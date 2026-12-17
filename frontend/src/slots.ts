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
