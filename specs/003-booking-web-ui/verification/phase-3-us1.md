# Compte rendu : phase 3 (User Story 1 — consulter la journée d'une salle)

Date : 2026-12-17. Branche de travail partie de `main` `500cde4`. Lu par T106 (rapport final).

## Étape Rouge (T041)

Commande : `cd frontend && npx vitest run -t f003`.

| Tests | Échec attendu | Échec constaté |
|-------|---------------|----------------|
| T033 « première salle sélectionnée » | état inchangé | `expected { status: 'loading' } to deeply equal { status: 'ready', … }` |
| T034 « réponse périmée ignorée » | état inchangé | `expected null to be 'Borée'` |
| T035 « changement de choix… » | état inchangé | `expected '2027-01-15' to be '2027-01-16'` |
| T036 « US1-1, US1-2 » | liste « Salle » introuvable | `Unable to find a label with the text of: Salle` |
| T037 « US1-3 » | tableau introuvable | `Unable to find role="table"` |
| T038 « US1-4, CL1 » | texte introuvable | `Unable to find an element with the text: Chargement…` |
| T039 « US1-5, CL2 » | tableau introuvable | `Unable to find role="table"` |
| T040 « US1-6, CL11 » | texte introuvable | `Unable to find an element with the text: Aucune réservation pour cette salle ce jour-là.` |

Bilan : 8 tests en échec, les 10 tests de la phase 2 verts.

## Vert

- Après T042 : `state.test.ts` 5/5 verts.
- Après T043, T044 : front-end 4 fichiers, 18 tests verts (`slots` 1, `api` 6, `state` 5, `App` 6).

## Décisions d'implémentation

- `App` lance la lecture de la journée dans un effet dépendant de `(salle si journée en
  chargement, date, daySeq)` ; le nettoyage de l'effet ignore une réponse arrivée après une
  nouvelle demande (en plus du contrôle de `seq` par le réducteur, CL2). Une liste de salles
  vide (`room = null`) n'émet aucune demande et n'affiche pas de journée.
- `dayRefused` et `dayUnreachable` sont déjà émis par `App` mais restent sans effet dans le
  réducteur jusqu'à US4 (tasks.md « Main reste livrable ») : une date vidée laisse donc
  « Chargement… » affiché (constaté à l'essai réel, voir ci-dessous).
- `DayView` ne rend rien pour les variantes `refused`/`unreachable` jusqu'à US4 ; la colonne
  « Action » arrive avec US3.

## Point de contrôle (T045)

- `./check.sh` : vert (back-end 49 + 33 tests ; front-end 18 tests).
- `grep -rnE "todo!|unimplemented!" backend/src frontend/src` : aucune occurrence.
- Essai réel (API `TZ=Europe/Paris cargo run`, interface `npm run dev`, J+1 = 2026-12-18) :

| Requête | Résultat |
|---------|----------|
| `GET :5173/` | `200`, `<div id="root">` |
| `GET :5173/api/rooms` | `200` Atlas (8), Borée (4) |
| `POST :5173/api/rooms/Atlas/reservations` J+1 14:00–15:00 puis 09:00–10:00 | `201` n° 1, `201` n° 2 |
| `GET :5173/api/rooms/Atlas/reservations?date=J+1` | `200`, n° 2 (09:00) puis n° 1 (14:00) |
| `GET :5173/api/rooms/Bor%C3%A9e/reservations?date=J+1` | `200`, journée vide |
| `GET :5173/api/rooms/Atlas/reservations` (sans date) | `400 INVALID_REQUEST` |
| `GET …?date=2027-02-30` | `400 INVALID_REQUEST` |
| `GET …Atlas…?date=J+1` puis `GET /api/rooms` après les refus | `200`, `200` |

- Chromium headless (complément, hors rôle « agent » strict) : options « Atlas (8 places) »,
  « Borée (4 places) », date du jour présélectionnée, titre « Réservations du 2026-12-17 —
  Atlas » et journée vide ; J+1 → deux lignes dans l'ordre 09:00, 14:00 ; Borée → « Aucune
  réservation… », aucun tableau ; date vidée → requête refusée `400`, « Chargement… » reste
  affiché (effet assumé jusqu'à US4) ; date et salle rechoisies → la journée s'affiche de
  nouveau. Seule erreur console : le `400` de la requête refusée.

Tous les processus lancés (API, Vite) ont été arrêtés.
