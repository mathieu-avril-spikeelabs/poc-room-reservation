/**
 * État de l'écran et réducteur pur (research.md W4, data-model.md §3, plan.md D4).
 *
 * `reduce` ne lit ni horloge, ni réseau, ni DOM ; le composant `App` déclenche les effets.
 * Il accepte tous les événements de data-model.md §3 sans jamais lever d'exception ; le `switch`
 * est exhaustif (vérifié par `tsc`).
 */
import type { Reservation, Room } from "./api";

/** Journée affichée (FR-004, FR-005, FR-011). */
export type DayView =
  | { status: "loading"; afterAction: boolean }
  | { status: "loaded"; reservations: Reservation[] }
  | { status: "refused"; message: string }
  | { status: "unreachable"; afterAction: boolean };

/** Résultat de la dernière action ; un seul à la fois (FR-012). */
export type ActionMessage =
  | { kind: "booked"; reservation: Reservation }
  | { kind: "cancelled"; reservation: Reservation }
  | { kind: "modified"; reservation: Reservation }
  /** `action` n'est posé que par un refus de modification (004, P3). */
  | { kind: "refused"; message: string; action?: "modify" }
  | { kind: "unreachable"; action: "book" | "cancel" | "modify" };

/** Champs du formulaire ; `""` = « non choisi » ou vide (FR-015). */
export type FormField = "start" | "end" | "participants";

/** Champs de la modification : ceux du formulaire et la date (004, FR-010). */
export type EditField = "date" | FormField;

/** État complet de l'écran (data-model.md §3 `ScreenState`). */
export type ScreenState = {
  /** Liste des salles (FR-001, FR-002). */
  rooms: { status: "loading" } | { status: "ready"; rooms: Room[] } | { status: "unreachable" };
  /** Salle choisie (FR-002). */
  room: string | null;
  /** Date choisie, `YYYY-MM-DD` (FR-003). */
  date: string;
  /** Journée affichée (FR-004, FR-005). */
  day: DayView;
  /** Numéro de la dernière demande de journée ; les réponses d'un autre numéro sont ignorées (CL2). */
  daySeq: number;
  /** Saisie en cours, conservée après tout refus et toute panne (FR-009, FR-011). */
  form: Record<FormField, string>;
  /** Demande en cours (FR-013). */
  pending: null | { action: "book" } | { action: "cancel" | "modify"; number: number };
  /** Réservation dont l'annulation attend confirmation (FR-007). */
  confirmCancel: Reservation | null;
  /** Modification ouverte, une seule à la fois ; saisie distincte de `form` (004, FR-010, FR-014). */
  edit: { reservation: Reservation; form: Record<EditField, string> } | null;
  /** Résultat de la dernière action (FR-008, FR-009, FR-011, FR-012). */
  message: ActionMessage | null;
};

/** Tous les événements de data-model.md §3 (003) et §5 (004). */
export type ScreenEvent =
  | { type: "roomsLoaded"; rooms: Room[] }
  | { type: "roomsUnreachable" }
  | { type: "roomsRetry" }
  | { type: "roomSelected"; name: string }
  | { type: "dateSelected"; date: string }
  | { type: "dayLoaded"; seq: number; reservations: Reservation[] }
  | { type: "dayRefused"; seq: number; message: string }
  | { type: "dayUnreachable"; seq: number }
  | { type: "dayRetry" }
  | { type: "fieldChanged"; field: FormField; value: string }
  | { type: "bookSubmitted" }
  | { type: "bookAccepted"; reservation: Reservation }
  | { type: "bookRefused"; message: string }
  | { type: "bookUnreachable" }
  | { type: "cancelRequested"; reservation: Reservation }
  | { type: "cancelAbandoned" }
  | { type: "cancelConfirmed" }
  | { type: "cancelAccepted"; reservation: Reservation }
  | { type: "cancelRefused"; message: string }
  | { type: "cancelUnreachable" }
  | { type: "modifyRequested"; reservation: Reservation }
  | { type: "modifyFieldChanged"; field: EditField; value: string }
  | { type: "modifyAbandoned" }
  | { type: "modifySubmitted" }
  | { type: "modifyAccepted"; reservation: Reservation }
  | { type: "modifyRefused"; message: string }
  | { type: "modifyUnreachable" };

/** État à l'ouverture : salles en chargement, aucune salle choisie, date du jour (FR-003). */
export function initial(today: string): ScreenState {
  return {
    rooms: { status: "loading" },
    room: null,
    date: today,
    day: { status: "loading", afterAction: false },
    daySeq: 0,
    form: { start: "", end: "", participants: "" },
    pending: null,
    confirmCancel: null,
    edit: null,
    message: null,
  };
}

/** Nouvelle demande de journée : `daySeq` avance, toute réponse antérieure sera ignorée (CL2). */
export function requestDay(state: ScreenState, afterAction = false): ScreenState {
  return { ...state, day: { status: "loading", afterAction }, daySeq: state.daySeq + 1 };
}

/** Transition pure (data-model.md §3). */
export function reduce(state: ScreenState, event: ScreenEvent): ScreenState {
  switch (event.type) {
    // FR-001, FR-002 : la première salle de la liste est choisie (aucune si la liste est vide).
    case "roomsLoaded":
      return requestDay({
        ...state,
        rooms: { status: "ready", rooms: event.rooms },
        room: event.rooms[0]?.name ?? null,
      });
    // US4-9, FR-011 : ni liste vide trompeuse ni journée ; « Réessayer » recharge les salles (P4).
    case "roomsUnreachable":
      return { ...state, rooms: { status: "unreachable" } };
    case "roomsRetry":
      return state.rooms.status === "unreachable"
        ? { ...state, rooms: { status: "loading" } }
        : state;
    // FR-004, FR-012, US1-5 : le changement de choix efface le message, garde la saisie ;
    // il abandonne la modification ouverte (004, FR-011).
    case "roomSelected":
      return requestDay({
        ...state,
        room: event.name,
        message: null,
        confirmCancel: null,
        edit: null,
      });
    case "dateSelected":
      return requestDay({
        ...state,
        date: event.date,
        message: null,
        confirmCancel: null,
        edit: null,
      });
    // FR-004, SC-006, CL2 : liste affichée dans l'ordre fourni ; réponse périmée ignorée.
    case "dayLoaded":
      return event.seq === state.daySeq
        ? { ...state, day: { status: "loaded", reservations: event.reservations } }
        : state;
    // P1, FR-010 : refus d'une consultation, motif du système affiché dans la zone de la journée.
    case "dayRefused":
      return event.seq === state.daySeq
        ? { ...state, day: { status: "refused", message: event.message } }
        : state;
    // FR-011, CL7 : `afterAction` hérité de la demande en cours (« vue non mise à jour »).
    case "dayUnreachable":
      return event.seq === state.daySeq
        ? { ...state, day: { status: "unreachable", afterAction: afterAction(state) } }
        : state;
    // FR-011 : « Réessayer » relance la lecture de la journée.
    case "dayRetry":
      return requestDay(state, afterAction(state));
    // FR-006 : saisie en cours, sans aucune validation côté client (FR-010).
    case "fieldChanged":
      return { ...state, form: { ...state.form, [event.field]: event.value } };
    // FR-013, CL3 : une seule demande à la fois ; une nouvelle demande efface le message (FR-012).
    case "bookSubmitted":
      return state.pending === null
        ? { ...state, pending: { action: "book" }, message: null }
        : state;
    // FR-008, W9 : confirmation, formulaire remis à vide, journée relue (salle et date conservées).
    case "bookAccepted":
      return requestDay(
        {
          ...state,
          pending: null,
          message: { kind: "booked", reservation: event.reservation },
          form: { start: "", end: "", participants: "" },
        },
        true,
      );
    // FR-009, FR-011, FR-013 : la demande est levée, le motif ou l'indisponibilité est affiché ;
    // saisie et journée inchangées.
    case "bookRefused":
      return state.pending?.action === "book"
        ? { ...state, pending: null, message: { kind: "refused", message: event.message } }
        : state;
    case "bookUnreachable":
      return state.pending?.action === "book"
        ? { ...state, pending: null, message: { kind: "unreachable", action: "book" } }
        : state;
    // FR-007, US3-1 : panneau de confirmation, refusé pendant une demande (FR-013).
    case "cancelRequested":
      return state.pending === null
        ? { ...state, confirmCancel: event.reservation, message: null }
        : state;
    // US3-2 : renoncer ferme le panneau, rien n'est envoyé.
    case "cancelAbandoned":
      return { ...state, confirmCancel: null };
    // FR-007, FR-013 : la demande d'annulation part pour la réservation du panneau.
    case "cancelConfirmed":
      return state.pending === null && state.confirmCancel !== null
        ? {
            ...state,
            pending: { action: "cancel", number: state.confirmCancel.number },
            confirmCancel: null,
          }
        : state;
    // FR-008, W9 : confirmation et journée relue.
    case "cancelAccepted":
      return requestDay(
        {
          ...state,
          pending: null,
          message: { kind: "cancelled", reservation: event.reservation },
        },
        true,
      );
    // FR-009, FR-011, US4-6, US4-7 : la demande est levée, le motif ou l'indisponibilité est
    // affiché ; panneau déjà fermé, ligne conservée.
    case "cancelRefused":
      return state.pending?.action === "cancel"
        ? { ...state, pending: null, message: { kind: "refused", message: event.message } }
        : state;
    case "cancelUnreachable":
      return state.pending?.action === "cancel"
        ? { ...state, pending: null, message: { kind: "unreachable", action: "cancel" } }
        : state;
    // 004, FR-010, US3-1, P1 : une seule modification ouverte, préremplie ; rien n'est envoyé.
    case "modifyRequested": {
      if (state.pending !== null || state.edit !== null) return state;
      const { date, start, end, participants } = event.reservation;
      return {
        ...state,
        edit: {
          reservation: event.reservation,
          form: { date, start, end, participants: String(participants) },
        },
        message: null,
      };
    }
    // 004, FR-010, FR-014 : saisie transmise telle quelle, sans validation côté client.
    case "modifyFieldChanged":
      return state.edit !== null
        ? {
            ...state,
            edit: {
              ...state.edit,
              form: { ...state.edit.form, [event.field]: event.value },
            },
          }
        : state;
    // 004, FR-011, US3-3, P3 : rien n'est envoyé ; seul le message de cette modification est caduc.
    case "modifyAbandoned":
      return state.pending === null
        ? { ...state, edit: null, message: isModifyFailure(state.message) ? null : state.message }
        : state;
    // 004, FR-011, FR-014 : une seule demande à la fois, le message précédent est effacé.
    case "modifySubmitted":
      return state.pending === null && state.edit !== null
        ? {
            ...state,
            pending: { action: "modify", number: state.edit.reservation.number },
            message: null,
          }
        : state;
    // 004, FR-012, US3-2, US3-5 : confirmation, modification fermée, journée relue (salle et date
    // de la vue conservées).
    case "modifyAccepted":
      return state.pending?.action === "modify"
        ? requestDay(
            {
              ...state,
              pending: null,
              edit: null,
              message: { kind: "modified", reservation: event.reservation },
            },
            true,
          )
        : state;
    // 004, FR-013, US3-4, US3-6 : la modification reste ouverte, saisie et journée inchangées.
    case "modifyRefused":
      return state.pending?.action === "modify"
        ? {
            ...state,
            pending: null,
            message: { kind: "refused", message: event.message, action: "modify" },
          }
        : state;
    case "modifyUnreachable":
      return state.pending?.action === "modify"
        ? { ...state, pending: null, message: { kind: "unreachable", action: "modify" } }
        : state;
    default:
      return unhandled(event, state);
  }
}

/** Refus ou indisponibilité d'une modification (004, P3). */
function isModifyFailure(message: ActionMessage | null): boolean {
  return (
    (message?.kind === "refused" || message?.kind === "unreachable") && message.action === "modify"
  );
}

/** La demande de journée en cours (ou en échec) suit-elle une action acceptée ? (CL7) */
function afterAction(state: ScreenState): boolean {
  return (
    (state.day.status === "loading" || state.day.status === "unreachable") && state.day.afterAction
  );
}

/** `tsc` refuse l'appel si un événement n'est pas traité ; à l'exécution, état inchangé. */
function unhandled(_event: never, state: ScreenState): ScreenState {
  return state;
}
