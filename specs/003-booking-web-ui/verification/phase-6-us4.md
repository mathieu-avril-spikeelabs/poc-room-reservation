# Compte rendu : phase 6 (User Story 4 — comprendre un refus ou une panne sans perdre sa saisie)

Date : 2026-12-17. Branche de travail partie de `main` `236842e`. Lu par T106 (rapport final).

## Étape Rouge (T091)

Commande : `cd frontend && npx vitest run -t f003` (tests T073 à T090 écrits, aucun code) :
**20 tests en échec, 32 verts** (toutes les phases précédentes, hors les deux tests provisoires
révisés ci-dessous).

| Tests | Échec attendu | Échec constaté |
|-------|---------------|----------------|
| T073 « refus » | `message` resté `null` | `expected null to deeply equal { kind: 'refused', message: 'motif' }` |
| T074 « injoignable » | `message` resté `null` | `expected null to deeply equal { kind: 'unreachable', action: 'book' }` |
| T075 « refus puis succès » | `message` resté `null` | `expected null to deeply equal { kind: 'refused', message: 'motif' }` |
| T076 « vue non mise à jour » | état inchangé | `expected { Object (status, afterAction) } to deeply equal { status: 'unreachable', …(1) }` (`day` resté en chargement) |
| T077 « refus et panne de l'annulation » | `message` resté `null` | `expected null to deeply equal { kind: 'refused', message: 'motif' }` |
| T078 « consultations refusées ou injoignables » | `roomsRetry` absent, état inchangé | `expected { status: 'loading' } to deeply equal { status: 'unreachable' }` (`roomsUnreachable` non traité) |
| T079, T080, T082, T084, T089 | aucun motif ni message | `Unable to find role="alert"` |
| T081 | motif non affiché | `Unable to find an element with the text: Réservation terminée : …` |
| T083 | texte et « Réessayer » introuvables | `Unable to find an element with the text: Le système de réservation est injoignable : impossible d'afficher la liste des salles.` |
| T085 | motif de la journée non affiché | `Unable to find an element with the text: Requête invalide : …` |
| T086 | refus non affiché | `Unable to find an element with the text: Créneau déjà réservé : …` |
| T087 (délai de 10 s) | message d'indisponibilité absent | `Unable to find an accessible element with the role "alert"` |
| T088 | texte « vue non mise à jour » absent | `Unable to find an element with the text: La vue de la journée n'a pas pu être mise à jour : …` |
| T090 | « Réessayer » introuvable | `Unable to find role="button" and name "Réessayer"` |
| Tests provisoires révisés (voir ci-dessous) | `message` attendu | `expected { …(9) } to deeply equal { …(9) }` (champ `message` resté `null`) |

## Décisions d'implémentation

- **Tests provisoires révisés** : les tests « FR-013 : refus ou panne de réservation / d'annulation :
  contrôles réactivés » (PR #29 et T064b) attendaient explicitement `message = null` « jusqu'à
  US4 ». Ils sont mis à jour au moment de la phase Rouge pour attendre le message de refus ou
  d'indisponibilité ; ils échouent donc aussi à l'étape Rouge, puis repassent au vert.
- Le test de totalité du réducteur inclut désormais `roomsRetry` (20 événements).
- `fakeApi` d'`App.test.tsx` reçoit un quatrième paramètre facultatif `roomsImpl` et renvoie
  l'espion `listRooms` (sans effet sur les tests existants).
- `roomsRetry` n'agit que si la liste des salles est `unreachable` ; l'effet de chargement des
  salles d'`App` se relance à chaque passage de `rooms` en chargement.
- `dayUnreachable` hérite `afterAction` de la demande en cours ; `dayRetry` le conserve aussi, pour
  qu'un nouvel échec après une action acceptée affiche toujours « la vue n'a pas pu être mise à
  jour ».
- `dayRefused` est affiché dans la zone de la journée (`<p role="status">`, motif tel quel), sans
  tableau ni « Aucune réservation ».
- Composant `Unavailable` (texte + « Réessayer ») partagé par la liste des salles et la journée ;
  le bouton « Réessayer » de la journée est désactivé pendant une demande (P3).
- Le `switch` du réducteur se termine par `unhandled(event: never, state)` : `tsc` refuse tout
  événement non traité ; à l'exécution, état inchangé (jamais d'exception).
- Les commentaires « provisoire jusqu'à US4 » et « livrés par US4 » ont été retirés.

## Point de contrôle (T096)

- `cd frontend && npx vitest run -t f003` : 52 tests verts (`slots` 3, `messages` 2, `api` 6,
  `state` 17, `App` 24).
- `./check.sh` : vert (back-end 49 + 33 tests ; front-end 52 tests), « Toutes les
  vérifications passent ».
- `grep -rnE "todo!|unimplemented!" backend/src frontend/src` : aucune occurrence
  (`prochaine version` : aucune occurrence non plus).
- Essai réel, rôle de l'agent (API `TZ=Europe/Paris cargo run`, interface `npm run dev`,
  J+1 = 2026-12-18), à travers le proxy `http://127.0.0.1:5173/api/…` :

| Requête | Résultat |
|---------|----------|
| `GET :5173/` | `200`, `<div id="root">` |
| `GET :5173/api/rooms` | `200` Atlas (8), Borée (4) |
| `POST …/Atlas/reservations` J+1 10:00–11:00, 5 | `201` n° 1 |
| `POST …/Atlas/reservations` J+1 10:30–11:30, 3 | `409 SLOT_ALREADY_BOOKED` |
| `GET …/Atlas/reservations?date=J+1` | `200`, n° 1 |
| `POST …` 12:00–13:00, 9 participants | `422 CAPACITY_EXCEEDED` |
| `POST …` `start: ""`, `participants: ""` | `400 INVALID_REQUEST` |
| `GET …/Atlas/reservations?date=` (P1) | `400 INVALID_REQUEST` |
| `GET /api/rooms` après les refus | `200` |
| `POST …` 14:00–15:00, 2 puis `DELETE /api/reservations/2` | `201` n° 2, puis `200` |
| `DELETE /api/reservations/9999` | `404 RESERVATION_NOT_FOUND` |
| `GET …/Atlas/reservations?date=J+1` | `200`, n° 1 seule |
| **API seule arrêtée** : `GET :5173/api/rooms` | `502` du proxy (classé « injoignable », P2) ; `GET :5173/` toujours `200` |
| API relancée : `GET :5173/api/rooms` | `200` |

- Chromium headless (complément) : API arrêtée → « Le système de réservation est injoignable :
  impossible d'afficher la liste des salles. » et « Réessayer », sans liste ni journée ; API
  relancée, « Réessayer » → liste des salles et journée affichées. Demande 10:00–11:00 pour 3 en
  chevauchement → `role="alert"` « Créneau déjà réservé : la salle est déjà réservée sur une
  partie du créneau demandé. », saisie 10:00 / 11:00 / 3 conservée, « Réserver » actif ; puis
  12:00–13:00 → « Réservation n° 2 confirmée … », plus aucune alerte. Annulation d'une
  réservation supprimée par ailleurs → alerte « Réservation inconnue : aucune réservation ne
  porte ce numéro. », ligne conservée. Aucune erreur JavaScript de page. `GET /api/rooms` `200`
  ensuite.

Tous les processus lancés (API, Vite) ont été arrêtés.
