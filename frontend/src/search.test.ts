import { describe, expect, it } from "vitest";
import type { AvailableRooms, Reservation, Room } from "./api";
import {
  type AppEvent,
  type AppState,
  initialApp,
  isBusy,
  reduceApp,
  type SearchState,
} from "./search";
import { reduce, type ScreenEvent, type ScreenState } from "./state";

const TODAY = "2027-01-15";
const atlas: Room = { name: "Atlas", capacity: 8 };
const borea: Room = { name: "Borée", capacity: 4 };
const reservation: Reservation = {
  number: 7,
  room: "Atlas",
  date: TODAY,
  start: "10:00",
  end: "11:00",
  participants: 5,
};
const found: AvailableRooms = { rooms: [borea, atlas] };
const criteria = { date: "2027-01-20", start: "10:00", end: "11:00", participants: "3" };

/** Écran prêt (Atlas, journée chargée) et recherche remplie ; `screen` et `search` les ajustent. */
function app(screen: Partial<ScreenState> = {}, search: Partial<SearchState> = {}): AppState {
  const start = initialApp(TODAY);
  return {
    screen: {
      ...start.screen,
      rooms: { status: "ready", rooms: [atlas, borea] },
      room: "Atlas",
      day: { status: "loaded", reservations: [reservation] },
      daySeq: 1,
      form: { start: "14:00", end: "15:00", participants: "2" },
      ...screen,
    },
    search: { ...start.search, form: criteria, ...search },
  };
}

const booking: Partial<ScreenState> = { pending: { action: "book" } };
const cancelling: Partial<ScreenState> = { pending: { action: "cancel", number: 7 } };
const searching: Partial<SearchState> = { pending: { action: "search" } };
const bookingFound: Partial<SearchState> = {
  result: found,
  pending: { action: "book", room: "Borée" },
};
/** Réponse du système à la réservation de Borée avec `criteria`. */
const booked: Reservation = {
  number: 12,
  room: "Borée",
  date: "2027-01-20",
  start: "10:00",
  end: "11:00",
  participants: 3,
};
const refusedSearch: Partial<SearchState> = { message: { kind: "refused", message: "Refus" } };

describe("f005 — search", () => {
  it("US1-7, FR-006 : état initial, date du jour et rien d'autre", () => {
    const state = initialApp(TODAY);
    expect(state.search).toMatchObject({
      form: { date: TODAY, start: "", end: "", participants: "" },
      result: null,
      pending: null,
      message: null,
    });
    expect(state.screen.date).toBe(TODAY);
    expect(isBusy(state)).toBe(false);
  });

  it("FR-012 : occupé dès qu'une demande est en cours dans l'une des deux zones", () => {
    expect(isBusy(app())).toBe(false);
    expect(isBusy(app(booking))).toBe(true);
    expect(isBusy(app(cancelling))).toBe(true);
    expect(isBusy(app({}, searching))).toBe(true);
  });

  it("FR-010, FR-012, US2-4 : searchFieldChanged change le critère, retire résultat et message", () => {
    const changes = [
      ["date", "2027-01-21"],
      ["start", "09:00"],
      ["end", "12:00"],
      ["participants", "4"],
    ] as const;
    for (const [field, value] of changes) {
      const before = app({}, { result: found, ...refusedSearch });
      const after = reduceApp(before, { type: "searchFieldChanged", field, value });
      expect(after.search).toEqual({
        ...before.search,
        form: { ...criteria, [field]: value },
        result: null,
        message: null,
      });
      expect(after.screen).toEqual(before.screen);
    }
  });

  it("FR-010, FR-012, Q1 : searchSubmitted lance la demande, efface résultat et messages des deux zones", () => {
    const before = app(
      { message: { kind: "cancelled", reservation } },
      { result: found, ...refusedSearch },
    );
    const after = reduceApp(before, { type: "searchSubmitted" });
    expect(after.search).toEqual({
      ...before.search,
      pending: { action: "search" },
      result: null,
      message: null,
    });
    expect(after.screen).toEqual({ ...before.screen, message: null });
  });

  it("FR-007 : searchSucceeded garde le résultat tel quel, vide ou non trié", () => {
    const results: AvailableRooms[] = [
      { rooms: [atlas, borea] },
      { rooms: [], message: "Aucune salle" },
    ];
    for (const result of results) {
      const before = app({}, searching);
      const after = reduceApp(before, { type: "searchSucceeded", result });
      expect(after.search).toEqual({ ...before.search, pending: null, result });
      expect(after.screen).toEqual(before.screen);
    }
  });

  it("FR-011, FR-012 : searchRefused et searchUnreachable gardent les critères, sans résultat", () => {
    const before = app({}, searching);
    const refused = reduceApp(before, { type: "searchRefused", message: "Créneau invalide" });
    expect(refused.search).toEqual({
      ...before.search,
      pending: null,
      message: { kind: "refused", message: "Créneau invalide" },
    });
    const down = reduceApp(before, { type: "searchUnreachable" });
    expect(down.search).toEqual({
      ...before.search,
      pending: null,
      message: { kind: "unreachable", action: "search" },
    });
    for (const after of [refused, down]) {
      expect(after.search.form).toEqual(criteria);
      expect(after.search.result).toBeNull();
      expect(after.screen).toEqual(before.screen);
    }
  });

  it("CL9 : (complément) réponse de recherche sans demande en cours ignorée", () => {
    const state = app({}, { result: found });
    const answers: AppEvent[] = [
      { type: "searchSucceeded", result: { rooms: [] } },
      { type: "searchRefused", message: "Refus" },
      { type: "searchUnreachable" },
    ];
    for (const event of answers) expect(reduceApp(state, event)).toEqual(state);
  });

  it("FR-012, CL9 : searchFieldChanged et searchSubmitted ignorés si l'une des zones est occupée", () => {
    const states = [app(booking), app(cancelling), app({}, searching)];
    const events: AppEvent[] = [
      { type: "searchFieldChanged", field: "start", value: "09:00" },
      { type: "searchSubmitted" },
    ];
    for (const state of states) {
      for (const event of events) expect(reduceApp(state, event)).toEqual(state);
    }
  });

  it("FR-012 : bookSubmitted, cancelRequested et cancelConfirmed ignorés pendant une recherche", () => {
    const state = app({ confirmCancel: reservation }, searching);
    const events: AppEvent[] = [
      { type: "bookSubmitted" },
      { type: "cancelRequested", reservation: { ...reservation, number: 8 } },
      { type: "cancelConfirmed" },
    ];
    for (const event of events) expect(reduceApp(state, event)).toEqual(state);
  });

  it("FR-012, Q1 : search.message effacé quand une demande part de la vue de la journée", () => {
    const search = { result: found, ...refusedSearch };
    const booked = reduceApp(app({}, search), { type: "bookSubmitted" });
    expect(booked.screen.pending).toEqual({ action: "book" });
    expect(booked.search.message).toBeNull();
    expect(booked.search.result).toEqual(found);

    // Ouvrir le panneau n'envoie rien : le message reste jusqu'à la confirmation.
    const asked = reduceApp(app({}, search), { type: "cancelRequested", reservation });
    expect(asked.screen.confirmCancel).toEqual(reservation);
    expect(asked.search.message).toEqual(refusedSearch.message);
    const confirmed = reduceApp(asked, { type: "cancelConfirmed" });
    expect(confirmed.screen.pending).toEqual({ action: "cancel", number: 7 });
    expect(confirmed.search.message).toBeNull();
    expect(confirmed.search.result).toEqual(found);
  });

  it("FR-010, CL8 : bookAccepted et cancelAccepted retirent le résultat, gardent les critères", () => {
    const cases: [Partial<ScreenState>, ScreenEvent][] = [
      [booking, { type: "bookAccepted", reservation }],
      [cancelling, { type: "cancelAccepted", reservation }],
    ];
    for (const [screen, event] of cases) {
      const before = app(screen, { result: found });
      const after = reduceApp(before, event);
      expect(after.search).toEqual({ ...before.search, result: null });
      expect(after.screen).toEqual(reduce(before.screen, event));
    }
  });

  it("FR-006, FR-010, Q1 : roomSelected et dateSelected laissent la recherche inchangée", () => {
    const events: ScreenEvent[] = [
      { type: "roomSelected", name: "Borée" },
      { type: "dateSelected", date: "2027-01-16" },
    ];
    for (const search of [{ result: found }, refusedSearch]) {
      for (const event of events) {
        const before = app({}, search);
        const after = reduceApp(before, event);
        expect(after.search).toEqual(before.search);
        expect(after.screen).toEqual(reduce(before.screen, event));
      }
    }
  });

  it("FR-006, SC-006 : tout autre événement de 003 donne le même écran que reduce", () => {
    const others: ScreenEvent[] = [
      { type: "roomsLoaded", rooms: [borea, atlas] },
      { type: "roomsUnreachable" },
      { type: "roomsRetry" },
      { type: "dayLoaded", seq: 1, reservations: [] },
      { type: "dayRefused", seq: 1, message: "Refus" },
      { type: "dayUnreachable", seq: 1 },
      { type: "dayRetry" },
      { type: "fieldChanged", field: "participants", value: "5" },
      { type: "bookRefused", message: "Refus" },
      { type: "bookUnreachable" },
      { type: "cancelAbandoned" },
      { type: "cancelRefused", message: "Refus" },
      { type: "cancelUnreachable" },
    ];
    const screens: Partial<ScreenState>[] = [
      { confirmCancel: reservation },
      booking,
      cancelling,
      { rooms: { status: "unreachable" } },
    ];
    for (const screen of screens) {
      for (const event of others) {
        const before = app(screen, { result: found });
        const after = reduceApp(before, event);
        expect(after.screen).toEqual(reduce(before.screen, event));
        expect(after.search).toEqual(before.search);
      }
    }
  });

  it("FR-008, FR-012, Q1 : foundRoomSubmitted enregistre la demande, efface les messages des deux zones", () => {
    const before = app(
      { message: { kind: "cancelled", reservation } },
      { result: found, ...refusedSearch },
    );
    const after = reduceApp(before, { type: "foundRoomSubmitted", room: "Borée" });
    expect(after.search).toEqual({
      ...before.search,
      pending: { action: "book", room: "Borée" },
      message: null,
    });
    expect(after.screen).toEqual({ ...before.screen, message: null });
    expect(isBusy(after)).toBe(true);
  });

  it("FR-008, FR-012 : foundRoomSubmitted ignoré si une zone est occupée ou si la salle n'est pas proposée", () => {
    // Témoin : la même demande part quand rien n'est occupé et que la salle est proposée.
    const free = app({}, { result: found });
    expect(reduceApp(free, { type: "foundRoomSubmitted", room: "Borée" })).not.toEqual(free);
    const states = [
      app(booking, { result: found }),
      app(cancelling, { result: found }),
      app({}, searching),
      app({}, { result: found, pending: { action: "book", room: "Atlas" } }),
      app({}, { result: { rooms: [atlas] } }),
      app({}, { result: null }),
    ];
    for (const state of states) {
      expect(reduceApp(state, { type: "foundRoomSubmitted", room: "Borée" })).toEqual(state);
    }
  });

  it("US2-2, US2-3, FR-009, Q3 : foundRoomAccepted confirme, affiche la journée réservée, vide la recherche sauf la date", () => {
    // Autre salle et autre date, puis salle et date déjà affichées : journée redemandée.
    for (const view of [{}, { room: "Borée", date: "2027-01-20" }]) {
      const before = app({ ...view, confirmCancel: reservation }, bookingFound);
      const after = reduceApp(before, { type: "foundRoomAccepted", reservation: booked });
      expect(after.search).toEqual({
        form: { date: "2027-01-20", start: "", end: "", participants: "" },
        result: null,
        pending: null,
        message: null,
        bookedNumber: 12,
      });
      expect(after.screen).toEqual({
        ...before.screen,
        room: "Borée",
        date: "2027-01-20",
        day: { status: "loading", afterAction: true },
        daySeq: before.screen.daySeq + 1,
        message: { kind: "booked", reservation: booked },
        confirmCancel: null,
      });
      expect(after.screen.form).toEqual({ start: "14:00", end: "15:00", participants: "2" });
    }
  });

  it("FR-011, FR-012, CL10 : foundRoomRefused et foundRoomUnreachable gardent critères, résultat et journée", () => {
    const before = app({}, bookingFound);
    const refused = reduceApp(before, { type: "foundRoomRefused", message: "Déjà réservé" });
    expect(refused.search).toEqual({
      ...before.search,
      pending: null,
      message: { kind: "refused", message: "Déjà réservé" },
    });
    const down = reduceApp(before, { type: "foundRoomUnreachable" });
    expect(down.search).toEqual({
      ...before.search,
      pending: null,
      message: { kind: "unreachable", action: "book", room: "Borée" },
    });
    for (const after of [refused, down]) {
      expect(after.search.form).toEqual(criteria);
      expect(after.search.result).toEqual(found);
      expect(after.screen).toEqual(before.screen);
    }
  });

  it("CL9 : (complément) réponse sans la demande correspondante ignorée", () => {
    const answers: AppEvent[] = [
      { type: "foundRoomAccepted", reservation: booked },
      { type: "foundRoomRefused", message: "Refus" },
      { type: "foundRoomUnreachable" },
    ];
    for (const state of [app({}, { result: found }), app({}, searching)]) {
      for (const event of answers) expect(reduceApp(state, event)).toEqual(state);
    }
    // Témoin : les mêmes réponses comptent pendant la réservation d'une salle proposée.
    const state = app({}, bookingFound);
    for (const event of answers) expect(reduceApp(state, event)).not.toEqual(state);
    const searchAnswers: AppEvent[] = [
      { type: "searchSucceeded", result: { rooms: [] } },
      { type: "searchRefused", message: "Refus" },
      { type: "searchUnreachable" },
    ];
    for (const event of searchAnswers) expect(reduceApp(state, event)).toEqual(state);
  });

  it("FR-012 : actions des deux zones ignorées pendant la réservation d'une salle proposée", () => {
    const state = reduceApp(app({ confirmCancel: reservation }, { result: found }), {
      type: "foundRoomSubmitted",
      room: "Borée",
    });
    expect(state.search.pending).toEqual({ action: "book", room: "Borée" });
    const events: AppEvent[] = [
      { type: "bookSubmitted" },
      { type: "cancelRequested", reservation: { ...reservation, number: 8 } },
      { type: "cancelConfirmed" },
      { type: "searchFieldChanged", field: "start", value: "09:00" },
      { type: "searchSubmitted" },
    ];
    for (const event of events) expect(reduceApp(state, event)).toEqual(state);
  });

  it("FR-012 : searchFieldChanged retire la confirmation issue de la recherche, aucun autre message", () => {
    const change: AppEvent = { type: "searchFieldChanged", field: "start", value: "09:00" };
    const accepted = reduceApp(app({}, bookingFound), {
      type: "foundRoomAccepted",
      reservation: booked,
    });
    expect(accepted.screen.message).toEqual({ kind: "booked", reservation: booked });
    expect(reduceApp(accepted, change).screen).toEqual({ ...accepted.screen, message: null });

    const others: ScreenState["message"][] = [
      { kind: "booked", reservation },
      // Même numéro que la réservation issue de la recherche, mais annulation.
      { kind: "cancelled", reservation: booked },
      { kind: "refused", message: "Refus" },
      { kind: "unreachable", action: "cancel" },
    ];
    for (const message of others) {
      const before = app({ message }, { bookedNumber: 12 });
      expect(reduceApp(before, change).screen).toEqual(before.screen);
    }
  });

  /** Modification de la réservation n° 7 ouverte (004). */
  const edit: ScreenState["edit"] = {
    reservation,
    form: { date: TODAY, start: "14:00", end: "15:00", participants: "5" },
  };
  const modifying: Partial<ScreenState> = { edit, pending: { action: "modify", number: 7 } };

  it("FR-010, CL8 : modifyAccepted retire le résultat, garde les critères", () => {
    const before = app(modifying, { result: found });
    const event: ScreenEvent = { type: "modifyAccepted", reservation };
    const after = reduceApp(before, event);
    expect(after.search).toEqual({ ...before.search, result: null });
    expect(after.screen).toEqual(reduce(before.screen, event));
    expect(after.screen.message).toEqual({ kind: "modified", reservation });
  });

  it("FR-010, CL9 : (complément) modifyAccepted sans modification en cours ignoré", () => {
    const state = app({ edit }, { result: found });
    expect(reduceApp(state, { type: "modifyAccepted", reservation })).toEqual(state);
  });

  it("CL12, FR-010 : modification refusée, injoignable ou abandonnée, résultat conservé", () => {
    const cases: [Partial<ScreenState>, ScreenEvent][] = [
      [modifying, { type: "modifyRefused", message: "Refus" }],
      [modifying, { type: "modifyUnreachable" }],
      [{ edit }, { type: "modifyFieldChanged", field: "start", value: "09:00" }],
      [{ edit }, { type: "modifyAbandoned" }],
    ];
    for (const [screen, event] of cases) {
      const before = app(screen, { result: found });
      const after = reduceApp(before, event);
      expect(after.search).toEqual(before.search);
      expect(after.screen).toEqual(reduce(before.screen, event));
      expect(after.screen).not.toEqual(before.screen);
    }
  });

  it("FR-012 : modifyRequested, modifyAbandoned et modifySubmitted ignorés pendant une demande de la recherche", () => {
    for (const search of [searching, bookingFound]) {
      const closed = app({}, search);
      expect(reduceApp(closed, { type: "modifyRequested", reservation })).toEqual(closed);
      const open = app({ edit }, search);
      expect(reduceApp(open, { type: "modifyAbandoned" })).toEqual(open);
      expect(reduceApp(open, { type: "modifySubmitted" })).toEqual(open);
    }
  });

  it("FR-012, Q1 : search.message effacé quand une modification est enregistrée, pas à l'ouverture", () => {
    const opened = reduceApp(app({}, { result: found, ...refusedSearch }), {
      type: "modifyRequested",
      reservation,
    });
    expect(opened.screen.edit).not.toBeNull();
    expect(opened.search.message).toEqual(refusedSearch.message);
    const sent = reduceApp(opened, { type: "modifySubmitted" });
    expect(sent.screen.pending).toEqual({ action: "modify", number: 7 });
    expect(sent.search.message).toBeNull();
    expect(sent.search.result).toEqual(found);
  });

  it("CL13, FR-011 de 004 : foundRoomAccepted abandonne la modification si la salle ou la date change", () => {
    const views: [Partial<ScreenState>, ScreenState["edit"]][] = [
      [{ room: "Atlas", date: "2027-01-20" }, null],
      [{ room: "Borée", date: TODAY }, null],
      [{ room: "Borée", date: "2027-01-20" }, edit],
    ];
    for (const [view, expected] of views) {
      const after = reduceApp(app({ ...view, edit }, bookingFound), {
        type: "foundRoomAccepted",
        reservation: booked,
      });
      expect(after.screen.edit).toEqual(expected);
    }
  });
});
