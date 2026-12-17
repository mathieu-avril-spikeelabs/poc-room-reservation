/**
 * État de l'écran et réducteur pur (research.md W4, data-model.md §3, plan.md D4).
 *
 * `reduce` ne lit ni horloge, ni réseau, ni DOM ; le composant `App` déclenche les effets.
 * Il accepte tous les événements de data-model.md §3 sans jamais lever d'exception. Un événement
 * dont la story n'est pas encore livrée renvoie l'état inchangé (tasks.md « Main reste
 * livrable à chaque point de contrôle »).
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
  | { kind: "refused"; message: string }
  | { kind: "unreachable"; action: "book" | "cancel" };

/** Champs du formulaire ; `""` = « non choisi » ou vide (FR-015). */
export type FormField = "start" | "end" | "participants";

export type ScreenState = {
  /** Liste des salles (FR-001, FR-002). */
  rooms: { status: "loading" } | { status: "ready"; rooms: Room[] } | { status: "unreachable" };
  /** Salle choisie (FR-002). */
  room: string | null;
  /** Date choisie, `YYYY-MM-DD` (FR-003). */
  date: string;
  /** Journée affichée (FR-004, FR-005). */
  day: DayView;
  /** Numéro de la dernière demande de journée ; les réponses d'un autre numéro sont ignorées. */
  daySeq: number;
  /** Saisie en cours, conservée après tout refus et toute panne (FR-009, FR-011). */
  form: Record<FormField, string>;
  /** Demande en cours (FR-013). */
  pending: null | { action: "book" } | { action: "cancel"; number: number };
  /** Réservation dont l'annulation attend confirmation (FR-007). */
  confirmCancel: Reservation | null;
  /** Résultat de la dernière action (FR-008, FR-009, FR-011, FR-012). */
  message: ActionMessage | null;
};

/** Tous les événements de data-model.md §3. */
export type ScreenEvent =
  | { type: "roomsLoaded"; rooms: Room[] }
  | { type: "roomsUnreachable" }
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
  | { type: "cancelUnreachable" };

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
    message: null,
  };
}

/** Transition pure ; à ce stade, aucun événement n'est encore pris en charge. */
export function reduce(state: ScreenState, _event: ScreenEvent): ScreenState {
  return state;
}
