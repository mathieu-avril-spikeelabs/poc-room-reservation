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
      expect(await call(createHttpApi(fetchReturning(502, "<html>Bad Gateway</html>")))).toEqual(
        { kind: "unreachable" },
      );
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
