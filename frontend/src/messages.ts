/**
 * Textes des messages produits par l'interface (contracts/ui.md §3 de 003, §2 de 005).
 * Les valeurs sont celles de la réservation **renvoyée par le système** (FR-008).
 */
import type { Reservation } from "./api";

/** Recherche d'une salle libre sans réponse du système (005, FR-012). */
export const SEARCH_UNREACHABLE =
  "Le système de réservation est injoignable : la recherche n'a pas pu aboutir. Vous pouvez la relancer.";

/** Réservation d'une salle proposée sans réponse du système : résultat inconnu (005, FR-012, CL10). */
export function formatFoundRoomUnreachable(room: string, date: string): string {
  return `Le système de réservation est injoignable : la réservation de la salle ${room} n'a pas pu être confirmée. Vérifiez la journée du ${date} pour cette salle avant de réessayer.`;
}

/** Détail commun : salle, date, horaires et participants. */
function details(r: Reservation): string {
  return `salle ${r.room}, le ${r.date}, de ${r.start} à ${r.end}, pour ${r.participants} participant(s).`;
}

/** Confirmation d'une réservation acceptée (FR-008, US2-1). */
export function formatBooked(r: Reservation): string {
  return `Réservation n° ${r.number} confirmée : ${details(r)}`;
}

/** Confirmation d'une annulation acceptée (FR-008, US3-3). */
export function formatCancelled(r: Reservation): string {
  return `Réservation n° ${r.number} annulée : ${details(r)}`;
}

/** Confirmation d'une modification acceptée (004, FR-012, US3-2). */
export function formatModified(r: Reservation): string {
  return `Réservation n° ${r.number} modifiée : ${details(r)}`;
}
