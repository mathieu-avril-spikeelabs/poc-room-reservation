/**
 * Textes des messages d'action produits par l'interface (contracts/ui.md §3).
 * Les valeurs sont celles de la réservation **renvoyée par le système** (FR-008).
 */
import type { Reservation } from "./api";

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
