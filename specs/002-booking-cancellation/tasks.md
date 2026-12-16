---

description: "Liste des tâches d'implémentation de l'annulation d'une réservation (002)"
---

# Tâches : Annulation d'une réservation

**Entrée** : documents de conception de `specs/002-booking-cancellation/`

**Prérequis** : [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/openapi.yaml](./contracts/openapi.yaml),
[quickstart.md](./quickstart.md)

**Tests** : OBLIGATOIRES (constitution, principe II, non négociable). Dans chaque phase, les
tâches de test précèdent les tâches d'implémentation, et une tâche explicite « Rouge : lancer
`cargo test` et constater l'échec » sépare les deux. Chaque test de la stratégie de test du plan
(13 nouveaux tests du domaine, 15 nouveaux tests d'intégration de l'API, adaptation de la suite
de 001) apparaît dans une tâche ; la correspondance scénario → test est donnée en
[annexe](#annexe--matrice-de-couverture).

**Traçabilité** (principe IV) : chaque tâche cite les exigences couvertes (FR-xxx de 002,
USx-n, cas limite « CL », SC-xxx) et le chemin exact des fichiers concernés. Les champs
contraints renvoient à leur définition canonique dans `data-model.md` (`Entité.champ`), sans la
recopier. Les références « FR-xxx de 001 » désignent la spec de 001.

**Organisation** : Setup → Fondations → une phase par user story dans l'ordre de priorité de
la spec (US1 P1, US2 P1, US3 P2) → Finition et vérification finale.

**Aucun code n'est écrit par cette étape** : ce fichier décrit le travail de
`/speckit-implement`.

## Format : `[ID] [P?] [Story] Description`

- **[P]** : parallélisable (fichier différent, aucune dépendance sur une tâche non terminée).
  Les tests du domaine partagent `backend/src/domain/tests.rs` et ceux de l'API
  `backend/tests/api.rs` : les tâches qui écrivent dans un même fichier sont séquentielles.
- **[Story]** : user story concernée (US1, US2, US3).
- **CL** : cas limite de la section « Edge Cases » de la spec 002, numérotés dans l'ordre de la
  spec (CL1 à CL9, voir l'annexe).

## Conventions de chemins

Paquet `backend/` du workspace Cargo (plan.md, « Project Structure ») ; toutes les commandes se
lancent depuis la racine du dépôt.

```text
backend/src/domain.rs  backend/src/domain/tests.rs  backend/src/api.rs  backend/src/main.rs
backend/tests/api.rs   backend/README.md
```

`backend/src/rooms.rs`, `backend/src/lib.rs`, `backend/Cargo.toml`, `Cargo.toml` et
`Cargo.lock` ne changent pas (plan.md, aucune dépendance ajoutée).

## Regroupement des tests de 002

Pour éviter toute ambiguïté avec les tests de 001, dont les noms portent les mêmes préfixes
(`us1_…`, `us2_…`) mais renvoient aux user stories de 001, **tous les nouveaux tests de 002**
sont placés dans un sous-module `mod f002` (avec `use super::*;`) : à la fin de
`backend/src/domain/tests.rs` pour le domaine, et à la fin de `backend/tests/api.rs` pour
l'API. Les fonctions d'aide propres à 002 (`delete`, `app_avec_store`, horloges ajoutées) sont
déclarées dans le sous-module de `backend/tests/api.rs`. Les tests de 001 adaptés (T003, T004,
T014) restent à leur place actuelle, hors du sous-module. Dans ce fichier, `f002::nom` désigne
le test `nom` du sous-module.

## Convention de l'étape Rouge

Une tâche « Rouge » consiste à lancer `cargo test --locked` et à constater que **les tests
listés échouent pour la raison attendue** (erreur de compilation due à une signature absente,
panique `not yet implemented`, champ JSON absent, statut HTTP ou variante inattendus), et que
les tests des phases précédentes restent verts. Les tests signalés « garde-fou » peuvent déjà
passer : ils protègent contre une régression ou une implémentation trop large. Un test qui
passe alors qu'il devait échouer doit être revu avant d'écrire le code.

---

## Phase 1 : Setup (état de référence)

**Objectif** : constater que la base de 001 est verte et garder la liste de ses tests pour
prouver SC-004 en fin de fonctionnalité. Aucune initialisation de projet n'est nécessaire :
le paquet `backend/` existe.

- [ ] T001 Depuis la racine, lancer `cargo test --locked`, `cargo fmt --check` et `cargo clippy --all-targets --locked -- -D warnings` sur l'état de départ (`backend/`) et constater qu'ils passent ; tout échec est traité avant de commencer (SC-004, principe II)
- [ ] T002 [P] Enregistrer la liste des tests existants de 001 (`cargo test --locked -- --list`, sortie gardée hors du dépôt, par exemple dans un répertoire temporaire) pour vérifier en T063 qu'aucun test de `backend/src/domain/tests.rs` ni de `backend/tests/api.rs` n'a été supprimé ou ignoré (SC-004, principe II)

**Point de contrôle** : base verte, liste de référence disponible.

---

## Phase 2 : Fondations (prérequis bloquants)

**Objectif** : introduire le numéro dans le modèle, le stockage `Store` et les squelettes de
l'annulation, en adaptant la suite de 001 **sans changer ses résultats attendus** (plan.md,
« Adaptation des tests existants de 001 »), afin que chaque story puisse écrire des tests qui
compilent et échouent.

**⚠️ CRITIQUE** : aucune tâche de user story ne commence avant la fin de cette phase.

### Adaptation des tests de 001 (écrite AVANT le code) ⚠️

- [ ] T003 Adapter les utilitaires et appels de `backend/src/domain/tests.rs` : la fonction d'aide `resa` reçoit un numéro (`data-model.md` `Reservation.number`) et le recopie dans la réservation ; chaque appel à `validate_booking` passe un numéro en dernier paramètre (data-model.md §2, `validate_booking(request, rooms, existing, now, number)`) et chaque `Ok(Reservation)` attendu porte ce même numéro ; aucune variante de `Refusal` ni aucun ordre attendu ne change (SC-004, plan.md D2)
- [ ] T004 [P] Adapter la fonction d'aide `app(now)` de `backend/tests/api.rs` pour construire `AppState { rooms, store: Mutex::new(Store::default()), now }` (import de `Store` depuis `api`) ; aucun autre test de 001 n'est modifié à cette étape (SC-004, research.md N2)
- [ ] T005 Rouge : lancer `cargo test --locked` et constater l'échec (compilation impossible : champ `Reservation.number`, paramètre `number` de `validate_booking` et type `Store` inexistants) — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

### Implémentation des fondations

- [ ] T006 Dans `backend/src/domain.rs`, ajouter le champ `pub number: u64` à `Reservation` (`data-model.md` `Reservation.number`) et le paramètre `number: u64` en dernière position de `validate_booking`, recopié tel quel dans `Ok(Reservation { number, … })` ; les sept règles de 001 et leur ordre (FR-007 de 001) ne changent pas ; `reservations_for_day` n'est pas modifiée (FR-001, FR-002, FR-003, data-model.md §2, plan.md D2)
- [ ] T007 Dans `backend/src/domain.rs`, ajouter l'énumération fermée `CancellationRefusal { UnknownReservation, ReservationEnded }`, variantes déclarées dans l'ordre de priorité de FR-008 et sans données portées (`data-model.md` `CancellationRefusal`), et le squelette `pub fn validate_cancellation(number: u64, existing: &[Reservation], now: NaiveDateTime) -> Result<usize, CancellationRefusal>` dont le corps est `todo!()` ; commentaires de documentation citant FR-005 et FR-008 (research.md N3, plan.md D3)
- [ ] T008 Dans `backend/src/api.rs`, ajouter `#[derive(Default)] pub struct Store` aux champs publics `reservations: Vec<Reservation>` et `last_number: u64` (`data-model.md` `Store.reservations`, `Store.last_number`) et remplacer `AppState.reservations` par `pub store: Mutex<Store>` ; les gestionnaires `POST` et `GET` lisent `store.reservations` sous ce verrou unique ; le gestionnaire `POST` passe `store.last_number + 1` à `validate_booking` **sans encore mettre à jour `last_number`** ni exposer le numéro dans `ReservationDto` (fait en T021–T022, US1) (research.md N2, plan.md D2)
- [ ] T009 Dans `backend/src/main.rs`, construire `AppState` avec `store: Mutex::new(Store::default())` à la place de `reservations` ; rien d'autre ne change (plan.md, « Architecture »)
- [ ] T010 Vert : lancer `cargo test --locked` et constater que toute la suite de 001 adaptée passe avec les mêmes résultats attendus (SC-004) — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

**Point de contrôle** : le modèle porte le numéro, le stockage est un `Store` sous un seul
verrou, `validate_cancellation` existe en squelette ; la suite de 001 est verte.

---

## Phase 3 : User Story 1 — Recevoir et retrouver le numéro de sa réservation (Priorité : P1) 🎯 MVP

**Objectif** : chaque réservation acceptée reçoit un numéro unique (toutes salles confondues),
indiqué dans la confirmation et dans la consultation ; un refus n'attribue ni n'indique aucun
numéro.

**Test indépendant** : salle Atlas libre ; réserver Atlas le 2027-01-15 de 10:00 à 11:00 puis de
14:00 à 15:00 → deux `201` avec des `number` différents ; `GET
/rooms/Atlas/reservations?date=2027-01-15` affiche chaque réservation avec le numéro reçu.

### Tests du domaine de la User Story 1 (écrits AVANT l'implémentation) ⚠️

Ces trois tests sont des **garde-fous** au niveau du domaine : le recopiage du numéro est en
place depuis T006 ; ils fixent le comportement attendu de FR-001 à FR-003 dans le domaine.

- [ ] T011 [US1] Créer le sous-module `mod f002` (avec `use super::*;`) à la fin de `backend/src/domain/tests.rs`, puis y ajouter `f002::us1_1_confirmation_porte_le_numero` dans `backend/src/domain/tests.rs` : Atlas 2027-01-15 10:00–11:00, 5 participants, `number` = 1, horloge par défaut → `Ok(Reservation { number: 1, … })` reprenant salle, date, horaires et participants (US1-1, FR-001, FR-002)
- [ ] T012 [US1] Ajouter `f002::us1_5_refus_sans_numero` dans `backend/src/domain/tests.rs` : réservation existante Atlas 10:00–11:00 ; même créneau demandé avec `number` = 2 → `Err(Refusal::SlotAlreadyBooked)`, `Refusal` ne portant aucun numéro (US1-5, FR-002, CL9)
- [ ] T013 [US1] Ajouter `f002::us1_3_consultation_avec_numeros` dans `backend/src/domain/tests.rs` : existants n° 1 Atlas 14:00–15:00 puis n° 2 Atlas 09:00–10:00 → `reservations_for_day` renvoie `[n° 2 09:00, n° 1 14:00]`, chacun avec heure de début, heure de fin, participants et numéro (US1-3, FR-003)

### Tests d'API de la User Story 1 (écrits AVANT l'implémentation) ⚠️

- [ ] T014 [P] [US1] Adapter `post_reservation_acceptee_201` dans `backend/tests/api.rs` : le corps attendu contient en plus `"number": 1` (premier numéro d'un serveur neuf) ; les cinq autres champs et leurs formats sont inchangés (US1-1, FR-002, SC-004, `data-model.md` `Reservation.number`)
- [ ] T015 [US1] Créer le sous-module `mod f002` (avec `use super::*;`) à la fin de `backend/tests/api.rs`, puis y ajouter `f002::post_confirmation_avec_numero_201` dans `backend/tests/api.rs` : `POST /rooms/Atlas/reservations` 2027-01-15 10:00–11:00, 5 participants → `201`, `number` entier ≥ 1 en plus des champs de 001 (US1-1, FR-002, contracts/openapi.yaml schéma `Reservation`)
- [ ] T016 [US1] Ajouter `f002::post_numeros_distincts_toutes_salles` dans `backend/tests/api.rs` : POST Atlas 10:00–11:00, Atlas 14:00–15:00, Borée 10:00–11:00 le 2027-01-15 → trois `201` et trois numéros deux à deux distincts (US1-2, US1-4, FR-001)
- [ ] T017 [US1] Ajouter `f002::post_refus_sans_numero_et_sans_consommation` dans `backend/tests/api.rs` : POST Atlas 10:00–11:00 → `number` = 1 ; même POST → `409 SLOT_ALREADY_BOOKED`, corps sans champ `number` ; POST Atlas 14:00–15:00 → `number` = 2 (aucun numéro consommé par le refus) (US1-5, FR-002, CL9, `data-model.md` `Store.last_number`)
- [ ] T018 [US1] Ajouter `f002::get_consultation_avec_numeros` dans `backend/tests/api.rs` : POST Atlas 14:00–15:00 puis 09:00–10:00, numéros relevés dans les confirmations ; `GET /rooms/Atlas/reservations?date=2027-01-15` → `200`, ordre 09:00 puis 14:00, chaque élément avec `start`, `end`, `participants` et le `number` de sa confirmation (US1-3, FR-003)
- [ ] T019 [US1] Rouge : lancer `cargo test --locked` et constater l'échec de T014 à T018 (champ `number` absent du JSON ; numéros non distincts faute d'incrément) ; T011 à T013 (garde-fous) et la suite de 001 restent verts — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

### Implémentation de la User Story 1

- [ ] T020 [US1] Dans `backend/src/api.rs`, ajouter le champ `number: u64` à `ReservationDto` (`data-model.md` `Reservation.number` ; contracts/openapi.yaml, `number` requis dans `Reservation`) et le recopier dans `From<&Reservation>` ; il apparaît ainsi dans la réponse `201` du POST et dans chaque élément de la consultation (FR-002, FR-003, research.md N7)
- [ ] T021 [US1] Dans `backend/src/api.rs`, gestionnaire `POST` : sous le même verrou que la décision, **seulement en cas d'acceptation**, enregistrer la réservation dans `store.reservations` et poser `store.last_number = number` ; un refus ne modifie ni les réservations ni `store.last_number` (FR-001, FR-002, `data-model.md` `Store.last_number`, research.md N1, N2)
- [ ] T022 [US1] Vert : lancer `cargo test --locked` et constater que T011 à T018 et toute la suite de 001 passent — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

**Point de contrôle** : US1 fonctionne seule (MVP) : chaque confirmation et chaque consultation
indique le numéro ; les refus n'en consomment pas.

---

## Phase 4 : User Story 2 — Annuler une réservation à partir de son numéro (Priorité : P1)

**Objectif** : `DELETE /reservations/{number}` annule une réservation existante non terminée,
renvoie la réservation annulée, la retire de la consultation et libère immédiatement son
créneau.

**Test indépendant** : réserver Atlas le 2027-01-15 de 10:00 à 11:00, l'annuler avec son
numéro → `200` ; la consultation d'Atlas pour le 2027-01-15 ne la montre plus ; un nouveau POST
10:00–11:00 est accepté.

**Dépendances** : les tests d'API relèvent les numéros dans les confirmations du POST (US1).

### Tests du domaine de la User Story 2 (écrits AVANT l'implémentation) ⚠️

- [ ] T023 [US2] Ajouter `f002::us2_1_annulation_avant_le_debut` dans `backend/src/domain/tests.rs` : now 2027-01-14 16:00 ; existant n° 1 Atlas 2027-01-15 10:00–11:00, 5 participants ; `validate_cancellation(1, …)` → `Ok(0)` (US2-1, FR-005)
- [ ] T024 [US2] Ajouter `f002::us2_2_annulation_cible_la_seule_reservation_designee` dans `backend/src/domain/tests.rs` : existants n° 1 Atlas 09:00–10:00 et n° 2 Atlas 10:00–11:00 ; annuler 2 → `Ok(1)` (US2-2, CL7)
- [ ] T025 [US2] Ajouter `f002::us2_4_annulation_en_cours` dans `backend/src/domain/tests.rs` : now 2027-01-15 10:12 ; existant n° 1 Atlas 10:00–11:00 ; annuler 1 → `Ok(0)` (US2-4, FR-005, CL1)
- [ ] T026 [US2] Ajouter `f002::us2_5_autre_salle_non_concernee` dans `backend/src/domain/tests.rs` : existants n° 1 Atlas et n° 2 Borée 2027-01-15 10:00–11:00 ; annuler 1 → `Ok(0)` (position de la réservation d'Atlas uniquement) (US2-5)
- [ ] T027 [US2] Ajouter `f002::cl_creneau_en_cours_libere_reservable` dans `backend/src/domain/tests.rs` : now 2027-01-15 10:12, aucune réservation existante (la réservation 10:00–11:00 a été retirée) ; `validate_booking` Atlas 10:00–11:00, 10:00–10:30 et 10:30–11:00 → `Ok` pour chacune ; **garde-fou** (règles de 001, FR-006 de 001) (CL1, FR-007)

### Tests d'API de la User Story 2 (écrits AVANT l'implémentation) ⚠️

- [ ] T028 [P] [US2] Dans le sous-module `f002` de `backend/tests/api.rs`, ajouter la fonction d'aide `delete(app, uri)` (requête `DELETE` sans corps, via `lire`) et une horloge fixée au 2027-01-14 16:00, puis le test `f002::delete_annulation_acceptee_200` : POST Atlas 2027-01-15 10:00–11:00, 5 participants → numéro n ; `DELETE /reservations/{n}` → `200`, corps = réservation annulée (`number` n, `room`, `date`, `start`, `end`, `participants`) (US2-1, FR-004, FR-006, FR-010, contracts/openapi.yaml `DELETE /reservations/{number}`)
- [ ] T029 [US2] Ajouter `f002::delete_puis_consultation` dans `backend/tests/api.rs` : POST Atlas 09:00–10:00 et 10:00–11:00 ; DELETE de celle de 10:00 → `200` ; GET Atlas 2027-01-15 → seule la réservation 09:00–10:00 (US2-2, FR-007, CL7)
- [ ] T030 [US2] Ajouter `f002::delete_puis_rereservation_nouveau_numero` dans `backend/tests/api.rs` : POST Atlas 10:00–11:00 → n° 1 ; DELETE 1 → `200` ; même POST → `201` avec un `number` différent de 1 (US2-3, FR-001, FR-007, CL6)
- [ ] T031 [US2] Ajouter `f002::delete_en_cours_creneau_partiel_reservable` dans `backend/tests/api.rs` : horloge `horloge_10h12` ; POST Atlas 10:00–11:00 ; DELETE → `200` ; POST Atlas 10:30–11:00 → `201` (US2-4, FR-005, FR-007, CL1)
- [ ] T032 [US2] Ajouter `f002::delete_autre_salle_intacte` dans `backend/tests/api.rs` : POST Atlas et Borée 2027-01-15 10:00–11:00 ; DELETE de celle d'Atlas → `200` ; GET Borée 2027-01-15 → sa réservation est inchangée (même numéro, mêmes champs) (US2-5)
- [ ] T033 [US2] Rouge : lancer `cargo test --locked` et constater l'échec de T023 à T026 (panique `not yet implemented` du squelette de T007) et de T028 à T032 (route `DELETE` absente : statut 404/405 au lieu de 200) ; T027 (garde-fou) et les phases précédentes restent vertes — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

### Implémentation de la User Story 2

- [ ] T034 [US2] Dans `backend/src/domain.rs`, implémenter dans `validate_cancellation` la recherche de la réservation dont `number` est égal au numéro demandé (`data-model.md` `Reservation.number`) et renvoyer `Ok(position)` ; la branche « aucune réservation trouvée » reste `todo!()` en attendant la règle 1 de US3 (T051), et la règle 2 « non terminée » n'est pas encore évaluée (T051) (FR-004, FR-005, data-model.md §2)
- [ ] T035 [US2] Dans `backend/src/api.rs`, ajouter le gestionnaire `cancel_reservation` et la route `DELETE /reservations/{number}` : lecture du segment par `u64::from_str` puis vérification que l'écriture décimale de la valeur est identique au segment (data-model.md §3, research.md N6) ; lecture de `(state.now)()` une seule fois ; sous le verrou de `store`, appel de `validate_cancellation(n, &store.reservations, now)` ; si `Ok(position)`, `store.reservations.remove(position)` et réponse `200` avec le `ReservationDto` de la réservation retirée ; `store.last_number` n'est jamais décrémenté ; segment non canonique et `Err(_)` restent `todo!()` en attendant T052–T053 (FR-004, FR-006, FR-007, FR-010, `data-model.md` `Store.reservations`, `Store.last_number`, plan.md D4)
- [ ] T036 [US2] Vert : lancer `cargo test --locked` et constater que T023 à T032 et toutes les phases précédentes passent — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

**Point de contrôle** : US1 et US2 fonctionnent : une réservation non terminée désignée par son
numéro est annulée, confirmée, retirée et son créneau est libéré.

---

## Phase 5 : User Story 3 — Refus des annulations impossibles (Priorité : P2)

**Objectif** : une annulation lisible impossible est refusée avec **un seul** motif, le premier
applicable dans l'ordre de FR-008 (`RESERVATION_NOT_FOUND` > `RESERVATION_ENDED`), sans rien
modifier ; une demande sans numéro est rejetée en `400 INVALID_REQUEST` avant tout motif
(FR-009).

**Test indépendant** : `DELETE /reservations/999` → `404 RESERVATION_NOT_FOUND` ; une
réservation 10:00–11:00 avec horloge à 11:20 → `422 RESERVATION_ENDED` ; la consultation est
inchangée après chaque refus.

**Dépendances** : la partie domaine (T037–T041, T051) ne dépend que des Fondations et de T034 ;
l'API dépend de US2 (gestionnaire `DELETE`) et de US1 (numéros des confirmations).

### Tests du domaine de la User Story 3 (écrits AVANT l'implémentation) ⚠️

Chaque test compare la variante **exacte** de `CancellationRefusal` (SC-003).

- [ ] T037 [US3] Ajouter `f002::us3_1_numero_inconnu` dans `backend/src/domain/tests.rs` : existant n° 1 ; `validate_cancellation(999, …)` → `Err(CancellationRefusal::UnknownReservation)` (US3-1, FR-008 règle 1, CL4, CL8)
- [ ] T038 [US3] Ajouter `f002::us3_3_reservation_terminee` dans `backend/src/domain/tests.rs` : now 2027-01-15 11:20 ; existant n° 1 Atlas 10:00–11:00 → `Err(CancellationRefusal::ReservationEnded)` (US3-3, FR-008 règle 2, CL2)
- [ ] T039 [US3] Ajouter `f002::us3_4_fin_egale_au_moment_de_la_demande` dans `backend/src/domain/tests.rs` : now 2027-01-15 11:00 ; existant n° 1 Atlas 10:00–11:00 → `Err(CancellationRefusal::ReservationEnded)` (US3-4, FR-005, CL2)
- [ ] T040 [US3] Ajouter `f002::cl_reservation_d_un_jour_precedent_terminee` dans `backend/src/domain/tests.rs` : now 2027-01-15 09:00 ; existant n° 1 Atlas 2027-01-14 14:00–15:00 → `Err(CancellationRefusal::ReservationEnded)` (CL2, FR-005)
- [ ] T041 [US3] Ajouter `f002::cl_aucune_reservation_numero_inconnu` dans `backend/src/domain/tests.rs` : `existing` vide ; annuler 1 → `Err(CancellationRefusal::UnknownReservation)` (CL4, CL8 : la règle 1 ne dépend pas de `now`)

### Tests d'API de la User Story 3 (écrits AVANT l'implémentation) ⚠️

Chaque test vérifie le statut, le `code` exact, un `message` non vide en français, et, par un
GET après le refus, que les réservations sont inchangées (SC-003).

- [ ] T042 [P] [US3] Dans le sous-module `f002` de `backend/tests/api.rs`, ajouter la fonction d'aide `app_avec_store(now, store: Store)` qui construit le routeur avec un `Store` pré-rempli (champs publics `data-model.md` `Store.reservations`, `Store.last_number`, cohérents : numéros présents `≤ last_number`) et les horloges fixées au 2027-01-15 11:20 et 11:00 (research.md N8, plan.md D8)
- [ ] T043 [US3] Ajouter `f002::delete_numero_inconnu_404` dans `backend/tests/api.rs` : créer 7 réservations par POST (numéros 1 à 7) ; `DELETE /reservations/999`, `/abc`, `/0`, `/007`, `/-1` → chacun `404 RESERVATION_NOT_FOUND`, avec un message identique dans tous les cas ; `007` n'annule pas la réservation 7 ; GET : les 7 réservations sont toujours présentes (US3-1, FR-008, CL4, data-model.md §3)
- [ ] T044 [US3] Ajouter `f002::delete_double_annulation_404` dans `backend/tests/api.rs` : POST → n ; DELETE n → `200` ; second DELETE n → `404 RESERVATION_NOT_FOUND`, même message que pour un numéro jamais attribué (US3-2, CL3, CL4)
- [ ] T045 [US3] Ajouter `f002::delete_ancien_numero_ne_cible_pas_la_nouvelle` dans `backend/tests/api.rs` : POST Atlas 10:00–11:00 → n° 1 ; DELETE 1 ; même POST → n° 2 ; DELETE 1 → `404 RESERVATION_NOT_FOUND` ; GET : la réservation n° 2 est présente (CL6, FR-001)
- [ ] T046 [US3] Ajouter `f002::delete_reservation_terminee_422` dans `backend/tests/api.rs` : `app_avec_store` avec n° 1 Atlas 2027-01-15 10:00–11:00 et horloge 11:20 ; DELETE 1 → `422 RESERVATION_ENDED` ; GET Atlas 2027-01-15 : la réservation est toujours présente (US3-3, FR-008, CL2)
- [ ] T047 [US3] Ajouter `f002::delete_fin_egale_moment_422` dans `backend/tests/api.rs` : même stockage pré-rempli, horloge 11:00 ; DELETE 1 → `422 RESERVATION_ENDED` (US3-4, FR-005, CL2)
- [ ] T048 [US3] Ajouter `f002::delete_sans_numero_400` dans `backend/tests/api.rs` : après un POST, `DELETE /reservations` et `DELETE /reservations/` → chacun `400 INVALID_REQUEST` ; GET : réservation inchangée (US3-5, FR-009, CL5)
- [ ] T049 [US3] Rouge : lancer `cargo test --locked` et constater l'échec de T037 et T041 (panique `not yet implemented` de la branche laissée par T034), de T038 à T040 (`Ok` au lieu de `ReservationEnded`), de T043 à T047 (panique `not yet implemented` ou `200` au lieu du refus) et de T048 (statut 404/405 au lieu de 400) ; les phases précédentes restent vertes — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

### Implémentation de la User Story 3

- [ ] T050 [P] [US3] Dans `backend/src/api.rs`, ajouter la correspondance `From<CancellationRefusal> for ApiError` : `UnknownReservation` → `404 RESERVATION_NOT_FOUND`, `ReservationEnded` → `422 RESERVATION_ENDED`, corps `{code, message}` avec message français ; le message de `RESERVATION_NOT_FOUND` est unique et ne révèle pas si le numéro a existé (`data-model.md` `CancellationRefusal`, research.md N5, contracts/openapi.yaml, FR-008, CL4)
- [ ] T051 [US3] Dans `backend/src/domain.rs`, compléter `validate_cancellation` dans l'ordre de FR-008 : règle 1, aucune réservation de ce numéro → `Err(UnknownReservation)` (remplace le `todo!()` de T034) ; règle 2, évaluée seulement ensuite, `date.and_time(end) > now` sinon `Err(ReservationEnded)` (fin égale au moment de la demande = passée) ; puis `Ok(position)` (FR-005, FR-008, data-model.md §2)
- [ ] T052 [US3] Dans `backend/src/api.rs`, compléter `cancel_reservation` : segment non canonique ou hors `u64` → `404 RESERVATION_NOT_FOUND` directement, sans appeler le domaine ; `Err(refus)` → `ApiError::from(refus)` ; aucun refus ne modifie `store` (remplace les `todo!()` de T035) (FR-008, data-model.md §3, research.md N6)
- [ ] T053 [US3] Dans `backend/src/api.rs`, déclarer explicitement pour la méthode `DELETE` les routes `/reservations` et `/reservations/`, qui renvoient `400 INVALID_REQUEST` via `ApiError::invalid_request` avec un message français, avant tout motif de FR-008 et sans toucher à `store` (FR-009, research.md N6, plan.md « Points à remonter » n° 1)
- [ ] T054 [US3] Vert : lancer `cargo test --locked` et constater que T037 à T048 et toutes les phases précédentes passent — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

**Point de contrôle** : les trois user stories fonctionnent et sont testées ; chaque refus
d'annulation renvoie un seul motif, le prioritaire, et ne modifie rien.

---

## Phase 6 : Finition et vérification finale

**Objectif** : documentation à jour, suite verte, code propre, couverture de la spec prouvée,
guide rapide déroulé.

- [ ] T055 [P] Mettre à jour `backend/README.md` : numéro de réservation dans la confirmation et la consultation, endpoint `DELETE /reservations/{number}` avec ses codes (`RESERVATION_NOT_FOUND`, `RESERVATION_ENDED`, `INVALID_REQUEST`), lien vers `specs/002-booking-cancellation/` et vers le contrat v1.1.0 ; la commande unique `cargo test --locked` reste documentée (principe V, plan.md « Effet sur la documentation de 001 », research.md N7)
- [ ] T056 [P] Relire `backend/src/domain.rs` et `backend/src/api.rs` : chaque élément ajouté (champ `number`, `Store`, `CancellationRefusal`, `validate_cancellation`, `cancel_reservation`, routes `DELETE`) porte un commentaire de documentation citant son exigence (FR-xxx de 002, research.md Nx), sans abstraction hors plan (pas de type numéro dédié, pas de trait, pas de `GET /reservations/{number}`) (principes I et IV)
- [ ] T057 Comparer l'implémentation à `specs/002-booking-cancellation/contracts/openapi.yaml` : chemins et méthodes, statuts (`200`, `201`, `400`, `404`, `409`, `422`), `number` requis dans `Reservation`, codes d'erreur et forme `{code, message}` ; tout écart est corrigé dans le code, ou signalé si le contrat semble faux (principe III), dans `backend/src/api.rs`
- [ ] T058 Lancer `cargo test --locked` depuis la racine : tous les tests passent ; vérifier par `cargo test --locked -- --list` la présence des 13 nouveaux tests du domaine (sous-module `f002` de `backend/src/domain/tests.rs`) et des 15 nouveaux tests d'API (sous-module `f002` de `backend/tests/api.rs`) nommés dans plan.md, tous listés sous le chemin `f002::`, et l'absence de tout `#[ignore]` (principe II)
- [ ] T059 Lancer `cargo clippy --all-targets --locked -- -D warnings` depuis la racine : aucun avertissement (corrections dans `backend/src/` ou `backend/tests/`)
- [ ] T060 Lancer `cargo fmt --check` depuis la racine : aucun écart (sinon `cargo fmt`, puis relancer T058)
- [ ] T061 Vérifier la couverture à l'aide de l'[annexe](#annexe--matrice-de-couverture) : chacun des 15 scénarios d'acceptation (US1-1 à US3-5) et chacun des 9 cas limites (CL1 à CL9) a au moins un test présent et vert dans `backend/src/domain/tests.rs` ou `backend/tests/api.rs` ; SC-001 à SC-004 sont couverts par les tests listés dans plan.md, « Correspondance avec les critères de succès »
- [ ] T062 Dérouler `specs/002-booking-cancellation/quickstart.md` : §1 (commandes de T058 à T060) puis §2, serveur lancé par `TZ=Europe/Paris cargo run` et requêtes `curl` dans l'ordre du guide ; constater chaque résultat attendu (numéros 1, 2 puis 3 après le refus, ordre de consultation, `200` à l'annulation, `404` ×3 avec le même message, `400` sans numéro), puis arrêter le serveur ; tout écart est corrigé dans `backend/src/` ou signalé
- [ ] T063 Vérifier les invariants de livraison : `git diff origin/main -- Cargo.toml Cargo.lock backend/Cargo.toml backend/src/rooms.rs backend/src/lib.rs` est vide (aucune dépendance ajoutée, plan.md) et chaque test de la liste de référence de T002 existe toujours (SC-004)

**Point de contrôle** : fonctionnalité 002 prête pour la revue (principes II, III, IV, V
vérifiés).

---

## Dépendances et ordre d'exécution

### Dépendances entre phases

- **Setup (phase 1)** : aucune dépendance.
- **Fondations (phase 2)** : dépend du Setup ; **bloque toutes les user stories**.
- **US1 (phase 3)** : dépend des Fondations.
- **US2 (phase 4)** : le domaine (T023–T027, T034) ne dépend que des Fondations ; l'API dépend
  de US1 (les tests relèvent les numéros dans les confirmations du POST, T020–T021).
- **US3 (phase 5)** : le domaine (T037–T041, T051) dépend des Fondations et de T034 (recherche
  par numéro) ; l'API dépend de US2 (gestionnaire `DELETE` de T035) et de US1.
- **Finition (phase 6)** : dépend de toutes les stories.

### Ordre au sein d'une story

1. Tests du domaine et tests d'API (deux fichiers distincts : en parallèle).
2. Étape Rouge : `cargo test --locked`, échec constaté pour la raison attendue.
3. Implémentation du domaine et de l'API (`backend/src/domain.rs` et `backend/src/api.rs`).
4. Étape Verte : `cargo test --locked`, succès constaté.

### Opportunités de parallélisme

- Setup : T002 en parallèle de T001.
- Fondations : T003 (`backend/src/domain/tests.rs`) ∥ T004 (`backend/tests/api.rs`) ; T008
  et T009 attendent T006–T007 (signatures du domaine).
- US1 : T011–T013 ∥ T014–T018 (deux fichiers de test) ; T020–T021 sont dans le même fichier.
- US2 : T023–T027 ∥ T028–T032 ; T034 (domaine) peut être écrite avant T035 (API).
- US3 : T037–T041 ∥ T042–T048 ; T050 (`backend/src/api.rs`) ∥ T051 (`backend/src/domain.rs`).
- Finition : T055 et T056 en parallèle, avant les vérifications T057–T063.

---

## Exemples d'exécution parallèle

### User Story 1

```text
Agent A : T011 → T012 → T013           (backend/src/domain/tests.rs)
Agent B : T014 → T015 → T016 → T017 → T018   (backend/tests/api.rs)
Puis    : T019 (Rouge) → T020 → T021 → T022 (Vert)
```

### User Story 2

```text
Agent A : T023 → T024 → T025 → T026 → T027   (backend/src/domain/tests.rs)
Agent B : T028 → T029 → T030 → T031 → T032   (backend/tests/api.rs)
Puis    : T033 (Rouge) → T034 → T035 → T036 (Vert)
```

### User Story 3

```text
Agent A : T037 → T038 → T039 → T040 → T041   (backend/src/domain/tests.rs)
Agent B : T042 → T043 → … → T048              (backend/tests/api.rs)
Puis    : T049 (Rouge) → [T050 ∥ T051] → T052 → T053 → T054 (Vert)
```

---

## Stratégie d'implémentation

### MVP d'abord (US1)

1. Phases 1 et 2 : base verte, numéro et `Store` en place, suite de 001 adaptée et verte.
2. Phase 3 (US1) : chaque réservation acceptée reçoit et affiche son numéro.
3. **S'arrêter et valider** : US1 seule, via son test indépendant ; SC-004 vérifié.

### Livraison incrémentale

1. US1 → numéros visibles (prérequis de l'annulation).
2. US2 → annulation nominale : l'essentiel de la valeur.
3. US3 → refus explicites et demande sans numéro.
4. Finition → documentation, CI, couverture, quickstart.

Chaque phase se termine par une étape Verte ; un commit Conventional Commits en français par
étape Rouge ou Verte est recommandé, en citant les tâches et exigences (par exemple
`test(002): tests d'annulation acceptée (T023-T032, US2)`).

---

## Annexe : matrice de couverture

### Scénarios d'acceptation

| Scénario | Tests du domaine | Tests d'API |
|----------|------------------|-------------|
| US1-1 | T011 `f002::us1_1_confirmation_porte_le_numero` | T014 `post_reservation_acceptee_201` (adapté), T015 `f002::post_confirmation_avec_numero_201` |
| US1-2 | — | T016 `f002::post_numeros_distincts_toutes_salles` |
| US1-3 | T013 `f002::us1_3_consultation_avec_numeros` | T018 `f002::get_consultation_avec_numeros` |
| US1-4 | — | T016 `f002::post_numeros_distincts_toutes_salles` |
| US1-5 | T012 `f002::us1_5_refus_sans_numero` | T017 `f002::post_refus_sans_numero_et_sans_consommation` |
| US2-1 | T023 `f002::us2_1_annulation_avant_le_debut` | T028 `f002::delete_annulation_acceptee_200` |
| US2-2 | T024 `f002::us2_2_annulation_cible_la_seule_reservation_designee` | T029 `f002::delete_puis_consultation` |
| US2-3 | — | T030 `f002::delete_puis_rereservation_nouveau_numero` |
| US2-4 | T025 `f002::us2_4_annulation_en_cours` | T031 `f002::delete_en_cours_creneau_partiel_reservable` |
| US2-5 | T026 `f002::us2_5_autre_salle_non_concernee` | T032 `f002::delete_autre_salle_intacte` |
| US3-1 | T037 `f002::us3_1_numero_inconnu` | T043 `f002::delete_numero_inconnu_404` |
| US3-2 | — | T044 `f002::delete_double_annulation_404` |
| US3-3 | T038 `f002::us3_3_reservation_terminee` | T046 `f002::delete_reservation_terminee_422` |
| US3-4 | T039 `f002::us3_4_fin_egale_au_moment_de_la_demande` | T047 `f002::delete_fin_egale_moment_422` |
| US3-5 | — (rejet à la frontière API) | T048 `f002::delete_sans_numero_400` |

### Cas limites (spec, « Edge Cases », dans l'ordre)

| CL | Cas limite | Tests |
|----|------------|-------|
| CL1 | Réservation en cours annulable ; créneau (entier ou partiel) de nouveau réservable | T025, T027, T031 |
| CL2 | Fin égale ou antérieure au moment de la demande, ou jour précédent → « réservation terminée », toujours visible | T038, T039, T040, T046, T047 |
| CL3 | Double annulation → « réservation inconnue » | T044 |
| CL4 | Numéro jamais attribué, mal recopié ou annulé → « réservation inconnue », sans révéler s'il a existé | T037, T041, T043, T044 |
| CL5 | Demande sans numéro → demande illisible | T048 |
| CL6 | Numéro jamais réattribué | T030, T045 |
| CL7 | Annulation d'une réservation adjacente : seule la réservation désignée est retirée | T024, T029 |
| CL8 | Ordre des motifs : « inconnue » avant « terminée » | T037, T041 (règle 1 indépendante de `now`) ; aucun conflit testable, une réservation inconnue n'ayant pas de fin (plan.md) |
| CL9 | Les refus de réservation ne produisent aucun numéro | T012, T017 |

### Critères de succès

| SC | Tâches |
|----|--------|
| SC-001 | T011, T013, T015, T016, T018, T030, T045 |
| SC-002 | T023–T027, T028, T029, T031 |
| SC-003 | T037–T041, T043, T044, T046–T048 |
| SC-004 | T003, T004, T010, T014, T022, T063 |
