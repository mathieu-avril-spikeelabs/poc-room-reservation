import { describe, expect, it } from "vitest";
import { localDate } from "./slots";

describe("f003 — slots", () => {
  it("FR-003 : localDate utilise les composantes locales de la date", () => {
    // 00:30 heure locale : toISOString() donnerait la veille dans un fuseau à l'est d'UTC.
    expect(localDate(new Date(2027, 0, 15, 0, 30))).toBe("2027-01-15");
    expect(localDate(new Date(2027, 11, 31, 23, 59))).toBe("2027-12-31");
  });
});
