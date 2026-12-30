/**
 * État de la recherche d'une salle libre et réducteur de l'application (005, research.md S5,
 * data-model.md §3).
 *
 * `reduceApp` enveloppe `reduce` (003, 004) : il traite les événements de la recherche, délègue les
 * autres, puis applique les règles croisées entre les deux zones. Pur, il ne lève jamais
 * d'exception.
 */
import type { AvailableRooms, Reservation } from "./api";
import { initial, reduce, requestDay, type ScreenEvent, type ScreenState } from "./state";

/** Critères de recherche ; `""` = « non choisi » ou vide (FR-006). */
export type SearchField = "date" | "start" | "end" | "participants";

/** Refus ou panne affiché dans la zone de recherche (FR-011, FR-012). */
export type SearchMessage =
  | { kind: "refused"; message: string }
  | { kind: "unreachable"; action: "search" }
  | { kind: "unreachable"; action: "book"; room: string };

/** État de la zone de recherche (data-model.md §3 `SearchState`). */
export type SearchState = {
  /** Critères saisis, indépendants de la vue de la journée (FR-006). */
  form: Record<SearchField, string>;
  /** Résultat affiché ; `form` contient alors exactement ses critères (FR-007, FR-010). */
  result: AvailableRooms | null;
  /** Demande en cours issue de la recherche (FR-012). */
  pending: null | { action: "search" } | { action: "book"; room: string };
  /** Refus ou panne de la dernière demande (FR-011, FR-012). */
  message: SearchMessage | null;
  /** Dernière réservation acceptée depuis la recherche ; sert à retirer sa confirmation (FR-012). */
  bookedNumber: number | null;
};

/** État de l'application : vue de la journée (003, 004) et recherche (005). */
export type AppState = { screen: ScreenState; search: SearchState };

/** Événements de la recherche (data-model.md §3). */
export type SearchEvent =
  | { type: "searchFieldChanged"; field: SearchField; value: string }
  | { type: "searchSubmitted" }
  | { type: "searchSucceeded"; result: AvailableRooms }
  | { type: "searchRefused"; message: string }
  | { type: "searchUnreachable" }
  | { type: "foundRoomSubmitted"; room: string }
  | { type: "foundRoomAccepted"; reservation: Reservation }
  | { type: "foundRoomRefused"; message: string }
  | { type: "foundRoomUnreachable" };

export type AppEvent = ScreenEvent | SearchEvent;

/** État à l'ouverture : date du jour, autres critères vides, aucun résultat (US1-7, FR-006). */
export function initialApp(today: string): AppState {
  return {
    screen: initial(today),
    search: {
      form: { date: today, start: "", end: "", participants: "" },
      result: null,
      pending: null,
      message: null,
      bookedNumber: null,
    },
  };
}

/** Une seule demande à la fois, quelle que soit la zone d'origine (FR-012). */
export function isBusy({ screen, search }: AppState): boolean {
  return screen.pending !== null || search.pending !== null;
}

/** Transition pure (data-model.md §3). */
export function reduceApp(state: AppState, event: AppEvent): AppState {
  const { screen, search } = state;
  switch (event.type) {
    // FR-010, FR-012, US2-4 : le résultat et les messages ne valent que pour les critères envoyés,
    // y compris la confirmation d'une réservation issue de la recherche.
    case "searchFieldChanged":
      return isBusy(state)
        ? state
        : {
            screen: withoutFoundRoomConfirmation(state),
            search: {
              ...search,
              form: { ...search.form, [event.field]: event.value },
              result: null,
              message: null,
            },
          };
    // FR-010, FR-012, Q1 : une demande qui part efface les messages des deux zones.
    case "searchSubmitted":
      return isBusy(state)
        ? state
        : {
            screen: { ...screen, message: null },
            search: { ...search, pending: { action: "search" }, result: null, message: null },
          };
    // FR-007 : résultat gardé tel quel.
    case "searchSucceeded":
      return answered(state, { result: event.result });
    // FR-011, FR-012 : critères conservés, aucun résultat.
    case "searchRefused":
      return answered(state, { message: { kind: "refused", message: event.message } });
    case "searchUnreachable":
      return answered(state, { message: { kind: "unreachable", action: "search" } });
    // FR-008, FR-012, Q1 : seule une salle du résultat affiché peut être demandée.
    case "foundRoomSubmitted":
      return isBusy(state) || !search.result?.rooms.some((r) => r.name === event.room)
        ? state
        : {
            screen: { ...screen, message: null },
            search: { ...search, pending: { action: "book", room: event.room }, message: null },
          };
    // FR-009, US2-2, US2-3, Q3 : confirmation, journée réservée relue, recherche vidée sauf la
    // date ; la saisie de la vue de la journée est conservée. Une modification ouverte est
    // abandonnée si la salle ou la date de la vue change (CL13, FR-011 de 004).
    case "foundRoomAccepted": {
      if (search.pending?.action !== "book") return state;
      const { reservation } = event;
      const sameView = screen.room === reservation.room && screen.date === reservation.date;
      return {
        screen: requestDay(
          {
            ...screen,
            room: reservation.room,
            date: reservation.date,
            message: { kind: "booked", reservation },
            confirmCancel: null,
            edit: sameView ? screen.edit : null,
          },
          true,
        ),
        search: {
          form: { date: search.form.date, start: "", end: "", participants: "" },
          result: null,
          pending: null,
          message: null,
          bookedNumber: reservation.number,
        },
      };
    }
    // FR-011, FR-012, US3-7, CL10 : critères, salles proposées et journée inchangés.
    case "foundRoomRefused":
      return search.pending?.action === "book"
        ? {
            screen,
            search: {
              ...search,
              pending: null,
              message: { kind: "refused", message: event.message },
            },
          }
        : state;
    case "foundRoomUnreachable":
      return search.pending?.action === "book"
        ? {
            screen,
            search: {
              ...search,
              pending: null,
              message: { kind: "unreachable", action: "book", room: search.pending.room },
            },
          }
        : state;
    // FR-012 : aucune action de la vue de la journée pendant une demande de la recherche ;
    // une demande qui part efface aussi le message de la recherche (Q1).
    case "bookSubmitted":
    case "cancelRequested":
    case "cancelConfirmed":
    case "modifyRequested":
    case "modifyAbandoned":
    case "modifySubmitted": {
      if (search.pending !== null) return state;
      const next = reduce(screen, event);
      const sent = screen.pending === null && next.pending !== null;
      return { screen: next, search: sent ? { ...search, message: null } : search };
    }
    // FR-010, CL8 : les salles proposées peuvent être périmées ; critères conservés.
    case "bookAccepted":
    case "cancelAccepted":
      return { screen: reduce(screen, event), search: { ...search, result: null } };
    // FR-010, clarification du 2026-12-29 : de même pour une modification acceptée (004).
    case "modifyAccepted":
      return screen.pending?.action === "modify"
        ? { screen: reduce(screen, event), search: { ...search, result: null } }
        : state;
    // FR-006, FR-010, CL12 : le reste de 003 et de 004 est sans effet sur la recherche.
    default:
      return { screen: reduce(screen, event), search };
  }
}

/** Écran sans la confirmation de la dernière réservation issue de la recherche (FR-012). */
function withoutFoundRoomConfirmation({ screen, search }: AppState): ScreenState {
  return screen.message?.kind === "booked" &&
    screen.message.reservation.number === search.bookedNumber
    ? { ...screen, message: null }
    : screen;
}

/** Fin de la recherche en cours ; une réponse sans recherche en cours est ignorée (CL9). */
function answered(
  state: AppState,
  outcome: Partial<Pick<SearchState, "result" | "message">>,
): AppState {
  return state.search.pending?.action === "search"
    ? { ...state, search: { ...state.search, pending: null, ...outcome } }
    : state;
}
