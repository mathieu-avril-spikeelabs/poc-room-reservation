# Compte rendu : phases 1 et 2 (Setup et Fondations)

Date : 2026-12-17. Branche de travail partie de `main` `2146f6f`. Lu par T106 (rapport final).

## Phase 1 (T001, T002)

- `./check.sh` sur `main` : vert (back-end seul, 81 tests).
- Liste de référence : [`tests-reference-avant-003.txt`](./tests-reference-avant-003.txt)
  (81 tests ; chemins `target/…` retirés, ils changent à chaque compilation).

## Étape Rouge (T021)

| Suite | Échec attendu | Échec constaté |
|-------|---------------|----------------|
| `cargo test --locked` | `f003::get_rooms_liste_ordonnee` : `404` au lieu de `200` | `left: 404, right: 200` (corps `null`) ; 32 autres tests d'API et 49 tests de domaine verts |
| `npx vitest run -t f003` | T012 à T020 : modules absents | 4 fichiers en échec : `Failed to resolve import "./slots"`, `"./api"`, `"./state"`, `"./App"` |

## Vert (T027)

- Back-end : 49 + 33 tests verts (dont `f003::get_rooms_liste_ordonnee`).
- Front-end : 4 fichiers, 10 tests verts (`slots` 1, `api` 6, `state` 2, `App` 1).

## Décisions d'implémentation

- Versions exactes (research.md W3, au 2026-12-17) : react/react-dom 19.3.1, typescript 7.0.2,
  vite 8.4.4, vitest 5.1.2, jsdom 31.3.0, @testing-library/react 16.3.3,
  @testing-library/dom 10.4.2, @types/react 19.3.4, @types/react-dom 19.3.0,
  @biomejs/biome 2.6.11. `@vitejs/plugin-react` n'a **pas** été nécessaire : la transformation
  JSX native de Vite suffit (vérifié en navigateur headless, ci-dessous).
- `DayView` en chargement porte `afterAction` (T025) : l'état initial a
  `day = { status: "loading", afterAction: false }` et `daySeq = 0`.
- Événements du réducteur : discriminant `type`, noms de data-model.md §3 (19 événements).
- Délai de 10 s : `createHttpApi` met en concurrence l'échange et une minuterie qui annule la
  requête (`AbortController`) et résout `unreachable`, de sorte qu'un `fetch` qui ignore le
  signal ne bloque pas le résultat.
- `biome.json` migré au format de Biome 2.6 (`linter.rules.preset: "recommended"`).
- CI : `actions/setup-node@v7` (Node 22, cache npm) ; le nom du job reste « Vérification (fmt, clippy, tests) », check exigé par le ruleset protection-main (demande du relecteur sur la PR #27, qui remplace la mention du front-end dans le nom prévue par T010).

## Point de contrôle (T032)

- `./check.sh` : vert (back-end puis `npm ci && npm run check`).
- `grep -rnE "todo!|unimplemented!" backend/src frontend/src` : aucune occurrence.
- `openapi-spec-validator contracts/openapi.yaml` : OK (contrat 1.2.0).
- Essai réel (API `TZ=Europe/Paris cargo run`, interface `npm run dev`) :

| Requête | Résultat |
|---------|----------|
| `GET :3000/rooms` | `200` `[{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]` |
| `POST :3000/rooms/Atlas/reservations` corps `{pas du json` | `400 INVALID_REQUEST` |
| `GET :3000/rooms` après le refus | `200`, même liste |
| `GET :5173/` | `200`, `<html lang="fr">`, titre « Réservation de salles », `<div id="root">` |
| `GET :5173/api/rooms` (proxy) | `200`, même liste |
| `POST :5173/api/rooms/Atlas/reservations` (J+1, 10:00–11:00, 5) | `201`, `number: 1` |
| `POST :5173/api/…` avec `start: ""` | `400 INVALID_REQUEST` (champ « start ») |
| `GET :5173/api/rooms/Bor%C3%A9e/reservations?date=J+1` | `200`, journée vide |
| `GET :5173/api/rooms` après le refus | `200` |
| Chromium headless sur `:5173` | `h1` « Réservation de salles », texte « La consultation des salles arrive dans une prochaine version. », aucune erreur console |
| `GET :5173/api/rooms` API arrêtée | `502` du proxy (cas classé `unreachable` par le client, P2) |

Tous les processus lancés (API, Vite) ont été arrêtés.
