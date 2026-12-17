/**
 * Fonctions pures utilitaires de l'écran (data-model.md §4).
 */

/** Complète un nombre à deux chiffres (`5` → `"05"`). */
function pad2(n: number): string {
  return String(n).padStart(2, "0");
}

/**
 * Date `YYYY-MM-DD` à partir des composantes **locales** de `d` (FR-003, research.md W5) :
 * jamais `toISOString()`, qui donnerait la date UTC.
 */
export function localDate(d: Date): string {
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

/**
 * Les 48 heures `00:00`, `00:30`, …, `23:30`, dans l'ordre (FR-015, US4-3) : seules valeurs
 * proposées par les listes « Heure de début » et « Heure de fin ».
 */
export function halfHourSlots(): string[] {
  return Array.from({ length: 48 }, (_, i) => `${pad2(Math.floor(i / 2))}:${pad2((i % 2) * 30)}`);
}

/**
 * Valeur envoyée pour `participants` (FR-010, research.md W7, data-model.md §4) : texte sans
 * espaces autour ; s'il est non vide et que `Number(texte)` est fini, ce nombre ; sinon le texte.
 * Aucune autre règle : le système décide (zéro, négatif ou décimal sont transmis).
 */
export function toParticipants(text: string): number | string {
  const trimmed = text.trim();
  const n = Number(trimmed);
  return trimmed !== "" && Number.isFinite(n) ? n : trimmed;
}
