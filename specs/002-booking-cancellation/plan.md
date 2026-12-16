# Plan d'implémentation : Annulation d'une réservation

**Branch**: `claude/stoic-brown-b9a1od` | **Date**: 2026-12-16 | **Spec**: [spec.md](./spec.md)

**Input**: Spécification fonctionnelle de `specs/002-booking-cancellation/spec.md`

**Note** : ce plan est produit par `/speckit-plan`. Il s'arrête à la conception (phase 1) :
aucun code d'application n'est écrit à cette étape. Les chemins de code sont relatifs à
`backend/`.

## Résumé

Faire évoluer l'API de 001 pour que chaque réservation acceptée reçoive un **numéro unique**
(entier croissant à partir de 1, jamais réattribué), indiqué dans la confirmation et dans la
consultation, et permettre d'**annuler** une réservation non terminée par
`DELETE /reservations/{number}`.

Le domaine reste pur : `validate_booking` reçoit le numéro à attribuer en paramètre, et une
nouvelle fonction `validate_cancellation(numéro, réservations, moment de la demande)` renvoie la
position de la réservation à supprimer ou **un seul** motif (`réservation inconnue` >
`réservation terminée`, FR-008). La couche HTTP tient un compteur à côté des réservations sous un
seul verrou, lit l'horloge injectée, applique la suppression et traduit chaque motif en code
stable et message français. Aucune dépendance n'est ajoutée ; tout se teste avec `cargo test`,
sans réseau.

## Technical Context

**Language/Version** : inchangé — Rust, édition 2024, `rust-version = "1.85"` (research.md de 001, R1)

**Primary Dependencies** : inchangées — `axum` 0.8, `tokio` 1, `serde` 1, `serde_json` 1,
`chrono` 0.4 ; `tower` 0.5 en test. **Aucune nouvelle dépendance.**

**Storage** : en mémoire ; `Mutex<Store>` où `Store = { reservations: Vec<Reservation>,
last_number: u64 }` remplace `Mutex<Vec<Reservation>>` — research.md N2

**Testing** : `cargo test --locked` : tests unitaires du domaine (`src/domain/tests.rs`) et tests
d'intégration en mémoire (`tests/api.rs`, `oneshot`, sans port) ; horloge fixée par test

**Target Platform** : Linux, sans dépendance système (inchangé)

**Project Type** : service web (API REST JSON), paquet `backend/` du workspace Cargo

**Performance Goals** : aucun (POC pédagogique)

**Constraints** : domaine pur et déterministe ; horloge injectée (`fn() -> NaiveDateTime`) ; fuseau
unique implicite ; un seul utilisateur à la fois ; numéro prévisible assumé (clarification du
2026-12-16) ; aucune authentification (FR-010)

**Scale/Scope** : 1 endpoint ajouté (`DELETE /reservations/{number}`) + 1 champ ajouté
(`number`) dans les réponses existantes ; 2 salles, quelques dizaines de réservations

Aucune inconnue ne subsiste : les choix nouveaux sont justifiés dans [research.md](./research.md)
(N1 à N8).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Vérification initiale (avant la phase 0), sur la base de la spec et du contexte technique :

| Principe | Exigence | Statut | Comment le plan la respecte |
|----------|----------|--------|-----------------------------|
| I. Simplicité | Dépendances minimales et justifiées | ✅ | Aucune dépendance ajoutée : numéro = compteur `u64` (pas d'`uuid`, pas de `rand`), research.md N1. |
| I. Simplicité | Pas d'abstraction « au cas où » | ✅ | Pas de type `ReservationNumber`, pas de trait générateur, pas de `GET /reservations/{number}` ; une fonction pure et une énumération à deux variantes (N3, N4). |
| I. Simplicité | Une fonctionnalité à la fois | ✅ | 001 est livrée (spec, tests, code, README sur `main`) ; seule 002 est en cours. |
| II. Tests d'abord | Chaque règle métier testée, tests avant le code | ✅ | Matrice ci-dessous : chaque scénario US1-1 à US3-5 et chaque cas limite a son test ; l'annulation, citée nommément par le principe II, est couverte au domaine et à l'API. `/speckit-tasks` placera les tests avant le code. |
| III. Spec source de vérité | Aucun comportement absent de la spec | ✅ | Tout comportement découle de FR-001 à FR-010 et des cas limites. Les trois choix d'interprétation listés ci-dessous ont été validés par le relecteur et consignés dans la section Clarifications de la spec ; aucun n'ajoute de règle métier. |
| IV. Traçabilité | Tâches et commits référencent les exigences | ✅ | Chaque test porte sa référence (US/FR/cas limite) ; contrat et data-model citent les FR de 002. |
| V. Exécutable partout | `cargo test`, aucun service externe | ✅ | Stockage toujours en mémoire, aucune dépendance système, tests sans port, horloge fixée. |

**Résultat** : porte franchie. Aucune violation (« Complexity Tracking » vide).

### Points à remonter (principe III) — interprétations validées

**Statut** : les trois points ci-dessous ont été **validés** par le relecteur lors de la revue des
tâches (PR #13) et consignés dans la section Clarifications de la spec (session 2026-12-16).

1. **Demande « sans numéro » dans une API REST (FR-009)** : la spec parle d'un « champ absent ou
   vide ». Avec `DELETE /reservations/{number}`, le numéro est un segment de chemin : le plan
   traite `DELETE /reservations` et `DELETE /reservations/` comme la demande sans numéro
   (`400 INVALID_REQUEST`), ces deux routes étant déclarées explicitement. Si le relecteur juge
   que FR-009 impose un vrai champ de corps, l'alternative est `POST /cancellations
   {"number": …}` (research.md N4) ; le reste du plan est inchangé.
2. **Écritures non canoniques du numéro** (`abc`, `0`, `007`, `+7`, ` 7`, nombre hors `u64`) :
   traitées comme « réservation inconnue » (`404 RESERVATION_NOT_FOUND`), en application du cas
   limite « numéro mal recopié → réservation inconnue ». En particulier `007` **n'annule pas** la
   réservation 7 (une seule écriture par numéro, research.md N6). Seuls l'absence et le vide sont
   « illisibles ».
3. **Durée de l'unicité** : le compteur vit en mémoire, comme les réservations ; il repart de 1 au
   redémarrage du serveur. C'est conforme à la dernière hypothèse de la spec (« l'unicité vaut
   pour toute la durée pendant laquelle le système conserve les réservations, selon la
   persistance retenue par 001 »), mais un numéro noté avant un redémarrage peut ensuite désigner
   une autre réservation.

Aucun comportement absent de la spec n'est **ajouté** ; les statuts HTTP (200, 400, 404, 422) et
les codes (`RESERVATION_NOT_FOUND`, `RESERVATION_ENDED`) sont des choix de contrat
(research.md N5).

### Effet sur la documentation de 001

La spec 002 amende FR-008 et FR-009 de 001. Les artefacts de 001 ne sont pas modifiés par ce
plan : le contrat de 002 ([contracts/openapi.yaml](./contracts/openapi.yaml), v1.1.0) devient le
contrat de référence de l'API (research.md N7), et le data-model de 002 lève l'invariant de 001
« aucune identité technique ». Le README de `backend/` devra mentionner l'annulation et pointer
vers `specs/002-booking-cancellation/` (tâche de documentation à prévoir dans `tasks.md`).

## Conception

### Architecture

```text
HTTP (axum)                           Domaine pur (aucune dépendance HTTP ni horloge)
─────────────────────────────────     ──────────────────────────────────────────────────
POST /rooms/{room}/reservations
  analyse (inchangée) ──────────────► validate_booking(req, rooms, &store.reservations,
  now = (state.now)()                                  now, store.last_number + 1)
  verrou store { valider ;                └─► Ok(Reservation{number,…}) | Err(Refusal)
    si Ok : push + last_number = n }
  201 + Reservation (avec number)

GET /rooms/{room}/reservations?date=  ► reservations_for_day(…)   (inchangée ; number inclus)

DELETE /reservations/{number}
  segment canonique ? sinon 404 ─────► validate_cancellation(n, &store.reservations, now)
  now = (state.now)()                     └─► Ok(position) | Err(CancellationRefusal)
  verrou store { décider ;
    si Ok : remove(position) }
  200 + Reservation annulée
DELETE /reservations[/] ─► 400 INVALID_REQUEST (FR-009)
```

- **Domaine** (`src/domain.rs`) : champ `number: u64` dans `Reservation` ; paramètre `number` de
  `validate_booking` ; nouvelle énumération `CancellationRefusal` et nouvelle fonction
  `validate_cancellation`. Détail : [data-model.md](./data-model.md) §1–2.
- **API** (`src/api.rs`) : `Store` et `AppState.store: Mutex<Store>` ; `ReservationDto.number` ;
  gestionnaire `cancel_reservation` ; routes `DELETE /reservations/{number}`, `/reservations`,
  `/reservations/` ; correspondance `CancellationRefusal` → statut/code/message (research.md N5).
- **Binaire** (`src/main.rs`) : construit `AppState` avec `Store::default()`. Rien d'autre.
- **Salles** (`src/rooms.rs`) : inchangé.

### Exigences de conception de 001 (rappel → réponse pour 002)

| # | Exigence | Réponse |
|---|----------|---------|
| 1 | Logique métier = fonctions pures, un seul motif | `validate_cancellation` : entrées en lecture seule, `Result<usize, CancellationRefusal>`, ordre FR-008 ; `validate_booking` reste pure, le numéro est un paramètre. |
| 2 | Horloge injectée | `now` paramètre de `validate_cancellation` ; le gestionnaire `DELETE` lit `state.now` une fois par requête. |
| 3 | Contrat OpenAPI, codes stables, messages FR | [contracts/openapi.yaml](./contracts/openapi.yaml) v1.1.0 (OpenAPI 3.1, validé par `openapi-spec-validator`) ; nouveaux codes `RESERVATION_NOT_FOUND`, `RESERVATION_ENDED`. |
| 4 | Formats et fuseau | Inchangés ; numéro : entier JSON, écriture décimale canonique dans l'URL (N6). |
| 5 | Tests sans réseau | `oneshot` en mémoire ; stockage pré-rempli pour les réservations terminées (N8). |

### Contrat d'API (résumé des évolutions)

| Endpoint | Succès | Erreurs |
|----------|--------|---------|
| `POST /rooms/{roomName}/reservations` | `201` + réservation **avec `number`** | inchangées |
| `GET /rooms/{roomName}/reservations?date=` | `200`, chaque élément **avec `number`** | inchangées |
| `DELETE /reservations/{number}` (nouveau) | `200` + réservation annulée | `404 RESERVATION_NOT_FOUND`, `422 RESERVATION_ENDED` |
| `DELETE /reservations` et `/reservations/` (nouveau) | — | `400 INVALID_REQUEST` |

## Stratégie de test

Toutes les suites s'exécutent avec `cargo test --locked`, sans réseau ni base, indépendamment de
la date réelle. Principe II : chaque test est écrit et constaté en échec avant le code.

### Adaptation des tests existants de 001 (SC-004)

- Domaine : les appels à `validate_booking` reçoivent un numéro (par ex. via les fonctions
  d'aide `req`/`resa`) ; les réservations attendues portent ce numéro. **Aucun résultat attendu
  ne change par ailleurs** (mêmes variantes de `Refusal`, même ordre).
- API : la fonction d'aide `app(now)` construit `store: Mutex::new(Store::default())` ;
  `post_reservation_acceptee_201` compare désormais un corps contenant `"number": 1` ; les autres
  tests de 001 restent inchangés. Leur passage prouve SC-004.

### Nouveaux tests unitaires du domaine (`src/domain/tests.rs`)

Jeu de données : salles Atlas (8) et Borée (4), date 2027-01-15, comme en 001.

| Test | Référence | Entrée → résultat attendu |
|------|-----------|---------------------------|
| `us1_1_confirmation_porte_le_numero` | US1-1, FR-001, FR-002 | Atlas 10:00–11:00, 5 pers., `number` = 1 → `Ok(Reservation { number: 1, … })` |
| `us1_5_refus_sans_numero` | US1-5, FR-002 | existant 10:00–11:00 ; même créneau, `number` = 2 → `Err(SlotAlreadyBooked)` (le type `Refusal` ne porte aucun numéro) |
| `us1_3_consultation_avec_numeros` | US1-3, FR-003 | existants n° 1 à 14:00 et n° 2 à 09:00 → `[n° 2 09:00, n° 1 14:00]` |
| `us2_1_annulation_avant_le_debut` | US2-1, FR-005 | now 2027-01-14 16:00 ; n° 1 Atlas 10:00–11:00 → `Ok(0)` |
| `us2_2_annulation_cible_la_seule_reservation_designee` | US2-2, cas limite adjacentes | n° 1 09:00–10:00, n° 2 10:00–11:00 ; annuler 2 → `Ok(1)` |
| `us2_4_annulation_en_cours` | US2-4, FR-005 | now 2027-01-15 10:12 ; n° 1 10:00–11:00 → `Ok(0)` |
| `us2_5_autre_salle_non_concernee` | US2-5 | n° 1 Atlas et n° 2 Borée 10:00–11:00 ; annuler 1 → `Ok(0)` |
| `us3_1_numero_inconnu` | US3-1, FR-008 (1) | n° 1 existant ; annuler 999 → `Err(UnknownReservation)` |
| `us3_3_reservation_terminee` | US3-3, FR-008 (2) | now 11:20 ; n° 1 10:00–11:00 → `Err(ReservationEnded)` |
| `us3_4_fin_egale_au_moment_de_la_demande` | US3-4, FR-005 | now 11:00 ; n° 1 10:00–11:00 → `Err(ReservationEnded)` |
| `cl_reservation_d_un_jour_precedent_terminee` | Cas limite | now 2027-01-15 09:00 ; n° 1 le 2027-01-14 14:00–15:00 → `Err(ReservationEnded)` |
| `cl_aucune_reservation_numero_inconnu` | Cas limite | `existing` vide ; annuler 1 → `Err(UnknownReservation)` |
| `cl_creneau_en_cours_libere_reservable` | Cas limite, FR-007 | now 10:12 ; après retrait de 10:00–11:00, `validate_booking` 10:00–11:00, 10:00–10:30 et 10:30–11:00 → `Ok` |

L'ordre de FR-008 (inconnue > terminée) n'a pas de cas de conflit testable au domaine : une
réservation inconnue n'a pas de fin. `cl_aucune_reservation_numero_inconnu` et `us3_1` vérifient
que la règle 1 est évaluée sans dépendre de `now`.

### Nouveaux tests d'intégration de l'API (`tests/api.rs`)

| Test | Référence | Vérification |
|------|-----------|--------------|
| `post_confirmation_avec_numero_201` | US1-1, FR-002 | 201 ; `number` entier ≥ 1 en plus des champs de 001 |
| `post_numeros_distincts_toutes_salles` | US1-2, US1-4, FR-001 | Atlas 10:00, Atlas 14:00, Borée 10:00 → 3 numéros distincts |
| `post_refus_sans_numero_et_sans_consommation` | US1-5, FR-002 | POST n° 1, POST en conflit → 409 sans `number` ; POST suivant → `number` = 2 |
| `get_consultation_avec_numeros` | US1-3, FR-003 | POST 14:00 puis 09:00 → GET : ordre 09:00, 14:00, numéros égaux à ceux des confirmations |
| `delete_annulation_acceptee_200` | US2-1, FR-006 | horloge 2027-01-14 16:00 ; 200, corps = réservation annulée avec son numéro |
| `delete_puis_consultation` | US2-2, FR-007 | 09:00 et 10:00, annuler 10:00 → GET : seule 09:00 |
| `delete_puis_rereservation_nouveau_numero` | US2-3, FR-001, FR-007 | annuler n° 1, re-POST même créneau → 201, numéro ≠ 1 |
| `delete_en_cours_creneau_partiel_reservable` | US2-4, cas limite | horloge 10:12 ; annuler 10:00–11:00 → 200 ; POST 10:30–11:00 → 201 |
| `delete_autre_salle_intacte` | US2-5 | annuler Atlas → GET Borée inchangé |
| `delete_numero_inconnu_404` | US3-1, FR-008, cas limites | `999`, `abc`, `0`, `007` (alors que 7 existe), `-1` → 404 `RESERVATION_NOT_FOUND`, même message ; GET inchangé |
| `delete_double_annulation_404` | US3-2 | 2ᵉ DELETE du même numéro → 404 |
| `delete_ancien_numero_ne_cible_pas_la_nouvelle` | Cas limite « jamais réattribué » | n° 1 annulé, même créneau re-réservé (n° 2) ; DELETE 1 → 404 ; GET : n° 2 présent |
| `delete_reservation_terminee_422` | US3-3, FR-008 | stockage pré-rempli (N8), horloge 11:20 → 422 `RESERVATION_ENDED` ; GET : toujours présente |
| `delete_fin_egale_moment_422` | US3-4 | stockage pré-rempli, horloge 11:00 → 422 `RESERVATION_ENDED` |
| `delete_sans_numero_400` | US3-5, FR-009 | `DELETE /reservations` et `DELETE /reservations/` → 400 `INVALID_REQUEST` ; GET inchangé |

### Correspondance avec les critères de succès

- **SC-001** : `us1_1`, `us1_3`, `post_confirmation_avec_numero_201`,
  `post_numeros_distincts_toutes_salles`, `get_consultation_avec_numeros`,
  `delete_puis_rereservation_nouveau_numero`, `delete_ancien_numero_ne_cible_pas_la_nouvelle`.
- **SC-002** : `us2_*`, `delete_annulation_acceptee_200`, `delete_puis_consultation`,
  `delete_en_cours_creneau_partiel_reservable`, `cl_creneau_en_cours_libere_reservable`.
- **SC-003** : `us3_*`, `cl_*` du domaine ; `delete_*_404`, `delete_*_422`, `delete_sans_numero_400`
  vérifient le `code` exact et l'absence de modification (GET après le refus).
- **SC-004** : suite de 001 adaptée (seul le numéro change).

## Project Structure

### Documentation (this feature)

```text
specs/002-booking-cancellation/
├── spec.md              # Spécification (entrée)
├── plan.md              # Ce fichier
├── research.md          # Phase 0 : décisions nouvelles (N1 à N8)
├── data-model.md        # Phase 1 : évolutions du modèle, validate_cancellation
├── quickstart.md        # Phase 1 : guide de validation
├── contracts/
│   └── openapi.yaml     # Phase 1 : contrat complet de l'API, v1.1.0
├── checklists/
│   └── requirements.md  # Checklist qualité de la spec
└── tasks.md             # Phase 2 (/speckit-tasks, non créé ici)
```

### Source Code (racine du dépôt)

```text
Cargo.toml               # workspace (inchangé)
backend/
├── Cargo.toml           # inchangé (aucune dépendance ajoutée)
├── README.md            # à compléter : annulation, lien vers specs/002
├── src/
│   ├── domain.rs        # + Reservation.number, param number, CancellationRefusal, validate_cancellation
│   ├── domain/tests.rs  # tests de 001 adaptés + tests de 002
│   ├── api.rs           # + Store, routes DELETE, ReservationDto.number, CancellationRefusal → HTTP
│   ├── rooms.rs         # inchangé
│   ├── lib.rs           # inchangé
│   └── main.rs          # AppState avec Store::default()
└── tests/
    └── api.rs           # app(now) adapté + tests de 002
```

**Structure Decision** : on reste dans les modules existants de `backend/` (`domain`, `api`). La
fonctionnalité ajoute une fonction et une énumération au domaine et un gestionnaire à l'API : un
nouveau module n'apporterait rien (principe I).

## Re-vérification de la Constitution Check (après la phase 1)

| Principe | Statut | Constat après conception |
|----------|--------|--------------------------|
| I. Simplicité | ✅ | Aucune dépendance ajoutée ; un champ, une énumération à 2 variantes, une fonction pure, une structure `Store` à 2 champs ; pas de type numéro dédié ni de trait. |
| II. Tests d'abord | ✅ | 13 nouveaux tests du domaine et 15 nouveaux tests d'intégration couvrent les 15 scénarios d'acceptation (US1-1 à US3-5) et tous les cas limites ; la suite de 001 est conservée et adaptée sans changement de résultat attendu. |
| III. Spec source de vérité | ✅ | Aucun comportement hors spec ; trois interprétations (FR-009 en REST, écritures non canoniques, remise à zéro au redémarrage) validées par le relecteur et consignées dans les Clarifications de la spec. |
| IV. Traçabilité | ✅ | Tests nommés et référencés ; contrat et data-model citent les FR de 002 ; commit Conventional Commits. |
| V. Exécutable partout | ✅ | `cargo test --locked` seul ; mémoire ; pas de port ; horloge fixée. |

**Résultat** : conforme. Aucune dérogation à justifier.

## Décisions prises

| # | Décision | Justification | Détail |
|---|----------|---------------|--------|
| D1 | Numéro = `u64` croissant depuis 1, jamais réutilisé | Lisible et ressaisissable ; prévisible accepté par la spec ; unicité par construction | N1 |
| D2 | Numéro en paramètre de `validate_booking` ; compteur `last_number` dans `Store` sous le même `Mutex` que les réservations | Domaine pur ; un refus ne consomme pas de numéro ; un seul verrou | N2 |
| D3 | `validate_cancellation` pure → `Result<usize, CancellationRefusal>` ; énumération distincte de `Refusal` | Même schéma que 001 ; deux ordres de priorité indépendants | N3 |
| D4 | `DELETE /reservations/{number}` → `200` + réservation annulée | Numéro seul (FR-004) ; confirmation détaillée (FR-006) | N4 |
| D5 | `404 RESERVATION_NOT_FOUND`, `422 RESERVATION_ENDED`, `400 INVALID_REQUEST` | Grille de 001 ; ne révèle pas si un numéro a existé | N5 |
| D6 | Écriture décimale canonique ; sinon « inconnue » ; absent/vide → 400 | Cas limite « mal recopié » ; FR-009 | N6 |
| D7 | Contrat 002 complet en v1.1.0, champ `number` requis | Ajout compatible ; un seul fichier de référence | N7 |
| D8 | Tests « réservation terminée » avec stockage pré-rempli | Horloge fixe par état ; pas d'état global | N8 |

## Complexity Tracking

Aucune violation de la constitution : section sans objet.
