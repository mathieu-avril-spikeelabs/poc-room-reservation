import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { Api } from "./api";
import { App } from "./App";

/** Api simulée en mémoire (research.md W5) : salles Atlas et Borée, journée vide. */
function fakeApi(): Api {
  return {
    listRooms: async () => ({
      kind: "ok",
      value: [
        { name: "Atlas", capacity: 8 },
        { name: "Borée", capacity: 4 },
      ],
    }),
    listDay: async () => ({ kind: "ok", value: [] }),
    book: async () => ({ kind: "unreachable" }),
    cancel: async () => ({ kind: "unreachable" }),
  };
}

describe("f003 — App", () => {
  afterEach(() => {
    cleanup();
  });

  it("FR-014 : titre « Réservation de salles » et rendu sans erreur", () => {
    render(<App api={fakeApi()} today={() => "2027-01-15"} />);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Réservation de salles");
  });
});
