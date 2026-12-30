import { afterEach, describe, expect, it, vi } from "vitest";
import { type Api, createHttpApi, REQUEST_TIMEOUT_MS } from "./api";

/** Réponse simulée : statut et corps (objet sérialisé en JSON, ou texte brut). */
function response(status: number, body: unknown): Response {
  const text = typeof body === "string" ? body : JSON.stringify(body);
  return new Response(text, { status });
}

/** `fetch` simulé qui renvoie toujours la même réponse et mémorise ses appels. */
function fetchReturning(status: number, body: unknown) {
  return vi.fn<typeof fetch>(async () => response(status, body));
}

const atlas = { name: "Atlas", capacity: 8 };
const borea = { name: "Borée", capacity: 4 };
const reservation = {
  number: 7,
  room: "Atlas",
  date: "2027-01-15",
  start: "10:00",
  end: "11:00",
  participants: 5,
};

/** Les quatre opérations, appelées avec des arguments types. */
const operations: [string, (api: Api) => Promise<unknown>][] = [
  ["listRooms", (api) => api.listRooms()],
  ["listDay", (api) => api.listDay("Atlas", "2027-01-15")],
  [
    "book",
    (api) =>
      api.book("Atlas", { date: "2027-01-15", start: "10:00", end: "11:00", participants: 5 }),
  ],
  ["cancel", (api) => api.cancel(7)],
];

describe("f003 — api", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it("W2, W7 : URL et corps des quatre opérations", async () => {
    const fetchMock = fetchReturning(200, [atlas]);
    const api = createHttpApi(fetchMock);

    await api.listRooms();
    await api.listDay("Borée", "2027-01-15");
    await api.book("Atlas", { date: "2027-01-15", start: "10:00", end: "11:00", participants: 5 });
    await api.cancel(7);

    const calls = fetchMock.mock.calls;
    expect(calls).toHaveLength(4);

    expect(calls[0][0]).toBe("/api/rooms");
    expect(calls[0][1]?.method ?? "GET").toBe("GET");

    expect(calls[1][0]).toBe("/api/rooms/Bor%C3%A9e/reservations?date=2027-01-15");
    expect(calls[1][1]?.method ?? "GET").toBe("GET");

    expect(calls[2][0]).toBe("/api/rooms/Atlas/reservations");
    expect(calls[2][1]?.method).toBe("POST");
    expect(JSON.parse(String(calls[2][1]?.body))).toEqual({
      date: "2027-01-15",
      start: "10:00",
      end: "11:00",
      participants: 5,
    });
    expect(new Headers(calls[2][1]?.headers).get("Content-Type")).toBe("application/json");

    expect(calls[3][0]).toBe("/api/reservations/7");
    expect(calls[3][1]?.method).toBe("DELETE");
  });

  it("W6 : 2xx avec un corps du contrat → ok", async () => {
    expect(await createHttpApi(fetchReturning(200, [atlas, borea])).listRooms()).toEqual({
      kind: "ok",
      value: [atlas, borea],
    });
    const day = {
      room: "Atlas",
      date: "2027-01-15",
      reservations: [reservation],
    };
    expect(await createHttpApi(fetchReturning(200, day)).listDay("Atlas", "2027-01-15")).toEqual({
      kind: "ok",
      value: [reservation],
    });
    const emptyDay = { room: "Atlas", date: "2027-01-20", reservations: [], message: "Aucune" };
    expect(
      await createHttpApi(fetchReturning(200, emptyDay)).listDay("Atlas", "2027-01-20"),
    ).toEqual({ kind: "ok", value: [] });
    expect(
      await createHttpApi(fetchReturning(201, reservation)).book("Atlas", {
        date: "2027-01-15",
        start: "10:00",
        end: "11:00",
        participants: 5,
      }),
    ).toEqual({ kind: "ok", value: reservation });
    expect(await createHttpApi(fetchReturning(200, reservation)).cancel(7)).toEqual({
      kind: "ok",
      value: reservation,
    });
  });

  it("FR-009 : 4xx avec {code, message} → refused, message intact", async () => {
    const message =
      "Créneau déjà réservé : la salle est déjà réservée sur une partie du créneau demandé.";
    const fetchMock = fetchReturning(409, { code: "SLOT_ALREADY_BOOKED", message });
    for (const [, call] of operations) {
      expect(await call(createHttpApi(fetchMock))).toEqual({
        kind: "refused",
        code: "SLOT_ALREADY_BOOKED",
        message,
      });
    }
  });

  it("FR-011 : erreur réseau → unreachable, sans promesse rejetée", async () => {
    const fetchMock = vi.fn<typeof fetch>(async () => {
      throw new TypeError("Failed to fetch");
    });
    for (const [, call] of operations) {
      await expect(call(createHttpApi(fetchMock))).resolves.toEqual({ kind: "unreachable" });
    }
  });

  it("P2, SC-005 : 5xx ou corps hors contrat → unreachable", async () => {
    // Réponse du proxy quand l'API est arrêtée.
    for (const [, call] of operations) {
      expect(await call(createHttpApi(fetchReturning(502, "<html>Bad Gateway</html>")))).toEqual({
        kind: "unreachable",
      });
    }
    // 200 avec un corps qui n'est pas une liste de salles.
    expect(await createHttpApi(fetchReturning(200, {})).listRooms()).toEqual({
      kind: "unreachable",
    });
    // 200 avec une réservation à laquelle il manque `number`.
    const { number: _number, ...withoutNumber } = reservation;
    expect(
      await createHttpApi(
        fetchReturning(200, { room: "Atlas", date: "2027-01-15", reservations: [withoutNumber] }),
      ).listDay("Atlas", "2027-01-15"),
    ).toEqual({ kind: "unreachable" });
    expect(await createHttpApi(fetchReturning(200, withoutNumber)).cancel(7)).toEqual({
      kind: "unreachable",
    });
    // 400 dont le corps n'a pas `message`.
    expect(
      await createHttpApi(fetchReturning(400, { code: "INVALID_REQUEST" })).book("Atlas", {
        date: "",
        start: "",
        end: "",
        participants: "",
      }),
    ).toEqual({ kind: "unreachable" });
    // JSON illisible.
    expect(await createHttpApi(fetchReturning(200, "pas du JSON")).listRooms()).toEqual({
      kind: "unreachable",
    });
  });

  it("FR-011, CL9 : délai de 10 s → unreachable et requête annulée", async () => {
    vi.useFakeTimers();
    expect(REQUEST_TIMEOUT_MS).toBe(10_000);
    let signal: AbortSignal | undefined;
    const fetchMock = vi.fn<typeof fetch>((_input, init) => {
      signal = init?.signal ?? undefined;
      return new Promise<Response>(() => {});
    });
    let result: unknown = "en attente";
    void createHttpApi(fetchMock)
      .listRooms()
      .then((r) => {
        result = r;
      });

    await vi.advanceTimersByTimeAsync(9_999);
    expect(result).toBe("en attente");
    expect(signal?.aborted).toBe(false);

    await vi.advanceTimersByTimeAsync(1);
    expect(result).toEqual({ kind: "unreachable" });
    expect(signal?.aborted).toBe(true);
  });
});

describe("f004 — api", () => {
  const payload = { date: "2027-01-15", start: "14:00", end: "15:00", participants: 5 };
  const modified = { ...reservation, start: "14:00", end: "15:00" };

  afterEach(() => {
    vi.useRealTimers();
  });

  it("M1, M6 : modify envoie PATCH, l'en-tête JSON et les quatre champs", async () => {
    const fetchMock = fetchReturning(200, modified);
    await createHttpApi(fetchMock).modify(7, payload);
    expect(fetchMock).toHaveBeenCalledTimes(1);
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe("/api/reservations/7");
    expect(init?.method).toBe("PATCH");
    expect(new Headers(init?.headers).get("Content-Type")).toBe("application/json");
    expect(JSON.parse(String(init?.body))).toEqual(payload);
  });

  it("FR-013 : modify acceptée → ok avec la réservation renvoyée", async () => {
    expect(await createHttpApi(fetchReturning(200, modified)).modify(7, payload)).toEqual({
      kind: "ok",
      value: modified,
    });
  });

  it("FR-013 : modify refusée → refused, message intact", async () => {
    const message =
      "Réservation terminée : une réservation déjà terminée ne peut plus être modifiée.";
    const fetchMock = fetchReturning(422, { code: "RESERVATION_ENDED", message });
    expect(await createHttpApi(fetchMock).modify(7, payload)).toEqual({
      kind: "refused",
      code: "RESERVATION_ENDED",
      message,
    });
  });

  it("FR-013 : erreur réseau ou 5xx → unreachable", async () => {
    const down = vi.fn<typeof fetch>(async () => {
      throw new TypeError("Failed to fetch");
    });
    await expect(createHttpApi(down).modify(7, payload)).resolves.toEqual({ kind: "unreachable" });
    const proxy = fetchReturning(502, "<html>Bad Gateway</html>");
    expect(await createHttpApi(proxy).modify(7, payload)).toEqual({ kind: "unreachable" });
  });

  it("FR-014 : délai de 10 s → unreachable et requête annulée", async () => {
    vi.useFakeTimers();
    let signal: AbortSignal | undefined;
    const fetchMock = vi.fn<typeof fetch>((_input, init) => {
      signal = init?.signal ?? undefined;
      return new Promise<Response>(() => {});
    });
    let result: unknown = "en attente";
    void createHttpApi(fetchMock)
      .modify(7, payload)
      .then((r) => {
        result = r;
      });
    await vi.advanceTimersByTimeAsync(9_999);
    expect(result).toBe("en attente");
    await vi.advanceTimersByTimeAsync(1);
    expect(result).toEqual({ kind: "unreachable" });
    expect(signal?.aborted).toBe(true);
  });
});

describe("f005 — api", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  const criteria = { date: "2027-01-15", start: "10:00", end: "11:00", participants: 3 };

  /** Paramètres de requête de l'appel `index`, après vérification du chemin et de la méthode. */
  function sentParams(fetchMock: ReturnType<typeof fetchReturning>, index: number) {
    const [url, init] = fetchMock.mock.calls[index];
    expect(init?.method ?? "GET").toBe("GET");
    expect(init?.body).toBeUndefined();
    const parsed = new URL(String(url), "http://test");
    expect(parsed.pathname).toBe("/api/available-rooms");
    return Array.from(parsed.searchParams);
  }

  it("FR-012 : searchRooms transmet les quatre critères encodés, participants en texte", async () => {
    const fetchMock = fetchReturning(200, { rooms: [borea, atlas] });
    const api = createHttpApi(fetchMock);

    await api.searchRooms(criteria);
    await api.searchRooms({ ...criteria, participants: "3 & 4=é" });

    expect(fetchMock).toHaveBeenCalledTimes(2);
    expect(sentParams(fetchMock, 0)).toEqual([
      ["date", "2027-01-15"],
      ["start", "10:00"],
      ["end", "11:00"],
      ["participants", "3"],
    ]);
    // Sans encodage, `&` et `=` créeraient un paramètre de plus.
    expect(sentParams(fetchMock, 1)[3]).toEqual(["participants", "3 & 4=é"]);
    expect(sentParams(fetchMock, 1)).toHaveLength(4);
  });

  it("FR-012 : searchRooms transmet les valeurs vides telles quelles", async () => {
    const fetchMock = fetchReturning(200, { rooms: [atlas] });
    await createHttpApi(fetchMock).searchRooms({ date: "", start: "", end: "", participants: "" });
    expect(sentParams(fetchMock, 0)).toEqual([
      ["date", ""],
      ["start", ""],
      ["end", ""],
      ["participants", ""],
    ]);
  });

  it("FR-005, SC-005 : résultat conforme → ok, liste vide sans message → unreachable", async () => {
    const search = (body: unknown) =>
      createHttpApi(fetchReturning(200, body)).searchRooms(criteria);
    expect(await search({ rooms: [borea, atlas] })).toEqual({
      kind: "ok",
      value: { rooms: [borea, atlas] },
    });
    const empty = { rooms: [], message: "Aucune salle ne peut accueillir 9 personnes." };
    expect(await search(empty)).toEqual({ kind: "ok", value: empty });

    expect(await search({ rooms: [] })).toEqual({ kind: "unreachable" });
    // (complément) Autres corps hors contrat.
    expect(await search({ rooms: [], message: 9 })).toEqual({ kind: "unreachable" });
    expect(await search({ rooms: [{ name: "Atlas" }] })).toEqual({ kind: "unreachable" });
    expect(await search([atlas])).toEqual({ kind: "unreachable" });
  });

  it("FR-011 : searchRooms refusée (422) → refused, message intact", async () => {
    const message = "Créneau dans le passé : le créneau demandé est déjà terminé.";
    const api = createHttpApi(fetchReturning(422, { code: "SLOT_IN_PAST", message }));
    expect(await api.searchRooms(criteria)).toEqual({
      kind: "refused",
      code: "SLOT_IN_PAST",
      message,
    });
  });

  it("FR-012, CL9 : searchRooms sans résultat après 10 s → unreachable, réponse tardive ignorée", async () => {
    vi.useFakeTimers();
    let late: (r: Response) => void = () => {};
    const fetchMock = vi.fn<typeof fetch>(
      () =>
        new Promise<Response>((r) => {
          late = r;
        }),
    );
    const results: unknown[] = [];
    void createHttpApi(fetchMock)
      .searchRooms(criteria)
      .then((r) => results.push(r));

    await vi.advanceTimersByTimeAsync(9_999);
    expect(results).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(results).toEqual([{ kind: "unreachable" }]);

    late(response(200, { rooms: [atlas] }));
    await vi.advanceTimersByTimeAsync(0);
    expect(results).toEqual([{ kind: "unreachable" }]);
  });
});
