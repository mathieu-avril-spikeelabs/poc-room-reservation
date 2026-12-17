import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type { Api, ApiResult, Reservation, Room } from "./api";
import { formatBooked, formatCancelled } from "./messages";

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
) {
  const listDay = vi.fn((room: string, date: string): Promise<DayResult> => {
    const day = days[`${room} ${date}`];
    if (day instanceof Promise) return day;
    return Promise.resolve({ kind: "ok", value: day ?? [] });
  });
  const book = vi.fn(bookImpl);
  const cancel = vi.fn(cancelImpl);
  const api: Api = {
    listRooms: async () => ({ kind: "ok", value: rooms }),
    listDay,
    book,
    cancel,
  };
  return { api, listDay, book, cancel };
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
});
