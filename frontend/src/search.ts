/**
 * État de la recherche d'une salle libre et réducteur de l'application (005, research.md S5,
 * data-model.md §3).
 *
 * `reduceApp` enveloppe `reduce` (003) : il traite les événements de la recherche, délègue les
 * autres, puis applique les règles croisées entre les deux zones. Pur, il ne lève jamais
 * d'exception.
 */
import type { AvailableRooms } from "./api";
import { initial, reduce, type ScreenEvent, type ScreenState } from "./state";

/** Critères de recherche ; `""` = « non choisi » ou vide (FR-006). */
export type SearchField = "date" | "start" | "end" | "participants";

/** Refus ou panne affiché dans la zone de recherche (FR-011, FR-012). */
export type SearchMessage =
  { kind: "refused"; message: string } | { kind: "unreachable"; action: "search" };

/** État de la zone de recherche (data-model.md §3 `SearchState`). */
export type SearchState = {
  /** Critères saisis, indépendants de la vue de la journée (FR-006). */
  form: Record<SearchField, string>;
  /** Résultat affiché ; `form` contient alors exactement ses critères (FR-007, FR-010). */
  result: AvailableRooms | null;
  /** Demande en cours issue de la recherche (FR-012). */
  pending: null | { action: "search" };
  /** Refus ou panne de la dernière demande (FR-011, FR-012). */
  message: SearchMessage | null;
};

/** État de l'application : vue de la journée (003) et recherche (005). */
export type AppState = { screen: ScreenState; search: SearchState };

/** Événements de la recherche (data-model.md §3). */
export type SearchEvent =
  | { type: "searchFieldChanged"; field: SearchField; value: string }
  | { type: "searchSubmitted" }
  | { type: "searchSucceeded"; result: AvailableRooms }
  | { type: "searchRefused"; message: string }
  | { type: "searchUnreachable" };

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
    // FR-010, FR-012, US2-4 : le résultat et le message ne valent que pour les critères envoyés.
    case "searchFieldChanged":
      return isBusy(state)
        ? state
        : {
            screen,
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
    // FR-012 : aucune action de la vue de la journée pendant une demande de la recherche ;
    // une demande qui part efface aussi le message de la recherche (Q1).
    case "bookSubmitted":
    case "cancelRequested":
    case "cancelConfirmed": {
      if (search.pending !== null) return state;
      const next = reduce(screen, event);
      const sent = screen.pending === null && next.pending !== null;
      return { screen: next, search: sent ? { ...search, message: null } : search };
    }
    // FR-010, CL8 : les salles proposées peuvent être périmées ; critères conservés.
    case "bookAccepted":
    case "cancelAccepted":
      return { screen: reduce(screen, event), search: { ...search, result: null } };
    // FR-006, FR-010 : le reste de 003 est sans effet sur la recherche.
    default:
      return { screen: reduce(screen, event), search };
  }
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
