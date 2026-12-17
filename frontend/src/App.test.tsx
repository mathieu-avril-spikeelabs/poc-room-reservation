import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type { Api, ApiResult, Reservation, Room } from "./api";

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
function fakeApi(days: Record<string, Reservation[] | Promise<DayResult>> = {}) {
  const listDay = vi.fn((room: string, date: string): Promise<DayResult> => {
    const day = days[`${room} ${date}`];
    if (day instanceof Promise) return day;
    return Promise.resolve({ kind: "ok", value: day ?? [] });
  });
  const api: Api = {
    listRooms: async () => ({ kind: "ok", value: rooms }),
    listDay,
    book: async () => ({ kind: "unreachable" }),
    cancel: async () => ({ kind: "unreachable" }),
  };
  return { api, listDay };
}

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
    await screen.findByText("13:00");
    expect(tableRows().map((r) => r[0])).toEqual(["5"]);

    // Retour à Atlas (réponse en attente), puis de nouveau Borée avant qu'Atlas réponde.
    days[`Atlas ${TODAY}`] = late.promise;
    fireEvent.change(screen.getByLabelText("Salle"), { target: { value: "Atlas" } });
    fireEvent.change(screen.getByLabelText("Salle"), { target: { value: "Borée" } });
    await screen.findByText("13:00");
    await act(async () => {
      late.resolve({ kind: "ok", value: atlasDays });
    });
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe(
      `Réservations du ${TODAY} — Borée`,
    );
    expect(tableRows().map((r) => r[0])).toEqual(["5"]);
    expect(screen.queryByText("09:00")).toBeNull();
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
});
