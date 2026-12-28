# Rapport de vérification finale : 003 — Interface web de réservation de salles

Date : 2026-12-17. Phase 7 (T097 à T106), branche de travail partie de `main` `560e2e2`.
État durable lu par les postes suivants et par le relecteur de la PR finale `sdd:done`.
Comptes rendus détaillés des phases précédentes : [phase-2-fondations.md](./phase-2-fondations.md),
[phase-3-us1.md](./phase-3-us1.md), [phase-4-us2.md](./phase-4-us2.md),
[phase-5-us3.md](./phase-5-us3.md), [phase-6-us4.md](./phase-6-us4.md).

Environnement : Node.js 22.23.5, cargo 1.97.0.

## 1. `./check.sh` (T100)

- Commit `e017f89` (après T097 à T099) : **vert**, « Toutes les vérifications passent ».
  Back-end : 49 tests (`src/lib.rs`) + 33 tests (`tests/api.rs`), formatage et clippy sans
  avertissement ; front-end : `biome ci .`, `tsc --noEmit`, 52 tests Vitest verts.
- Relancé sur le commit final de la PR (rapport inclus) : vert également (voir la description de
  la PR).

## 2. Tests de 003 (T100)

| Partie | Nombre | Détail |
|--------|--------|--------|
| Back-end | 1 | `f003::get_rooms_liste_ordonnee` (présent dans `cargo test --locked -- --list`) |
| Front-end | 52 | `slots` 3, `messages` 2, `api` 6, `state` 17, `App` 24 (`npx vitest run -t f003 --reporter=verbose`) |

- Chaque fichier de test du front-end a exactement un bloc de premier niveau
  `describe("f003 — <fichier>")` ; les 52 tests sont sélectionnés par `-t f003`.
- Correspondance tâches → tests : T012 à T020 (10 tests, T019 en compte deux), T033 à T040 (8),
  T046 à T054 (9), T062 à T066 et T064b (6), T073 à T090 (18), soit 51 tests, plus le test
  « FR-013 : refus ou panne de réservation : contrôles réactivés » ajouté en revue de la PR #29.
  Tous présents et verts.
- `#[ignore]`, `.skip`, `.only`, `.todo`, `xit(` dans `backend/tests/`, `backend/src/`,
  `frontend/src/` : **aucune occurrence**.

## 3. Matrice de couverture (T101)

Chaque test cité par l'[annexe de tasks.md](../tasks.md#annexe--matrice-de-couverture) est
présent et vert (§2).

- Scénarios d'acceptation : US1-1 à US1-6 ✓, US2-1 à US2-3 ✓, US3-1 à US3-4 ✓, US4-1 à US4-10 ✓
  (23/23).
- Cas limites : CL1 à CL11 ✓ (11/11).
- Points du plan : P1 ✓ (T078, T085), P2 ✓ (T017 ; essai réel de T096 : `502` du proxy quand
  l'API est arrêtée), P3 ✓ (T054), P4 ✓ (T076, T078, T083, T088).
- Critères de succès : SC-002 à SC-006 ✓ par les tests listés dans l'annexe ; **SC-001** reste à
  constater par le relecteur humain (§7).
- Exigences fonctionnelles FR-001 à FR-015 : chacune a au moins un test présent et vert.

## 4. Invariants de livraison (T102)

- Les 81 tests de [tests-reference-avant-003.txt](./tests-reference-avant-003.txt) (T002) sont
  tous présents dans `cargo test --locked -- --list` (82 tests : les 81 + `f003::get_rooms_liste_ordonnee`).
- `git diff origin/main -- check.sh Cargo.toml Cargo.lock backend/Cargo.toml backend/src/domain.rs
  backend/src/domain backend/src/rooms.rs backend/src/lib.rs backend/src/main.rs` : vide. Contrôle
  plus fort : le même `git diff` depuis `2146f6f` (`main` avant 003) est vide aussi. Depuis
  `2146f6f`, le back-end ne change que dans `backend/src/api.rs` (`GET /rooms`),
  `backend/tests/api.rs` (`mod f003`) et `backend/README.md`.

## 5. Relecture (T097, T098, T099)

- **T097** : `README.md`, `frontend/README.md` et `CLAUDE.md` complétés : version `1.2.0` du
  contrat, prérequis Node.js 22, répartition de l'essai réel (agent / relecteur humain), liens
  vers `quickstart.md` et `contracts/openapi.yaml`.
- **T098** : commentaires de traçabilité ajoutés sur `ScreenState` (`state.ts`, data-model.md §3,
  CL2 pour `daySeq`) et `DayContent` (`components.tsx`) ; les autres éléments ajoutés en avaient
  déjà. Aucune abstraction hors plan (ni routeur client, ni `createContext`/`useContext`, ni
  bibliothèque d'état ou de requêtes, ni CORS). Dépendances de `frontend/package.json` identiques
  à la liste de research.md W3. `grep -rnE "todo!|unimplemented!|prochaine version" backend/src
  frontend/src` : vide.
- **T099** : conforme à `contracts/openapi.yaml` `1.2.0`, aucun écart. `GET /rooms` → `200`,
  `[{name, capacity}]` dans l'ordre de configuration ; `frontend/src/api.ts` n'appelle que
  `GET /rooms`, `GET /rooms/{roomName}/reservations?date=`, `POST /rooms/{roomName}/reservations`
  (corps `{date, start, end, participants}`) et `DELETE /reservations/{number}`, avec
  `encodeURIComponent` sur la salle et la date ; il ne lit de la journée que `reservations` (champ
  requis du schéma `DayReservations`). Le préfixe `/api` n'apparaît pas dans le contrat.

## 6. Essais réels (T103, T104, T105)

J+1 = 2026-12-18. Tous les processus lancés (API, Vite) ont été arrêtés par leur identifiant ;
les ports 3000 et 5173 ne répondent plus ensuite.

### T103 — back-end (`TZ=Europe/Paris cargo run`, `curl` sur `127.0.0.1:3000`)

| Requête | Résultat |
|---------|----------|
| `GET /rooms` | `200` Atlas (8), Borée (4) |
| `POST /rooms/Atlas/reservations` J+1 10:00–11:00, 5 | `201` n° 1 |
| `GET /rooms/Atlas/reservations?date=J+1` | `200`, n° 1 |
| `POST …` corps `{pas du json` | `400 INVALID_REQUEST` ; puis `GET /rooms` `200` |
| `POST …` 10:30–11:30, 3 (chevauchement) | `409 SLOT_ALREADY_BOOKED` ; puis `GET /rooms` `200` |
| `DELETE /reservations/9999` | `404 RESERVATION_NOT_FOUND` ; puis `GET /rooms` `200` |
| `POST …` 14:00–15:00, 2 puis `DELETE /reservations/2` | `201` n° 2, puis `200` (réservation renvoyée) |
| `GET /rooms/Atlas/reservations?date=J+1` | `200`, n° 1 seule |

### T104 — front-end, rôle de l'agent (quickstart.md §2 bis, API relancée à neuf)

| Requête | Résultat |
|---------|----------|
| `GET :5173/` | `200`, corps avec `<div id="root"></div>` |
| `GET :5173/api/rooms` | `200` `[{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]` |
| `POST :5173/api/rooms/Atlas/reservations` J+1 10:00–11:00, 5 | `201` n° 1 |
| `POST …` 10:30–11:30, 3 | `409 SLOT_ALREADY_BOOKED` |
| `GET :5173/api/rooms/Atlas/reservations?date=J+1` | `200`, la seule réservation 10:00–11:00 |
| `POST …` 12:00–13:00, 9 participants | `422 CAPACITY_EXCEEDED` |
| `DELETE :5173/api/reservations/9999` | `404 RESERVATION_NOT_FOUND` |
| `GET :5173/api/rooms` après les refus | `200` |

Complément (Chromium headless, sans valeur de recette humaine) : titre « Réservation de
salles », liste « Salle » = Atlas (8 places), Borée (4 places) ; J+1 affiche la réservation n° 1 ;
10:30–11:30 pour 3 → `role="alert"` « Créneau déjà réservé : … » ; 12:00–13:00 → « Réservation
n° 2 confirmée : salle Atlas, le 2026-12-18, de 12:00 à 13:00, pour 3 participant(s). », plus
aucune alerte ; aucune erreur JavaScript de page ; `GET :5173/api/rooms` `200` ensuite.

### T105 — quickstart.md

- §1 `./check.sh` : vert (§1 ci-dessus).
- §2 démarrage : `TZ=Europe/Paris cargo run` et `cd frontend && npm ci && npm run dev` démarrent
  sans erreur, interface sur `127.0.0.1:5173`.
- §2 bis : voir T104, tous les résultats attendus constatés.
- §3 `curl http://127.0.0.1:3000/rooms` : `[{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]`.
- §4 : réservé au relecteur humain (§7).

## 7. Écarts constatés et traitement

- Aucun écart fonctionnel ni écart au contrat.
- Commentaires de traçabilité manquants sur `ScreenState` et `DayContent` : ajoutés (T098).
- Documentation : version du contrat et répartition de l'essai réel absentes de
  `frontend/README.md`, `README.md` et `CLAUDE.md` (prérequis Node.js) : complétées (T097).
- T102 : comparé à `origin/main`, le `git diff` est vide par construction (la branche part de
  `main`, où 003 est déjà fusionnée phase par phase) ; le contrôle a donc aussi été fait depuis
  `2146f6f`, `main` avant 003 — vide.

## 8. À faire par le relecteur humain (PR finale `sdd:done`)

Dans un navigateur, l'API (`TZ=Europe/Paris cargo run`) et l'interface (`cd frontend && npm ci &&
npm run dev`) lancées, dérouler les 17 scénarios de
[quickstart.md §4](../quickstart.md#4-scénarios-à-vérifier-à-la-main-relecteur-humain-pr-finale-sddone) :

- [x] 1. Ouverture : Atlas et la date du jour présélectionnées, journée affichée (US1-1, US1-2)
- [x] 2. Journée sans réservation (US1-4)
- [x] 3. Deux réservations successives, vue triée, champs remis à zéro (US2-1, US2-2) — **chronométrer SC-001**
- [x] 4. Chevauchement : motif du système, saisie conservée (US4-1)
- [x] 5. Correction : la confirmation remplace le refus (US4-10)
- [x] 6. Capacité dépassée (US4-2)
- [x] 7. Fin ≤ début, participants `0`, participants vide (US4-5, cas limites)
- [x] 8. Liste « Heure de début » : « non choisi » puis 00:00 … 23:30 (US4-3, FR-015)
- [x] 9. Créneau passé aujourd'hui (US4-4)
- [x] 10. Annuler puis « Renoncer » : aucune requête dans l'onglet Réseau (US3-1, US3-2)
- [x] 11. Confirmer l'annulation (US3-3, US3-4) — **chronométrer SC-001**
- [x] 12. Changement de salle : message effacé (US1-5, FR-012)
- [x] 13. Double clic sur « Réserver » : une seule réservation (FR-013)
- [x] 14. API arrêtée, réserver : message « injoignable », saisie conservée (US4-8)
- [x] 15. API arrêtée : journée puis liste des salles indisponibles avec « Réessayer » (US4-9, SC-005)
- [x] 16. API relancée, « Réessayer », la réservation aboutit sans ressaisie (cas limite « le système revient »)
- [x] 17. Parcours au clavier, `Échap` ferme le panneau d'annulation (FR-014)

SC-001 (scénarios 1, 3, 11) : un utilisateur qui découvre l'interface, sans documentation de
l'API, consulte une journée, réserve un créneau libre puis l'annule en **moins de 2 minutes au
total** ; durée à consigner par le relecteur.

## 9. Correction post-revue : motifs `INVALID_REQUEST` (T107, 2026-12-28)

**Constat du relecteur** (scénario 7 de quickstart.md §4, commentaire sur la PR #32) : avec
« Nombre de participants » vide, l'interface affichait « Requête invalide : le corps doit être un
objet JSON avec les champs « date », « start » et « end » (chaînes) et « participants » (nombre). »,
motif technique.

**Cause** : l'interface affiche le motif tel quel (FR-009), et l'API désérialisait le corps d'un
seul bloc dans une structure typée : tout champ absent ou du mauvais type (dont
`participants: ""`) faisait échouer la lecture entière et produisait ce message générique, écrit
pour un développeur. Les autres messages `INVALID_REQUEST` citaient aussi des formats et
paramètres techniques.

**Spec** : clarification du 2026-12-28 ajoutée à `spec.md` par le relecteur (commit `8c10aad`) ;
répercutée dans plan.md (P5), tasks.md (T107), `contracts/api-changes.md` et quickstart.md §4.

**Correction** (`backend/src/api.rs`) : corps lu comme objet JSON puis analysé champ par champ
dans l'ordre date, début, fin, participants ; le premier champ absent, vide, du mauvais type ou mal
formé donne son message ; seul un corps qui n'est pas un objet JSON reçoit le message générique.
Statuts, codes et priorité (FR-012 avant FR-007) inchangés. Contrat `1.2.1` (exemples et
historique). Les tests de 001 et 002 ne vérifiaient déjà que le statut, le code et un message non
vide : aucun n'a été modifié.

**Étape Rouge** : `cargo test --locked f003`, après écriture des trois tests et avant la
correction : 3 échecs, 1 vert (`get_rooms_liste_ordonnee`) :

| Test | Échec constaté |
|------|----------------|
| `post_invalid_request_message_du_champ` | participants absent → « Requête invalide : le corps doit être un objet JSON… » au lieu de « Indiquez le nombre de participants (un nombre entier). » |
| `get_invalid_request_message_date` | sans date → « Requête invalide : le paramètre « date » est obligatoire… » au lieu de « Indiquez une date valide. » |
| `delete_invalid_request_message_numero` | `/reservations` → « Requête invalide : le numéro de la réservation à annuler est obligatoire (DELETE /reservations/{numéro}). » au lieu de « Indiquez le numéro de la réservation à annuler. » |

**Vert** : `cargo test --locked` 49 + 36 tests ; `./check.sh` vert sur `4d6a742` (front-end 52 tests).
Tests `f003` back-end : 4.

**Essai réel via le proxy** (API `TZ=Europe/Paris cargo run`, `npm run dev`, J+1 = 2026-12-29) :

| Requête `:5173/api/…` | Résultat |
|--------------------------|----------|
| `POST …/Atlas/reservations` 10:00–11:00, `participants: ""` | `400` « Indiquez le nombre de participants (un nombre entier). » ; puis `GET /api/rooms` `200` |
| `GET …/Atlas/reservations?date=` (date vidée) | `400` « Indiquez une date valide. » ; puis `GET /api/rooms` `200` |
| `POST …` `start: ""`, `participants: ""` | `400` « Choisissez une heure de début. » |
| `POST …` corps `{pas du json` | `400` « La demande n'a pas pu être lue. Vérifiez votre saisie et réessayez. » |
| `DELETE /api/reservations/` | `400` « Indiquez le numéro de la réservation à annuler. » |
| `POST …` 10:00–11:00, 3 puis consultation | `201` n° 1, puis `200` avec n° 1 |

Complément Chromium headless : participants vide → alerte « Indiquez le nombre de participants (un
nombre entier). » ; date vidée → « Indiquez une date valide. » dans la zone de la journée ; aucune
erreur JavaScript. API et Vite arrêtés ensuite.

**À revérifier par le relecteur** : scénario 7 de quickstart.md §4 (texte attendu mis à jour).
