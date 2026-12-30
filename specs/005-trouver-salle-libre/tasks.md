---

description: "Liste des tâches d'implémentation de la recherche d'une salle libre (005)"
---

# Tâches : Trouver une salle libre

**Entrée** : documents de conception de `specs/005-trouver-salle-libre/`

**Prérequis** : [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/api-changes.md](./contracts/api-changes.md),
[contracts/ui.md](./contracts/ui.md), [quickstart.md](./quickstart.md)

**Tests** : OBLIGATOIRES (constitution, principe II). Les tests précèdent le code, et une tâche
« Rouge : lancer les tests et constater l'échec » les sépare. Chaque test de la stratégie de test du
plan est repris dans une tâche ; ceux qui s'y ajoutent sont signalés « (complément) ».

**Traçabilité** (principe IV) : sans autre précision, FR-xxx, USx-n et SC-xxx désignent la spec de
005 ; CL1 à CL13 désignent ses cas limites dans l'ordre de la spec (voir l'[annexe](#annexe--matrice-de-couverture)) ;
Q1 à Q4 les points du plan ; S1 à S7 les décisions de research.md. Les champs contraints renvoient à
`data-model.md` (`Entité.champ`), les textes affichés à `contracts/ui.md`.

**Aucun code n'est écrit à cette étape.**

## Format : `[ID] [P?] [Story] Description`

- **[P]** : parallélisable (fichier différent, aucune dépendance sur une tâche non terminée).
- **[Story]** : user story concernée (US1 à US3).

## Conventions

- Commandes lancées depuis la racine du dépôt. Aucune dépendance n'est ajoutée ; `check.sh`,
  `Cargo.lock`, `frontend/package.json` et `frontend/package-lock.json` ne changent pas.
- **Regroupement des tests** : `mod f005` (avec `use super::*;`) à la fin de
  `backend/src/domain/tests.rs` et de `backend/tests/api.rs` ; bloc de premier niveau
  `describe("f005 — <fichier>", …)` dans chaque fichier de test du front-end. Le nom de chaque test
  commence par sa référence. Les aides partagées de `App.test.tsx` restent hors des blocs `describe`.
- **Tests de 001 à 003** : aucune assertion n'est modifiée (SC-006). Seule exception : la fausse
  `Api` (`fakeApi`) de `frontend/src/App.test.tsx` reçoit `searchRooms`.
- **Données de test** : Atlas (8) puis Borée (4) ; horloge du 2027-01-01 08:00 côté back-end, date du
  jour `2027-01-15` côté front-end, sauf mention contraire. Aucun réseau ni port.
- **Étape Rouge** : l'échec doit avoir la cause annoncée ; un test qui passe déjà est revu, sauf s'il
  est signalé « garde-fou ». Commandes : `cargo test --locked --lib f005`,
  `cargo test --locked --test api f005`, `(cd frontend && npx vitest run -t f005)`. L'état rouge
  n'est jamais fusionné.
- **État durable** : chaque phase consigne dans `specs/005-trouver-salle-libre/verification/` ses
  échecs constatés, son essai réel et ses décisions. Les postes suivants ne lisent que le dépôt.

## La branche reste utilisable à chaque point de contrôle

Chaque phase est fusionnée dans `feature/005-trouver-salle-libre` à son point de contrôle :
`./check.sh` est vert, l'application démarre et répond, et aucun `todo!()`, `unimplemented!()`,
`panic!` de remplacement ni `throw` « pas implémenté » n'existe.

| Après la phase | Ce qui fonctionne | Pas encore livré |
|----------------|-------------------|------------------|
| 2 | `GET /available-rooms` complet, messages d'absence de salle compris | l'interface, inchangée, ne montre pas de recherche |
| 3 (US1) | rechercher ; absence de salle, refus et panne de la recherche affichés | réservation directe : un texte sous la liste l'annonce et renvoie vers « Nouvelle réservation » |
| 4 (US2) | réserver une salle proposée ; refus et panne affichés | rien |
| 5 (US3) | idem, scénarios d'explication vérifiés de bout en bout | rien |

- **API** : l'opération est livrée en entier dans la phase 2. Si un gestionnaire provisoire devenait
  nécessaire, il renverrait `501` avec un corps `{code, message}`.
- **Interface** : `reduceApp` traite tout événement de son type sans exception, et `createHttpApi` ne
  rejette jamais sa promesse.

---

## Phase 1 : Setup (état de référence)

**Objectif** : constater que la base est verte et conserver la liste de ses tests.

- [X] T001 Lancer `./check.sh` sur la branche de la fonctionnalité à jour et constater qu'il passe ; traiter tout échec avant de commencer (constitution, principes II et V)
- [X] T002 Enregistrer la liste triée des tests existants dans `specs/005-trouver-salle-libre/verification/tests-reference-backend.txt` (`cargo test --locked -- --list 2>/dev/null | grep ': test$' | LC_ALL=C sort`) et `specs/005-trouver-salle-libre/verification/tests-reference-frontend.txt` (`cd frontend && npx vitest list | LC_ALL=C sort`), sans ligne d'en-tête : T057 les compare à l'état final (SC-006, principe II). À la rédaction de ce fichier : 85 tests back-end, 52 tests front-end

**Point de contrôle** : base verte, listes de référence versionnées.

---

## Phase 2 : Fondations — API de recherche complète

**Objectif** : livrer `GET /available-rooms` en entier (FR-001 à FR-005), prérequis de toutes les
stories.

**⚠️ CRITIQUE** : aucune tâche de user story ne commence avant la fin de cette phase.

### Contrat (première tâche de l'implémentation)

- [X] T003 Mettre `contracts/openapi.yaml` en version `1.3.0` selon `specs/005-trouver-salle-libre/contracts/api-changes.md` : `info.version`, entrée d'historique, texte ajouté à « Erreurs », opération `GET /available-rooms`, schéma `AvailableRooms`, description de `InvalidRequest` ; rien d'autre ne change ; valider avec `openapi-spec-validator contracts/openapi.yaml`, hors `./check.sh` (FR-001 à FR-005, CLAUDE.md « Contrat d'API »)

### Domaine : tests

- [X] T004 Créer `mod f005` dans `backend/src/domain/tests.rs` et y tester les salles proposées par `find_available_rooms` : 3 participants → Borée, Atlas ; 5 → Atlas ; 4 → Borée, Atlas ; 8 → Atlas (US1-1 à US1-3, FR-002, FR-003) ; avec Borée prise 10:00–11:00, recherches 10:30–11:30, 09:30–11:30 et 10:00–10:30 → Atlas seule (US1-4, CL1) ; 11:00–12:00 et 09:00–10:00 → Borée, Atlas (US1-5) ; réservation à une autre date ou d'une autre salle → sans effet (CL2)
- [X] T005 Dans `mod f005` de `backend/src/domain/tests.rs`, tester l'ordre : liste de salles non triée → capacité croissante ; capacités égales → ordre de la liste conservé (FR-003)
- [X] T006 Dans `mod f005` de `backend/src/domain/tests.rs`, tester l'absence de salle : 9 participants → `NoRoomLargeEnough { largest_capacity: 8 }`, sans réservation puis avec toutes les salles prises (US3-1, CL3) ; 5 participants avec Atlas prise → `AllLargeEnoughBooked` (US3-2, FR-005)
- [X] T007 Dans `mod f005` de `backend/src/domain/tests.rs`, tester les refus : chacun des quatre motifs seul, puis chaque paire voisine dans l'ordre de FR-004, dont 14:00–13:00 pour 0 participant → `InvalidSlot` (CL4, CL5) ; créneau passé et 9 participants → `SlotInPast` (CL4) ; à 10:12, 09:00–10:00 → `SlotInPast` et 10:00–10:30 → Borée, Atlas pour 3 participants (US3-5) ; fin égale à `now` → `SlotInPast`
- [X] T008 Dans `mod f005` de `backend/src/domain/tests.rs`, tester l'équivalence de FR-002 et SC-002 : sur une grille de créneaux (alignés ou non, inversés, passés) et de participants (de -1 à 9), avec des réservations dans les deux salles, l'ensemble des salles proposées est exactement celui des salles pour lesquelles `validate_booking` accepte la même demande ; vérifier aussi que la grille produit au moins un cas à 0, 1 et 2 salles, pour que le test ne soit pas vide de sens
- [X] T009 Rouge : lancer `cargo test --locked --lib f005` et constater l'échec : erreurs de compilation dues uniquement à `find_available_rooms`, `RoomSearch` et `RoomSearchOutcome`, absents de `backend/src/domain.rs` (FR-002 à FR-005)

### Domaine : implémentation

- [X] T010 Écrire dans `backend/src/domain.rs` `RoomSearch`, `RoomSearchOutcome` et la fonction pure `find_available_rooms`, selon l'algorithme de data-model.md §1 : `validate_booking` appelée **sans la modifier** pour chaque salle, tri stable. Champs : data-model.md `RoomSearch.date`, `RoomSearch.start`, `RoomSearch.end`, `RoomSearch.participants` ; variantes data-model.md `RoomSearchOutcome.Available`, `RoomSearchOutcome.NoRoomLargeEnough.largest_capacity`, `RoomSearchOutcome.AllLargeEnoughBooked`. Constater `cargo test --locked --lib` vert (FR-002 à FR-005, S2)

### API : tests

- [X] T011 Créer `mod f005` dans `backend/tests/api.rs` et y tester les réponses `200` : 3 participants → corps exact `{"rooms":[Borée, Atlas]}`, sans clé `message` (US1-1, FR-003) ; 9 participants → `rooms` vide et message exact de data-model.md §2 ; 5 participants avec Atlas prise → `rooms` vide et second message exact (US3-1, US3-2, FR-005)
- [X] T012 Dans `mod f005` de `backend/tests/api.rs`, tester chacun des quatre refus → `422`, code et message existants (FR-004, US3-3 à US3-5) ; participants `0`, `-3` et `2.5` → `422 INVALID_PARTICIPANTS` (S3) ; créneau passé et 9 participants → `422 SLOT_IN_PAST` (CL4)
- [X] T013 Dans `mod f005` de `backend/tests/api.rs`, tester les demandes illisibles → `400 INVALID_REQUEST` et message exact du champ : chacun des quatre paramètres absent, vide puis mal formé (dont participants `abc`) ; tous absents → message de la date ; plusieurs défauts → le premier dans l'ordre date, début, fin, participants ; paramètre illisible et créneau invalide à la fois → `400` (FR-004, US3-6). (complément) `participants=1&participants=5` → dernière valeur retenue (Q4)
- [X] T014 Dans `mod f005` de `backend/tests/api.rs`, tester : réservation de Borée puis annulation → Borée de nouveau proposée (US1-6) ; recherche répétée → même réponse, et la réservation suivante porte le numéro attendu, donc la recherche n'a rien enregistré ni consommé (FR-001, CL6) ; salles proposées = salles dont le `POST` identique répond `201`, sur plusieurs recherches (SC-002)
- [X] T015 Rouge : lancer `cargo test --locked --test api f005` et constater l'échec : `404` à corps vide au lieu de `200`, `422` ou `400`, car la route n'existe pas (FR-001, FR-004)

### API : implémentation

- [X] T016 Dans `backend/src/api.rs`, extraire de `parse_booking` la lecture commune de la date et des deux heures, sans changement de comportement (mêmes messages, même ordre) ; constater que les tests existants de `backend/tests/api.rs` restent verts (FR-004, SC-006)
- [X] T017 Dans `backend/src/api.rs`, ajouter `AvailableRoomsDto` (data-model.md `AvailableRoomsDto.rooms`, `AvailableRoomsDto.message`), le gestionnaire `search_available_rooms` et la route `GET /available-rooms` : lecture par `Query<HashMap<String, String>>` et participants lus comme un nombre JSON puis `participants_to_i64` (S3), horloge lue une fois, verrou pris par `lock_store`, refus convertis par `Refusal` → `ApiError`, messages de data-model.md §2 (FR-001 à FR-005, S1, S4). Constater `cargo test --locked` vert

### Documentation et clôture

- [X] T018 [P] Mettre à jour la version du contrat (`1.3.0`) dans `CLAUDE.md` (section Structure, avec l'ajout de `GET /available-rooms` pour 005), `README.md`, `backend/README.md` et `frontend/README.md`, et décrire `GET /available-rooms` dans les points d'accès de `backend/README.md` : paramètres, résultat vide avec message, refus (FR-001, FR-004, FR-005)
- [X] T019 Essai réel de l'API : lancer `TZ=Europe/Paris cargo run`, dérouler les 12 commandes de `specs/005-trouver-salle-libre/quickstart.md` §2 en direct (`B=http://127.0.0.1:3000`), relancer la commande 6 après chaque refus, puis arrêter l'API (FR-001 à FR-005)
- [X] T020 Lancer `./check.sh`, puis consigner Rouge (T009, T015), essai réel (T019) et décisions dans `specs/005-trouver-salle-libre/verification/phase-2-fondations.md` (principes II et V)

**Point de contrôle** : API complète et utilisable seule ; l'interface n'a pas changé. Fusion.

---

## Phase 3 : User Story 1 — Voir les salles libres et assez grandes (P1) 🎯 MVP

**Objectif** : la zone de recherche affiche les salles fournies par le système. L'absence de salle,
les refus et les pannes de la recherche s'affichent dès cette phase, pour ne pas laisser l'écran muet
(plan.md, « Ordre de réalisation »).

**Test indépendant** : Borée réservée le 2027-01-15 de 10:00 à 11:00, recherche pour 3 participants :
de 10:30 à 11:30, Atlas seule ; de 11:00 à 12:00, Borée puis Atlas.

### Tests

- [X] T021 [P] [US1] Créer `describe("f005 — api")` dans `frontend/src/api.test.ts` pour `searchRooms` : un `GET` sur `/api/available-rooms` avec les quatre paramètres encodés, participants convertis en texte ; valeurs vides transmises telles quelles (FR-012) ; résultat conforme → `ok` ; liste vide avec `message` → `ok` ; liste vide sans `message` → `unreachable` (FR-005, SC-005) ; `422` → `refused`, message intact ; aucun résultat après 10 s → `unreachable`, réponse tardive ignorée (FR-012, CL9)
- [X] T022 [P] [US1] Créer `describe("f005 — messages")` dans `frontend/src/messages.test.ts` : texte exact de la recherche injoignable (contracts/ui.md §2, FR-012)
- [X] T023 [P] [US1] Créer `frontend/src/search.test.ts` avec `describe("f005 — search")` : état initial — date du jour, autres critères vides, ni résultat, ni message, ni demande (US1-7), vérifié par `toMatchObject` car T041 ajoute un champ ; une transition par ligne de data-model.md §3 pour `searchFieldChanged` (résultat et message retirés), `searchSubmitted` (messages des deux zones effacés, résultat retiré), `searchSucceeded`, `searchRefused` et `searchUnreachable` (critères conservés, aucun résultat) (FR-007, FR-010 à FR-012, Q1)
- [X] T024 [US1] Dans `frontend/src/search.test.ts`, tester les règles croisées : `searchFieldChanged` et `searchSubmitted` ignorés si l'une des deux zones est occupée ; `bookSubmitted`, `cancelRequested` et `cancelConfirmed` ignorés pendant une recherche ; `search.message` effacé quand une demande part de la vue de la journée ; `bookAccepted` et `cancelAccepted` retirent le résultat et gardent les critères ; `roomSelected` et `dateSelected` laissent `search` inchangé, message compris ; tout autre événement de 003 donne le même `screen` que `reduce` (FR-006, FR-010, FR-012, CL8, CL9, Q1)
- [X] T025 [US1] Dans `frontend/src/App.test.tsx`, ajouter à `fakeApi` un paramètre facultatif pour `searchRooms` (injoignable par défaut) et l'espion correspondant, sans toucher aux assertions de 003 ; créer `describe("f005 — App")` et y tester l'ouverture : zone présente, date du jour, heures et participants vides, ni résultat, ni `alert`, ni message d'absence de salle, aucun appel à `searchRooms` (US1-7, FR-006) ; zone absente tant que les salles ne sont pas chargées ou sont injoignables (Q2)
- [X] T026 [US1] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester une recherche : un seul appel avec les critères exacts ; rappel de la date, du créneau et des participants ; salles avec nom et capacité dans l'ordre fourni, y compris un ordre volontairement non trié (US1-1, FR-007) ; « Recherche en cours… » et tous les contrôles des deux zones désactivés pendant la demande, y compris ceux d'un panneau d'annulation ouvert, où `Échap` est sans effet (FR-012, Q3)
- [X] T027 [US1] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester le retrait des salles : critère modifié → retirées ; salle ou date de la vue changée → conservées ; réservation, puis annulation, acceptée dans la vue → retirées, critères conservés (US2-4, FR-010, CL8)
- [X] T028 [US1] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester une recherche sans salle : message du système tel quel en `status`, rappel des critères présent, saisie conservée (US3-1, FR-005, FR-007) ; une recherche refusée : motif tel quel en `alert`, aucune salle, saisie conservée (US3-3, FR-011) ; une recherche injoignable : message de contracts/ui.md §2 en `alert`, saisie conservée, puis nouvelle recherche réussie sans recharger (US3-8, FR-012)
- [X] T029 [US1] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester que chaque contrôle de la recherche est un élément natif trouvé par son libellé visible (contracts/ui.md §1), et que chaque liste d'heures compte 49 options, « non choisi » compris (FR-006, FR-012)
- [X] T030 [US1] Rouge : lancer `(cd frontend && npx vitest run -t f005)` et constater l'échec : `searchRooms` et le texte d'indisponibilité absents, module `search.ts` introuvable, zone de recherche introuvable dans `App`. Garde-fou admis : zone absente quand les salles ne sont pas chargées (FR-006, FR-007)

### Implémentation

- [X] T031 [P] [US1] Dans `frontend/src/api.ts`, ajouter le type `AvailableRooms` et `Api.searchRooms` à `createHttpApi` : `URLSearchParams`, délai et classement des réponses existants ; data-model.md `AvailableRooms.rooms`, `AvailableRooms.message` (FR-005, FR-012, S4)
- [X] T032 [P] [US1] Dans `frontend/src/messages.ts`, ajouter le texte de la recherche injoignable (contracts/ui.md §2, FR-012)
- [X] T033 [US1] Exporter `requestDay` dans `frontend/src/state.ts`, sans autre changement, et créer `frontend/src/search.ts` : `AppState`, `SearchState` (data-model.md `SearchState.form`, `SearchState.result`, `SearchState.pending`, `SearchState.message`), état initial, `isBusy` et `reduceApp` pur, qui délègue à `reduce` et applique les règles croisées de data-model.md §3, pour les événements de la recherche seulement ; ceux de la réservation d'une salle proposée arrivent avec T041 (FR-006, FR-010 à FR-012, S5)
- [X] T034 [US1] Dans `frontend/src/components.tsx`, ajouter `RoomSearch` selon contracts/ui.md §1 et §2, sans bouton « Réserver », sans validation, tri ni filtre ; sous une liste non vide, un texte sans rôle indique que la réservation directe arrive dans une prochaine version et renvoie vers « Nouvelle réservation » (retiré par T042) ; réutiliser `HOUR_OPTIONS` ; ajouter à `CancelConfirmation` la propriété `disabled`, qui désactive ses boutons et `Échap` (FR-006, FR-007, FR-011, FR-012, Q3, S7)
- [X] T035 [US1] Dans `frontend/src/App.tsx`, remplacer `reduce` par `reduceApp`, calculer `busy` pour les deux zones, afficher `RoomSearch` après la vue de la journée quand les salles sont chargées, et ajouter l'effet de recherche sur le modèle des effets existants (un seul appel, participants convertis par `toParticipants`) ; dans `frontend/src/styles.css`, deux colonnes sur écran large, une seule sinon (FR-006, FR-012, Q2). Constater `(cd frontend && npx vitest run)` vert, tests de 003 compris (SC-006)
- [X] T036 [US1] Essai réel : lancer l'API et le serveur Vite, dérouler `specs/005-trouver-salle-libre/quickstart.md` §2 à travers le proxy (page en `200` avec `<div id="root">`, 12 commandes, commande 6 après chaque refus), arrêter les processus ; lancer `./check.sh` ; consigner Rouge, essai et décisions dans `specs/005-trouver-salle-libre/verification/phase-3-us1.md` (FR-001 à FR-007, SC-004)

**Point de contrôle** : la recherche est utilisable ; on réserve par « Nouvelle réservation ». Fusion.

---

## Phase 4 : User Story 2 — Réserver directement une salle proposée (P1)

**Objectif** : un bouton « Réserver » par salle proposée, sans ressaisie, avec toutes ses suites.

**Test indépendant** : rechercher le 2027-01-15 de 10:00 à 11:00 pour 3 participants, réserver Borée :
confirmation avec numéro, et la vue montre Borée ce jour-là avec la réservation.

### Tests

- [X] T037 [P] [US2] Dans `describe("f005 — messages")` de `frontend/src/messages.test.ts`, tester le texte exact de la réservation injoignable, avec la salle et la date (contracts/ui.md §2, FR-012, CL10)
- [X] T038 [P] [US2] Dans `describe("f005 — search")` de `frontend/src/search.test.ts`, tester une transition par ligne restante de data-model.md §3 : `foundRoomSubmitted` (demande enregistrée, messages des deux zones effacés ; ignoré si l'une des zones est occupée ou si la salle n'est pas dans le résultat) ; `foundRoomAccepted` (recherche vidée sauf la date, vue sur la salle et la date réservées, journée redemandée même si elles étaient déjà affichées, confirmation, panneau d'annulation fermé, saisie de la journée intacte) ; `foundRoomRefused` et `foundRoomUnreachable` (critères, résultat et journée inchangés) ; actions de 003 ignorées pendant cette demande ; confirmation retirée par `searchFieldChanged`, alors qu'un autre message de la vue de la journée est conservé (FR-008 à FR-012, US2-2, US2-3, Q1, Q3)
- [X] T039 [US2] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester : « Réserver la salle Borée » → un seul appel `book`, avec Borée et les critères exacts, sans confirmation, `searchRooms` non rappelé (US2-1, FR-008, SC-003) ; depuis Atlas le 2027-01-20 avec une saisie en cours, après acceptation : confirmation avec numéro, vue sur Borée le 2027-01-15 avec la réservation, recherche vidée sauf la date, saisie de la journée intacte (US2-2, US2-3, FR-009) ; recherche relancée → Atlas seule, confirmation disparue (US2-5, FR-012) ; critère modifié → plus aucun bouton « Réserver la salle … » (US2-4) ; pendant la demande, « Réservation en cours… » sur le seul bouton choisi et contrôles des deux zones désactivés, un second clic n'envoie rien (FR-012) ; refus → motif en `alert` dans la zone de recherche, liste et saisie en place (US3-7, FR-011) ; injoignable → message de contracts/ui.md §2 avec la salle et la date (CL10)
- [X] T040 [US2] Rouge : lancer `(cd frontend && npx vitest run -t f005)` et constater l'échec des seuls tests T037 à T039 : texte absent, événements `foundRoom…` sans effet, bouton « Réserver la salle Borée » introuvable (FR-008, FR-009). Garde-fou admis : absence de bouton après modification d'un critère

### Implémentation

- [X] T041 [US2] Dans `frontend/src/messages.ts`, ajouter le texte de la réservation injoignable ; dans `frontend/src/search.ts`, compléter les types et `reduceApp` avec `foundRoomSubmitted`, `foundRoomAccepted`, `foundRoomRefused` et `foundRoomUnreachable` ; data-model.md `SearchState.bookedNumber`, `SearchState.pending` et `SearchState.message` (variantes `book`) (FR-008 à FR-012, S5, S6)
- [X] T042 [US2] Dans `frontend/src/components.tsx`, ajouter à chaque ligne de `RoomSearch` le bouton « Réserver » (nom accessible et libellé en cours de contracts/ui.md §1), afficher le message de réservation injoignable et retirer le texte « prochaine version » de T034 (FR-008, FR-011, FR-012, S7)
- [X] T043 [US2] Dans `frontend/src/App.tsx`, ajouter l'effet de réservation d'une salle proposée : un seul `api.book(salle, critères)` par demande, critères lus dans `search.form`, résultat traduit en événement (FR-008, FR-009, FR-012). Constater `(cd frontend && npx vitest run)` vert
- [X] T044 [US2] Essai réel : lancer l'API et le serveur Vite, dérouler `specs/005-trouver-salle-libre/quickstart.md` §2 à travers le proxy, puis réserver une seconde fois Borée sur le même créneau (`409 SLOT_ALREADY_BOOKED`) et vérifier que l'API répond toujours ; arrêter les processus ; lancer `./check.sh` ; consigner Rouge, essai et décisions dans `specs/005-trouver-salle-libre/verification/phase-4-us2.md` (US2-1, US2-5, US3-7)

**Point de contrôle** : besoin complet, de la recherche à la réservation. Fusion.

---

## Phase 5 : User Story 3 — Comprendre une absence de salle ou un échec (P2)

**Objectif** : prouver de bout en bout les scénarios d'explication et les cas limites restants.

**Test indépendant** : 9 participants → aucune salle assez grande, la plus grande accueille 8 ; Atlas
réservée de 10:00 à 11:00, recherche pour 5 → salles assez grandes déjà réservées.

Le code correspondant est livré avec ses propres tests dans les phases 2 à 4 (T006, T011 à T013,
T021 à T028, T037 à T039). Les tests ci-dessous vérifient des enchaînements complets et doivent donc
passer d'emblée. L'étape Rouge (T050) prouve qu'ils savent échouer, en neutralisant provisoirement le
code visé, sans jamais committer cette neutralisation. Si un test échoue d'emblée, il révèle un
défaut : l'échec est consigné, puis corrigé par T051.

### Tests

- [X] T045 [US3] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester à la suite les deux absences de salle : message « aucune salle assez grande », puis, critères modifiés, message « déjà réservées » ; les deux textes sont affichés tels quels en `status`, jamais ensemble ni en `alert`, saisie conservée (US3-1, US3-2, FR-005, SC-005)
- [X] T046 [US3] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester chaque refus de recherche : créneau invalide, participants invalides (`0`), créneau passé, heure de début non choisie (`""` transmis), et horaires non alignés renvoyés malgré tout ; à chaque fois un appel part, le motif du système est affiché tel quel, aucune salle n'est affichée, la saisie est conservée et la recherche peut être relancée (US3-3 à US3-6, CL4, CL5, FR-011)
- [X] T047 [US3] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester la réservation refusée puis réussie : « créneau déjà réservé » pour Borée → liste, critères et vue inchangés, puis « Réserver la salle Atlas » aboutit et le refus disparaît (US3-7) ; même déroulement avec « créneau dans le passé » (CL7)
- [X] T048 [US3] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, avec `createHttpApi`, un `fetch` simulé et des minuteurs simulés : réservation d'une salle proposée sans réponse pendant 10 s → message « n'a pas pu être confirmée » avec la salle et la date, encore affiché après un changement de salle dans la vue, réponse tardive ignorée (CL10, Q1) ; recherche sans réponse pendant 10 s → message d'indisponibilité, contrôles réactivés, réponse tardive ignorée (US3-8, CL9)
- [X] T049 [US3] Dans `describe("f005 — App")` de `frontend/src/App.test.tsx`, tester une réservation acceptée dont la journée ne peut pas être relue : la confirmation avec le numéro et « La vue de la journée n'a pas pu être mise à jour… » sont affichés ensemble (CL11, FR-009)
- [X] T050 [US3] Rouge : lancer `(cd frontend && npx vitest run -t f005)`, puis neutraliser localement, un point à la fois, et constater l'échec attendu avant de rétablir : affichage du `message` d'un résultat vide (T045) et affichage d'un refus (T046) dans `frontend/src/components.tsx` ; conservation du résultat dans `foundRoomRefused` (T047) et relecture `afterAction` dans `foundRoomAccepted` (T049) dans `frontend/src/search.ts` ; délai de 10 s dans `frontend/src/api.ts` (T048). Terminer par `git diff --exit-code -- frontend/src/components.tsx frontend/src/search.ts frontend/src/api.ts`, qui doit ne rien montrer (principe II, FR-005, FR-009, FR-011, FR-012)

### Implémentation

- [X] T051 [US3] Corriger dans `frontend/src/search.ts`, `frontend/src/components.tsx` ou `frontend/src/App.tsx` tout défaut révélé par T045 à T049, sans changer la spec ni affaiblir un test ; s'il n'y en a pas, le consigner (FR-005, FR-009, FR-011, FR-012)
- [X] T052 [US3] Essai réel : lancer l'API et le serveur Vite, dérouler les commandes 3 et 7 à 12 de `specs/005-trouver-salle-libre/quickstart.md` §2 à travers le proxy, réserver Atlas puis rechercher ce créneau pour 5 (message « déjà réservées ») ; arrêter l'API seule et constater que `/api/available-rooms` répond en `5xx`, donc « injoignable » pour l'interface ; la relancer et refaire la recherche ; arrêter les processus ; lancer `./check.sh` ; consigner Rouge, essai et décisions dans `specs/005-trouver-salle-libre/verification/phase-5-us3.md` (US3-1 à US3-6, US3-8)

**Point de contrôle** : toutes les stories sont vérifiées. Fusion.

---

## Phase 6 : Finition et vérification finale

- [X] T053 [P] Mettre à jour `frontend/README.md` : renvoi vers `specs/005-trouver-salle-libre/` et commande `npx vitest run -t f005` ; ajouter à `CLAUDE.md` (section Vérifications) la même commande ciblée et `cargo test --locked f005` (principe V)
- [X] T054 [P] Vérifier l'absence d'échafaudage : aucun `todo!`, `unimplemented!`, `throw new Error` ni « prochaine version » dans `backend/src/` et `frontend/src/` ; aucun test ignoré (`#[ignore]`, `.skip`, `.only`, `.todo`) dans `backend/` et `frontend/src/` (principe II)
- [X] T055 Contrôler la [matrice de couverture](#annexe--matrice-de-couverture) : pour chaque scénario et chaque cas limite, retrouver le test nommé dans `cargo test --locked f005 -- --list` ou `npx vitest list -t f005`, et noter son nom dans `specs/005-trouver-salle-libre/verification/rapport.md` ; toute ligne sans test est complétée avant de continuer (principe II, SC-002, SC-005)
- [X] T056 Vérifier que `contracts/openapi.yaml`, `backend/src/api.rs`, `frontend/src/api.ts` et `specs/005-trouver-salle-libre/contracts/` concordent (chemin, paramètres, champs, messages) ; revalider le contrat avec `openapi-spec-validator` (FR-001 à FR-005, principe III)
- [X] T057 Vérifier SC-006 : régénérer les deux listes de T002 et constater avec `LC_ALL=C comm -23 <référence> <nouvelle liste>` qu'aucun test n'a disparu ; constater par `git diff "$(git merge-base origin/main HEAD)" -- backend/tests/api.rs backend/src/domain/tests.rs frontend/src/` qu'aucune assertion de 001 à 003 n'a changé dans les fichiers de test (seule `fakeApi` a changé)
- [X] T058 Essai réel complet : dérouler `specs/005-trouver-salle-libre/quickstart.md` §1 et §2 (API et serveur Vite lancés, requêtes invalides comprises, API toujours joignable après chaque refus), refaire à travers le proxy une réservation, une consultation et une annulation de 001 à 003, puis arrêter tous les processus (SC-004, SC-006)
- [X] T059 Lancer `./check.sh` et constater qu'il passe, puis terminer `specs/005-trouver-salle-libre/verification/rapport.md` : résultats de T054 à T058, choix Q1 à Q4 appliqués, et parcours du relecteur à faire avant la livraison (quickstart.md §3, 14 étapes, dont SC-001 au clavier et chronométré), signalé comme **non réalisé par l'agent** (principes III à V)

**Point de contrôle** : fonctionnalité prête pour le parcours du relecteur, puis la livraison vers
`main` par l'humain.

---

## Phase 7 : Intégration de `main` avant la livraison (004 livrée)

**Objectif** : la recherche et la modification d'une réservation fonctionnent ensemble.

- [X] T060 Fusionner `origin/main` dans la branche en gardant 004 et 005 ; `contracts/openapi.yaml` et les documents qui le citent en version `1.4.0`, entrée de 005 à la suite de celle de 004 ; constater qu'aucun test des deux branches n'a disparu (SC-006, `CLAUDE.md`)
- [X] T061 Répercuter dans `spec.md` (FR-010, cas limites, SC-006), `data-model.md` et `contracts/ui.md` la clarification du 2026-12-29 : une modification acceptée retire les salles proposées (FR-010, principe III)
- [X] T062 Dans `mod f005` de `backend/tests/api.rs`, tester qu'une modification acceptée libère l'ancien créneau et occupe le nouveau dans la recherche (FR-002 ; garde-fou, vert dès l'écriture)
- [X] T063 Dans `frontend/src/search.test.ts` et `frontend/src/App.test.tsx`, tester : `modifyAccepted` retire les salles et garde les critères (FR-010) ; modification refusée ou injoignable → salles conservées (CL12) ; modification ouverte abandonnée si la vue change, conservée sinon (CL13) ; actions de modification ignorées pendant une demande de la recherche et `search.message` effacé à l'enregistrement (FR-012, Q1)
- [X] T064 Rouge : lancer `(cd frontend && npx vitest run -t f005)` et constater l'échec des tests de T063, sauf les garde-fous (FR-010, FR-012)
- [X] T065 Dans `frontend/src/search.ts`, traiter `modifyAccepted`, `modifyRequested`, `modifyAbandoned`, `modifySubmitted` et fermer la modification dans `foundRoomAccepted` selon `data-model.md` §3 ; constater le vert (FR-010, FR-012)
- [X] T066 Lancer `./check.sh`, dérouler l'essai réel de 004 et de 005 (`quickstart.md` §2 de chacune), arrêter les processus et consigner les résultats dans `specs/005-trouver-salle-libre/verification/phase-7-integration.md` (SC-006, principes II et V)

---

## Dépendances et ordre d'exécution

- **Phase 1** → **phase 2** → **phase 3 (US1)** → **phase 4 (US2)** → **phase 5 (US3)** → **phase 6** → **phase 7**.
- **US2 dépend de US1** : le bouton « Réserver » appartient au résultat de la recherche.
- **US3 dépend de US1 et US2** : elle vérifie les refus et pannes des deux actions.
- Dans chaque cycle : tests, Rouge, implémentation, essai réel, `./check.sh`. La phase 2 contient deux
  cycles, domaine (T004 à T010) puis API (T011 à T017).

### Parallélisme

| Phase | Tâches en parallèle |
|-------|---------------------|
| 2 | T018 (documentation), dès T003 terminée, avec toute tâche de code |
| 3 (US1) | T021 `api.test.ts`, T022 `messages.test.ts`, T023 `search.test.ts` ; puis T031 `api.ts`, T032 `messages.ts` |
| 4 (US2) | T037 `messages.test.ts`, T038 `search.test.ts` |
| 5 (US3) | aucune : un seul fichier de test |
| 6 | T053 (documentation), T054 (recherche) |

---

## Stratégie d'implémentation

- **MVP** : phases 1 à 3. L'utilisateur sait quelles salles sont libres et réserve par le formulaire
  existant.
- **Livraison incrémentale** : une phase par PR vers `feature/005-trouver-salle-libre` ; la livraison
  vers `main` se fait en une fois, après la phase 6 et le parcours du relecteur.
- **Conflit possible avec 004** (survenu, traité en phase 7) : si 004 est livrée avant avec un changement de contrat, fusionner
  `main` dans la branche avant la livraison, prendre la version suivante de celle de `main` et ajouter
  l'entrée à la suite de l'historique (`CLAUDE.md`), y compris dans les fichiers de T018.

---

## Annexe : matrice de couverture

### Scénarios d'acceptation

| Scénario | Tests (tâches) |
|----------|----------------|
| US1-1 | T004, T011, T026 |
| US1-2, US1-3, US1-4, US1-5 | T004 |
| US1-6 | T014 |
| US1-7 | T023, T025 |
| US2-1 | T039 |
| US2-2, US2-3 | T038, T039 |
| US2-4 | T023, T027, T039 |
| US2-5 | T039 (interface), T004 (salle prise non proposée) |
| US3-1 | T006, T011, T028, T045 |
| US3-2 | T006, T011, T045 |
| US3-3 | T007, T012, T028, T046 |
| US3-4 | T007, T012, T046 |
| US3-5 | T007, T012, T046 |
| US3-6 | T013, T046 |
| US3-7 | T038, T039, T047 |
| US3-8 | T021, T023, T028, T048 |

### Cas limites (dans l'ordre de la spec)

| # | Cas limite | Tests (tâches) |
|---|------------|----------------|
| CL1 | Chevauchement partiel, englobant ou inclus | T004 |
| CL2 | Autre date ou autre salle : sans effet | T004 |
| CL3 | Trop de participants et salles prises : « aucune assez grande » l'emporte | T006 |
| CL4 | Plusieurs motifs : un seul ; un refus l'emporte sur l'absence de salle | T007, T012, T046 |
| CL5 | Horaires non alignés | T007, T012, T046 |
| CL6 | Recherche répétée : même résultat, rien n'est bloqué | T014 |
| CL7 | Créneau devenu passé avant la réservation | T047 |
| CL8 | Réservation ou annulation acceptée dans la vue : salles retirées | T024, T027 |
| CL9 | Critères non modifiables pendant la recherche, réponse tardive ignorée | T021, T024, T026, T048 |
| CL10 | Réservation sans réponse : « non confirmée » | T037, T038, T039, T048 |
| CL11 | Réservation acceptée, journée non relue | T049 |
| CL12 | Modification refusée, sans réponse ou abandonnée : salles conservées | T063 |
| CL13 | Modification ouverte quand une salle proposée est réservée | T063 |

### Exigences et points du plan

| Élément | Tâches |
|---------|--------|
| FR-001 | T003, T014, T017 |
| FR-002 | T004, T008, T010, T062 |
| FR-003 | T004, T005, T010, T011 |
| FR-004 | T007, T012, T013, T016, T017 |
| FR-005 | T006, T011, T021, T028, T045 |
| FR-006 | T024, T025, T029, T033 à T035 |
| FR-007 | T026, T028, T034 |
| FR-008, FR-009 | T038, T039, T041 à T043, T049 |
| FR-010 | T023, T024, T027, T033, T062 à T065 |
| FR-011 | T028, T038, T039, T046, T047 |
| FR-012 | T021 à T024, T026, T028, T029, T037 à T039, T048 |
| Q1 (messages entre zones) | T023, T024, T038, T048 |
| Q2 (zone absente sans salles) | T025, T035 |
| Q3 (panneau d'annulation) | T026, T034, T038 |
| Q4 (paramètre répété) | T013 |

### Critères de succès

| Critère | Vérification |
|---------|--------------|
| SC-001 | parcours du relecteur (quickstart.md §3, étape 14), consigné comme à faire dans T059 |
| SC-002 | T008, T014 |
| SC-003 | T039 |
| SC-004 | T036, T058 |
| SC-005 | T021, T028, T045, T046, T048 |
| SC-006 | T002, T016, T035, T057 |
