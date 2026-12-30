import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import {
  type Api,
  type ApiResult,
  type AvailableRooms,
  createHttpApi,
  type Reservation,
  type Room,
} from "./api";
import { formatBooked, formatCancelled, formatModified } from "./messages";

const TODAY = "2027-01-15";

const rooms: Room[] = [
  { name: "Atlas", capacity: 8 },
  { name: "Borée", capacity: 4 },
];

/** Réservation de test (valeurs par défaut : Atlas, 2027-01-15). */
function resa(number: number, start: string, end: string, extra: Partial<Reservation> = {}) {
  return { number, room: "Atlas", date: TODAY, start, end, participants: 4, ...extra };
}

type DayResult = ApiResult<Reservation[]>;

/** Réponse différée : le test décide quand la journée arrive. */
function deferred() {
  let resolve: (value: DayResult) => void = () => {};
  const promise = new Promise<DayResult>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

/**
 * Api simulée en mémoire (research.md W5) : salles Atlas et Borée ; la journée de
 * `"{salle} {date}"` est lue dans `days` (vide par défaut). `listDay` est un espion.
 */
function fakeApi(
  days: Record<string, Reservation[] | Promise<DayResult>> = {},
  bookImpl: Api["book"] = async () => ({ kind: "unreachable" }),
  cancelImpl: Api["cancel"] = async () => ({ kind: "unreachable" }),
  roomsImpl: Api["listRooms"] = async () => ({ kind: "ok", value: rooms }),
  modifyImpl: Api["modify"] = async () => ({ kind: "unreachable" }),
  searchImpl: Api["searchRooms"] = async () => ({ kind: "unreachable" }),
) {
  const listDay = vi.fn((room: string, date: string): Promise<DayResult> => {
    const day = days[`${room} ${date}`];
    if (day instanceof Promise) return day;
    return Promise.resolve({ kind: "ok", value: day ?? [] });
  });
  const book = vi.fn(bookImpl);
  const cancel = vi.fn(cancelImpl);
  const listRooms = vi.fn(roomsImpl);
  const modify = vi.fn(modifyImpl);
  const searchRooms = vi.fn(searchImpl);
  const api: Api = {
    listRooms,
    listDay,
    book,
    cancel,
    modify,
    searchRooms,
  };
  return { api, listDay, book, cancel, listRooms, modify, searchRooms };
}

/** Sélectionne une valeur dans une liste ou un champ trouvé par son libellé. */
function choose(label: string, value: string) {
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
}

/** Options d'une liste trouvée par son libellé : `[valeur, texte]`. */
function optionsOf(label: string): [string, string][] {
  const select = screen.getByLabelText(label) as HTMLSelectElement;
  return Array.from(select.options).map((o) => [o.value, o.textContent ?? ""]);
}

/** Valeur d'un contrôle trouvé par son libellé. */
function controlValue(label: string): string {
  return (screen.getByLabelText(label) as HTMLInputElement | HTMLSelectElement).value;
}

/** Les 48 heures attendues, par 30 minutes (FR-015). */
const HOURS = Array.from(
  { length: 48 },
  (_, i) => `${String(Math.floor(i / 2)).padStart(2, "0")}:${i % 2 === 0 ? "00" : "30"}`,
);

function renderApp(api: Api) {
  return render(<App api={api} today={() => TODAY} />);
}

/** Lignes de données du tableau (sans la ligne d'en-tête), chaque ligne en liste de cellules. */
function tableRows(): string[][] {
  const table = screen.getByRole("table");
  return within(table)
    .getAllByRole("row")
    .slice(1)
    .map((row) =>
      within(row)
        .getAllByRole("cell")
        .map((c) => c.textContent ?? ""),
    );
}

describe("f003 — App", () => {
  afterEach(() => {
    cleanup();
  });

  it("FR-014 : titre « Réservation de salles » et rendu sans erreur", () => {
    renderApp(fakeApi().api);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Réservation de salles");
  });

  it("US1-1, US1-2 : salles dans l'ordre, Atlas et le jour même présélectionnés", async () => {
    const { api, listDay } = fakeApi();
    renderApp(api);
    const select = (await screen.findByLabelText("Salle")) as HTMLSelectElement;
    expect(select.tagName).toBe("SELECT");
    expect(Array.from(select.options).map((o) => o.textContent)).toEqual([
      "Atlas (8 places)",
      "Borée (4 places)",
    ]);
    expect(select.selectedOptions[0]?.textContent).toBe("Atlas (8 places)");
    expect((screen.getByLabelText("Date") as HTMLInputElement).value).toBe(TODAY);
    expect(
      (await screen.findByRole("heading", { level: 2, name: `Réservations du ${TODAY} — Atlas` }))
        .textContent,
    ).toBe(`Réservations du ${TODAY} — Atlas`);
    expect(listDay).toHaveBeenCalledWith("Atlas", TODAY);
  });

  it("US1-3 : trois réservations dans l'ordre fourni", async () => {
    const { api } = fakeApi({
      [`Atlas ${TODAY}`]: [
        resa(2, "09:00", "10:00", { participants: 3 }),
        resa(3, "11:00", "12:30", { participants: 6 }),
        resa(1, "14:00", "15:00", { participants: 8 }),
      ],
    });
    renderApp(api);
    await screen.findByRole("table");
    const headers = within(screen.getByRole("table"))
      .getAllByRole("columnheader")
      .map((h) => h.textContent);
    expect(headers.slice(0, 4)).toEqual(["N°", "Début", "Fin", "Participants"]);
    expect(tableRows().map((r) => r.slice(0, 4))).toEqual([
      ["2", "09:00", "10:00", "3"],
      ["3", "11:00", "12:30", "6"],
      ["1", "14:00", "15:00", "8"],
    ]);
  });

  it("US1-4, CL1 : « Chargement… » puis journée vide explicite", async () => {
    const day = deferred();
    const { api } = fakeApi({ [`Atlas ${TODAY}`]: day.promise });
    renderApp(api);
    expect((await screen.findByText("Chargement…")).getAttribute("role")).toBe("status");
    await act(async () => {
      day.resolve({ kind: "ok", value: [] });
    });
    expect(screen.getByText("Aucune réservation pour cette salle ce jour-là.")).toBeTruthy();
    expect(screen.queryByText("Chargement…")).toBeNull();
    expect(screen.queryByRole("table")).toBeNull();
  });

  it("US1-5, CL2 : changement de salle, réponse d'Atlas tardive ignorée", async () => {
    const late = deferred();
    const atlasDays = [resa(1, "09:00", "10:00")];
    const days: Record<string, Reservation[] | Promise<DayResult>> = {
      [`Atlas ${TODAY}`]: atlasDays,
      [`Borée ${TODAY}`]: [resa(5, "13:00", "14:00", { room: "Borée", participants: 2 })],
    };
    const { api, listDay } = fakeApi(days);
    renderApp(api);
    await screen.findByRole("table");
    expect(tableRows().map((r) => r[0])).toEqual(["1"]);

    fireEvent.change(screen.getByLabelText("Salle"), { target: { value: "Borée" } });
    await screen.findByRole("heading", { level: 2, name: `Réservations du ${TODAY} — Borée` });
    expect(listDay).toHaveBeenLastCalledWith("Borée", TODAY);
    await screen.findByRole("cell", { name: "13:00" });
    expect(tableRows().map((r) => r[0])).toEqual(["5"]);

    // Retour à Atlas (réponse en attente), puis de nouveau Borée avant qu'Atlas réponde.
    days[`Atlas ${TODAY}`] = late.promise;
    fireEvent.change(screen.getByLabelText("Salle"), { target: { value: "Atlas" } });
    fireEvent.change(screen.getByLabelText("Salle"), { target: { value: "Borée" } });
    await screen.findByRole("cell", { name: "13:00" });
    await act(async () => {
      late.resolve({ kind: "ok", value: atlasDays });
    });
    expect(screen.getByRole("heading", { level: 2, name: /^Réservations du/ }).textContent).toBe(
      `Réservations du ${TODAY} — Borée`,
    );
    expect(tableRows().map((r) => r[0])).toEqual(["5"]);
    expect(screen.queryByRole("cell", { name: "09:00" })).toBeNull();
  });

  it("US1-6, CL11 : une autre date affiche ses réservations, même terminées", async () => {
    const { api, listDay } = fakeApi({
      "Atlas 2027-01-14": [resa(4, "16:00", "17:00", { date: "2027-01-14", participants: 2 })],
    });
    renderApp(api);
    await screen.findByText("Aucune réservation pour cette salle ce jour-là.");
    fireEvent.change(screen.getByLabelText("Date"), { target: { value: "2027-01-14" } });
    await screen.findByRole("heading", { level: 2, name: "Réservations du 2027-01-14 — Atlas" });
    expect(listDay).toHaveBeenLastCalledWith("Atlas", "2027-01-14");
    await screen.findByRole("table");
    expect(tableRows().map((r) => r.slice(0, 4))).toEqual([["4", "16:00", "17:00", "2"]]);
  });

  it("US2-1, US2-2, SC-003 : réservation acceptée, confirmation et vue relue", async () => {
    const existing = resa(1, "14:00", "15:00");
    const days: Record<string, Reservation[]> = { [`Atlas ${TODAY}`]: [existing] };
    const booked = resa(2, "09:00", "10:00", { participants: 5 });
    const { api, listDay, book } = fakeApi(days, async () => {
      days[`Atlas ${TODAY}`] = [booked, existing];
      return { kind: "ok", value: booked };
    });
    renderApp(api);
    await screen.findByRole("table");
    expect(listDay).toHaveBeenCalledTimes(1);

    choose("Heure de début", "09:00");
    choose("Heure de fin", "10:00");
    choose("Nombre de participants", "5");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));

    const confirmation = await screen.findByText(formatBooked(booked));
    expect(confirmation.getAttribute("role")).toBe("status");
    expect(book).toHaveBeenCalledTimes(1);
    await screen.findByRole("cell", { name: "09:00" });
    expect(listDay).toHaveBeenCalledTimes(2);
    expect(tableRows().map((r) => r[1])).toEqual(["09:00", "14:00"]);
    expect(controlValue("Heure de début")).toBe("");
    expect(controlValue("Heure de fin")).toBe("");
    expect(controlValue("Nombre de participants")).toBe("");
    const room = screen.getByLabelText("Salle") as HTMLSelectElement;
    expect(room.selectedOptions[0]?.textContent).toBe("Atlas (8 places)");
    expect(controlValue("Date")).toBe(TODAY);
  });

  it("US2-3, FR-006 : la salle et la date affichées sont envoyées, participants convertis", async () => {
    const { api, book } = fakeApi({}, async (room, payload) => ({
      kind: "ok",
      value: resa(3, String(payload.start), String(payload.end), {
        room,
        date: payload.date,
        participants: Number(payload.participants),
      }),
    }));
    renderApp(api);
    await screen.findByText("Aucune réservation pour cette salle ce jour-là.");
    choose("Salle", "Borée");
    choose("Date", "2027-01-16");
    await screen.findByRole("heading", { level: 2, name: "Réservations du 2027-01-16 — Borée" });
    choose("Heure de début", "10:00");
    choose("Heure de fin", "11:30");
    choose("Nombre de participants", " 3 ");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    await screen.findByRole("button", { name: "Réserver" });
    expect(book).toHaveBeenCalledTimes(1);
    expect(book).toHaveBeenCalledWith("Borée", {
      date: "2027-01-16",
      start: "10:00",
      end: "11:30",
      participants: 3,
    });
  });

  it("US4-3, FR-015, CL5 : heures choisies dans deux listes identiques par 30 minutes", async () => {
    renderApp(fakeApi().api);
    await screen.findByLabelText("Heure de début");
    for (const label of ["Heure de début", "Heure de fin"]) {
      expect(screen.getByLabelText(label).tagName).toBe("SELECT");
    }
    const expected = [["", "non choisi"], ...HOURS.map((h) => [h, h])];
    expect(optionsOf("Heure de début")).toEqual(expected);
    expect(optionsOf("Heure de fin")).toEqual(expected);
    expect(optionsOf("Heure de début")).toHaveLength(49);
    choose("Heure de début", "14:00");
    expect(controlValue("Heure de début")).toBe("14:00");
    expect(optionsOf("Heure de fin")).toEqual(expected);
  });

  it("FR-013, CL3, P3 : une seule demande, contrôles désactivés pendant la demande", async () => {
    let answer: (value: ApiResult<Reservation>) => void = () => {};
    const { api, book } = fakeApi(
      {},
      () =>
        new Promise<ApiResult<Reservation>>((r) => {
          answer = r;
        }),
    );
    renderApp(api);
    await screen.findByText("Aucune réservation pour cette salle ce jour-là.");
    choose("Heure de début", "10:00");
    choose("Heure de fin", "11:00");
    choose("Nombre de participants", "2");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    fireEvent.click(screen.getByRole("button", { name: /^Réserv/ }));
    expect(book).toHaveBeenCalledTimes(1);

    const busy = screen.getByRole("button", { name: "Réservation en cours…" }) as HTMLButtonElement;
    expect(busy.disabled).toBe(true);
    const controls = ["Salle", "Date", "Heure de début", "Heure de fin", "Nombre de participants"];
    for (const label of controls) {
      expect((screen.getByLabelText(label) as HTMLInputElement).disabled).toBe(true);
    }

    await act(async () => {
      answer({ kind: "ok", value: resa(9, "10:00", "11:00", { participants: 2 }) });
    });
    const ready = screen.getByRole("button", { name: "Réserver" }) as HTMLButtonElement;
    expect(ready.disabled).toBe(false);
    for (const label of controls) {
      expect((screen.getByLabelText(label) as HTMLInputElement).disabled).toBe(false);
    }
    expect(book).toHaveBeenCalledTimes(1);
  });

  it("US3-1, US3-2, FR-007, W8 : confirmation puis renoncement, aucun appel", async () => {
    const { api, cancel } = fakeApi({ [`Atlas ${TODAY}`]: [resa(7, "10:00", "11:00")] });
    renderApp(api);
    await screen.findByRole("table");
    const ask = screen.getByRole("button", { name: "Annuler la réservation n° 7" });
    expect(ask.textContent).toBe("Annuler");

    fireEvent.click(ask);
    const panel = screen.getByRole("group", {
      name: "Annuler la réservation n° 7 (10:00–11:00) ?",
    });
    expect(within(panel).getByRole("button", { name: "Confirmer l'annulation" })).toBeTruthy();
    const giveUp = within(panel).getByRole("button", { name: "Renoncer" });
    expect(document.activeElement).toBe(giveUp);
    fireEvent.click(giveUp);
    expect(screen.queryByRole("group")).toBeNull();
    expect(cancel).not.toHaveBeenCalled();
    expect(tableRows().map((r) => r[0])).toEqual(["7"]);

    fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 7" }));
    const reopened = screen.getByRole("group", { name: /^Annuler la réservation n° 7/ });
    fireEvent.keyDown(reopened, { key: "Escape" });
    expect(screen.queryByRole("group")).toBeNull();
    expect(cancel).not.toHaveBeenCalled();
    expect(tableRows().map((r) => r[0])).toEqual(["7"]);
  });

  it("US3-3, US3-4, SC-003 : annulation acceptée, confirmation et vue relue", async () => {
    const kept = resa(6, "09:00", "10:00");
    const target = resa(7, "10:00", "11:00", { participants: 3 });
    const days: Record<string, Reservation[]> = { [`Atlas ${TODAY}`]: [kept, target] };
    const { api, listDay, cancel } = fakeApi(days, undefined, async () => {
      days[`Atlas ${TODAY}`] = [kept];
      return { kind: "ok", value: target };
    });
    renderApp(api);
    await screen.findByRole("table");
    expect(tableRows().map((r) => r[1])).toEqual(["09:00", "10:00"]);

    fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 7" }));
    fireEvent.click(screen.getByRole("button", { name: "Confirmer l'annulation" }));

    const confirmation = await screen.findByText(formatCancelled(target));
    expect(confirmation.getAttribute("role")).toBe("status");
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(cancel).toHaveBeenCalledWith(7);
    await screen.findByRole("table");
    await act(async () => {});
    expect(listDay).toHaveBeenCalledTimes(2);
    expect(tableRows().map((r) => r[1])).toEqual(["09:00"]);
    expect(screen.queryByRole("group")).toBeNull();
  });

  /** Refus du système (corps `{code, message}` de 001 ou 002). */
  function refusal(code: string, message: string): ApiResult<Reservation> {
    return { kind: "refused", code, message };
  }

  const SLOT_TAKEN =
    "Créneau déjà réservé : la salle est déjà réservée sur une partie du créneau demandé.";
  const BOOK_DOWN =
    "Le système de réservation est injoignable : la réservation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer.";
  const CANCEL_DOWN =
    "Le système de réservation est injoignable : l'annulation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer.";
  const ROOMS_DOWN =
    "Le système de réservation est injoignable : impossible d'afficher la liste des salles.";
  const DAY_DOWN =
    "Le système de réservation est injoignable : impossible d'afficher les réservations.";
  const VIEW_STALE =
    "La vue de la journée n'a pas pu être mise à jour : le système de réservation est injoignable.";
  const EMPTY_DAY = "Aucune réservation pour cette salle ce jour-là.";

  it("US4-1, FR-009, SC-004 : refus affiché tel quel, saisie et vue conservées", async () => {
    const { api, listDay, book } = fakeApi(
      { [`Atlas ${TODAY}`]: [resa(1, "10:00", "11:00")] },
      async () => refusal("SLOT_ALREADY_BOOKED", SLOT_TAKEN),
    );
    renderApp(api);
    await screen.findByRole("table");
    choose("Heure de début", "10:30");
    choose("Heure de fin", "11:30");
    choose("Nombre de participants", "3");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe(SLOT_TAKEN);
    expect(book).toHaveBeenCalledTimes(1);
    expect(controlValue("Heure de début")).toBe("10:30");
    expect(controlValue("Heure de fin")).toBe("11:30");
    expect(controlValue("Nombre de participants")).toBe("3");
    expect(tableRows().map((r) => r.slice(0, 3))).toEqual([["1", "10:00", "11:00"]]);
    expect(listDay).toHaveBeenCalledTimes(1);
  });

  it("US4-2, US4-4, US4-5, CL5, CL6, CL11 : chaque refus affiché tel quel, rien n'est bloqué", async () => {
    const cases: [string, string, string, string, string][] = [
      [
        "CAPACITY_EXCEEDED",
        "Capacité dépassée : la salle accueille au maximum 8 participants.",
        "10:00",
        "11:00",
        "9",
      ],
      [
        "SLOT_IN_PAST",
        "Créneau dans le passé : le créneau demandé est déjà terminé.",
        "08:00",
        "09:00",
        "2",
      ],
      [
        "INVALID_SLOT",
        "Créneau invalide : l'heure de fin doit être strictement postérieure à l'heure de début, le même jour.",
        "14:00",
        "13:00",
        "2",
      ],
      [
        "INVALID_PARTICIPANTS",
        "Nombre de participants invalide : il doit être un entier strictement positif.",
        "10:00",
        "11:00",
        "0",
      ],
      [
        "MISALIGNED_TIMES",
        "Horaires non alignés : le début et la fin doivent tomber sur une tranche de 30 minutes (minutes à 00 ou 30).",
        "10:00",
        "11:00",
        "2",
      ],
    ];
    let next = 0;
    const { api, book } = fakeApi({}, async () => {
      const [code, message] = cases[next];
      return refusal(code, message);
    });
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    for (const [i, [, message, start, end, participants]] of cases.entries()) {
      next = i;
      choose("Heure de début", start);
      choose("Heure de fin", end);
      choose("Nombre de participants", participants);
      fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
      expect((await screen.findByRole("alert")).textContent).toBe(message);
      expect(book).toHaveBeenCalledTimes(i + 1);
      expect(controlValue("Heure de début")).toBe(start);
      expect(controlValue("Heure de fin")).toBe(end);
      expect(controlValue("Nombre de participants")).toBe(participants);
    }
  });

  it("US4-6, US4-7, CL8 : refus d'annulation affichés tels quels, ligne conservée", async () => {
    const ENDED = "Réservation terminée : une réservation déjà terminée ne peut plus être annulée.";
    const UNKNOWN = "Réservation inconnue : aucune réservation ne porte ce numéro.";
    const answers = [
      refusal("RESERVATION_ENDED", ENDED),
      refusal("RESERVATION_NOT_FOUND", UNKNOWN),
    ];
    const { api, cancel } = fakeApi(
      { [`Atlas ${TODAY}`]: [resa(3, "08:00", "09:00")] },
      undefined,
      async () => answers[cancel.mock.calls.length - 1],
    );
    renderApp(api);
    await screen.findByRole("table");
    // CL8 : une réservation terminée propose bien « Annuler ».
    for (const expected of [ENDED, UNKNOWN]) {
      fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 3" }));
      fireEvent.click(screen.getByRole("button", { name: "Confirmer l'annulation" }));
      await screen.findByText(expected);
      expect(screen.getByRole("alert").textContent).toBe(expected);
      expect(tableRows().map((r) => r[0])).toEqual(["3"]);
    }
    expect(cancel).toHaveBeenCalledTimes(2);
  });

  it("US4-8, CL10, SC-005 : réservation injoignable, puis nouvel essai sans ressaisie", async () => {
    let up = false;
    const booked = resa(2, "10:00", "11:00", { participants: 3 });
    const { api, book } = fakeApi({}, async () =>
      up ? { kind: "ok", value: booked } : { kind: "unreachable" },
    );
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    choose("Heure de début", "10:00");
    choose("Heure de fin", "11:00");
    choose("Nombre de participants", "3");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe(BOOK_DOWN);
    expect(alert.textContent).not.toMatch(/refus/i);
    expect(screen.queryByText(/confirmée :/)).toBeNull();
    expect(controlValue("Heure de début")).toBe("10:00");
    expect(controlValue("Heure de fin")).toBe("11:00");
    expect(controlValue("Nombre de participants")).toBe("3");

    up = true;
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    await screen.findByText(formatBooked(booked));
    expect(book).toHaveBeenCalledTimes(2);
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("US4-9, CL10, P4 : salles puis journée injoignables, « Réessayer »", async () => {
    let up = false;
    const days: Record<string, Reservation[] | Promise<DayResult>> = {};
    const { api, listRooms, listDay } = fakeApi({ ...days }, undefined, undefined, async () =>
      up ? { kind: "ok", value: rooms } : { kind: "unreachable" },
    );
    renderApp(api);
    expect((await screen.findByText(ROOMS_DOWN)).textContent).toBe(ROOMS_DOWN);
    expect(screen.queryByLabelText("Salle")).toBeNull();
    expect(screen.queryByRole("heading", { level: 2, name: /^Réservations du/ })).toBeNull();
    expect(listDay).not.toHaveBeenCalled();

    up = true;
    fireEvent.click(screen.getByRole("button", { name: "Réessayer" }));
    await screen.findByText(EMPTY_DAY);
    expect(listRooms).toHaveBeenCalledTimes(2);
    expect(screen.getByLabelText("Salle")).toBeTruthy();
    expect(screen.queryByText(ROOMS_DOWN)).toBeNull();

    listDay.mockImplementation(async () => ({ kind: "unreachable" }));
    choose("Date", "2027-01-16");
    await screen.findByText(DAY_DOWN);
    expect(screen.queryByText(EMPTY_DAY)).toBeNull();
    expect(screen.queryByRole("table")).toBeNull();
    const calls = listDay.mock.calls.length;
    fireEvent.click(screen.getByRole("button", { name: "Réessayer" }));
    await screen.findByText(DAY_DOWN);
    expect(listDay).toHaveBeenCalledTimes(calls + 1);
    expect(listDay).toHaveBeenLastCalledWith("Atlas", "2027-01-16");
  });

  it("FR-011, SC-005 : annulation injoignable", async () => {
    const { api, cancel } = fakeApi({ [`Atlas ${TODAY}`]: [resa(7, "10:00", "11:00")] });
    renderApp(api);
    await screen.findByRole("table");
    fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 7" }));
    fireEvent.click(screen.getByRole("button", { name: "Confirmer l'annulation" }));
    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe(CANCEL_DOWN);
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(tableRows().map((r) => r[0])).toEqual(["7"]);
    expect(screen.queryByText(/annulée :/)).toBeNull();
  });

  it("P1, FR-010 : journée refusée (date vidée), motif affiché", async () => {
    const INVALID = "Indiquez une date valide.";
    const { api, listDay } = fakeApi({
      "Atlas ": Promise.resolve({ kind: "refused", code: "INVALID_REQUEST", message: INVALID }),
    });
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    choose("Date", "");
    await screen.findByText(INVALID);
    expect(listDay).toHaveBeenLastCalledWith("Atlas", "");
    expect(screen.queryByRole("table")).toBeNull();
    expect(screen.queryByText(EMPTY_DAY)).toBeNull();
  });

  it("US4-10, FR-012 : la confirmation remplace le refus", async () => {
    const booked = resa(2, "11:00", "12:00", { participants: 3 });
    const { api } = fakeApi({ [`Atlas ${TODAY}`]: [resa(1, "10:00", "11:00")] }, async (_r, p) =>
      p.start === "10:30"
        ? refusal("SLOT_ALREADY_BOOKED", SLOT_TAKEN)
        : { kind: "ok", value: booked },
    );
    renderApp(api);
    await screen.findByRole("table");
    choose("Heure de début", "10:30");
    choose("Heure de fin", "11:30");
    choose("Nombre de participants", "3");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    await screen.findByText(SLOT_TAKEN);

    choose("Heure de début", "11:00");
    choose("Heure de fin", "12:00");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    await screen.findByText(formatBooked(booked));
    expect(screen.queryByText(SLOT_TAKEN)).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("CL9, W6 : délai de 10 s dépassé", async () => {
    vi.useFakeTimers();
    try {
      let late: (r: Response) => void = () => {};
      const fetchMock = vi.fn<typeof fetch>((input, init) => {
        const url = String(input);
        if (init?.method === "POST") {
          return new Promise<Response>((r) => {
            late = r;
          });
        }
        if (url === "/api/rooms") return Promise.resolve(new Response(JSON.stringify(rooms)));
        return Promise.resolve(new Response(JSON.stringify({ reservations: [] })));
      });
      render(<App api={createHttpApi(fetchMock)} today={() => TODAY} />);
      await act(async () => {
        await vi.advanceTimersByTimeAsync(0);
      });
      expect(screen.getByText(EMPTY_DAY)).toBeTruthy();
      choose("Heure de début", "10:00");
      choose("Heure de fin", "11:00");
      choose("Nombre de participants", "3");
      fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
      await act(async () => {
        await vi.advanceTimersByTimeAsync(9_999);
      });
      expect(screen.queryByRole("alert")).toBeNull();
      await act(async () => {
        await vi.advanceTimersByTimeAsync(1);
      });
      expect(screen.getByRole("alert").textContent).toBe(BOOK_DOWN);
      const submit = screen.getByRole("button", { name: "Réserver" }) as HTMLButtonElement;
      expect(submit.disabled).toBe(false);
      expect(controlValue("Heure de début")).toBe("10:00");
      expect(controlValue("Nombre de participants")).toBe("3");

      // Réponse 201 tardive : sans effet.
      const body = JSON.stringify(resa(9, "10:00", "11:00", { participants: 3 }));
      await act(async () => {
        late(new Response(body, { status: 201 }));
        await vi.advanceTimersByTimeAsync(0);
      });
      expect(screen.getByRole("alert").textContent).toBe(BOOK_DOWN);
      expect(screen.queryByText(/confirmée :/)).toBeNull();
      expect(controlValue("Heure de début")).toBe("10:00");
    } finally {
      vi.useRealTimers();
    }
  });

  it("CL7, FR-011 : vue non mise à jour après une réservation acceptée", async () => {
    const booked = resa(2, "10:00", "11:00", { participants: 3 });
    const { api, listDay } = fakeApi({}, async () => ({ kind: "ok", value: booked }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    listDay.mockImplementation(async () => ({ kind: "unreachable" }));
    choose("Heure de début", "10:00");
    choose("Heure de fin", "11:00");
    choose("Nombre de participants", "3");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    await screen.findByText(VIEW_STALE);
    expect(screen.getByText(formatBooked(booked)).getAttribute("role")).toBe("status");
    expect(screen.getByRole("button", { name: "Réessayer" })).toBeTruthy();
    expect(screen.queryByText(EMPTY_DAY)).toBeNull();
  });

  it("CL4, FR-010, W7 : champ vide transmis tel quel", async () => {
    const INVALID = "Choisissez une heure de début.";
    const { api, book } = fakeApi({}, async () => refusal("INVALID_REQUEST", INVALID));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    choose("Heure de fin", "11:00");
    expect(controlValue("Heure de début")).toBe("");
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    expect((await screen.findByRole("alert")).textContent).toBe(INVALID);
    expect(book).toHaveBeenCalledWith("Atlas", {
      date: TODAY,
      start: "",
      end: "11:00",
      participants: "",
    });
    expect(controlValue("Heure de début")).toBe("");
    expect(controlValue("Heure de fin")).toBe("11:00");
    expect(controlValue("Nombre de participants")).toBe("");
  });

  it("FR-014 : libellés visibles, éléments natifs", async () => {
    const { api } = fakeApi(
      { [`Atlas ${TODAY}`]: [resa(7, "10:00", "11:00")] },
      undefined,
      undefined,
    );
    renderApp(api);
    await screen.findByRole("table");
    const tags: Record<string, string> = {
      Salle: "SELECT",
      Date: "INPUT",
      "Heure de début": "SELECT",
      "Heure de fin": "SELECT",
      "Nombre de participants": "INPUT",
    };
    for (const [label, tag] of Object.entries(tags)) {
      expect(screen.getByLabelText(label).tagName).toBe(tag);
    }
    expect(screen.getByRole("button", { name: "Réserver" }).tagName).toBe("BUTTON");
    fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 7" }));
    expect(screen.getByRole("button", { name: "Confirmer l'annulation" }).tagName).toBe("BUTTON");
    expect(screen.getByRole("button", { name: "Renoncer" }).tagName).toBe("BUTTON");
    fireEvent.click(screen.getByRole("button", { name: "Renoncer" }));

    // « Réessayer » : journée injoignable.
    cleanup();
    const down = fakeApi();
    down.listDay.mockImplementation(async () => ({ kind: "unreachable" }));
    renderApp(down.api);
    expect((await screen.findByRole("button", { name: "Réessayer" })).tagName).toBe("BUTTON");
  });
});

describe("f004 — App", () => {
  afterEach(() => {
    cleanup();
  });

  const SLOT_TAKEN =
    "Créneau déjà réservé : la salle est déjà réservée sur une partie du créneau demandé.";
  const UNKNOWN = "Réservation inconnue : aucune réservation ne porte ce numéro.";
  const MODIFY_DOWN =
    "Le système de réservation est injoignable : la modification n'a pas pu être confirmée. Vérifiez la journée avant de réessayer.";
  const VIEW_STALE =
    "La vue de la journée n'a pas pu être mise à jour : le système de réservation est injoignable.";

  const first = resa(1, "10:00", "11:00", { participants: 5 });
  const noon = resa(2, "12:00", "13:00", { participants: 2 });
  const FIELDS = ["Date", "Heure de début", "Heure de fin", "Nombre de participants"];

  function button(name: string) {
    return screen.getByRole("button", { name }) as HTMLButtonElement;
  }

  /** Formulaire de modification ouvert (nommé par son titre). */
  function editForm() {
    return screen.getByRole("form", { name: /^Modifier la réservation n° / });
  }

  function editField(label: string) {
    return within(editForm()).getByLabelText(label) as HTMLInputElement | HTMLSelectElement;
  }

  function editValues() {
    return FIELDS.map((label) => editField(label).value);
  }

  function edit(label: string, value: string) {
    fireEvent.change(editField(label), { target: { value } });
  }

  /** Champ du formulaire « Nouvelle réservation ». */
  function bookingField(label: string) {
    const form = screen.getByRole("form", { name: "Nouvelle réservation" });
    return within(form).getByLabelText(label) as HTMLInputElement | HTMLSelectElement;
  }

  function save() {
    fireEvent.click(within(editForm()).getByRole("button", { name: "Enregistrer" }));
  }

  /** Affiche la journée (n° 1 à 10:00 et n° 2 à 12:00 par défaut) et ouvre la modification de la n° 1. */
  async function openFirst(
    modifyImpl?: Api["modify"],
    days: Record<string, Reservation[] | Promise<DayResult>> = {
      [`Atlas ${TODAY}`]: [first, noon],
    },
    others: { book?: Api["book"]; cancel?: Api["cancel"] } = {},
  ) {
    const fake = fakeApi(days, others.book, others.cancel, undefined, modifyImpl);
    renderApp(fake.api);
    await screen.findByRole("table");
    fireEvent.click(button("Modifier la réservation n° 1"));
    return fake;
  }

  it("US3-1, FR-010, P1, P2 : formulaire prérempli, focus sur « Date », aucun appel", async () => {
    const { modify } = await openFirst();
    expect(button("Modifier la réservation n° 1").textContent).toBe("Modifier");
    const title = within(editForm()).getByRole("heading", { level: 2 });
    expect(title.textContent).toBe("Modifier la réservation n° 1 — salle Atlas");
    expect(within(editForm()).queryByLabelText("Salle")).toBeNull();
    expect(editValues()).toEqual([TODAY, "10:00", "11:00", "5"]);
    const expected = [["", "non choisi"], ...HOURS.map((h) => [h, h])];
    expect(expected).toHaveLength(49);
    for (const label of ["Heure de début", "Heure de fin"]) {
      const { options } = editField(label) as HTMLSelectElement;
      expect(Array.from(options).map((o) => [o.value, o.textContent])).toEqual(expected);
    }
    expect(document.activeElement).toBe(editField("Date"));

    // contracts/ui.md §2 : une seule modification ouverte, « Annuler » reste actif.
    for (const n of [1, 2]) {
      expect(button(`Modifier la réservation n° ${n}`).disabled).toBe(true);
      expect(button(`Annuler la réservation n° ${n}`).disabled).toBe(false);
    }
    expect(modify).not.toHaveBeenCalled();
  });

  it("US3-2, FR-012, SC-001 : acceptée, message, vue relue, formulaire fermé", async () => {
    const moved = { ...first, start: "14:00", end: "15:00" };
    const days = { [`Atlas ${TODAY}`]: [first, noon] };
    const { modify, listDay } = await openFirst(async () => {
      days[`Atlas ${TODAY}`] = [noon, moved];
      return { kind: "ok", value: moved };
    }, days);
    edit("Heure de début", "14:00");
    edit("Heure de fin", "15:00");
    save();

    const confirmation = await screen.findByText(
      "Réservation n° 1 modifiée : salle Atlas, le 2027-01-15, de 14:00 à 15:00, pour 5 participant(s).",
    );
    expect(confirmation.getAttribute("role")).toBe("status");
    await screen.findByRole("cell", { name: "14:00" });
    expect(tableRows().map((r) => r.slice(0, 2))).toEqual([
      ["2", "12:00"],
      ["1", "14:00"],
    ]);
    expect(screen.queryByRole("form", { name: /^Modifier/ })).toBeNull();
    expect(button("Modifier la réservation n° 1").disabled).toBe(false);
    expect(listDay).toHaveBeenCalledTimes(2);
    expect(modify).toHaveBeenCalledTimes(1);
    expect(modify).toHaveBeenCalledWith(1, {
      date: TODAY,
      start: "14:00",
      end: "15:00",
      participants: 5,
    });
  });

  it("US3-5, FR-012 : autre date, vue conservée et ligne disparue", async () => {
    const moved = { ...first, date: "2027-01-16" };
    const days = { [`Atlas ${TODAY}`]: [first, noon] };
    const { listDay } = await openFirst(async () => {
      days[`Atlas ${TODAY}`] = [noon];
      return { kind: "ok", value: moved };
    }, days);
    edit("Date", "2027-01-16");
    // Changer la date dans la modification ne change pas la vue (contracts/ui.md §2).
    expect(listDay).toHaveBeenCalledTimes(1);
    save();
    expect((await screen.findByText(formatModified(moved))).textContent).toContain("2027-01-16");
    await screen.findByRole("table");
    expect(tableRows().map((r) => r[0])).toEqual(["2"]);
    expect(controlValue("Date")).toBe(TODAY);
    expect(listDay).toHaveBeenLastCalledWith("Atlas", TODAY);
    expect(
      screen.getByRole("heading", { level: 2, name: `Réservations du ${TODAY} — Atlas` }),
    ).toBeTruthy();
  });

  it("US3-3, FR-011 : renoncer, aucun appel, ligne d'origine", async () => {
    const { modify, listDay } = await openFirst();
    edit("Heure de début", "15:00");
    edit("Heure de fin", "16:00");
    fireEvent.click(within(editForm()).getByRole("button", { name: "Renoncer à la modification" }));
    expect(screen.queryByRole("form", { name: /^Modifier/ })).toBeNull();
    expect(tableRows()[0].slice(0, 4)).toEqual(["1", "10:00", "11:00", "5"]);
    expect(modify).not.toHaveBeenCalled();
    expect(listDay).toHaveBeenCalledTimes(1);

    // La saisie abandonnée n'est pas reprise à la réouverture.
    fireEvent.click(button("Modifier la réservation n° 1"));
    expect(editValues()).toEqual([TODAY, "10:00", "11:00", "5"]);
  });

  it("FR-011, CL14 : changer la salle ou la date de la vue ferme sans appel", async () => {
    for (const [label, value] of [
      ["Salle", "Borée"],
      ["Date", "2027-01-16"],
    ]) {
      const { modify } = await openFirst();
      edit("Heure de début", "15:00");
      // Premier contrôle de ce libellé : celui de la vue, placé avant la modification.
      fireEvent.change(screen.getAllByLabelText(label)[0], { target: { value } });
      expect(screen.queryByRole("form", { name: /^Modifier/ })).toBeNull();
      await screen.findByText("Aucune réservation pour cette salle ce jour-là.");
      expect(modify).not.toHaveBeenCalled();
      cleanup();
    }
  });

  it("US3-4, FR-013, SC-005 : refus affiché tel quel, saisie et vue conservées", async () => {
    const { listDay } = await openFirst(async () => ({
      kind: "refused",
      code: "SLOT_ALREADY_BOOKED",
      message: SLOT_TAKEN,
    }));
    edit("Heure de début", "10:30");
    edit("Heure de fin", "11:30");
    save();
    expect((await screen.findByRole("alert")).textContent).toBe(SLOT_TAKEN);
    expect(editValues()).toEqual([TODAY, "10:30", "11:30", "5"]);
    expect(tableRows().map((r) => r.slice(0, 3))).toEqual([
      ["1", "10:00", "11:00"],
      ["2", "12:00", "13:00"],
    ]);
    expect(listDay).toHaveBeenCalledTimes(1);
  });

  it("CL13, P2 : réservation annulée entre-temps, motif affiché, formulaire ouvert", async () => {
    const days = { [`Atlas ${TODAY}`]: [first, noon] };
    const { modify } = await openFirst(
      async () => ({ kind: "refused", code: "RESERVATION_NOT_FOUND", message: UNKNOWN }),
      days,
      {
        cancel: async () => {
          days[`Atlas ${TODAY}`] = [noon];
          return { kind: "ok", value: first };
        },
      },
    );
    edit("Heure de début", "10:30");
    fireEvent.click(button("Annuler la réservation n° 1"));
    fireEvent.click(button("Confirmer l'annulation"));
    await screen.findByText(formatCancelled(first));
    await screen.findByRole("table");
    expect(tableRows().map((r) => r[0])).toEqual(["2"]);
    expect(editValues()).toEqual([TODAY, "10:30", "11:00", "5"]);

    save();
    expect((await screen.findByRole("alert")).textContent).toBe(UNKNOWN);
    expect(modify).toHaveBeenCalledTimes(1);
    expect(editValues()).toEqual([TODAY, "10:30", "11:00", "5"]);
  });

  it("US3-6, FR-013, SC-005, P5 : injoignable, puis second envoi sans ressaisie", async () => {
    let up = false;
    const moved = { ...first, start: "14:00", end: "15:00" };
    const { modify, listDay } = await openFirst(async () =>
      up ? { kind: "ok", value: moved } : { kind: "unreachable" },
    );
    edit("Heure de début", "14:00");
    edit("Heure de fin", "15:00");
    save();
    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe(MODIFY_DOWN);
    expect(alert.textContent).not.toMatch(/refus/i);
    expect(editValues()).toEqual([TODAY, "14:00", "15:00", "5"]);
    expect(listDay).toHaveBeenCalledTimes(1);

    up = true;
    save();
    await screen.findByText(formatModified(moved));
    expect(screen.queryByRole("alert")).toBeNull();
    expect(modify).toHaveBeenCalledTimes(2);
    expect(modify.mock.calls[1]).toEqual(modify.mock.calls[0]);
  });

  it("FR-012 : acceptée mais journée injoignable, confirmation conservée", async () => {
    const { listDay } = await openFirst(async () => ({ kind: "ok", value: first }));
    listDay.mockImplementation(async () => ({ kind: "unreachable" }));
    save();
    await screen.findByText(VIEW_STALE);
    expect(screen.getByText(formatModified(first)).getAttribute("role")).toBe("status");
    expect(button("Réessayer")).toBeTruthy();
  });

  it("CL6, FR-014, M6 : date vidée et participants « abc » transmis tels quels", async () => {
    const INVALID = "Indiquez une date valide.";
    const { modify } = await openFirst(async () => ({
      kind: "refused",
      code: "INVALID_REQUEST",
      message: INVALID,
    }));
    edit("Date", "");
    edit("Nombre de participants", "abc");
    save();
    expect((await screen.findByRole("alert")).textContent).toBe(INVALID);
    expect(modify).toHaveBeenCalledWith(1, {
      date: "",
      start: "10:00",
      end: "11:00",
      participants: "abc",
    });
    expect(editValues()).toEqual(["", "10:00", "11:00", "abc"]);
  });

  it("CL4, M6 : valeurs identiques transmises avec les quatre champs et acceptées", async () => {
    const { modify } = await openFirst(async () => ({ kind: "ok", value: first }));
    save();
    await screen.findByText(formatModified(first));
    expect(modify).toHaveBeenCalledTimes(1);
    expect(modify).toHaveBeenCalledWith(1, {
      date: TODAY,
      start: "10:00",
      end: "11:00",
      participants: 5,
    });
  });

  /** Tous les contrôles affichés (boutons, listes, champs). */
  function controls() {
    return Array.from(
      document.querySelectorAll<HTMLButtonElement | HTMLSelectElement | HTMLInputElement>(
        "button, select, input",
      ),
    );
  }

  it("FR-014 : demande en cours signalée, contrôles désactivés, un seul appel", async () => {
    let answer: (value: ApiResult<Reservation>) => void = () => {};
    const { modify } = await openFirst(
      () =>
        new Promise<ApiResult<Reservation>>((r) => {
          answer = r;
        }),
    );
    save();
    const busy = within(editForm()).getByRole("button", {
      name: "Enregistrement en cours…",
    }) as HTMLButtonElement;
    fireEvent.click(busy);
    fireEvent.submit(editForm());
    expect(modify).toHaveBeenCalledTimes(1);
    // Vue (2), lignes (4), modification (6), nouvelle réservation (4), recherche de 005 (5).
    expect(controls()).toHaveLength(21);
    expect(controls().filter((c) => !c.disabled)).toEqual([]);
    expect(button("Réserver").disabled).toBe(true);

    await act(async () => {
      answer({ kind: "refused", code: "SLOT_ALREADY_BOOKED", message: SLOT_TAKEN });
    });
    expect(within(editForm()).getByRole("button", { name: "Enregistrer" })).toBeTruthy();
    // Seuls les « Modifier » restent désactivés : la modification est toujours ouverte.
    expect(
      controls()
        .filter((c) => c.disabled)
        .map((c) => c.getAttribute("aria-label")),
    ).toEqual(["Modifier la réservation n° 1", "Modifier la réservation n° 2"]);
    expect(modify).toHaveBeenCalledTimes(1);
  });

  it("FR-014 : une réservation en cours désactive aussi la modification", async () => {
    const { book } = await openFirst(undefined, undefined, {
      book: () => new Promise<ApiResult<Reservation>>(() => {}),
    });
    fireEvent.click(button("Réserver"));
    expect(book).toHaveBeenCalledTimes(1);
    expect(controls().filter((c) => !c.disabled)).toEqual([]);
    expect(within(editForm()).getByRole("button", { name: "Enregistrer" })).toBeTruthy();
  });

  it("FR-014 : le panneau d'annulation resté ouvert est désactivé pendant l'enregistrement", async () => {
    const { cancel } = await openFirst(() => new Promise<ApiResult<Reservation>>(() => {}));
    fireEvent.click(button("Annuler la réservation n° 2"));
    expect(button("Confirmer l'annulation").disabled).toBe(false);
    save();
    expect(button("Confirmer l'annulation").disabled).toBe(true);
    expect(controls().filter((c) => !c.disabled)).toEqual([]);
    expect(cancel).not.toHaveBeenCalled();
  });

  it("FR-014 : saisie de « Nouvelle réservation » intacte après ouverture, refus, acceptation", async () => {
    let accept = false;
    const fake = fakeApi(
      { [`Atlas ${TODAY}`]: [first, noon] },
      undefined,
      undefined,
      undefined,
      async () =>
        accept
          ? { kind: "ok", value: first }
          : { kind: "refused", code: "SLOT_ALREADY_BOOKED", message: SLOT_TAKEN },
    );
    renderApp(fake.api);
    await screen.findByRole("table");
    choose("Heure de début", "16:00");
    choose("Heure de fin", "17:00");
    choose("Nombre de participants", "3");
    const typed = () =>
      ["Heure de début", "Heure de fin", "Nombre de participants"].map(
        (label) => bookingField(label).value,
      );

    fireEvent.click(button("Modifier la réservation n° 1"));
    edit("Heure de début", "12:30");
    expect(typed()).toEqual(["16:00", "17:00", "3"]);
    save();
    await screen.findByText(SLOT_TAKEN);
    expect(typed()).toEqual(["16:00", "17:00", "3"]);
    accept = true;
    save();
    await screen.findByText(formatModified(first));
    expect(typed()).toEqual(["16:00", "17:00", "3"]);
  });

  it("FR-014 : libellés visibles et éléments natifs dans la modification", async () => {
    await openFirst();
    expect(editForm().tagName).toBe("FORM");
    expect(FIELDS.map((label) => editField(label).tagName)).toEqual([
      "INPUT",
      "SELECT",
      "SELECT",
      "INPUT",
    ]);
    expect(editField("Date").getAttribute("type")).toBe("date");
    expect(editField("Nombre de participants").getAttribute("inputmode")).toBe("numeric");
    for (const label of FIELDS) expect(editField(label).labels?.[0]?.textContent).toContain(label);
    const save = within(editForm()).getByRole("button", { name: "Enregistrer" });
    expect([save.tagName, save.getAttribute("type")]).toEqual(["BUTTON", "submit"]);
    const giveUp = within(editForm()).getByRole("button", { name: "Renoncer à la modification" });
    expect([giveUp.tagName, giveUp.getAttribute("type")]).toEqual(["BUTTON", "button"]);
  });
});

describe("f005 — App", () => {
  afterEach(() => {
    cleanup();
  });

  const EMPTY_DAY = "Aucune réservation pour cette salle ce jour-là.";
  const SEARCH_DOWN =
    "Le système de réservation est injoignable : la recherche n'a pas pu aboutir. Vous pouvez la relancer.";
  const ZONE = "Trouver une salle libre";
  /** Contrôles de saisie des deux zones (contracts/ui.md §1 de 003 et de 005). */
  const DAY_CONTROLS = [
    "Salle",
    "Date",
    "Heure de début",
    "Heure de fin",
    "Nombre de participants",
  ];
  const SEARCH_CONTROLS = [
    "Date de la réunion",
    "Début de la réunion",
    "Fin de la réunion",
    "Participants à la réunion",
  ];
  /** Résultat de US1-1. */
  const both: AvailableRooms = {
    rooms: [
      { name: "Borée", capacity: 4 },
      { name: "Atlas", capacity: 8 },
    ],
  };

  /** Api dont la recherche répond `answer()` ; les autres opérations comme `fakeApi`. */
  function searchApi(
    answer: () => ApiResult<AvailableRooms> | Promise<ApiResult<AvailableRooms>>,
    days: Record<string, Reservation[]> = {},
    bookImpl?: Api["book"],
    cancelImpl?: Api["cancel"],
  ) {
    return fakeApi(days, bookImpl, cancelImpl, undefined, undefined, async () => answer());
  }

  /** Remplit les critères de US1-1, sauf ajustement. */
  function fillSearch({
    date = "2027-01-20",
    start = "10:00",
    end = "11:00",
    participants = "3",
  } = {}) {
    choose("Date de la réunion", date);
    choose("Début de la réunion", start);
    choose("Fin de la réunion", end);
    choose("Participants à la réunion", participants);
  }

  /** Critères affichés, dans l'ordre de l'écran. */
  const searchValues = () => SEARCH_CONTROLS.map(controlValue);

  async function submitSearch() {
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Rechercher" }));
    });
  }

  /** Salles proposées (sans leur bouton), dans l'ordre affiché ; `null` si aucune liste. */
  function foundRooms(): string[] | null {
    const list = screen.queryByRole("list");
    if (list === null) return null;
    return within(list)
      .getAllByRole("listitem")
      .map((li) => {
        const text = li.cloneNode(true) as HTMLElement;
        for (const button of text.querySelectorAll("button")) button.remove();
        return text.textContent?.trim() ?? "";
      });
  }

  const RESERVE_BOREA = "Réserver la salle Borée";
  const RESERVE_ATLAS = "Réserver la salle Atlas";
  /** Noms accessibles des boutons « Réserver la salle … ». */
  const reserveButtons = () =>
    screen
      .queryAllByRole("button", { name: /^Réserver la salle / })
      .map((b) => b.getAttribute("aria-label"));

  async function reserve(name: string) {
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name }));
    });
  }

  /** Zone de recherche, pour vérifier l'emplacement d'un message (contracts/ui.md §2). */
  function searchZone(): HTMLElement {
    return screen.getByRole("form", { name: ZONE }).closest("section") as HTMLElement;
  }

  /** Borée réservée depuis la recherche de US2-1. */
  const boreaBooked = resa(12, "10:00", "11:00", { room: "Borée", participants: 3 });

  const resultHeading = () => screen.queryByRole("heading", { level: 3 });
  const isDisabled = (el: HTMLElement) => (el as HTMLInputElement | HTMLButtonElement).disabled;

  it("US1-7, FR-006 : à l'ouverture, date du jour, reste vide, ni résultat ni message", async () => {
    const { api, searchRooms } = searchApi(() => ({ kind: "ok", value: both }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    expect(screen.getByRole("heading", { level: 2, name: ZONE })).toBeTruthy();
    expect(screen.getByRole("form", { name: ZONE })).toBeTruthy();
    expect(searchValues()).toEqual([TODAY, "", "", ""]);
    expect(resultHeading()).toBeNull();
    expect(foundRooms()).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
    // Seul `status` : la journée vide de 003.
    expect(screen.getAllByRole("status").map((e) => e.textContent)).toEqual([EMPTY_DAY]);
    expect(searchRooms).not.toHaveBeenCalled();
  });

  it("Q2 : zone absente tant que les salles ne sont pas chargées ou sont injoignables", async () => {
    let answer: (value: ApiResult<Room[]>) => void = () => {};
    const { api } = fakeApi(
      {},
      undefined,
      undefined,
      () =>
        new Promise((r) => {
          answer = r;
        }),
    );
    renderApp(api);
    expect(screen.getByText("Chargement des salles…")).toBeTruthy();
    expect(screen.queryByRole("heading", { name: ZONE })).toBeNull();
    await act(async () => {
      answer({ kind: "unreachable" });
    });
    expect(screen.getByRole("button", { name: "Réessayer" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: ZONE })).toBeNull();
  });

  it("US1-1, FR-007 : un seul appel, rappel des critères, salles avec nom et capacité", async () => {
    const { api, searchRooms, listDay } = searchApi(() => ({ kind: "ok", value: both }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ participants: " 3 " });
    await submitSearch();
    expect(searchRooms).toHaveBeenCalledTimes(1);
    expect(searchRooms).toHaveBeenCalledWith({
      date: "2027-01-20",
      start: "10:00",
      end: "11:00",
      participants: 3,
    });
    expect(resultHeading()?.textContent).toBe(
      "Résultat pour le 2027-01-20, de 10:00 à 11:00, 3 participant(s)",
    );
    expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
    expect(screen.queryByRole("alert")).toBeNull();
    // FR-006 : la vue de la journée ne suit pas les critères de recherche.
    expect(controlValue("Date")).toBe(TODAY);
    expect(listDay).toHaveBeenCalledTimes(1);
  });

  it("FR-007 : ordre fourni conservé, même non trié", async () => {
    const unsorted: AvailableRooms = {
      rooms: [
        { name: "Atlas", capacity: 8 },
        { name: "Borée", capacity: 4 },
        { name: "Cassiopée", capacity: 6 },
      ],
    };
    const { api } = searchApi(() => ({ kind: "ok", value: unsorted }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ participants: "5" });
    await submitSearch();
    // Borée (4 places) est affichée pour 5 participants : l'interface ne filtre pas non plus.
    expect(foundRooms()).toEqual(["Atlas (8 places)", "Borée (4 places)", "Cassiopée (6 places)"]);
  });

  it("FR-012, Q3 : « Recherche en cours… », contrôles des deux zones et du panneau désactivés", async () => {
    let answer: (value: ApiResult<AvailableRooms>) => void = () => {};
    const { api, searchRooms, cancel, book } = searchApi(
      () =>
        new Promise((r) => {
          answer = r;
        }),
      { [`Atlas ${TODAY}`]: [resa(7, "10:00", "11:00")] },
    );
    renderApp(api);
    await screen.findByRole("table");
    fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 7" }));
    fillSearch();
    await submitSearch();

    const busy = screen.getByRole("button", { name: "Recherche en cours…" });
    expect(screen.queryByRole("button", { name: "Rechercher" })).toBeNull();
    for (const label of [...DAY_CONTROLS, ...SEARCH_CONTROLS]) {
      expect(isDisabled(screen.getByLabelText(label)), label).toBe(true);
    }
    // Tous les boutons : recherche, réservation, annulation, panneau de confirmation.
    const names = screen.getAllByRole("button").map((b) => b.textContent);
    expect(names).toEqual([
      "Modifier",
      "Annuler",
      "Confirmer l'annulation",
      "Renoncer",
      "Réserver",
      "Recherche en cours…",
    ]);
    for (const button of screen.getAllByRole("button")) {
      expect(isDisabled(button), button.textContent ?? "").toBe(true);
    }
    const panel = screen.getByRole("group");
    fireEvent.keyDown(panel, { key: "Escape" });
    expect(screen.getByRole("group")).toBe(panel);
    fireEvent.click(busy);
    expect(searchRooms).toHaveBeenCalledTimes(1);

    await act(async () => {
      answer({ kind: "ok", value: both });
    });
    for (const label of [...DAY_CONTROLS, ...SEARCH_CONTROLS]) {
      expect(isDisabled(screen.getByLabelText(label)), label).toBe(false);
    }
    expect(isDisabled(screen.getByRole("button", { name: "Rechercher" }))).toBe(false);
    fireEvent.keyDown(screen.getByRole("group"), { key: "Escape" });
    expect(screen.queryByRole("group")).toBeNull();
    expect(cancel).not.toHaveBeenCalled();
    expect(book).not.toHaveBeenCalled();
  });

  it("US2-4, FR-010 : un critère modifié retire les salles proposées", async () => {
    const { api, searchRooms } = searchApi(() => ({ kind: "ok", value: both }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    const changes = [
      ["Date de la réunion", "2027-01-21"],
      ["Début de la réunion", "09:30"],
      ["Fin de la réunion", "12:00"],
      ["Participants à la réunion", "4"],
    ];
    for (const [label, value] of changes) {
      fillSearch();
      await submitSearch();
      expect(foundRooms()).toHaveLength(2);
      choose(label, value);
      expect(foundRooms()).toBeNull();
      expect(resultHeading()).toBeNull();
      expect(controlValue(label)).toBe(value);
    }
    expect(searchRooms).toHaveBeenCalledTimes(changes.length);
  });

  it("FR-010 : changer la salle ou la date de la vue conserve les salles proposées", async () => {
    const { api, searchRooms } = searchApi(() => ({ kind: "ok", value: both }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch();
    await submitSearch();
    choose("Salle", "Borée");
    choose("Date", "2027-01-16");
    await screen.findByRole("heading", { level: 2, name: "Réservations du 2027-01-16 — Borée" });
    await screen.findByText(EMPTY_DAY);
    expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
    expect(searchRooms).toHaveBeenCalledTimes(1);
  });

  it("FR-010, CL8 : réservation puis annulation acceptées dans la vue retirent les salles", async () => {
    const booked = resa(7, "14:00", "15:00");
    const { api } = searchApi(
      () => ({ kind: "ok", value: both }),
      { [`Atlas ${TODAY}`]: [booked] },
      async () => ({ kind: "ok", value: booked }),
      async () => ({ kind: "ok", value: booked }),
    );
    renderApp(api);
    await screen.findByRole("table");
    fillSearch();
    await submitSearch();
    expect(foundRooms()).toHaveLength(2);
    fireEvent.click(screen.getByRole("button", { name: "Réserver" }));
    await screen.findByText(formatBooked(booked));
    expect(foundRooms()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);

    await submitSearch();
    expect(foundRooms()).toHaveLength(2);
    fireEvent.click(await screen.findByRole("button", { name: "Annuler la réservation n° 7" }));
    expect(foundRooms()).toHaveLength(2);
    fireEvent.click(screen.getByRole("button", { name: "Confirmer l'annulation" }));
    await screen.findByText(formatCancelled(booked));
    expect(foundRooms()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
  });

  it("FR-010, CL8, CL12 : une modification refusée garde les salles, acceptée elle les retire", async () => {
    const listed = resa(7, "14:00", "15:00");
    const moved = { ...listed, start: "10:00", end: "11:00" };
    const refusal = "Créneau déjà réservé : la salle est déjà réservée.";
    const answers: ApiResult<Reservation>[] = [
      { kind: "refused", code: "SLOT_ALREADY_BOOKED", message: refusal },
      { kind: "ok", value: moved },
    ];
    const { api, modify, searchRooms } = fakeApi(
      { [`Atlas ${TODAY}`]: [listed] },
      undefined,
      undefined,
      undefined,
      async () => answers.shift() ?? { kind: "unreachable" },
      async () => ({ kind: "ok", value: both }),
    );
    renderApp(api);
    await screen.findByRole("table");
    fillSearch();
    await submitSearch();
    fireEvent.click(screen.getByRole("button", { name: "Modifier la réservation n° 7" }));
    expect(foundRooms()).toHaveLength(2);

    fireEvent.click(screen.getByRole("button", { name: "Enregistrer" }));
    await screen.findByText(refusal);
    expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);

    fireEvent.click(screen.getByRole("button", { name: "Enregistrer" }));
    await screen.findByText(formatModified(moved));
    expect(foundRooms()).toBeNull();
    expect(resultHeading()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
    expect(modify).toHaveBeenCalledTimes(2);
    expect(searchRooms).toHaveBeenCalledTimes(1);
  });

  it("CL13 : réserver une salle proposée ferme la modification ouverte sur une autre journée", async () => {
    const { api, modify } = searchApi(
      () => ({ kind: "ok", value: both }),
      { [`Atlas ${TODAY}`]: [resa(7, "14:00", "15:00")] },
      async () => ({ kind: "ok", value: boreaBooked }),
    );
    renderApp(api);
    await screen.findByRole("table");
    fireEvent.click(screen.getByRole("button", { name: "Modifier la réservation n° 7" }));
    fillSearch({ date: TODAY });
    await submitSearch();
    expect(screen.getByRole("form", { name: /^Modifier la réservation n° 7/ })).toBeTruthy();
    await reserve(RESERVE_BOREA);
    expect(screen.queryByRole("form", { name: /^Modifier/ })).toBeNull();
    expect(modify).not.toHaveBeenCalled();
  });

  it("US3-1, FR-005, FR-007 : aucune salle, message du système tel quel et critères rappelés", async () => {
    const message = "Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8.";
    const { api } = searchApi(() => ({ kind: "ok", value: { rooms: [], message } }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ participants: "9" });
    await submitSearch();
    expect(screen.getByText(message).getAttribute("role")).toBe("status");
    expect(resultHeading()?.textContent).toBe(
      "Résultat pour le 2027-01-20, de 10:00 à 11:00, 9 participant(s)",
    );
    expect(foundRooms()).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "9"]);
  });

  it("US3-3, FR-011 : recherche refusée, motif tel quel, aucune salle, saisie conservée", async () => {
    const message =
      "Créneau invalide : l'heure de fin doit être strictement postérieure à l'heure de début, le même jour.";
    const { api, searchRooms } = searchApi(() => ({
      kind: "refused",
      code: "INVALID_SLOT",
      message,
    }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ start: "14:00", end: "13:00" });
    await submitSearch();
    expect(searchRooms).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("alert").textContent).toBe(message);
    expect(foundRooms()).toBeNull();
    expect(resultHeading()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "14:00", "13:00", "3"]);
  });

  it("US3-8, FR-012 : recherche injoignable, puis relancée avec succès sans recharger", async () => {
    let up = false;
    const { api, searchRooms } = searchApi(() =>
      up ? { kind: "ok", value: both } : { kind: "unreachable" },
    );
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch();
    await submitSearch();
    expect(screen.getByRole("alert").textContent).toBe(SEARCH_DOWN);
    expect(foundRooms()).toBeNull();
    expect(resultHeading()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);

    up = true;
    await submitSearch();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
    expect(searchRooms).toHaveBeenCalledTimes(2);
  });

  it("FR-006, FR-012 : contrôles natifs trouvés par leur libellé, 49 options par liste", async () => {
    renderApp(fakeApi().api);
    await screen.findByText(EMPTY_DAY);
    expect(SEARCH_CONTROLS.map((label) => screen.getByLabelText(label).tagName)).toEqual([
      "INPUT",
      "SELECT",
      "SELECT",
      "INPUT",
    ]);
    expect(screen.getByLabelText("Date de la réunion").getAttribute("type")).toBe("date");
    const participants = screen.getByLabelText("Participants à la réunion");
    expect(participants.getAttribute("inputmode")).toBe("numeric");
    const submit = screen.getByRole("button", { name: "Rechercher" });
    expect([submit.tagName, submit.getAttribute("type")]).toEqual(["BUTTON", "submit"]);

    const expected = [["", "non choisi"], ...HOURS.map((h) => [h, h])];
    expect(expected).toHaveLength(49);
    expect(optionsOf("Début de la réunion")).toEqual(expected);
    choose("Début de la réunion", "14:00");
    expect(optionsOf("Fin de la réunion")).toEqual(expected);
  });

  it("US2-1, FR-008, SC-003 : « Réserver » envoie une seule demande, critères exacts, sans confirmation", async () => {
    const { api, book, searchRooms } = searchApi(
      () => ({ kind: "ok", value: both }),
      {},
      async () => ({ kind: "ok", value: boreaBooked }),
    );
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ date: TODAY, participants: " 3 " });
    await submitSearch();
    expect(reserveButtons()).toEqual([RESERVE_BOREA, RESERVE_ATLAS]);
    const button = screen.getByRole("button", { name: RESERVE_BOREA });
    expect(button.textContent).toBe("Réserver");
    expect(screen.queryByText(/prochaine version/)).toBeNull();

    await reserve(RESERVE_BOREA);
    expect(book).toHaveBeenCalledTimes(1);
    expect(book).toHaveBeenCalledWith("Borée", {
      date: TODAY,
      start: "10:00",
      end: "11:00",
      participants: 3,
    });
    expect(screen.queryByRole("group")).toBeNull();
    expect(screen.getByText(formatBooked(boreaBooked)).getAttribute("role")).toBe("status");
    expect(searchRooms).toHaveBeenCalledTimes(1);
  });

  it("US2-2, US2-3, US2-5, FR-009, FR-012 : vue sur la salle réservée, recherche vidée, puis Atlas seule", async () => {
    const days: Record<string, Reservation[]> = {};
    const { api, listDay } = searchApi(
      () => ({
        kind: "ok",
        value: days[`Borée ${TODAY}`] ? { rooms: [{ name: "Atlas", capacity: 8 }] } : both,
      }),
      days,
      async () => {
        days[`Borée ${TODAY}`] = [boreaBooked];
        return { kind: "ok", value: boreaBooked };
      },
    );
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    choose("Date", "2027-01-20");
    await screen.findByText(EMPTY_DAY);
    choose("Heure de début", "14:00");
    choose("Heure de fin", "15:00");
    choose("Nombre de participants", "6");
    fillSearch({ date: TODAY });
    await submitSearch();
    await reserve(RESERVE_BOREA);

    expect(screen.getByText(formatBooked(boreaBooked))).toBeTruthy();
    expect(
      screen.getByRole("heading", { level: 2, name: `Réservations du ${TODAY} — Borée` }),
    ).toBeTruthy();
    expect(DAY_CONTROLS.map(controlValue)).toEqual(["Borée", TODAY, "14:00", "15:00", "6"]);
    expect(listDay).toHaveBeenLastCalledWith("Borée", TODAY);
    expect(tableRows().map((r) => r.slice(0, 4))).toEqual([["12", "10:00", "11:00", "3"]]);
    expect(foundRooms()).toBeNull();
    expect(resultHeading()).toBeNull();
    expect(searchValues()).toEqual([TODAY, "", "", ""]);

    fillSearch({ date: TODAY });
    await submitSearch();
    expect(foundRooms()).toEqual(["Atlas (8 places)"]);
    expect(reserveButtons()).toEqual([RESERVE_ATLAS]);
    expect(screen.queryByText(formatBooked(boreaBooked))).toBeNull();
  });

  it("US2-4 : un critère modifié retire tout bouton « Réserver la salle … »", async () => {
    const { api, book } = searchApi(() => ({ kind: "ok", value: both }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch();
    await submitSearch();
    choose("Participants à la réunion", "4");
    expect(reserveButtons()).toEqual([]);
    expect(book).not.toHaveBeenCalled();
  });

  it("FR-012 : « Réservation en cours… » sur le seul bouton choisi, contrôles des deux zones désactivés", async () => {
    let answer: (value: ApiResult<Reservation>) => void = () => {};
    const { api, book, cancel, searchRooms } = searchApi(
      () => ({ kind: "ok", value: both }),
      { [`Atlas ${TODAY}`]: [resa(7, "10:00", "11:00")] },
      () =>
        new Promise((r) => {
          answer = r;
        }),
    );
    renderApp(api);
    await screen.findByRole("table");
    fireEvent.click(screen.getByRole("button", { name: "Annuler la réservation n° 7" }));
    fillSearch();
    await submitSearch();
    await reserve(RESERVE_BOREA);

    const busy = screen.getByRole("button", { name: "Réservation en cours…" });
    expect(busy.closest("li")?.textContent).toContain("Borée (4 places)");
    expect(screen.getAllByRole("button").map((b) => b.textContent)).toEqual([
      "Modifier",
      "Annuler",
      "Confirmer l'annulation",
      "Renoncer",
      "Réserver",
      "Rechercher",
      "Réservation en cours…",
      "Réserver",
    ]);
    expect(reserveButtons()).toEqual([RESERVE_ATLAS]);
    for (const label of [...DAY_CONTROLS, ...SEARCH_CONTROLS]) {
      expect(isDisabled(screen.getByLabelText(label)), label).toBe(true);
    }
    for (const button of screen.getAllByRole("button")) {
      expect(isDisabled(button), button.textContent ?? "").toBe(true);
    }
    fireEvent.click(busy);
    fireEvent.click(screen.getByRole("button", { name: RESERVE_ATLAS }));
    expect(book).toHaveBeenCalledTimes(1);
    expect(searchRooms).toHaveBeenCalledTimes(1);

    await act(async () => {
      answer({ kind: "unreachable" });
    });
    expect(reserveButtons()).toEqual([RESERVE_BOREA, RESERVE_ATLAS]);
    for (const el of [
      ...[...DAY_CONTROLS, ...SEARCH_CONTROLS].map((label) => screen.getByLabelText(label)),
      ...screen.getAllByRole("button"),
    ]) {
      expect(isDisabled(el)).toBe(false);
    }
    expect(cancel).not.toHaveBeenCalled();
  });

  it("US3-7, FR-011 : réservation refusée, motif dans la zone de recherche, liste et saisie en place", async () => {
    const message = "Créneau déjà réservé : une réservation existante chevauche ce créneau.";
    const { api, book, listDay } = searchApi(
      () => ({ kind: "ok", value: both }),
      {},
      async () => ({ kind: "refused", code: "SLOT_ALREADY_BOOKED", message }),
    );
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch();
    await submitSearch();
    await reserve(RESERVE_BOREA);
    expect(book).toHaveBeenCalledTimes(1);
    expect(screen.getAllByRole("alert")).toHaveLength(1);
    expect(within(searchZone()).getByRole("alert").textContent).toBe(message);
    expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
    expect(reserveButtons()).toEqual([RESERVE_BOREA, RESERVE_ATLAS]);
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
    expect([controlValue("Salle"), controlValue("Date")]).toEqual(["Atlas", TODAY]);
    expect(listDay).toHaveBeenCalledTimes(1);
  });

  it("CL10, FR-012 : réservation injoignable, « non confirmée » avec la salle et la date", async () => {
    const { api } = searchApi(() => ({ kind: "ok", value: both }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch();
    await submitSearch();
    await reserve(RESERVE_BOREA);
    expect(within(searchZone()).getByRole("alert").textContent).toBe(
      "Le système de réservation est injoignable : la réservation de la salle Borée n'a pas pu être confirmée. Vérifiez la journée du 2027-01-20 pour cette salle avant de réessayer.",
    );
    expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
  });

  it("US3-1, US3-2, FR-005, SC-005 : aucune salle assez grande, puis salles déjà réservées, jamais ensemble", async () => {
    const tooSmall = "Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8.";
    const allBooked =
      "Toutes les salles assez grandes sont déjà réservées sur tout ou partie de ce créneau.";
    let message = tooSmall;
    const { api, searchRooms } = searchApi(() => ({ kind: "ok", value: { rooms: [], message } }));
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ participants: "9" });
    await submitSearch();
    const zoneStatuses = () =>
      within(searchZone())
        .queryAllByRole("status")
        .map((e) => e.textContent);
    expect(zoneStatuses()).toEqual([tooSmall]);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(foundRooms()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "9"]);

    message = allBooked;
    choose("Participants à la réunion", "5");
    expect(zoneStatuses()).toEqual([]);
    await submitSearch();
    expect(zoneStatuses()).toEqual([allBooked]);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(foundRooms()).toBeNull();
    expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "5"]);
    expect(searchRooms).toHaveBeenCalledTimes(2);
  });

  it.each([
    {
      ref: "créneau invalide",
      criteria: { start: "14:00", end: "13:00" },
      sent: { start: "14:00", end: "13:00", participants: 3 },
      code: "INVALID_SLOT",
      message:
        "Créneau invalide : l'heure de fin doit être strictement postérieure à l'heure de début, le même jour.",
    },
    {
      ref: "participants invalides",
      criteria: { participants: "0" },
      sent: { start: "10:00", end: "11:00", participants: 0 },
      code: "INVALID_PARTICIPANTS",
      message: "Nombre de participants invalide : il doit être un entier strictement positif.",
    },
    {
      ref: "créneau passé",
      criteria: { date: TODAY, start: "09:00", end: "10:00" },
      sent: { date: TODAY, start: "09:00", end: "10:00", participants: 3 },
      code: "SLOT_IN_PAST",
      message: "Créneau dans le passé : le créneau demandé est déjà terminé.",
    },
    {
      ref: "heure de début non choisie",
      criteria: { start: "" },
      sent: { start: "", end: "11:00", participants: 3 },
      code: "INVALID_REQUEST",
      message: "Choisissez une heure de début.",
    },
    {
      ref: "horaires non alignés",
      criteria: {},
      sent: { start: "10:00", end: "11:00", participants: 3 },
      code: "MISALIGNED_TIMES",
      message:
        "Horaires non alignés : le début et la fin doivent tomber sur une tranche de 30 minutes (minutes à 00 ou 30).",
    },
  ])(
    "US3-3 à US3-6, CL4, CL5, FR-011 : $ref, motif tel quel, saisie conservée, recherche relancée",
    async ({ criteria, sent, code, message }) => {
      let refused = true;
      const { api, searchRooms } = searchApi(() =>
        refused ? { kind: "refused", code, message } : { kind: "ok", value: both },
      );
      renderApp(api);
      await screen.findByText(EMPTY_DAY);
      fillSearch(criteria);
      const typed = searchValues();
      await submitSearch();
      expect(searchRooms).toHaveBeenCalledTimes(1);
      expect(searchRooms).toHaveBeenCalledWith({ date: "2027-01-20", ...sent });
      expect(within(searchZone()).getByRole("alert").textContent).toBe(message);
      expect(foundRooms()).toBeNull();
      expect(resultHeading()).toBeNull();
      expect(searchValues()).toEqual(typed);

      refused = false;
      await submitSearch();
      expect(searchRooms).toHaveBeenCalledTimes(2);
      expect(screen.queryByRole("alert")).toBeNull();
      expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
    },
  );

  it.each([
    {
      ref: "créneau déjà réservé",
      code: "SLOT_ALREADY_BOOKED",
      message: "Créneau déjà réservé : une réservation existante chevauche ce créneau.",
    },
    {
      ref: "créneau devenu passé",
      code: "SLOT_IN_PAST",
      message: "Créneau dans le passé : le créneau demandé est déjà terminé.",
    },
  ])(
    "US3-7, CL7, FR-011 : $ref, refus pour Borée, puis Atlas réservée depuis la même liste",
    async ({ code, message }) => {
      const atlasBooked = resa(13, "10:00", "11:00", { date: "2027-01-20", participants: 3 });
      const { api, book, listDay, searchRooms } = searchApi(
        () => ({ kind: "ok", value: both }),
        {},
        async (room) =>
          room === "Borée"
            ? { kind: "refused", code, message }
            : { kind: "ok", value: atlasBooked },
      );
      renderApp(api);
      await screen.findByText(EMPTY_DAY);
      fillSearch();
      await submitSearch();
      await reserve(RESERVE_BOREA);
      expect(within(searchZone()).getByRole("alert").textContent).toBe(message);
      expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
      expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
      expect([controlValue("Salle"), controlValue("Date")]).toEqual(["Atlas", TODAY]);
      expect(listDay).toHaveBeenCalledTimes(1);

      await reserve(RESERVE_ATLAS);
      expect(book.mock.calls.map(([room]) => room)).toEqual(["Borée", "Atlas"]);
      expect(book).toHaveBeenLastCalledWith("Atlas", {
        date: "2027-01-20",
        start: "10:00",
        end: "11:00",
        participants: 3,
      });
      expect(screen.getByText(formatBooked(atlasBooked))).toBeTruthy();
      expect(screen.queryByRole("alert")).toBeNull();
      expect(screen.queryByText(message)).toBeNull();
      expect(controlValue("Date")).toBe("2027-01-20");
      expect(searchRooms).toHaveBeenCalledTimes(1);
    },
  );

  /** Avance l'horloge simulée et laisse React appliquer les réponses. */
  async function advance(ms: number) {
    await act(async () => {
      await vi.advanceTimersByTimeAsync(ms);
    });
  }

  /** `fetch` simulé : salles et journées vides servies, `held` décide des demandes retenues. */
  function heldFetch(held: (url: string, init?: RequestInit) => boolean) {
    const pending: ((r: Response) => void)[] = [];
    const fetchMock = vi.fn<typeof fetch>((input, init) => {
      const url = String(input);
      if (held(url, init)) return new Promise<Response>((r) => pending.push(r));
      if (url === "/api/rooms") return Promise.resolve(new Response(JSON.stringify(rooms)));
      if (url.startsWith("/api/available-rooms"))
        return Promise.resolve(new Response(JSON.stringify(both)));
      return Promise.resolve(new Response(JSON.stringify({ reservations: [] })));
    });
    return { fetchMock, pending };
  }

  it("CL10, Q1, FR-012 : réservation sans réponse en 10 s, « non confirmée » conservée, réponse tardive ignorée", async () => {
    vi.useFakeTimers();
    try {
      const { fetchMock, pending } = heldFetch((_url, init) => init?.method === "POST");
      render(<App api={createHttpApi(fetchMock)} today={() => TODAY} />);
      await advance(0);
      fillSearch();
      fireEvent.click(screen.getByRole("button", { name: "Rechercher" }));
      await advance(0);
      fireEvent.click(screen.getByRole("button", { name: RESERVE_BOREA }));
      await advance(9_999);
      expect(screen.queryByRole("alert")).toBeNull();
      expect(isDisabled(screen.getByLabelText("Salle"))).toBe(true);
      await advance(1);
      const down =
        "Le système de réservation est injoignable : la réservation de la salle Borée n'a pas pu être confirmée. Vérifiez la journée du 2027-01-20 pour cette salle avant de réessayer.";
      expect(within(searchZone()).getByRole("alert").textContent).toBe(down);
      expect(isDisabled(screen.getByLabelText("Salle"))).toBe(false);

      // Q1 : l'utilisateur va vérifier la journée de Borée, la consigne reste lisible.
      choose("Salle", "Borée");
      await advance(0);
      expect(within(searchZone()).getByRole("alert").textContent).toBe(down);

      // Réponse 201 tardive : sans effet.
      expect(pending).toHaveLength(1);
      const calls = fetchMock.mock.calls.length;
      await act(async () => {
        pending[0]?.(new Response(JSON.stringify(boreaBooked), { status: 201 }));
        await vi.advanceTimersByTimeAsync(0);
      });
      expect(within(searchZone()).getByRole("alert").textContent).toBe(down);
      expect(screen.queryByText(/confirmée :/)).toBeNull();
      expect(foundRooms()).toEqual(["Borée (4 places)", "Atlas (8 places)"]);
      expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
      expect([controlValue("Salle"), controlValue("Date")]).toEqual(["Borée", TODAY]);
      expect(fetchMock).toHaveBeenCalledTimes(calls);
    } finally {
      vi.useRealTimers();
    }
  });

  it("US3-8, CL9, FR-012 : recherche sans réponse en 10 s, contrôles réactivés, réponse tardive ignorée", async () => {
    vi.useFakeTimers();
    try {
      const { fetchMock, pending } = heldFetch((url) => url.startsWith("/api/available-rooms"));
      render(<App api={createHttpApi(fetchMock)} today={() => TODAY} />);
      await advance(0);
      fillSearch();
      fireEvent.click(screen.getByRole("button", { name: "Rechercher" }));
      const controls = [...DAY_CONTROLS, ...SEARCH_CONTROLS];
      const disabled = () => controls.map((label) => isDisabled(screen.getByLabelText(label)));
      await advance(9_999);
      expect(screen.queryByRole("alert")).toBeNull();
      expect(disabled()).toEqual(controls.map(() => true));
      await advance(1);
      expect(within(searchZone()).getByRole("alert").textContent).toBe(SEARCH_DOWN);
      expect(disabled()).toEqual(controls.map(() => false));
      expect(isDisabled(screen.getByRole("button", { name: "Rechercher" }))).toBe(false);

      // Réponse 200 tardive : sans effet.
      expect(pending).toHaveLength(1);
      await act(async () => {
        pending[0]?.(new Response(JSON.stringify(both)));
        await vi.advanceTimersByTimeAsync(0);
      });
      expect(within(searchZone()).getByRole("alert").textContent).toBe(SEARCH_DOWN);
      expect(foundRooms()).toBeNull();
      expect(resultHeading()).toBeNull();
      expect(searchValues()).toEqual(["2027-01-20", "10:00", "11:00", "3"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("CL11, FR-009 : réservation acceptée mais journée non relue, confirmation et panne ensemble", async () => {
    const { api, listDay } = searchApi(
      () => ({ kind: "ok", value: both }),
      {},
      async () => ({ kind: "ok", value: boreaBooked }),
    );
    renderApp(api);
    await screen.findByText(EMPTY_DAY);
    fillSearch({ date: TODAY });
    await submitSearch();
    listDay.mockImplementation(async () => ({ kind: "unreachable" }));
    await reserve(RESERVE_BOREA);
    expect(listDay).toHaveBeenLastCalledWith("Borée", TODAY);
    expect(formatBooked(boreaBooked)).toContain("n° 12");
    expect(screen.getAllByRole("status").map((e) => e.textContent)).toEqual([
      "La vue de la journée n'a pas pu être mise à jour : le système de réservation est injoignable.",
      formatBooked(boreaBooked),
    ]);
    expect(screen.queryByText(EMPTY_DAY)).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
