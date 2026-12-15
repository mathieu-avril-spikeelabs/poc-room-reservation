---

description: "Liste des tâches d'implémentation de la réservation de salles de réunion (001)"
---

# Tâches : Réservation de salles de réunion

**Entrée** : documents de conception de `specs/001-room-booking/`

**Prérequis** : [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/openapi.yaml](./contracts/openapi.yaml),
[quickstart.md](./quickstart.md)

**Tests** : OBLIGATOIRES (constitution, principe II, non négociable). Dans chaque phase, les
tâches de test précèdent les tâches d'implémentation, et une tâche explicite « lancer
`cargo test` et constater l'échec » (Rouge) sépare les deux. Chaque test de la matrice du plan
(35 tests du domaine, 1 test des salles, 16 tests d'intégration de l'API) apparaît dans une
tâche ; la correspondance scénario → test est donnée en [annexe](#annexe--matrice-de-couverture).

**Traçabilité** (principe IV) : chaque tâche cite les exigences couvertes (FR-xxx, USx-n, cas
limite « CL ») et le chemin exact des fichiers concernés. Les champs contraints renvoient à
leur définition canonique dans `data-model.md` (`Entité.champ`), sans la recopier.

**Organisation** : Setup → Fondations → une phase par user story dans l'ordre de priorité de
la spec (US1 P1, US2 P1, US3 P2) → Finition et vérification.

## Format : `[ID] [P?] [Story] Description`

- **[P]** : parallélisable (fichier différent, aucune dépendance sur une tâche non terminée).
  Les tests du domaine partagent `src/domain/tests.rs` et ceux de l'API `tests/api.rs` : les
  tâches qui écrivent dans un même fichier sont séquentielles.
- **[Story]** : user story concernée (US1, US2, US3).
- **CL** : cas limite de la section « Edge Cases » de la spec.

## Conventions de chemins

Projet unique à la racine du dépôt (plan.md, « Project Structure ») :

```text
Cargo.toml  README.md  .gitignore
src/lib.rs  src/domain.rs  src/domain/tests.rs  src/api.rs  src/rooms.rs  src/main.rs
tests/api.rs
```

## Convention de l'étape Rouge

Une tâche « Rouge » consiste à lancer `cargo test` et à constater que **les tests listés
échouent pour la raison attendue** (panique `not yet implemented`, statut HTTP ou variante
inattendus), et que les tests des phases précédentes restent verts. Les tests signalés
« garde-fou » peuvent déjà passer : ils protègent contre une implémentation trop large de la
phase. Un test qui passe alors qu'il devait échouer doit être revu avant d'écrire le code.

---

## Phase 1 : Setup (infrastructure partagée)

**Objectif** : paquet Cargo compilable, structure des fichiers et commande unique documentée.

- [x] T001 Créer `Cargo.toml` à la racine : paquet `poc-room-reservation`, `edition = "2024"`, `rust-version = "1.85"` ; dépendances exactement celles de research.md R2 à R5 (`axum` 0.8 sans features par défaut avec `http1`, `json`, `query`, `tokio` ; `tokio` 1 avec `macros`, `rt-multi-thread`, `net` ; `serde` 1 avec `derive` ; `serde_json` 1 ; `chrono` 0.4 sans features par défaut avec `std`, `clock`) et `[dev-dependencies]` `tower` 0.5 avec `util` (R6) — plan.md D1 à D6, principe I
- [x] T002 [P] Créer `.gitignore` à la racine avec l'entrée `/target` (principe V)
- [x] T003 Créer la structure du code : `src/lib.rs` déclarant `pub mod domain; pub mod api; pub mod rooms;`, fichiers vides `src/domain.rs`, `src/api.rs`, `src/rooms.rs`, et `src/main.rs` réduit à `fn main() {}` — plan.md « Source Code », research.md R13
- [x] T004 [P] Créer `README.md` (en français) : objet du POC, prérequis (Rust stable ≥ 1.85, aucune dépendance système ni service externe), **commande unique `cargo test`** pour installer et tester, lien vers `specs/001-room-booking/quickstart.md` — principe V
- [x] T005 Lancer `cargo build` puis `cargo test` : la compilation réussit, 0 test exécuté ; versionner le `Cargo.lock` généré (paquet avec binaire) — principe V

**Point de contrôle** : `cargo test` passe sur un dépôt neuf sans configuration manuelle.

---

## Phase 2 : Fondations (prérequis bloquants)

**Objectif** : types du domaine, ordre des motifs FR-007, frontière FR-012, squelettes des
fonctions et utilitaires de test, pour que chaque story puisse écrire des tests qui compilent
et échouent.

**⚠️ CRITIQUE** : aucune tâche de user story ne commence avant la fin de cette phase.

### Types du domaine (`src/domain.rs`)

- [x] T006 Définir `Room` dans `src/domain.rs` avec les champs `data-model.md` `Room.name` et `Room.capacity` (types de data-model §1), dérivant `Debug, Clone, PartialEq, Eq` — FR-001
- [x] T007 Définir `BookingRequest` dans `src/domain.rs` avec les champs `data-model.md` `BookingRequest.room`, `BookingRequest.date` (`chrono::NaiveDate`), `BookingRequest.start` et `BookingRequest.end` (`chrono::NaiveTime`), `BookingRequest.participants` (`i64`), dérivant `Debug, Clone, PartialEq, Eq` — FR-002
- [x] T008 Définir `Reservation` dans `src/domain.rs` avec les champs `data-model.md` `Reservation.room`, `Reservation.date`, `Reservation.start`, `Reservation.end`, `Reservation.participants` (`u32`), dérivant `Debug, Clone, PartialEq, Eq` ; commentaire de doc rappelant que seule `validate_booking` la construit (invariants de data-model §1) — FR-008, FR-010, FR-011
- [x] T009 Définir l'énumération `Refusal` dans `src/domain.rs`, variantes **déclarées dans l'ordre de priorité de FR-007** : `RoomNotFound(String)`, `InvalidSlot`, `MisalignedTimes`, `InvalidParticipants`, `SlotInPast`, `CapacityExceeded { capacity: u32 }`, `SlotAlreadyBooked` (data-model.md `Refusal`, §1) ; commentaire de doc numérotant la priorité 1 à 7 et précisant que la demande illisible (FR-012) n'est **pas** une variante : elle est rejetée par la couche API avant tout appel au domaine — FR-007, FR-012, SC-003
- [x] T010 Ajouter dans `src/domain.rs` les squelettes `pub fn validate_booking(request: &BookingRequest, rooms: &[Room], existing: &[Reservation], now: NaiveDateTime) -> Result<Reservation, Refusal>` et `pub fn reservations_for_day(rooms: &[Room], existing: &[Reservation], room: &str, date: NaiveDate) -> Result<Vec<Reservation>, Refusal>`, corps `todo!()`, commentaires de doc reprenant l'ordre des 7 règles de data-model §2 (sans logique) ; aucun import d'`axum` ni lecture d'horloge — FR-007, research.md R9, R13

### Utilitaires de test et salles prédéfinies

- [x] T011 Créer `src/domain/tests.rs` et le déclarer par `#[cfg(test)] mod tests;` dans `src/domain.rs` : utilitaires sans test — `rooms()` (Atlas 8, Borée 4), `d(y, m, j)`, `h(hh, mm)`, `req(salle, date, début, fin, participants)`, `resa(salle, date, début, fin, participants)`, `now_default()` = 2027-01-01 08:00, `at(date, hh, mm)` — plan.md « Tests unitaires du domaine »
- [x] T012 [P] Écrire le test `salles_predefinies_valides` dans un module `#[cfg(test)]` de `src/rooms.rs` : noms uniques (`data-model.md` `Room.name`), capacités > 0 (`Room.capacity`), Atlas présente avec capacité 8 — FR-001
- [x] T013 Rouge : lancer `cargo test` et constater l'échec de `salles_predefinies_valides` (erreur de compilation : `default_rooms` absente) — FR-001, principe II
- [x] T014 Implémenter `pub fn default_rooms() -> Vec<Room>` dans `src/rooms.rs` : Atlas (8) et Borée (4), research.md R10 ; puis lancer `cargo test` et constater que `salles_predefinies_valides` passe — FR-001

### Squelette de l'API et frontière FR-012 (`src/api.rs`, `tests/api.rs`)

- [x] T015 [P] Définir dans `src/api.rs` `pub struct AppState { pub rooms: Vec<Room>, pub reservations: Mutex<Vec<Reservation>>, pub now: fn() -> NaiveDateTime }` et `pub fn router(state: AppState) -> Router` qui place l'état dans un `Arc` (les clones du `Router` partagent les réservations) et **ne déclare encore aucune route** — research.md R7, R9, plan.md « Architecture »
- [x] T016 Définir dans `src/api.rs` le type d'erreur `ApiError { status, code, message }` implémentant `IntoResponse` avec un corps JSON `{"code", "message"}` (schéma `Error` de `contracts/openapi.yaml`) ; commentaire de module fixant l'ordre de traitement : **analyse (FR-012, `INVALID_REQUEST`) → domaine (FR-007)** — FR-007, FR-012, research.md R11
- [x] T017 Créer `tests/api.rs` avec les utilitaires sans test : `app(now: fn() -> NaiveDateTime) -> Router` (salles Atlas 8 et Borée 4 construites dans le test, réservations vides), horloges fixes `horloge_defaut` (2027-01-01 08:00) et `horloge_10h12` (2027-01-15 10:12) en fonctions sans capture, `post_json(&Router, chemin, corps: &str) -> (StatusCode, serde_json::Value)` et `get(&Router, uri) -> (StatusCode, serde_json::Value)` via `tower::ServiceExt::oneshot` sur un clone du routeur et `axum::body::to_bytes` (corps vide → `Value::Null`) ; aucun port ouvert — plan.md « Tests d'intégration de l'API », research.md R6
- [x] T018 Lancer `cargo test` : tout compile, seul `salles_predefinies_valides` s'exécute et passe — principe V

**Point de contrôle** : les types, l'ordre FR-007, la frontière FR-012 et les utilitaires de
test sont en place ; les user stories peuvent commencer.

---

## Phase 3 : User Story 1 — Réserver une salle sur un créneau libre (Priorité : P1) 🎯 MVP

**Objectif** : une demande valide sur un créneau libre est acceptée, enregistrée et confirmée
(salle, date, horaires, participants).

**Test indépendant** : salle Atlas (8) sans réservation ; `POST /rooms/Atlas/reservations`
`{"date":"2027-01-15","start":"10:00","end":"11:00","participants":5}` → `201` et corps
reprenant les cinq champs.

### Tests de la User Story 1 (écrits AVANT l'implémentation) ⚠️

- [x] T019 [P] [US1] Écrire `us1_1_creneau_libre_accepte` (Atlas 10:00–11:00, 5 pers. → `Ok` avec champs repris à l'identique) et `us1_2_capacite_inclusive` (8 pers. → `Ok`) dans `src/domain/tests.rs` — US1-1, US1-2, FR-002, FR-004, FR-008, CL participants = capacité
- [x] T020 [US1] Écrire `us1_3_creneaux_adjacents` (existant 10:00–11:00 ; 11:00–12:00 → `Ok`) et `us1_4_autre_salle_meme_creneau` (existant Atlas 10:00–11:00 ; Borée 10:00–11:00, 3 pers. → `Ok`) dans `src/domain/tests.rs` — US1-3, US1-4, FR-003, CL créneaux adjacents
- [x] T021 [US1] Écrire `us1_5_horaires_alignes_14h30_16h00` (→ `Ok`) et `us1_6_duree_minimale_30_min` (10:00–10:30 → `Ok`) dans `src/domain/tests.rs` — US1-5, US1-6, FR-011, CL durée de 30 minutes
- [x] T022 [US1] Écrire `us1_7_creneau_en_cours_accepte` (now 2027-01-15 10:12 ; 10:00–10:30 → `Ok`) et `cl_dernier_creneau_23h30` (23:00–23:30 → `Ok`) dans `src/domain/tests.rs` — US1-7, FR-006, FR-010, CL créneau en cours, CL dernier créneau
- [x] T023 [P] [US1] Écrire `post_reservation_acceptee_201` dans `tests/api.rs` : `201`, corps `{room, date, start, end, participants}` aux formats `YYYY-MM-DD` / `HH:MM` (schéma `Reservation` du contrat) — US1-1, FR-008
- [x] T024 [US1] Écrire `post_creneau_en_cours_horloge_injectee` (horloge 2027-01-15 10:12 ; 10:00–10:30 → `201`) et `post_salle_accentuee_encodee` (`/rooms/Bor%C3%A9e/reservations` → `201`, `room` = `Borée`) dans `tests/api.rs` — US1-7, US1-4, FR-001, FR-006, exigence de conception n° 2
- [x] T025 [US1] Rouge : lancer `cargo test` et constater l'échec des 8 tests du domaine de T019–T022 (panique `not yet implemented`) et des 3 tests d'API de T023–T024 (`404` au lieu de `201`, aucune route) ; `salles_predefinies_valides` reste vert — principe II

### Implémentation de la User Story 1

- [x] T026 [P] [US1] Implémenter le cas d'acceptation de `validate_booking` dans `src/domain.rs` : construire `Ok(Reservation)` en reprenant `data-model.md` `BookingRequest.room`, `.date`, `.start`, `.end` et `.participants` dans `Reservation.room`, `.date`, `.start`, `.end`, `.participants` ; **aucune règle de refus à ce stade** (ajoutées en US2) — FR-002, FR-008
- [x] T027 [P] [US1] Ajouter dans `src/api.rs` les DTO `BookingRequestDto { date: String, start: String, end: String, participants: serde_json::Number }` (`Deserialize`) et `ReservationDto` (`Serialize`, date `%Y-%m-%d`, heures `%H:%M`), et les fonctions `parse_date` / `parse_time` renvoyant `Option` : forme exacte `YYYY-MM-DD` (10 caractères) et `HH:MM` (5 caractères, deux chiffres de part et d'autre) vérifiée en plus de `chrono` ; conversion provisoire des participants par `Number::as_i64` (complétée en T060) — FR-002, FR-008, research.md R5, R8, `contracts/openapi.yaml` schémas `BookingRequest`, `Reservation`
- [x] T028 [US1] Déclarer la route `POST /rooms/{roomName}/reservations` dans `router` et son gestionnaire dans `src/api.rs` : nom de salle décodé par `Path`, corps `Json<BookingRequestDto>`, analyse en `BookingRequest`, verrou sur `reservations`, `now = (state.now)()` lu une fois, `validate_booking`, sur `Ok` ajout au `Vec` **sous le même verrou** puis `201` + `ReservationDto` ; tout autre cas renvoie provisoirement `400` sans corps (remplacé en T058–T060) — FR-002, FR-008, data-model.md §4, research.md R9, R12
- [x] T029 [US1] Remplacer `src/main.rs` : `#[tokio::main]`, `AppState` avec `rooms::default_rooms()`, réservations vides et `now` = fonction sans capture renvoyant `chrono::Local::now().naive_local()`, écoute sur `127.0.0.1:3000` via `tokio::net::TcpListener` et `axum::serve` — FR-001, FR-006, research.md R5, R9, R13
- [x] T030 [US1] Vert : lancer `cargo test` et constater que les 8 tests du domaine et les 3 tests d'API de US1 passent, ainsi que `salles_predefinies_valides` (12 tests verts) — US1, principe II

**Point de contrôle** : US1 est fonctionnelle et testée seule (MVP) ; `cargo run` démarre le
serveur.

---

## Phase 4 : User Story 2 — Refus des réservations invalides (Priorité : P1)

**Objectif** : toute demande lisible qui enfreint une règle est refusée avec **un seul** motif,
le premier applicable dans l'ordre de FR-007, sans rien enregistrer ; toute demande illisible
est rejetée en `400 INVALID_REQUEST` avant tout motif (FR-012).

**Test indépendant** : avec une réservation existante d'Atlas 10:00–11:00, les demandes
10:30–11:30 (5 pers.), 12 participants et 14:20–16:00 sont refusées respectivement par
`SLOT_ALREADY_BOOKED` (409), `CAPACITY_EXCEEDED` (422) et `MISALIGNED_TIMES` (422).

### Tests du domaine de la User Story 2 (écrits AVANT l'implémentation) ⚠️

Chaque test compare la variante **exacte** de `Refusal` (SC-003).

- [ ] T031 [P] [US2] Écrire `us2_6_salle_inconnue` (salle « Zéphyr » → `RoomNotFound("Zéphyr")`) dans `src/domain/tests.rs` — US2-6, FR-005, FR-007 (priorité 1)
- [ ] T032 [US2] Écrire `us2_5_fin_avant_debut` (11:00–10:00 → `InvalidSlot`), `cl_debut_egal_fin` (10:00–10:00 → `InvalidSlot`) et `cl_fin_a_minuit` (23:00–00:00 → `InvalidSlot`) dans `src/domain/tests.rs` — US2-5, FR-005, FR-010, CL fin ≤ début, CL fin à minuit
- [ ] T033 [US2] Écrire `us2_7_debut_non_aligne` (14:20–16:00 → `MisalignedTimes`) et `us2_8_fin_non_alignee` (10:00–10:45 → `MisalignedTimes`) dans `src/domain/tests.rs` — US2-7, US2-8, FR-011, CL début/fin non alignés
- [ ] T034 [US2] Écrire `cl_participants_nuls` (0 → `InvalidParticipants`) et `cl_participants_negatifs` (−3 → `InvalidParticipants`) dans `src/domain/tests.rs` — FR-005, CL participants nul ou négatif
- [ ] T035 [US2] Écrire `us2_10_creneau_passe` (now 2027-01-15 10:12 ; 09:00–10:00 → `SlotInPast`), `us2_11_fin_egale_au_moment_de_la_demande` (now 10:00 ; 09:30–10:00 → `SlotInPast`) et `cl_jour_precedent_dans_le_passe` (now 2027-01-15 10:12 ; 2027-01-14 14:00–15:00 → `SlotInPast`) dans `src/domain/tests.rs` — US2-10, US2-11, FR-006, CL créneau dans le passé
- [ ] T036 [US2] Écrire `us2_4_capacite_depassee` (9 pers. sur Atlas → `CapacityExceeded { capacity: 8 }`) dans `src/domain/tests.rs` — US2-4, FR-004
- [ ] T037 [US2] Écrire `us2_1_chevauchement_partiel` (existant 10:00–11:00 ; 10:30–11:30), `us2_2_creneau_englobant` (existant 10:00–11:00 ; 09:00–12:00) et `us2_3_creneau_inclus` (existant 10:00–12:00 ; 10:30–11:30), tous → `SlotAlreadyBooked`, dans `src/domain/tests.rs` — US2-1, US2-2, US2-3, FR-003, CL créneau englobant ou inclus
- [ ] T038 [US2] Écrire `cl_meme_horaire_autre_date` (existant le 15 10:00–11:00 ; le 16 10:00–11:00 → `Ok`, garde-fou) dans `src/domain/tests.rs` — FR-003
- [ ] T039 [US2] Écrire les tests de priorité `us2_9_capacite_prioritaire_sur_chevauchement` (existant 10:00–11:00 ; 10:30–11:30, 12 pers. → `CapacityExceeded`), `cl_priorite_salle_inconnue_avant_creneau_invalide` (Zéphyr 11:00–10:00 → `RoomNotFound`), `cl_priorite_salle_inconnue_avant_non_aligne` (Zéphyr 14:20–16:00 → `RoomNotFound`) et `cl_priorite_invalide_avant_non_aligne` (14:20–14:20 → `InvalidSlot`) dans `src/domain/tests.rs` — US2-9, FR-007 (1>2, 1>3, 2>3, 6>7), CL plusieurs motifs
- [ ] T040 [US2] Écrire les tests de priorité `cl_priorite_non_aligne_avant_participants` (10:00–10:45, 0 pers. → `MisalignedTimes`), `cl_priorite_participants_avant_passe` (now 10:12 ; 09:00–10:00, 0 pers. → `InvalidParticipants`) et `cl_priorite_passe_avant_capacite` (now 10:12 ; 09:00–10:00, 9 pers. → `SlotInPast`) dans `src/domain/tests.rs` — FR-007 (3>4, 4>5, 5>6), CL plusieurs motifs

### Tests d'API de la User Story 2 (écrits AVANT l'implémentation) ⚠️

Chaque test vérifie le statut, le `code` exact et un `message` non vide en français.

- [ ] T041 [P] [US2] Écrire `post_salle_inconnue_404` (`404 ROOM_NOT_FOUND`) et `post_creneau_invalide_422` (`422 INVALID_SLOT`) dans `tests/api.rs` — US2-6, US2-5, FR-005, research.md R11
- [ ] T042 [US2] Écrire `post_horaires_non_alignes_422` (14:20–16:00 → `422 MISALIGNED_TIMES`, heure lisible non alignée) et `post_participants_invalides_422` (`0` puis `2.5` → `422 INVALID_PARTICIPANTS`) dans `tests/api.rs` — US2-7, FR-005, FR-011, FR-012, CL demande illisible (10:45 et 2,5 restent lisibles)
- [ ] T043 [US2] Écrire `post_creneau_passe_horloge_injectee` (horloge 2027-01-15 10:12 ; 09:00–10:00 → `422 SLOT_IN_PAST`) et `post_capacite_depassee_422` (9 pers. → `422 CAPACITY_EXCEEDED`, message contenant « 8 ») dans `tests/api.rs` — US2-10, US2-4, FR-004, FR-006
- [ ] T044 [US2] Écrire `post_chevauchement_409` (POST 10:00–11:00 → `201`, puis POST 10:30–11:30 sur le même routeur → `409 SLOT_ALREADY_BOOKED`) dans `tests/api.rs` — US2-1, FR-003
- [ ] T045 [US2] Écrire `post_requete_illisible_400` dans `tests/api.rs` : corps non JSON, `date` = `2027-02-30`, `date` = `15/01/2027`, `start` = `25:00`, `start` = `24:00`, `start` = `9:00`, `participants` = `"abc"`, champ `end` manquant → chacun `400 INVALID_REQUEST` ; salle « Zéphyr » + date `2027-02-30` → `400` (FR-012 avant FR-007). La vérification finale « aucune réservation créée » par GET est ajoutée en T066 (US3) — US2-12, FR-012, SC-003, CL demande illisible
- [ ] T046 [US2] Rouge : lancer `cargo test` et constater l'échec des 22 tests de refus du domaine de T031–T040 (`Ok` reçu au lieu du motif) et des 8 tests d'API de T041–T045 (`400` sans corps ou `201` au lieu du statut et du `code` attendus) ; `cl_meme_horaire_autre_date` (garde-fou) et les 12 tests de US1 et des salles restent verts — principe II

### Implémentation du domaine (`src/domain.rs`, règles dans l'ordre de FR-007)

Chaque règle est ajoutée **avant** la construction de `Ok(Reservation)` de T026 et **après**
la règle précédente ; data-model.md §2 fait foi.

- [ ] T047 [US2] Règle 1 dans `validate_booking` (`src/domain.rs`) : rechercher la salle par `data-model.md` `Room.name` (comparaison exacte, sensible à la casse) avec `BookingRequest.room`, sinon `RoomNotFound(nom demandé)` ; lancer `cargo test` et constater que `us2_6_salle_inconnue` passe — FR-005, FR-007 (1)
- [ ] T048 [US2] Règle 2 dans `validate_booking` (`src/domain.rs`) : `BookingRequest.end` strictement postérieure à `BookingRequest.start`, sinon `InvalidSlot` ; constater que `us2_5_fin_avant_debut`, `cl_debut_egal_fin`, `cl_fin_a_minuit` et `cl_priorite_salle_inconnue_avant_creneau_invalide` passent — FR-005, FR-010, FR-007 (2)
- [ ] T049 [US2] Règle 3 dans `validate_booking` (`src/domain.rs`) : minutes de `BookingRequest.start` et `BookingRequest.end` dans {0, 30} (invariant `Reservation.start`, `Reservation.end` de data-model.md), sinon `MisalignedTimes` ; constater que `us2_7_debut_non_aligne`, `us2_8_fin_non_alignee`, `cl_priorite_salle_inconnue_avant_non_aligne`, `cl_priorite_invalide_avant_non_aligne` et `cl_priorite_non_aligne_avant_participants` passent — FR-011, FR-007 (3)
- [ ] T050 [US2] Règle 4 dans `validate_booking` (`src/domain.rs`) : `BookingRequest.participants ≥ 1`, sinon `InvalidParticipants` ; constater que `cl_participants_nuls`, `cl_participants_negatifs` et `cl_priorite_participants_avant_passe` passent — FR-005, FR-007 (4)
- [ ] T051 [US2] Règle 5 dans `validate_booking` (`src/domain.rs`) : `BookingRequest.date` combinée à `BookingRequest.end` strictement postérieure à `now`, sinon `SlotInPast` (créneau en cours accepté) ; constater que `us2_10_creneau_passe`, `us2_11_fin_egale_au_moment_de_la_demande`, `cl_jour_precedent_dans_le_passe` et `cl_priorite_passe_avant_capacite` passent et que `us1_7_creneau_en_cours_accepte` reste vert — FR-006, FR-007 (5)
- [ ] T052 [US2] Règle 6 dans `validate_booking` (`src/domain.rs`) : `BookingRequest.participants` ≤ `Room.capacity` (limite inclusive), sinon `CapacityExceeded { capacity }` ; la conversion vers `Reservation.participants` (`u32`) devient infaillible ; constater que `us2_4_capacite_depassee` passe et que `us1_2_capacite_inclusive` reste vert — FR-004, FR-007 (6)
- [ ] T053 [US2] Règle 7 dans `validate_booking` (`src/domain.rs`) : refuser `SlotAlreadyBooked` s'il existe `r` dans `existing` avec `r.room` = `BookingRequest.room`, `r.date` = `BookingRequest.date`, `request.start < r.end` et `r.start < request.end` (inégalités strictes) ; constater que `us2_1_chevauchement_partiel`, `us2_2_creneau_englobant`, `us2_3_creneau_inclus` et `us2_9_capacite_prioritaire_sur_chevauchement` passent et que `us1_3_creneaux_adjacents`, `us1_4_autre_salle_meme_creneau` et `cl_meme_horaire_autre_date` restent verts — FR-003, FR-007 (7)
- [ ] T054 [US2] Lancer `cargo test --lib` et constater que les 31 tests du domaine de US1 et US2 et `salles_predefinies_valides` passent — US1, US2, SC-001, SC-002, SC-003

### Implémentation de l'API (`src/api.rs`)

- [ ] T055 [P] [US2] Ajouter dans `src/api.rs` la fonction de correspondance `Refusal → ApiError` (statut, `code` stable, message français) selon research.md R11 : `ROOM_NOT_FOUND` 404 (message citant le nom), `INVALID_SLOT`, `MISALIGNED_TIMES` (message rappelant « minutes à 00 ou 30 »), `INVALID_PARTICIPANTS`, `SLOT_IN_PAST`, `CAPACITY_EXCEEDED` (message citant la capacité) en 422, `SLOT_ALREADY_BOOKED` 409 ; messages inspirés des exemples de `contracts/openapi.yaml` — FR-007, US2-4, US2-7, SC-003
- [ ] T056 [US2] Dans le gestionnaire POST de `src/api.rs`, renvoyer `ApiError` issu de T055 sur `Err(refusal)` sans rien ajouter au stockage (remplace le `400` provisoire de T028 pour les refus) ; lancer `cargo test` et constater que `post_salle_inconnue_404`, `post_creneau_invalide_422`, `post_horaires_non_alignes_422`, `post_creneau_passe_horloge_injectee`, `post_capacite_depassee_422` et `post_chevauchement_409` passent — FR-007, US2-1, US2-4 à US2-7, US2-10
- [ ] T057 [US2] Ajouter dans `src/api.rs` le constructeur `ApiError::invalid_request(message)` (`400 INVALID_REQUEST`, message désignant le champ illisible) — FR-012, research.md R11
- [ ] T058 [US2] Dans le gestionnaire POST de `src/api.rs`, recevoir le corps comme `Result<Json<BookingRequestDto>, JsonRejection>` et transformer tout rejet (JSON invalide, champ absent, mauvais type comme `"abc"`) en `INVALID_REQUEST` — FR-012, research.md R2
- [ ] T059 [US2] Dans le gestionnaire POST de `src/api.rs`, transformer un échec de `parse_date` / `parse_time` en `INVALID_REQUEST`, **avant** tout appel au domaine (une salle inconnue avec une date illisible donne donc `400`) ; lancer `cargo test` et constater que `post_requete_illisible_400` passe — FR-012, US2-12, CL demande illisible
- [ ] T060 [US2] Compléter dans `src/api.rs` la conversion de `BookingRequestDto.participants` vers `data-model.md` `BookingRequest.participants` selon data-model §3 et research.md R8 : entier → `i64` ; entier au-delà de `i64::MAX` → `i64::MAX` ; nombre à valeur entière hors bornes → saturé ; nombre non entier (`2.5`) → `0`, pour que le domaine renvoie `InvalidParticipants` à la priorité 4 ; lancer `cargo test` et constater que `post_participants_invalides_422` passe — FR-005, FR-007, FR-012, plan.md D14
- [ ] T061 [US2] Vert : lancer `cargo test` et constater que tous les tests de US1 et US2 passent (31 du domaine, 1 des salles, 11 d'API) — US1, US2, principe II

**Point de contrôle** : US1 et US2 fonctionnent ; chaque refus renvoie un seul motif, le
prioritaire ; aucune demande refusée ou illisible n'est enregistrée.

---

## Phase 5 : User Story 3 — Consulter les réservations d'une salle pour une journée (Priorité : P2)

**Objectif** : lister les réservations d'une salle à une date, triées par heure de début, avec
un message si la liste est vide.

**Test indépendant** : trois réservations d'Atlas le 2027-01-15 créées dans le désordre et une
le 2027-01-16 ; `GET /rooms/Atlas/reservations?date=2027-01-15` → `200`, exactement les trois
réservations du 15 dans l'ordre 09:00, 11:00, 14:00.

**Dépendances** : la partie domaine ne dépend que des Fondations ; les tests d'API créent leurs
données par `POST` et dépendent donc de US1 (et de US2 pour T065–T066).

### Tests de la User Story 3 (écrits AVANT l'implémentation) ⚠️

- [ ] T062 [P] [US3] Écrire `us3_1_journee_filtree_et_triee` (réservations construites par `resa(...)` à 14:00, 09:00, 11:00 le 15 et une le 16 → 3 réservations dans l'ordre 09:00, 11:00, 14:00) et `us3_2_journee_vide` (aucune le 2027-01-20 → `Ok(vec![])`) dans `src/domain/tests.rs` — US3-1, US3-2, FR-009, SC-004
- [ ] T063 [US3] Écrire `us3_3_autre_salle_exclue` (réservations de Borée uniquement → Atlas : `Ok(vec![])`) et `us3_4_consultation_salle_inconnue` (→ `RoomNotFound`) dans `src/domain/tests.rs` — US3-3, US3-4, FR-009
- [ ] T064 [P] [US3] Écrire `get_journee_triee_200` dans `tests/api.rs` : 3 POST d'Atlas le 2027-01-15 dans le désordre (14:00–15:00, 09:00–10:00, 11:00–12:30) et 1 le 2027-01-16, puis GET du 15 → `200`, `room`, `date`, 3 éléments triés avec `start`, `end`, `participants`, sans champ `message` — US3-1, FR-009, SC-004, schéma `DayReservations` du contrat
- [ ] T065 [US3] Écrire `get_journee_vide_avec_message` (`reservations: []` et `message` présent, non vide) et `get_salle_inconnue_404` (`404 ROOM_NOT_FOUND`) dans `tests/api.rs` — US3-2, US3-4, FR-009
- [ ] T066 [US3] Écrire `get_date_absente_ou_invalide_400` (sans `date`, puis `date=2027-13-01` → `400 INVALID_REQUEST`) dans `tests/api.rs`, et compléter `post_requete_illisible_400` (T045) par un GET final d'Atlas le 2027-01-15 constatant une liste vide — FR-012, US2-12, CL demande illisible (consultation)
- [ ] T067 [US3] Écrire `post_refus_n_enregistre_rien` dans `tests/api.rs` : POST accepté 10:00–11:00, POST en conflit 10:30–11:30 refusé (`409`), puis GET du 2027-01-15 → une seule réservation — FR-007, US2-1, SC-001
- [ ] T068 [US3] Rouge : lancer `cargo test` et constater l'échec des 4 tests du domaine de T062–T063 (panique `not yet implemented`) et des 6 tests d'API de T064–T067 (`405`, aucune route GET) ; les 43 tests des phases précédentes, hors `post_requete_illisible_400` complété, restent verts — principe II

### Implémentation de la User Story 3

- [ ] T069 [P] [US3] Implémenter `reservations_for_day` dans `src/domain.rs` selon data-model §2 : salle inconnue (`Room.name`) → `Err(RoomNotFound)` ; sinon réservations de `existing` dont `Reservation.room` et `Reservation.date` correspondent, triées par `Reservation.start` croissant ; lancer `cargo test --lib` et constater que les 4 tests `us3_*` passent — FR-009, US3-1 à US3-4, SC-004
- [ ] T070 [P] [US3] Ajouter dans `src/api.rs` le DTO `DayReservationsDto { room, date, reservations: Vec<ReservationDto>, message: Option<String> }` (`message` omis s'il vaut `None`) et la structure de requête `DayQuery { date: Option<String> }` — FR-009, US3-2, schéma `DayReservations` de `contracts/openapi.yaml`
- [ ] T071 [US3] Ajouter `.get(...)` sur la route `/rooms/{roomName}/reservations` dans `router` et son gestionnaire dans `src/api.rs` : `Result<Query<DayQuery>, QueryRejection>`, `date` absente ou illisible (`parse_date`) → `INVALID_REQUEST` **avant** la recherche de la salle ; verrou, `reservations_for_day`, `Err` → `ApiError` de T055 (`404`), `Ok` → `200` avec `message` « Aucune réservation pour la salle X le D. » si la liste est vide — FR-009, FR-012, US3-1 à US3-4
- [ ] T072 [US3] Vert : lancer `cargo test` et constater que les 52 tests passent (35 du domaine, 1 des salles, 16 d'API) — US1, US2, US3, principe II

**Point de contrôle** : les trois user stories fonctionnent et sont testées.

---

## Phase 6 : Finition et vérification finale

**Objectif** : suite verte, code propre, couverture de la spec prouvée, guide rapide déroulé.

- [ ] T073 Lancer `cargo test` depuis la racine : 52 tests exécutés, 0 échec, 0 ignoré ; constater par `grep -rn "#\[ignore\]" src tests` qu'aucun test n'est désactivé — principe II, SC-001 à SC-004
- [ ] T074 Lancer `cargo clippy --all-targets -- -D warnings` et corriger chaque avertissement dans le fichier signalé (`src/*.rs`, `src/domain/tests.rs`, `tests/api.rs`) jusqu'à zéro avertissement, puis relancer `cargo test` — principe I
- [ ] T075 Lancer `cargo fmt --check` ; en cas d'écart, lancer `cargo fmt`, relancer `cargo fmt --check` (aucune sortie) puis `cargo test` — principe V
- [ ] T076 Vérifier l'isolation du domaine : `grep -n "axum\|tokio\|Local::now\|SystemTime" src/domain.rs` ne renvoie rien (fonction pure, horloge injectée) — exigences de conception n° 1 et 2, research.md R9, R13
- [ ] T077 Vérifier la couverture de la spec : pour chaque ligne de l'[annexe](#annexe--matrice-de-couverture) (23 scénarios d'acceptation US1-1 à US3-4, 9 cas limites, FR-001), confirmer que chaque test cité existe sous ce nom exact (`grep -n "fn <nom>" src/domain/tests.rs src/rooms.rs tests/api.rs`) et qu'il passe ; tout manque se corrige par un nouveau test écrit et vu en échec avant le code — principe II, principe IV, SC-001 à SC-004
- [ ] T078 Dérouler manuellement `specs/001-room-booking/quickstart.md` §2 : `TZ=Europe/Paris cargo run`, puis chaque commande `curl` dans l'ordre, en comparant statut et `code` aux résultats attendus (si la date réelle atteint le 2027-01-15, remplacer la date des exemples par une date future) ; arrêter le serveur — US1-1, US1-4, US2-1, US2-7, US2-9, US3-1, US3-2, US3-4, principe V
- [ ] T079 [P] Compléter `README.md` : démarrage du serveur (`TZ=Europe/Paris cargo run`, écoute `127.0.0.1:3000`), liens vers `specs/001-room-booking/contracts/openapi.yaml` et `quickstart.md`, la commande unique `cargo test` restant en tête — principe V

---

## Dépendances et ordre d'exécution

### Dépendances entre phases

- **Setup (phase 1)** : aucune dépendance.
- **Fondations (phase 2)** : dépend du Setup ; **bloque toutes les user stories**.
- **US1 (phase 3)** : dépend des Fondations.
- **US2 (phase 4)** : dépend de US1 (les règles de refus s'insèrent avant la construction de
  `Ok` de T026 ; le gestionnaire POST de T028 est complété).
- **US3 (phase 5)** : le domaine (T062, T063, T069) ne dépend que des Fondations ; l'API dépend
  de US1 (POST pour créer les données) et de US2 (T065–T067 vérifient des refus et
  `ApiError`).
- **Finition (phase 6)** : dépend de toutes les stories.

### Ordre au sein d'une story

1. Tests du domaine et tests d'API (deux fichiers distincts : en parallèle).
2. Étape Rouge : `cargo test`, échec constaté.
3. Implémentation du domaine et de l'API (deux fichiers distincts : en parallèle au départ).
4. Étape Verte : `cargo test`, succès constaté.

### Opportunités de parallélisme

- Setup : T002 et T004 en parallèle de T001/T003.
- Fondations : T012 (`src/rooms.rs`) et T015 (`src/api.rs`) en parallèle de T011
  (`src/domain/tests.rs`), une fois T006–T010 terminées.
- US1 : T019 ∥ T023 (tests), puis T026 ∥ T027 (implémentation).
- US2 : T031 ∥ T041 (tests), T055 ∥ T047 (correspondance des motifs pendant l'ajout des règles).
- US3 : T062 ∥ T064 (tests), T069 ∥ T070 (implémentation) ; T062–T063 et T069 peuvent même être
  réalisées pendant US2, n'ayant besoin que des Fondations.
- Finition : T079 en parallèle des vérifications.

---

## Exemples d'exécution parallèle

### User Story 1

```text
Agent A : T019 → T020 → T021 → T022   (src/domain/tests.rs)
Agent B : T023 → T024                 (tests/api.rs)
Ensemble : T025 (Rouge)
Agent A : T026                        (src/domain.rs)
Agent B : T027 → T028 → T029          (src/api.rs, src/main.rs)
Ensemble : T030 (Vert)
```

### User Story 2

```text
Agent A : T031 → … → T040             (src/domain/tests.rs)
Agent B : T041 → … → T045             (tests/api.rs)
Ensemble : T046 (Rouge)
Agent A : T047 → … → T054             (src/domain.rs)
Agent B : T055                        (src/api.rs), puis T056 → T060 après T054
Ensemble : T061 (Vert)
```

### User Story 3

```text
Agent A : T062 → T063                 (src/domain/tests.rs)
Agent B : T064 → T065 → T066 → T067   (tests/api.rs)
Ensemble : T068 (Rouge)
Agent A : T069                        (src/domain.rs)
Agent B : T070 → T071                 (src/api.rs)
Ensemble : T072 (Vert)
```

---

## Stratégie d'implémentation

### MVP d'abord (User Story 1 seule)

1. Phase 1 (Setup) puis phase 2 (Fondations).
2. Phase 3 (US1) : tests → Rouge → implémentation → Vert.
3. **S'arrêter et valider** : `cargo test` vert, `cargo run` puis le `curl` US1-1 du quickstart.

### Livraison incrémentale

1. Setup + Fondations → base prête.
2. US1 → réservation d'un créneau libre (MVP).
3. US2 → refus fiables et ordonnés : la réservation devient sûre (même priorité P1 que US1 :
   à livrer avant toute démonstration publique).
4. US3 → consultation d'une journée.
5. Finition → clippy, fmt, couverture, quickstart.

Chaque incrément se termine par un commit Conventional Commits en français citant les tâches
et exigences, par exemple `test(domaine): scénarios de refus US2 (T031–T040, FR-003 à FR-007)`
puis `feat(domaine): règles de refus dans l'ordre FR-007 (T047–T054)`.

---

## Annexe : matrice de couverture

Utilisée par T077. Chaque scénario d'acceptation et chaque cas limite de la spec est couvert
par au moins un test nommé.

### Scénarios d'acceptation

| Scénario | Test(s) | Tâche(s) |
|----------|---------|----------|
| US1-1 | `us1_1_creneau_libre_accepte`, `post_reservation_acceptee_201` | T019, T023 |
| US1-2 | `us1_2_capacite_inclusive` | T019 |
| US1-3 | `us1_3_creneaux_adjacents` | T020 |
| US1-4 | `us1_4_autre_salle_meme_creneau`, `post_salle_accentuee_encodee` | T020, T024 |
| US1-5 | `us1_5_horaires_alignes_14h30_16h00` | T021 |
| US1-6 | `us1_6_duree_minimale_30_min` | T021 |
| US1-7 | `us1_7_creneau_en_cours_accepte`, `post_creneau_en_cours_horloge_injectee` | T022, T024 |
| US2-1 | `us2_1_chevauchement_partiel`, `post_chevauchement_409`, `post_refus_n_enregistre_rien` | T037, T044, T067 |
| US2-2 | `us2_2_creneau_englobant` | T037 |
| US2-3 | `us2_3_creneau_inclus` | T037 |
| US2-4 | `us2_4_capacite_depassee`, `post_capacite_depassee_422` | T036, T043 |
| US2-5 | `us2_5_fin_avant_debut`, `post_creneau_invalide_422` | T032, T041 |
| US2-6 | `us2_6_salle_inconnue`, `post_salle_inconnue_404` | T031, T041 |
| US2-7 | `us2_7_debut_non_aligne`, `post_horaires_non_alignes_422` | T033, T042 |
| US2-8 | `us2_8_fin_non_alignee` | T033 |
| US2-9 | `us2_9_capacite_prioritaire_sur_chevauchement` | T039 |
| US2-10 | `us2_10_creneau_passe`, `post_creneau_passe_horloge_injectee` | T035, T043 |
| US2-11 | `us2_11_fin_egale_au_moment_de_la_demande` | T035 |
| US2-12 | `post_requete_illisible_400` | T045, T066 |
| US3-1 | `us3_1_journee_filtree_et_triee`, `get_journee_triee_200` | T062, T064 |
| US3-2 | `us3_2_journee_vide`, `get_journee_vide_avec_message` | T062, T065 |
| US3-3 | `us3_3_autre_salle_exclue` | T063 |
| US3-4 | `us3_4_consultation_salle_inconnue`, `get_salle_inconnue_404` | T063, T065 |

### Cas limites (section « Edge Cases » de la spec)

| Cas limite | Test(s) | Tâche(s) |
|------------|---------|----------|
| Créneaux adjacents autorisés | `us1_3_creneaux_adjacents` | T020 |
| Créneau englobant ou inclus refusé | `us2_2_creneau_englobant`, `us2_3_creneau_inclus` | T037 |
| Participants = capacité accepté ; nul ou négatif refusé | `us1_2_capacite_inclusive`, `cl_participants_nuls`, `cl_participants_negatifs` | T019, T034 |
| Fin ≤ début, fin à 00:00, dernier créneau à 23:30 | `us2_5_fin_avant_debut`, `cl_debut_egal_fin`, `cl_fin_a_minuit`, `cl_dernier_creneau_23h30` | T032, T022 |
| Début ou fin non alignés | `us2_7_debut_non_aligne`, `us2_8_fin_non_alignee` | T033 |
| Durée de 30 minutes exactement | `us1_6_duree_minimale_30_min` | T021 |
| Créneau passé (même jour, jour précédent) ; créneau en cours accepté | `us2_10_creneau_passe`, `us2_11_fin_egale_au_moment_de_la_demande`, `cl_jour_precedent_dans_le_passe`, `us1_7_creneau_en_cours_accepte` | T035, T022 |
| Demande illisible (date, heure, participants, champ manquant, consultation) ; 10:45 et 2,5 restent lisibles | `post_requete_illisible_400`, `get_date_absente_ou_invalide_400`, `us2_8_fin_non_alignee`, `post_participants_invalides_422` | T045, T066, T033, T042 |
| Plusieurs motifs : un seul, le premier de FR-007 | `cl_priorite_invalide_avant_non_aligne`, `us2_9_capacite_prioritaire_sur_chevauchement`, `cl_priorite_salle_inconnue_avant_non_aligne`, `cl_priorite_salle_inconnue_avant_creneau_invalide`, `cl_priorite_non_aligne_avant_participants`, `cl_priorite_participants_avant_passe`, `cl_priorite_passe_avant_capacite` | T039, T040 |

### Autres exigences

| Exigence | Test(s) | Tâche(s) |
|----------|---------|----------|
| FR-001 (salles prédéfinies valides) | `salles_predefinies_valides`, `post_salle_accentuee_encodee` | T012, T024 |
| FR-003 (même horaire, autre date) | `cl_meme_horaire_autre_date` | T038 |

---

## Notes

- [P] = fichier différent, aucune dépendance sur une tâche non terminée.
- Ne jamais désactiver, ignorer ni supprimer un test pour obtenir une suite verte (principe II).
- Un comportement absent de la spec ne s'ajoute pas ici : amender d'abord la spec (principe III).
- Committer après chaque étape Rouge puis Verte d'une story, au format Conventional Commits en
  français, en citant les tâches et exigences (principe IV).
