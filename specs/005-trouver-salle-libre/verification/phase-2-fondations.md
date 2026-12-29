# Compte rendu : phases 1 et 2 (Setup et Fondations)

Date : 2026-12-29. Branche de travail `sdd/005-trouver-salle-libre-phase-2`, partie de
`feature/005-trouver-salle-libre` `f237dd3`. La phase 1 ne modifie aucun code : les deux phases sont
traitées dans la même PR. Lu par T057 et T059.

## Phase 1 (T001, T002)

- `./check.sh` avant toute modification : vert (85 tests back-end, 52 tests front-end).
- Listes de référence : [`tests-reference-backend.txt`](./tests-reference-backend.txt) (85) et
  [`tests-reference-frontend.txt`](./tests-reference-frontend.txt) (52).

## Étapes Rouge

| Tâche | Commande | Échec attendu | Échec constaté |
|-------|----------|---------------|----------------|
| T009 | `cargo test --locked --lib f005` | compilation : `find_available_rooms`, `RoomSearch`, `RoomSearchOutcome` absents | 18 erreurs, uniquement `cannot find` sur ces trois noms (8 + 3 + 7) |
| T015 | `cargo test --locked --test api f005` | `404` à corps vide au lieu de `200`, `422` ou `400` | 9 tests sur 9 en échec : `404` ou corps `null` ; 36 tests existants non touchés |

## Vert

- T010 : 60 tests de domaine (49 + 11 de `f005`).
- T016 : après le remaniement seul, les 36 tests d'API existants sont verts, les 9 de `f005`
  toujours en échec : comportement inchangé.
- T017 : 45 tests d'API (36 + 9 de `f005`).
- Aucun test de référence du back-end n'a disparu ; aucune ligne des tests existants n'est modifiée.

## Essai réel de l'API (T019)

API lancée par `TZ=Europe/Paris cargo run`, sans réservation préalable, J = 2026-12-30. Commandes de
`quickstart.md` §2, en direct sur `127.0.0.1:3000` :

| # | Résultat |
|---|----------|
| 1 | `200`, Borée (4) puis Atlas (8), sans `message` |
| 2 | `200`, Atlas seule |
| 3 | `200`, `rooms` vide, « Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8. » |
| 4 | `201`, Borée, `number: 1` après trois recherches |
| 5 | `200`, Atlas seule |
| 6 | `200`, Borée puis Atlas |
| 7 | `422 INVALID_SLOT` |
| 8 | `422 MISALIGNED_TIMES` |
| 9 | `422 INVALID_PARTICIPANTS` |
| 10 | `422 SLOT_IN_PAST` |
| 11 | `400 INVALID_REQUEST`, « Choisissez une heure de début. » |
| 12 | `400 INVALID_REQUEST`, « Indiquez le nombre de participants (un nombre entier). » |

Commande 6 relancée après chacun des refus 7 à 12 : toujours `200`, même résultat. En complément :
`participants=%FF` → `400`, message sur les participants ; aucun paramètre → `400`, message sur la
date. L'API a ensuite été arrêtée. L'interface n'est pas touchée par cette phase : pas d'essai à
travers le proxy.

## Décisions d'implémentation

- Les types et l'algorithme sont ceux de `data-model.md` §1 et §2, sans écart ; `validate_booking`
  n'est pas modifiée.
- Le numéro passé à `validate_booking` par la recherche est `0`, jamais attribué à une réservation.
- `parse_slot` (`backend/src/api.rs`) porte la lecture commune de la date et des heures.
- Q4 appliqué : paramètre répété → dernière valeur retenue.

## Point de contrôle (T020)

- `openapi-spec-validator contracts/openapi.yaml` : OK (contrat 1.3.0).
- `./check.sh` : vert (105 tests back-end, 52 tests front-end).
- `todo!`, `unimplemented!`, `#[ignore]` dans `backend/` : aucune occurrence.
