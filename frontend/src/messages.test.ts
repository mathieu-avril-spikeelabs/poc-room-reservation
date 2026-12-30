import { describe, expect, it } from "vitest";
import type { Reservation } from "./api";
import {
  formatBooked,
  formatCancelled,
  formatFoundRoomUnreachable,
  formatModified,
  SEARCH_UNREACHABLE,
} from "./messages";

const r12: Reservation = {
  number: 12,
  room: "Atlas",
  date: "2027-01-15",
  start: "10:00",
  end: "11:00",
  participants: 5,
};

describe("f003 — messages", () => {
  it("FR-008 : formatBooked reprend le texte de contracts/ui.md §3", () => {
    expect(formatBooked(r12)).toBe(
      "Réservation n° 12 confirmée : salle Atlas, le 2027-01-15, de 10:00 à 11:00, pour 5 participant(s).",
    );
  });

  it("FR-008, US3-3 : formatCancelled reprend le texte de contracts/ui.md §3", () => {
    expect(formatCancelled({ ...r12, number: 7, participants: 3 })).toBe(
      "Réservation n° 7 annulée : salle Atlas, le 2027-01-15, de 10:00 à 11:00, pour 3 participant(s).",
    );
  });
});

describe("f004 — messages", () => {
  it("FR-012 : formatModified reprend le texte de contracts/ui.md §3", () => {
    expect(formatModified({ ...r12, number: 1, start: "14:00", end: "15:00" })).toBe(
      "Réservation n° 1 modifiée : salle Atlas, le 2027-01-15, de 14:00 à 15:00, pour 5 participant(s).",
    );
  });
});

describe("f005 — messages", () => {
  it("FR-012 : recherche injoignable, texte de contracts/ui.md §2", () => {
    expect(SEARCH_UNREACHABLE).toBe(
      "Le système de réservation est injoignable : la recherche n'a pas pu aboutir. Vous pouvez la relancer.",
    );
  });

  it("FR-012, CL10 : réservation injoignable, avec la salle et la date (contracts/ui.md §2)", () => {
    expect(formatFoundRoomUnreachable("Borée", "2027-01-15")).toBe(
      "Le système de réservation est injoignable : la réservation de la salle Borée n'a pas pu être confirmée. Vérifiez la journée du 2027-01-15 pour cette salle avant de réessayer.",
    );
  });
});
