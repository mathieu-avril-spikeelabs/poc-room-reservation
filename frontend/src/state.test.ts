import { describe, expect, it } from "vitest";
import type { Reservation, Room } from "./api";
import { initial, reduce, type ScreenEvent, type ScreenState } from "./state";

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
  { type: "roomsRetry" },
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
      edit: null,
      message: null,
    });
  });

  it("data-model §3 : reduce est total (aucune exception, un état renvoyé)", () => {
    const types = new Set(everyEvent.map((e) => e.type));
    expect(types.size).toBe(20);
    let state = initial("2027-01-15");
    for (const event of everyEvent) {
      expect(() => reduce(initial("2027-01-15"), event)).not.toThrow();
      state = reduce(state, event);
      expect(state).toBeTypeOf("object");
      expect(state.date).toBeTypeOf("string");
    }
  });

  it("FR-002, US1-2, SC-006 : première salle sélectionnée, journée dans l'ordre fourni", () => {
    const start = initial("2027-01-15");
    const loaded = reduce(start, { type: "roomsLoaded", rooms });
    expect(loaded.rooms).toEqual({ status: "ready", rooms });
    expect(loaded.room).toBe("Atlas");
    expect(loaded.day).toEqual({ status: "loading", afterAction: false });
    expect(loaded.daySeq).toBe(start.daySeq + 1);

    const later = { ...reservation, number: 1, start: "14:00", end: "15:00" };
    const earlier = { ...reservation, number: 2, start: "09:00", end: "10:00" };
    // Ordre volontairement non trié : le réducteur ne retrie pas (SC-006).
    const list = [later, earlier];
    const day = reduce(loaded, { type: "dayLoaded", seq: loaded.daySeq, reservations: list });
    expect(day.day).toEqual({ status: "loaded", reservations: [later, earlier] });

    const none = reduce(start, { type: "roomsLoaded", rooms: [] });
    expect(none.rooms).toEqual({ status: "ready", rooms: [] });
    expect(none.room).toBeNull();
  });

  it("CL2, FR-004 : réponse périmée ignorée", () => {
    const loaded = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    const atlasSeq = loaded.daySeq;
    const boree = reduce(loaded, { type: "roomSelected", name: "Borée" });
    expect(boree.room).toBe("Borée");
    expect(boree.daySeq).toBe(atlasSeq + 1);

    const stale = reduce(boree, { type: "dayLoaded", seq: atlasSeq, reservations: [reservation] });
    expect(stale.day).toEqual({ status: "loading", afterAction: false });

    const fresh = reduce(stale, { type: "dayLoaded", seq: boree.daySeq, reservations: [] });
    expect(fresh.day).toEqual({ status: "loaded", reservations: [] });
  });

  it("FR-012, US1-5 : changement de choix efface le message, garde la saisie", () => {
    const loaded = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    const form = { start: "10:00", end: "11:00", participants: "3" };
    const busy: ScreenState = {
      ...loaded,
      day: { status: "loaded", reservations: [reservation] },
      form,
      confirmCancel: reservation,
      message: { kind: "refused", message: "Créneau déjà réservé" },
    };

    const byDate = reduce(busy, { type: "dateSelected", date: "2027-01-16" });
    expect(byDate.date).toBe("2027-01-16");
    expect(byDate.message).toBeNull();
    expect(byDate.confirmCancel).toBeNull();
    expect(byDate.form).toEqual(form);
    expect(byDate.day).toEqual({ status: "loading", afterAction: false });
    expect(byDate.daySeq).toBe(busy.daySeq + 1);

    const byRoom = reduce(
      { ...byDate, message: busy.message, confirmCancel: reservation },
      {
        type: "roomSelected",
        name: "Borée",
      },
    );
    expect(byRoom.room).toBe("Borée");
    expect(byRoom.date).toBe("2027-01-16");
    expect(byRoom.message).toBeNull();
    expect(byRoom.confirmCancel).toBeNull();
    expect(byRoom.form).toEqual(form);
    expect(byRoom.day).toEqual({ status: "loading", afterAction: false });
    expect(byRoom.daySeq).toBe(byDate.daySeq + 1);
  });

  it("FR-013, CL3 : demande unique", () => {
    const loaded = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    const withMessage: ScreenState = {
      ...loaded,
      message: { kind: "refused", message: "Créneau déjà réservé" },
    };
    const first = reduce(withMessage, { type: "bookSubmitted" });
    expect(first.pending).toEqual({ action: "book" });
    expect(first.message).toBeNull();
    const second = reduce(first, { type: "bookSubmitted" });
    expect(second).toBe(first);
  });

  it("FR-008, W9 : réservation acceptée", () => {
    let state = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    state = reduce(state, { type: "dayLoaded", seq: state.daySeq, reservations: [] });
    state = reduce(state, { type: "fieldChanged", field: "start", value: "10:00" });
    state = reduce(state, { type: "fieldChanged", field: "end", value: "11:00" });
    state = reduce(state, { type: "fieldChanged", field: "participants", value: "5" });
    expect(state.form).toEqual({ start: "10:00", end: "11:00", participants: "5" });
    const submitted = reduce(state, { type: "bookSubmitted" });
    expect(submitted.pending).toEqual({ action: "book" });

    const accepted = reduce(submitted, { type: "bookAccepted", reservation });
    expect(accepted.pending).toBeNull();
    expect(accepted.message).toEqual({ kind: "booked", reservation });
    expect(accepted.form).toEqual({ start: "", end: "", participants: "" });
    expect(accepted.room).toBe("Atlas");
    expect(accepted.date).toBe("2027-01-15");
    expect(accepted.day).toEqual({ status: "loading", afterAction: true });
    expect(accepted.daySeq).toBe(submitted.daySeq + 1);
  });

  it("FR-013 : refus ou panne de réservation : contrôles réactivés", () => {
    let state = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    state = reduce(state, { type: "dayLoaded", seq: state.daySeq, reservations: [reservation] });
    state = reduce(state, { type: "fieldChanged", field: "start", value: "10:30" });
    state = reduce(state, { type: "fieldChanged", field: "end", value: "11:30" });
    state = reduce(state, { type: "fieldChanged", field: "participants", value: "3" });
    const submitted = reduce(state, { type: "bookSubmitted" });

    // Depuis US4 : la demande est levée et le résultat affiché (motif ou indisponibilité).
    const refused = reduce(submitted, { type: "bookRefused", message: "Créneau déjà réservé" });
    expect(refused).toEqual({
      ...submitted,
      pending: null,
      message: { kind: "refused", message: "Créneau déjà réservé" },
    });

    const again = reduce(refused, { type: "bookSubmitted" });
    const unreachable = reduce(again, { type: "bookUnreachable" });
    expect(unreachable).toEqual({
      ...again,
      pending: null,
      message: { kind: "unreachable", action: "book" },
    });
    expect(unreachable.form).toEqual({ start: "10:30", end: "11:30", participants: "3" });
  });

  it("US3-1, US3-2, FR-007 : renoncer à annuler", () => {
    let state = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    state = reduce(state, { type: "dayLoaded", seq: state.daySeq, reservations: [reservation] });
    state = { ...state, message: { kind: "booked", reservation } };
    const requested = reduce(state, { type: "cancelRequested", reservation });
    expect(requested.confirmCancel).toEqual(reservation);
    expect(requested.message).toBeNull();
    const abandoned = reduce(requested, { type: "cancelAbandoned" });
    expect(abandoned.confirmCancel).toBeNull();
    expect(abandoned.pending).toBeNull();
    expect(abandoned.day).toEqual(state.day);

    const busy: ScreenState = { ...state, pending: { action: "book" } };
    expect(reduce(busy, { type: "cancelRequested", reservation })).toBe(busy);
  });

  it("US3-3, FR-008, W9 : annulation acceptée", () => {
    let state = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    state = reduce(state, { type: "dayLoaded", seq: state.daySeq, reservations: [reservation] });
    const requested = reduce(state, { type: "cancelRequested", reservation });
    const confirmed = reduce(requested, { type: "cancelConfirmed" });
    expect(confirmed.pending).toEqual({ action: "cancel", number: 7 });
    expect(confirmed.confirmCancel).toBeNull();

    const accepted = reduce(confirmed, { type: "cancelAccepted", reservation });
    expect(accepted.pending).toBeNull();
    expect(accepted.message).toEqual({ kind: "cancelled", reservation });
    expect(accepted.day).toEqual({ status: "loading", afterAction: true });
    expect(accepted.daySeq).toBe(confirmed.daySeq + 1);
  });

  it("FR-013 : refus ou panne d'annulation : contrôles réactivés", () => {
    let state = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    state = reduce(state, { type: "dayLoaded", seq: state.daySeq, reservations: [reservation] });
    state = reduce(state, { type: "fieldChanged", field: "start", value: "10:30" });
    const requested = reduce(state, { type: "cancelRequested", reservation });
    const confirmed = reduce(requested, { type: "cancelConfirmed" });

    // Depuis US4 : la demande est levée (panneau fermé, ligne et saisie conservées) et le motif
    // est affiché.
    const refused = reduce(confirmed, { type: "cancelRefused", message: "Réservation terminée" });
    expect(refused).toEqual({
      ...confirmed,
      pending: null,
      message: { kind: "refused", message: "Réservation terminée" },
    });
    expect(refused.confirmCancel).toBeNull();
    expect(refused.day).toEqual(state.day);
    expect(refused.form).toEqual(state.form);

    const again = reduce(reduce(refused, { type: "cancelRequested", reservation }), {
      type: "cancelConfirmed",
    });
    expect(again.pending).toEqual({ action: "cancel", number: 7 });
    const unreachable = reduce(again, { type: "cancelUnreachable" });
    expect(unreachable).toEqual({
      ...again,
      pending: null,
      message: { kind: "unreachable", action: "cancel" },
    });
  });

  /** Journée d'Atlas chargée avec la réservation n° 7, saisie 10:30–11:30 pour 3. */
  function withForm(): ScreenState {
    let state = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    state = reduce(state, { type: "dayLoaded", seq: state.daySeq, reservations: [reservation] });
    state = reduce(state, { type: "fieldChanged", field: "start", value: "10:30" });
    state = reduce(state, { type: "fieldChanged", field: "end", value: "11:30" });
    return reduce(state, { type: "fieldChanged", field: "participants", value: "3" });
  }

  it("FR-009, US4-1 à US4-5 : refus", () => {
    const state = withForm();
    const submitted = reduce(state, { type: "bookSubmitted" });
    const refused = reduce(submitted, { type: "bookRefused", message: "motif" });
    expect(refused.pending).toBeNull();
    expect(refused.message).toEqual({ kind: "refused", message: "motif" });
    expect(refused.form).toBe(state.form);
    expect(refused.day).toBe(state.day);
    expect(refused.daySeq).toBe(state.daySeq);
  });

  it("FR-011, US4-8 : injoignable", () => {
    const state = withForm();
    const submitted = reduce(state, { type: "bookSubmitted" });
    const unreachable = reduce(submitted, { type: "bookUnreachable" });
    expect(unreachable.pending).toBeNull();
    expect(unreachable.message).toEqual({ kind: "unreachable", action: "book" });
    expect(unreachable.form).toBe(state.form);
    expect(unreachable.day).toBe(state.day);
  });

  it("US4-10, FR-012 : refus puis succès", () => {
    const refused = reduce(reduce(withForm(), { type: "bookSubmitted" }), {
      type: "bookRefused",
      message: "motif",
    });
    expect(refused.message).toEqual({ kind: "refused", message: "motif" });
    const again = reduce(refused, { type: "bookSubmitted" });
    expect(again.message).toBeNull();
    const accepted = reduce(again, { type: "bookAccepted", reservation });
    expect(accepted.message).toEqual({ kind: "booked", reservation });
  });

  it("CL7, FR-011, W9 : vue non mise à jour", () => {
    const submitted = reduce(withForm(), { type: "bookSubmitted" });
    const accepted = reduce(submitted, { type: "bookAccepted", reservation });
    const failed = reduce(accepted, { type: "dayUnreachable", seq: accepted.daySeq });
    expect(failed.message).toEqual({ kind: "booked", reservation });
    expect(failed.day).toEqual({ status: "unreachable", afterAction: true });
    const retry = reduce(failed, { type: "dayRetry" });
    expect(retry.day.status).toBe("loading");
    expect(retry.daySeq).toBe(failed.daySeq + 1);
    expect(retry.message).toEqual({ kind: "booked", reservation });
  });

  it("US4-6, US4-7, SC-005 : refus et panne de l'annulation", () => {
    const state = withForm();
    const confirmed = reduce(reduce(state, { type: "cancelRequested", reservation }), {
      type: "cancelConfirmed",
    });
    const refused = reduce(confirmed, { type: "cancelRefused", message: "motif" });
    expect(refused.pending).toBeNull();
    expect(refused.message).toEqual({ kind: "refused", message: "motif" });
    expect(refused.day).toBe(state.day);
    expect(refused.form).toBe(state.form);

    const unreachable = reduce(confirmed, { type: "cancelUnreachable" });
    expect(unreachable.pending).toBeNull();
    expect(unreachable.message).toEqual({ kind: "unreachable", action: "cancel" });
    expect(unreachable.day).toBe(state.day);
  });

  it("US4-9, P1, P4, SC-005 : consultations refusées ou injoignables", () => {
    const start = initial("2027-01-15");
    const roomsDown = reduce(start, { type: "roomsUnreachable" });
    expect(roomsDown.rooms).toEqual({ status: "unreachable" });
    const roomsRetry = reduce(roomsDown, { type: "roomsRetry" });
    expect(roomsRetry.rooms).toEqual({ status: "loading" });

    const loaded = reduce(start, { type: "roomsLoaded", rooms });
    const refused = reduce(loaded, { type: "dayRefused", seq: loaded.daySeq, message: "motif" });
    expect(refused.day).toEqual({ status: "refused", message: "motif" });

    const down = reduce(loaded, { type: "dayUnreachable", seq: loaded.daySeq });
    expect(down.day).toEqual({ status: "unreachable", afterAction: false });

    // Réponses d'une demande précédente : ignorées.
    const stale = loaded.daySeq - 1;
    expect(reduce(loaded, { type: "dayRefused", seq: stale, message: "motif" })).toBe(loaded);
    expect(reduce(loaded, { type: "dayUnreachable", seq: stale })).toBe(loaded);
  });
});

describe("f004 — state", () => {
  const other: Reservation = { ...reservation, number: 8, start: "12:00", end: "13:00" };
  const bookingForm = { start: "16:00", end: "17:00", participants: "2" };
  const prefilled = { date: "2027-01-15", start: "10:00", end: "11:00", participants: "5" };

  /** Journée d'Atlas chargée (n° 7 et n° 8), saisie de nouvelle réservation en cours. */
  function loaded(): ScreenState {
    const ready = reduce(initial("2027-01-15"), { type: "roomsLoaded", rooms });
    const day = reduce(ready, {
      type: "dayLoaded",
      seq: ready.daySeq,
      reservations: [reservation, other],
    });
    return { ...day, form: bookingForm };
  }

  /** Modification de la n° 7 ouverte, début changé pour 10:30 ; l'ouverture est vérifiée. */
  function editing(): ScreenState {
    const opened = reduce(loaded(), { type: "modifyRequested", reservation });
    const state = reduce(opened, { type: "modifyFieldChanged", field: "start", value: "10:30" });
    expect(state.edit).toEqual({ reservation, form: { ...prefilled, start: "10:30" } });
    return state;
  }

  /** Modification de la n° 7 envoyée ; l'envoi est vérifié. */
  function submitted(): ScreenState {
    const state = reduce(editing(), { type: "modifySubmitted" });
    expect(state.pending).toEqual({ action: "modify", number: 7 });
    return state;
  }

  const modifyEvents: ScreenEvent[] = [
    { type: "modifyRequested", reservation },
    { type: "modifyFieldChanged", field: "date", value: "2027-01-16" },
    { type: "modifySubmitted" },
    { type: "modifyRefused", message: "motif" },
    { type: "modifyUnreachable" },
    { type: "modifyAbandoned" },
    { type: "modifyAccepted", reservation },
  ];

  it("US3-1, FR-010 : ouverture préremplie, message effacé", () => {
    const before: ScreenState = { ...loaded(), message: { kind: "refused", message: "motif" } };
    const opened = reduce(before, { type: "modifyRequested", reservation });
    expect(opened).toEqual({
      ...before,
      edit: { reservation, form: prefilled },
      message: null,
    });
  });

  it("FR-010, P1 : ouverture ignorée si une modification est ouverte ou une demande en cours", () => {
    const state = editing();
    expect(reduce(state, { type: "modifyRequested", reservation: other })).toBe(state);
    const busy: ScreenState = { ...loaded(), pending: { action: "book" } };
    expect(reduce(busy, { type: "modifyRequested", reservation })).toBe(busy);
  });

  it("FR-010 : modifyFieldChanged ne change que le champ visé", () => {
    const state = editing();
    const form = { ...prefilled, start: "10:30" };
    const changes = { date: "", start: "14:00", end: "15:00", participants: "abc" };
    for (const field of ["date", "start", "end", "participants"] as const) {
      const changed = reduce(state, { type: "modifyFieldChanged", field, value: changes[field] });
      expect(changed).toEqual({
        ...state,
        edit: { reservation, form: { ...form, [field]: changes[field] } },
      });
    }
  });

  it("US3-3, FR-011, P3 : renoncer ferme la modification et efface son seul message", () => {
    for (const event of [
      { type: "modifyRefused", message: "motif" },
      { type: "modifyUnreachable" },
    ] satisfies ScreenEvent[]) {
      const failed = reduce(submitted(), event);
      expect(failed.message).not.toBeNull();
      expect(reduce(failed, { type: "modifyAbandoned" })).toEqual({
        ...failed,
        edit: null,
        message: null,
      });
    }

    // Message d'une autre action, refus d'annulation compris : conservé.
    const messages: ScreenState["message"][] = [
      { kind: "refused", message: "Réservation terminée" },
      { kind: "unreachable", action: "cancel" },
      { kind: "cancelled", reservation: other },
    ];
    for (const message of messages) {
      const state: ScreenState = { ...editing(), message };
      const abandoned = reduce(state, { type: "modifyAbandoned" });
      expect(abandoned.edit).toBeNull();
      expect(abandoned.message).toEqual(message);
    }

    // Demande en cours : rien n'est abandonné.
    const busy = submitted();
    expect(reduce(busy, { type: "modifyAbandoned" })).toBe(busy);
  });

  it("FR-011, CL14 : changer la salle ou la date de la vue ferme la modification", () => {
    expect(reduce(editing(), { type: "roomSelected", name: "Borée" }).edit).toBeNull();
    expect(reduce(editing(), { type: "dateSelected", date: "2027-01-16" }).edit).toBeNull();
  });

  it("FR-011, FR-014 : demande unique, message effacé", () => {
    const before: ScreenState = { ...editing(), message: { kind: "refused", message: "motif" } };
    const first = reduce(before, { type: "modifySubmitted" });
    expect(first).toEqual({
      ...before,
      pending: { action: "modify", number: 7 },
      message: null,
    });
    expect(reduce(first, { type: "modifySubmitted" })).toBe(first);
    // Aucune modification ouverte : rien à envoyer.
    const closed = loaded();
    expect(reduce(closed, { type: "modifySubmitted" })).toBe(closed);
  });

  it("US3-2, US3-5, FR-012 : modification acceptée, journée relue, vue conservée", () => {
    const state = submitted();
    const moved = { ...reservation, date: "2027-01-16" };
    expect(reduce(state, { type: "modifyAccepted", reservation: moved })).toEqual({
      ...state,
      pending: null,
      edit: null,
      message: { kind: "modified", reservation: moved },
      day: { status: "loading", afterAction: true },
      daySeq: state.daySeq + 1,
    });
  });

  it("US3-4, US3-6, FR-013, SC-005 : refus ou panne, saisie et journée inchangées", () => {
    const state = submitted();
    expect(reduce(state, { type: "modifyRefused", message: "motif" })).toEqual({
      ...state,
      pending: null,
      message: { kind: "refused", message: "motif", action: "modify" },
    });
    expect(reduce(state, { type: "modifyUnreachable" })).toEqual({
      ...state,
      pending: null,
      message: { kind: "unreachable", action: "modify" },
    });
  });

  it("FR-014 : la saisie de nouvelle réservation n'est changée par aucun événement", () => {
    let state = loaded();
    for (const event of modifyEvents) {
      // Chaque événement est appliqué à un état où il a un effet, et à la suite des autres.
      const from = event.type === "modifyRequested" ? loaded() : submitted();
      expect(reduce(from, event).form).toBe(from.form);
      state = reduce(state, event);
      expect(state.form).toBe(bookingForm);
    }
  });

  it("FR-014, P2 : réserver ou annuler ne ferme pas la modification", () => {
    const state = editing();
    const booked = reduce(reduce(state, { type: "bookSubmitted" }), {
      type: "bookAccepted",
      reservation: other,
    });
    expect(booked.message?.kind).toBe("booked");
    expect(booked.edit).toBe(state.edit);

    // Même quand la réservation annulée est celle en cours de modification.
    const asked = reduce(state, { type: "cancelRequested", reservation });
    const cancelled = reduce(reduce(asked, { type: "cancelConfirmed" }), {
      type: "cancelAccepted",
      reservation,
    });
    expect(cancelled.message?.kind).toBe("cancelled");
    expect(cancelled.edit).toBe(state.edit);
  });

  it("data-model §5 : les événements modify* appliqués à l'état initial ne lèvent rien", () => {
    expect(new Set(modifyEvents.map((e) => e.type)).size).toBe(7);
    const start = initial("2027-01-15");
    for (const event of modifyEvents) expect(() => reduce(start, event)).not.toThrow();
    expect(reduce(start, { type: "modifyRequested", reservation }).edit).toEqual({
      reservation,
      form: prefilled,
    });
  });
});
