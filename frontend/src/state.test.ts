import { describe, expect, it } from "vitest";
import type { Reservation, Room } from "./api";
import { initial, reduce, type ScreenEvent } from "./state";

const rooms: Room[] = [
  { name: "Atlas", capacity: 8 },
  { name: "Borée", capacity: 4 },
];
const reservation: Reservation = {
  number: 7,
  room: "Atlas",
  date: "2027-01-15",
  start: "10:00",
  end: "11:00",
  participants: 5,
};

/** Un exemple de chaque événement de data-model.md §3. */
const everyEvent: ScreenEvent[] = [
  { type: "roomsLoaded", rooms },
  { type: "roomsUnreachable" },
  { type: "roomSelected", name: "Borée" },
  { type: "dateSelected", date: "2027-01-16" },
  { type: "dayLoaded", seq: 1, reservations: [reservation] },
  { type: "dayRefused", seq: 1, message: "Requête invalide" },
  { type: "dayUnreachable", seq: 1 },
  { type: "dayRetry" },
  { type: "fieldChanged", field: "participants", value: "5" },
  { type: "bookSubmitted" },
  { type: "bookAccepted", reservation },
  { type: "bookRefused", message: "Créneau déjà réservé" },
  { type: "bookUnreachable" },
  { type: "cancelRequested", reservation },
  { type: "cancelAbandoned" },
  { type: "cancelConfirmed" },
  { type: "cancelAccepted", reservation },
  { type: "cancelRefused", message: "Réservation terminée" },
  { type: "cancelUnreachable" },
];

describe("f003 — state", () => {
  it("FR-003, FR-015 : état initial", () => {
    expect(initial("2027-01-15")).toEqual({
      rooms: { status: "loading" },
      room: null,
      date: "2027-01-15",
      day: { status: "loading", afterAction: false },
      daySeq: 0,
      form: { start: "", end: "", participants: "" },
      pending: null,
      confirmCancel: null,
      message: null,
    });
  });

  it("data-model §3 : reduce est total (aucune exception, un état renvoyé)", () => {
    const types = new Set(everyEvent.map((e) => e.type));
    expect(types.size).toBe(19);
    let state = initial("2027-01-15");
    for (const event of everyEvent) {
      expect(() => reduce(initial("2027-01-15"), event)).not.toThrow();
      state = reduce(state, event);
      expect(state).toBeTypeOf("object");
      expect(state.date).toBeTypeOf("string");
    }
  });
});
