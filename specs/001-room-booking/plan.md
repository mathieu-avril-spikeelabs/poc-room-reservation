# Plan d'implémentation : Réservation de salles de réunion

> Note : depuis la réorganisation en monorepo, le code se trouve dans backend/ ; les chemins de ce document sont relatifs à ce dossier.

**Branch**: `claude/gifted-goldberg-wvdg0p` | **Date**: 2026-12-15 | **Spec**: [spec.md](./spec.md)

**Input**: Spécification fonctionnelle de `specs/001-room-booking/spec.md`

**Note** : ce plan est produit par `/speckit-plan`. Il s'arrête à la conception (phase 1) :
aucun code d'application n'est écrit à cette étape.

## Résumé

Exposer une API REST JSON en Rust qui permet de réserver une salle prédéfinie sur un créneau
aligné sur 30 minutes et de consulter les réservations d'une salle pour une journée.

Le cœur est une **fonction pure** `validate_booking(demande, salles, réservations existantes,
moment de la demande)`. Elle renvoie soit la réservation acceptée, soit **un seul** motif de
refus selon l'ordre de priorité de FR-007. Le moment de la demande est injecté : le domaine ne
lit jamais l'horloge. Une couche HTTP mince (axum) analyse les formats (`YYYY-MM-DD`, `HH:MM`),
appelle le domaine, enregistre en mémoire et traduit chaque motif en code stable, code HTTP et
message français. Tout se teste avec `cargo test`, sans réseau ni base de données.

## Technical Context

**Language/Version** : Rust, édition 2024, toolchain stable (`rust-version = "1.85"`) — research.md R1

**Primary Dependencies** : `axum` 0.8 (HTTP), `tokio` 1 (runtime), `serde` 1 + `serde_json` 1
(JSON), `chrono` 0.4 (dates, heure locale). En test seulement : `tower` 0.5 (`util`).
Chaque crate est justifiée dans research.md (R2 à R6).

**Storage** : en mémoire, `Mutex<Vec<Reservation>>`, perdu à l'arrêt — research.md R7

**Testing** : `cargo test` : tests unitaires du domaine (`src/domain/tests.rs`) et tests
d'intégration de l'API en mémoire via `tower::ServiceExt::oneshot`, sans port — research.md R6, R13

**Target Platform** : Linux (serveur local de développement), sans dépendance système

**Project Type** : service web (API REST JSON), un seul paquet Cargo bibliothèque + binaire

**Performance Goals** : aucun (POC pédagogique, aucune exigence de la spec)

**Constraints** : domaine pur et déterministe ; horloge injectée ; fuseau unique et implicite
(fuseau local du serveur) ; pas de CORS ni de front-end (YAGNI) ; un seul utilisateur à la fois
(spec, hypothèses)

**Scale/Scope** : 2 salles prédéfinies (Atlas 8, Borée 4), 2 endpoints, quelques dizaines de
réservations au plus

Aucune inconnue ne subsiste : toutes ont été levées dans [research.md](./research.md).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Vérification initiale (avant la phase 0), sur la base de la spec et du contexte technique :

| Principe | Exigence | Statut | Comment le plan la respecte |
|----------|----------|--------|-----------------------------|
| I. Simplicité | Dépendances minimales et justifiées | ✅ | 5 crates d'exécution + 1 de test, chacune justifiée (research.md R2–R6) ; features par défaut désactivées quand c'est possible. |
| I. Simplicité | Pas d'abstraction « au cas où » | ✅ | Ni trait `Clock` (pointeur de fonction), ni trait de dépôt, ni couche service ; 2 modules (`domain`, `api`). Pas de CORS, pas de `GET /rooms`, pas d'identifiant de réservation. |
| I. Simplicité | Une fonctionnalité à la fois | ✅ | Seule `001-room-booking` est en cours. |
| II. Tests d'abord | Chaque règle métier testée, tests avant le code | ✅ | Matrice de tests ci-dessous : chaque scénario et cas limite a son test ; `/speckit-tasks` placera les tâches de test avant celles d'implémentation. Domaine testable sans réseau ni base. |
| III. Spec source de vérité | Aucun comportement absent de la spec | ✅ | Chaque comportement observable de l'API découle d'une exigence de la spec, y compris le rejet `400 INVALID_REQUEST` d'une demande illisible, intégré à la spec (FR-012, US2-12, cas limite, clarification du 2026-12-15). |
| IV. Traçabilité | Tâches et commits référencent les exigences | ✅ | Chaque test porte la référence FR/US dans son nom ; la matrice ci-dessous servira de base à `tasks.md`. |
| V. Exécutable partout | `cargo test`, aucune dépendance système ni service externe | ✅ | Stockage en mémoire, pas de SQLite (qui exigerait un compilateur C), tests sans port réseau. Un README documentera la commande unique. |

**Résultat** : porte franchie. Aucune violation nécessitant une justification
(« Complexity Tracking » vide). Le point relevant du principe III est traité (voir ci-dessous).

### Points à remonter dans la spec (principe III)

1. ✅ **Traité — Requête illisible** : l'API répond `400 INVALID_REQUEST` à une requête qui ne
   peut pas être lue (JSON invalide, champ manquant ou de mauvais type, date inexistante comme
   `2027-02-30`, heure mal formée comme `25:00` ou `24:00`, paramètre `date` absent). Ce rejet
   précède les motifs de FR-007, qui ne s'appliquent qu'à une demande lisible. Intégré à la spec
   le 2026-12-15 : exigence **FR-012**, scénario **US2-12**, cas limite « Demande illisible » et
   entrée de la section Clarifications.
2. **Participants non entiers** (`2.5`) : traités comme « nombre de participants invalide »,
   conformément à la lettre de FR-005. Aucune modification de la spec n'est nécessaire.
3. **Message de liste vide** (US3-2) : fourni par l'API dans un champ `message`, présent
   seulement si la liste est vide. Conforme à la spec.

## Conception

### Architecture

```text
HTTP (axum)                       Domaine pur (aucune dépendance HTTP ni horloge)
─────────────────────────────     ───────────────────────────────────────────────
POST /rooms/{room}/reservations
  analyse JSON + formats ───────► validate_booking(req, rooms, &existing, now)
  now = (state.now)()                 └─► Ok(Reservation) | Err(Refusal)
  verrou { valider ; push si Ok }
  Refusal ─► (statut, code, message FR)

GET /rooms/{room}/reservations?date=
  analyse date ─────────────────► reservations_for_day(rooms, &existing, room, date)
                                      └─► Ok(Vec triée) | Err(RoomNotFound)
```

- **Domaine** (`src/domain.rs`) : types `Room`, `BookingRequest`, `Reservation`, `Refusal` ;
  fonctions `validate_booking` et `reservations_for_day`. Détail des règles et de leur ordre :
  [data-model.md](./data-model.md) §2.
- **API** (`src/api.rs`) : `AppState { rooms, reservations: Mutex<Vec<Reservation>>, now: fn() -> NaiveDateTime }`,
  `router(state) -> Router`, DTO, analyse des formats ([data-model.md](./data-model.md) §3),
  correspondance `Refusal` → statut/code/message (research.md R11).
- **Salles** (`src/rooms.rs`) : `default_rooms()` en dur (research.md R10).
- **Binaire** (`src/main.rs`) : horloge système `chrono::Local::now().naive_local()`, écoute
  sur `127.0.0.1:3000`.

### Exigences de conception (rappel → réponse)

| # | Exigence | Réponse |
|---|----------|---------|
| 1 | Validation = fonction pure, un seul motif selon FR-007 | `validate_booking` : entrées en lecture seule, sortie `Result<Reservation, Refusal>`, règles évaluées dans l'ordre FR-007 (data-model §2). |
| 2 | Horloge contrôlable | `now` est un paramètre du domaine ; l'API le lit via `state.now`, un pointeur de fonction remplacé dans les tests (research.md R9). |
| 3 | Contrat OpenAPI, codes stables, messages FR, statuts justifiés | [contracts/openapi.yaml](./contracts/openapi.yaml) (OpenAPI 3.1, validé) ; tableau des statuts : research.md R11. |
| 4 | Formats et fuseau | `YYYY-MM-DD`, `HH:MM`, fuseau local du serveur, sans décalage (research.md R8, R5). |
| 5 | Salles prédéfinies | Liste en dur Atlas 8 / Borée 4 (research.md R10). |
| 6 | Stratégie de test | Ci-dessous. |

### Contrat d'API (résumé)

| Endpoint | Succès | Erreurs |
|----------|--------|---------|
| `POST /rooms/{roomName}/reservations` corps `{date, start, end, participants}` | `201` + réservation (FR-008) | `400 INVALID_REQUEST`, `404 ROOM_NOT_FOUND`, `422 INVALID_SLOT / MISALIGNED_TIMES / INVALID_PARTICIPANTS / SLOT_IN_PAST / CAPACITY_EXCEEDED`, `409 SLOT_ALREADY_BOOKED` |
| `GET /rooms/{roomName}/reservations?date=YYYY-MM-DD` | `200` + `{room, date, reservations, message?}` (FR-009) | `400 INVALID_REQUEST`, `404 ROOM_NOT_FOUND` |

Corps d'erreur : `{"code": "...", "message": "..."}`. Détails et exemples : contracts/openapi.yaml.

## Stratégie de test

Toutes les suites s'exécutent avec `cargo test`, sans réseau, sans base de données et
indépendamment de la date réelle. Conformément au principe II, chaque test est écrit et
constaté en échec avant le code qui le satisfait.

### Tests unitaires du domaine (`src/domain/tests.rs`)

Jeu de données de base : salles Atlas (capacité 8) et Borée (capacité 4), comme la liste
prédéfinie (research.md R10), construites dans le
test ; date 2027-01-15. Moment de la demande par défaut : 2027-01-01 08:00 (avant tous les
créneaux), sauf mention contraire. Chaque test vérifie le résultat exact (`Ok` avec la
réservation attendue, ou `Err` avec la variante exacte de `Refusal`).

| Test | Référence | Entrée → résultat attendu |
|------|-----------|---------------------------|
| `us1_1_creneau_libre_accepte` | US1-1, FR-002, FR-008 | Atlas 10:00–11:00, 5 pers. → `Ok`, champs repris à l'identique |
| `us1_2_capacite_inclusive` | US1-2, FR-004 | 8 pers. sur Atlas → `Ok` |
| `us1_3_creneaux_adjacents` | US1-3, FR-003 | existant 10:00–11:00 ; 11:00–12:00 → `Ok` |
| `us1_4_autre_salle_meme_creneau` | US1-4, FR-003 | existant Atlas 10:00–11:00 ; Borée 10:00–11:00, 3 pers. → `Ok` |
| `us1_5_horaires_alignes_14h30_16h00` | US1-5, FR-011 | 14:30–16:00 → `Ok` |
| `us1_6_duree_minimale_30_min` | US1-6, FR-011 | 10:00–10:30 → `Ok` |
| `us1_7_creneau_en_cours_accepte` | US1-7, FR-006 | now 2027-01-15 10:12 ; 10:00–10:30 → `Ok` |
| `us2_1_chevauchement_partiel` | US2-1, FR-003 | existant 10:00–11:00 ; 10:30–11:30 → `SlotAlreadyBooked` |
| `us2_2_creneau_englobant` | US2-2, FR-003 | existant 10:00–11:00 ; 09:00–12:00 → `SlotAlreadyBooked` |
| `us2_3_creneau_inclus` | US2-3, FR-003 | existant 10:00–12:00 ; 10:30–11:30 → `SlotAlreadyBooked` |
| `us2_4_capacite_depassee` | US2-4, FR-004 | 9 pers. sur Atlas → `CapacityExceeded { capacity: 8 }` |
| `us2_5_fin_avant_debut` | US2-5, FR-005 | 11:00–10:00 → `InvalidSlot` |
| `us2_6_salle_inconnue` | US2-6, FR-005 | salle « Zéphyr » → `RoomNotFound` |
| `us2_7_debut_non_aligne` | US2-7, FR-011 | 14:20–16:00 → `MisalignedTimes` |
| `us2_8_fin_non_alignee` | US2-8, FR-011 | 10:00–10:45 → `MisalignedTimes` |
| `us2_9_capacite_prioritaire_sur_chevauchement` | US2-9, FR-007 | existant 10:00–11:00 ; 10:30–11:30, 12 pers. → `CapacityExceeded` |
| `us2_10_creneau_passe` | US2-10, FR-006 | now 10:12 ; 09:00–10:00 → `SlotInPast` |
| `us2_11_fin_egale_au_moment_de_la_demande` | US2-11, FR-006 | now 10:00 ; 09:30–10:00 → `SlotInPast` |
| `us3_1_journee_filtree_et_triee` | US3-1, FR-009, SC-004 | 14:00, 09:00, 11:00 le 15 + une le 16 → 3 réservations dans l'ordre 09:00, 11:00, 14:00 |
| `us3_2_journee_vide` | US3-2, FR-009 | aucune le 2027-01-20 → `Ok(vec![])` |
| `us3_3_autre_salle_exclue` | US3-3, FR-009 | réservations de Borée uniquement → Atlas : `Ok(vec![])` |
| `us3_4_consultation_salle_inconnue` | US3-4 | → `RoomNotFound` |
| `cl_debut_egal_fin` | Cas limite, FR-005 | 10:00–10:00 → `InvalidSlot` |
| `cl_fin_a_minuit` | Cas limite, FR-010 | 23:00–00:00 → `InvalidSlot` |
| `cl_dernier_creneau_23h30` | Cas limite, FR-010 | 23:00–23:30 → `Ok` |
| `cl_participants_nuls` | Cas limite, FR-005 | 0 pers. → `InvalidParticipants` |
| `cl_participants_negatifs` | Cas limite, FR-005 | −3 pers. → `InvalidParticipants` |
| `cl_jour_precedent_dans_le_passe` | Cas limite, FR-006 | now 2027-01-15 10:12 ; 2027-01-14 14:00–15:00 → `SlotInPast` |
| `cl_meme_horaire_autre_date` | Cas limite, FR-003 | existant le 15 10:00–11:00 ; le 16 10:00–11:00 → `Ok` |
| `cl_priorite_invalide_avant_non_aligne` | Cas limite, FR-007 | 14:20–14:20 → `InvalidSlot` |
| `cl_priorite_salle_inconnue_avant_non_aligne` | Cas limite, FR-007 | Zéphyr 14:20–16:00 → `RoomNotFound` |
| `cl_priorite_salle_inconnue_avant_creneau_invalide` | FR-007 (ordre 1 > 2) | Zéphyr 11:00–10:00 → `RoomNotFound` |
| `cl_priorite_non_aligne_avant_participants` | FR-007 (ordre 3 > 4) | 10:00–10:45, 0 pers. → `MisalignedTimes` |
| `cl_priorite_participants_avant_passe` | FR-007 (ordre 4 > 5) | now 10:12 ; 09:00–10:00, 0 pers. → `InvalidParticipants` |
| `cl_priorite_passe_avant_capacite` | FR-007 (ordre 5 > 6) | now 10:12 ; 09:00–10:00, 9 pers. → `SlotInPast` |

Test complémentaire dans `src/rooms.rs` :

| Test | Référence | Vérification |
|------|-----------|--------------|
| `salles_predefinies_valides` | FR-001 | noms uniques, capacités > 0, Atlas présente avec capacité 8 |

### Tests d'intégration de l'API (`tests/api.rs`)

Chaque test construit un `AppState` neuf (salles Atlas 8 et Borée 4, horloge fixe par une
fermeture sans capture, par défaut 2027-01-01 08:00) et appelle
`router(state).oneshot(requête)` : **aucun port n'est ouvert**. Les corps de réponse sont lus
avec `axum::body::to_bytes` et comparés au contrat (statut, `code` exact, `message` non vide
en français, forme JSON).

| Test | Référence | Vérification |
|------|-----------|--------------|
| `post_reservation_acceptee_201` | US1-1, FR-008 | 201 ; corps `{room, date, start, end, participants}` aux formats `YYYY-MM-DD` / `HH:MM` |
| `post_creneau_en_cours_horloge_injectee` | US1-7, FR-006, exigence n° 2 | horloge 2027-01-15 10:12 ; 10:00–10:30 → 201 |
| `post_creneau_passe_horloge_injectee` | US2-10, FR-006 | horloge 10:12 ; 09:00–10:00 → 422 `SLOT_IN_PAST` |
| `post_salle_inconnue_404` | US2-6 | 404 `ROOM_NOT_FOUND` |
| `post_creneau_invalide_422` | US2-5 | 422 `INVALID_SLOT` |
| `post_horaires_non_alignes_422` | US2-7 | 422 `MISALIGNED_TIMES` |
| `post_participants_invalides_422` | FR-005 | `0` et `2.5` → 422 `INVALID_PARTICIPANTS` |
| `post_capacite_depassee_422` | US2-4 | 422 `CAPACITY_EXCEEDED`, message contenant « 8 » |
| `post_chevauchement_409` | US2-1 | 409 `SLOT_ALREADY_BOOKED` |
| `post_refus_n_enregistre_rien` | FR-007 | POST accepté, puis POST en conflit refusé, puis GET → une seule réservation |
| `post_requete_illisible_400` | US2-12, FR-012 | JSON invalide, `date` = `2027-02-30`, `start` = `25:00`, `participants` = `"abc"`, champ manquant → 400 `INVALID_REQUEST` ; salle inconnue + date illisible → 400 (FR-012 avant FR-007) ; GET ensuite : aucune réservation créée |
| `post_salle_accentuee_encodee` | FR-001, US1-4 | `/rooms/Bor%C3%A9e/reservations` → 201, `room` = `Borée` |
| `get_journee_triee_200` | US3-1, SC-004 | 3 POST dans le désordre + 1 autre jour → GET : 3 éléments triés |
| `get_journee_vide_avec_message` | US3-2 | `reservations: []` et `message` présent |
| `get_salle_inconnue_404` | US3-4 | 404 `ROOM_NOT_FOUND` |
| `get_date_absente_ou_invalide_400` | FR-012, cas limite « Demande illisible » | sans `date` ou `date=2027-13-01` → 400 `INVALID_REQUEST` |

### Correspondance avec les critères de succès

- **SC-001** : tests `us2_*` et `cl_*` du domaine, tests de refus de l'API.
- **SC-002** : tests `us1_*`, `cl_dernier_creneau_23h30`, `cl_meme_horaire_autre_date`.
- **SC-003** : chaque test de refus compare la variante ou le `code` exact ; tests `cl_priorite_*`
  et `us2_9` couvrent l'ordre complet de FR-007 (1>2, 1>3, 2>3, 3>4, 4>5, 5>6, 6>7) ; `post_requete_illisible_400` et `get_date_absente_ou_invalide_400` couvrent le rejet des demandes illisibles (FR-012).
- **SC-004** : tests `us3_*` et `get_*`.

## Project Structure

### Documentation (this feature)

```text
specs/001-room-booking/
├── spec.md              # Spécification (entrée)
├── plan.md              # Ce fichier
├── research.md          # Phase 0 : décisions et justification des dépendances
├── data-model.md        # Phase 1 : entités, règles, fonctions du domaine
├── quickstart.md        # Phase 1 : guide de validation
├── contracts/
│   └── openapi.yaml     # Phase 1 : contrat de l'API (OpenAPI 3.1)
├── checklists/
│   └── requirements.md  # Checklist qualité de la spec
└── tasks.md             # Phase 2 (/speckit-tasks, non créé ici)
```

### Source Code (repository root)

```text
Cargo.toml               # paquet unique, édition 2024, rust-version 1.85
README.md                # commande unique : cargo test (principe V)
src/
├── lib.rs               # déclare les modules domain, api, rooms
├── domain.rs            # types et fonctions pures (validate_booking, reservations_for_day)
├── domain/
│   └── tests.rs         # tests unitaires du domaine (#[cfg(test)])
├── api.rs               # AppState, router, DTO, analyse des formats, Refusal → HTTP
├── rooms.rs             # salles prédéfinies + test FR-001
└── main.rs              # horloge système, écoute 127.0.0.1:3000
tests/
└── api.rs               # tests d'intégration de l'API (oneshot, sans port)
```

**Structure Decision** : un seul paquet Cargo à la racine, bibliothèque + binaire. Le domaine
est isolé dans son propre module, sans import d'axum ni de l'horloge, ce qui satisfait le
principe II et les exigences n° 1 et 2 sans workspace ni couche supplémentaire
(research.md R13).

## Re-vérification de la Constitution Check (après la phase 1)

| Principe | Statut | Constat après conception |
|----------|--------|--------------------------|
| I. Simplicité | ✅ | Dépendances d'exécution : `axum`, `tokio`, `serde`, `serde_json`, `chrono`, toutes justifiées (R2–R5) ; `tower` en test seulement (R6). Aucun trait introduit ; stockage `Vec` ; salles en dur ; pas de CORS, de journalisation, de configuration de port ni d'identifiant de réservation. |
| II. Tests d'abord | ✅ | 35 tests unitaires du domaine + 1 test des salles + 16 tests d'intégration, qui couvrent les 23 scénarios d'acceptation (US2-12 au niveau de l'API, l'analyse des formats précédant le domaine), tous les cas limites et chaque paire consécutive de l'ordre FR-007. Domaine pur testable sans réseau ni base. Ordre « tests avant code » à imposer dans `tasks.md`. |
| III. Spec source de vérité | ✅ | Tout comportement observable vient de la spec, y compris `INVALID_REQUEST` (FR-012). Point à remonter n° 1 traité. |
| IV. Traçabilité | ✅ | Chaque test nommé et référencé (US/FR/cas limite) ; contrat et data-model citent les FR. Commit de ce plan au format Conventional Commits. |
| V. Exécutable partout | ✅ | `cargo test` seul ; aucune dépendance système (pas de C, pas de SQLite, pas de TLS) ; pas de port réseau dans les tests ; horloge fixée, donc résultat indépendant de la date réelle. |

**Résultat** : conforme. Aucune dérogation à justifier.

## Décisions prises

| # | Décision | Justification | Détail |
|---|----------|---------------|--------|
| D1 | Rust 2024, `rust-version = "1.85"`, sans `rust-toolchain.toml` | Imposé ; pas de téléchargement de toolchain dans un environnement neuf | R1 |
| D2 | axum 0.8, features minimales | Routeur appelable en mémoire (tests sans port), rejets d'extracteurs personnalisables | R2 |
| D3 | tokio (`macros`, `rt-multi-thread`, `net`) | Runtime requis par axum ; features limitées à l'usage | R3 |
| D4 | serde + serde_json | Déjà requis par axum `Json` ; DTO dérivés, `Number` pour les participants | R4 |
| D5 | chrono (`std`, `clock`), domaine en types « naïfs » | Validation calendaire + heure locale dans le fuseau des salles ; `time` échoue à lire le fuseau local en multi-thread | R5 |
| D6 | tower (`util`) en dev uniquement | `oneshot` sans port ; déjà dans l'arbre de dépendances | R6 |
| D7 | Stockage en mémoire `Mutex<Vec<_>>` | Aucune persistance exigée ; SQLite bundled exigerait un compilateur C | R7 |
| D8 | Date `YYYY-MM-DD`, heures `HH:MM`, fuseau local implicite | Formats demandés ; « date + 2 heures » rend FR-010 vrai par construction | R8 |
| D9 | `now` en paramètre du domaine, `fn() -> NaiveDateTime` dans l'état | Scénarios horodatés reproductibles ; plus simple qu'un trait `Clock` | R9 |
| D10 | Salles en dur (Atlas 8, Borée 4) | Aucune dépendance ni cas d'erreur de configuration ; la gestion des salles est hors périmètre | R10 |
| D11 | `{code, message}` ; 404 / 422 / 409 / 400 | 404 ressource parente ; 422 règle métier ; 409 conflit d'état ; 400 demande illisible (FR-012) | R11 |
| D12 | Salle dans le chemin `/rooms/{roomName}/reservations`, pas d'id ni de `GET /rooms` | 404 cohérent ; rien d'exigé au-delà | R12 |
| D13 | Un paquet, modules `domain` / `api` / `rooms` | Isolation du domaine sans workspace ni couches | R13 |
| D14 | Participants non entiers → `INVALID_PARTICIPANTS` à la priorité 4 | Lettre de FR-005, ordre FR-007 préservé | data-model §3 |

## Complexity Tracking

Aucune violation de la constitution : section sans objet.
