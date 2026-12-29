# Compte rendu : phase 5 (US3, comprendre une absence de salle ou un échec)

Date : 2026-12-29. Branche de travail `sdd/005-trouver-salle-libre-phase-5`, partie de
`feature/005-trouver-salle-libre` `8e05c74`. Lu par T055, T057 et T059.

## Tests ajoutés (T045 à T049)

11 tests dans `describe("f005 — App")` de `frontend/src/App.test.tsx` : 1 pour T045, 5 pour T046,
2 pour T047, 2 pour T048, 1 pour T049. Aucun test existant n'est modifié.

## Étape Rouge (T050)

Comme annoncé dans `tasks.md`, les 11 tests passent d'emblée : le code date des phases 2 à 4.
Chaque point a ensuite été neutralisé seul, `(cd frontend && npx vitest run -t f005)` lancé, puis
le code rétabli.

| Neutralisation | Tests de la phase attendus en échec | Constaté | Autres tests en échec |
|----------------|--------------------------------------|----------|-----------------------|
| `components.tsx` : `message` d'un résultat vide non affiché | T045 | 1 sur 1 : `['']` au lieu du message | US3-1 (phase 3) |
| `components.tsx` : texte d'un refus vide | T046 | 5 sur 5 : `''` au lieu du motif | les 2 de T047 ; US3-3 (phase 3), US3-7 (phase 4) |
| `search.ts` : résultat retiré par `foundRoomRefused` | T047 | 2 sur 2 : liste `null` | US3-7 (phase 4), 1 de `search.test.ts` |
| `search.ts` : `afterAction` à `false` dans `foundRoomAccepted` | T049 | 1 sur 1 : texte « vue non mise à jour » absent | 1 de `search.test.ts` |
| `api.ts` : délai porté de 10 s à 60 s | T048 | 2 sur 2 : aucune `alert` à 10 s | 1 de `api.test.ts` |

`git diff --exit-code -- frontend/src/components.tsx frontend/src/search.ts frontend/src/api.ts`
ne montre rien ensuite. Aucune neutralisation n'a été committée.

## Corrections (T051)

Aucun défaut révélé : aucun code de production n'est modifié dans cette phase.

## Essai réel (T052)

API (`TZ=Europe/Paris`, binaire de `cargo build --locked`) et serveur Vite lancés, J = 2026-12-30, à
travers le proxy. `http://127.0.0.1:5173/` : `200`, avec `<div id="root">`.

| # | Résultat |
|---|----------|
| 3 | `200`, `rooms` vide, « Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8. » (US3-1) |
| 7 | `422 INVALID_SLOT` (US3-3) |
| 8 | `422 MISALIGNED_TIMES` |
| 9 | `422 INVALID_PARTICIPANTS` (US3-4) |
| 10 | `422 SLOT_IN_PAST` (US3-5, créneau de la veille) |
| 11 | `400 INVALID_REQUEST`, « Choisissez une heure de début. » (US3-6) |
| 12 | `400 INVALID_REQUEST`, « Indiquez le nombre de participants (un nombre entier). » |
| Atlas réservée J 10:00–11:00 pour 5 | `201`, `number: 1` |
| ce créneau pour 5 | `200`, `rooms` vide, « Toutes les salles assez grandes sont déjà réservées sur tout ou partie de ce créneau. » (US3-2) |
| ce créneau pour 9 | `200`, message « aucune salle assez grande », qui l'emporte (CL3) |
| API seule arrêtée | `/api/available-rooms` : `502`, donc « injoignable » ; la page répond toujours `200` (US3-8) |
| API relancée, ce créneau pour 5 | `200`, Atlas (le stockage en mémoire est reparti vide) |

Commande 6 relancée après chacun des refus 7 à 12 : toujours `200`, Borée puis Atlas. Les deux
processus ont ensuite été arrêtés, ports 3000 et 5173 fermés.

Non réalisé par l'agent : l'affichage dans un navigateur, laissé au parcours du relecteur
(`quickstart.md` §3, étapes 7 à 13).

## Décisions

- Les refus de T046 et de T047 sont des tests paramétrés (`it.each`). `npx vitest list` y affiche
  `$ref` sans le remplacer : les références (US, CL, FR) sont donc dans la partie fixe du titre, pour
  que T055 les retrouve. `npx vitest run -t f005 --reporter=verbose` donne les titres complets.
- « Horaires non alignés » (CL5) : l'interface ne permet pas de les saisir ; le test fait renvoyer ce
  motif par l'`Api` simulée.

## Point de contrôle

- `./check.sh` : vert (105 tests back-end, 108 tests front-end).
- US3-1 à US3-8 ont chacun un test de bout en bout côté interface.
