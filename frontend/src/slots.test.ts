import { describe, expect, it } from "vitest";
import { halfHourSlots, localDate, toParticipants } from "./slots";

describe("f003 — slots", () => {
  it("FR-003 : localDate utilise les composantes locales de la date", () => {
    // 00:30 heure locale : toISOString() donnerait la veille dans un fuseau à l'est d'UTC.
    expect(localDate(new Date(2027, 0, 15, 0, 30))).toBe("2027-01-15");
    expect(localDate(new Date(2027, 11, 31, 23, 59))).toBe("2027-12-31");
  });

  it("FR-015, US4-3 : halfHourSlots donne les 48 heures par pas de 30 minutes", () => {
    const slots = halfHourSlots();
    expect(slots).toHaveLength(48);
    expect(slots[0]).toBe("00:00");
    expect(slots[47]).toBe("23:30");
    const minutes = slots.map((s) => Number(s.slice(0, 2)) * 60 + Number(s.slice(3)));
    for (let i = 1; i < minutes.length; i++) {
      expect(minutes[i] - minutes[i - 1]).toBe(30);
    }
    expect(slots).not.toContain("14:20");
  });

  it("FR-010, CL4 : toParticipants convertit un nombre, transmet tout autre texte", () => {
    expect(toParticipants("5")).toBe(5);
    expect(toParticipants(" 9 ")).toBe(9);
    expect(toParticipants("0")).toBe(0);
    expect(toParticipants("-3")).toBe(-3);
    expect(toParticipants("2.5")).toBe(2.5);
    expect(toParticipants("")).toBe("");
    expect(toParticipants("abc")).toBe("abc");
  });
});
