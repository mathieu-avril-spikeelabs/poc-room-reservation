import { describe, expect, it } from "vitest";
import type { Reservation } from "./api";
import { formatBooked } from "./messages";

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
});
