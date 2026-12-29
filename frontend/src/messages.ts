/**
 * Textes des messages produits par l'interface (contracts/ui.md §3 de 003, §2 de 005).
 * Les valeurs sont celles de la réservation **renvoyée par le système** (FR-008).
 */
import type { Reservation } from "./api";

/** Recherche d'une salle libre sans réponse du système (005, FR-012). */
export const SEARCH_UNREACHABLE =
  "Le système de réservation est injoignable : la recherche n'a pas pu aboutir. Vous pouvez la relancer.";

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
