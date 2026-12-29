---

description: "Liste des tâches d'implémentation de la modification d'une réservation (004)"
---

# Tâches : Modification d'une réservation

**Entrée** : documents de conception de `specs/004-modifier-reservation/`

**Prérequis** : [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/api-changes.md](./contracts/api-changes.md),
[contracts/ui.md](./contracts/ui.md), [quickstart.md](./quickstart.md)

**Tests** : OBLIGATOIRES (constitution, principe II). Dans chaque user story, les tests précèdent
l'implémentation et une tâche « Rouge » les sépare. Chaque test de la stratégie du plan est repris ;
les tests ajoutés ici sont signalés « (complément) ». La correspondance scénario → test est en
[annexe](#annexe--matrice-de-couverture).

**Traçabilité** (principe IV) : chaque tâche cite ses exigences et ses fichiers. Sauf mention
contraire, FR, US et SC désignent la spec de 004, M1 à M7 les décisions de `research.md`, P1 à P5 les
points de `plan.md`, CL1 à CL14 les cas limites de la spec dans l'ordre (voir l'annexe). Les champs
contraints renvoient à `data-model.md` (`Entité.champ`), les textes à `contracts/`, sans les recopier.

**Aucun code n'est écrit par cette étape** : ce fichier décrit le travail de `/speckit-implement`.

## Format : `[ID] [P?] [Story] Description`

- **[P]** : parallélisable (fichier différent, aucune dépendance sur une tâche non terminée). Les
  tâches qui écrivent dans un même fichier sont séquentielles.
- **[Story]** : user story concernée (US1 à US3).

## Règles communes

**Commandes** : lancées depuis la racine du dépôt.

**Regroupement des tests** (pour les distinguer de ceux de 001, 002 et 003) :

- back-end : un sous-module `mod f004` (avec `use super::*;`) à la fin de
  `backend/src/domain/tests.rs` et un autre à la fin de `backend/tests/api.rs` ;
- front-end : un bloc de premier niveau `describe("f004 — <fichier>", …)` à la fin de chaque fichier
  `frontend/src/*.test.ts(x)` concerné ; le nom de chaque test commence par sa référence.

**Tests existants** : aucune assertion de 001, 002 ou 003 n'est retirée ni affaiblie. Seuls les deux
compléments de T035 sont permis.

**Branche utilisable** : chaque phase est fusionnée dans `feature/004-modifier-reservation` à son point
de contrôle. À ce moment, `./check.sh` est vert, l'application démarre et répond après chaque refus, et
`grep -rnE "todo!|unimplemented!|panic!" backend/src frontend/src` ne renvoie rien. Un comportement pas
encore livré répond `501` avec `{"code": "NOT_IMPLEMENTED", "message": …}` et ne modifie rien. Ce
`501` est transitoire : il est vérifié par `curl` au point de contrôle, sans test automatisé (un tel
test devrait être supprimé ensuite, ce que le principe II interdit). Aucun bouton « Modifier » n'est
affiché avant la phase 5, qui livre l'interface en entier.

**Étape Rouge** : lancer les tests et constater que chacun échoue pour la raison annoncée. Un test
qui passe avant l'implémentation ne prouve rien : le corriger avant de continuer. L'état Rouge n'est
jamais fusionné.

**État durable** : chaque phase consigne dans `specs/004-modifier-reservation/verification/` ses échecs
constatés, son essai réel et ses décisions ; les postes suivants ne lisent que le dépôt.

---

## Phase 1 : Setup (état de référence)

**Objectif** : partir d'une base verte et garder la liste des tests qui doivent survivre à 004.

- [X] T001 Lancer `./check.sh` sur la branche de la fonctionnalité et constater qu'il est vert ; sinon, s'arrêter et signaler (principe V, SC-006) — fichier : `check.sh` (non modifié)
- [X] T002 Créer `specs/004-modifier-reservation/verification/tests-reference-avant-004.txt` : date, commit, puis liste complète des tests donnée par `cargo test --locked -- --list` et par `cd frontend && npx vitest list` (SC-006, principe II) ; lu par T062

---

## Phase 2 : Fondations (préalables communs)

**Objectif** : contrat `1.3.0`, types du domaine et routes `PATCH` déclarées, qui répondent `501`.

**⚠️ Bloquant** : aucune user story ne commence avant la fin de cette phase.

- [X] T003 Mettre à jour `contracts/openapi.yaml` en `1.3.0` selon `specs/004-modifier-reservation/contracts/api-changes.md` : version, entrée d'historique à la suite, sections « Erreurs » et « Numéro de réservation », description de `Reservation.number`, étiquette `Modification`, opérations `patch` de `/reservations/{number}` et de `/reservations`, schéma `ReservationChanges` ; `Error.code`, autres opérations et schémas inchangés (FR-001 à FR-009, M1)
- [X] T004 [P] Remplacer la version `1.2.1` du contrat par `1.3.0` dans `README.md`, `backend/README.md`, `frontend/README.md` et `CLAUDE.md` (section Structure : ajouter « `1.3.0` ajoute `PATCH /reservations/{number}` pour 004 ») (principe V, plan.md « Documentation à mettre à jour »)
- [X] T005 [P] Dans `backend/src/domain.rs`, déclarer les types publics `ReservationChanges` (`data-model.md` `ReservationChanges.date`, `ReservationChanges.start`, `ReservationChanges.end`, `ReservationChanges.participants`) et `ModificationRefusal` (`data-model.md` `ModificationRefusal`, variantes dans l'ordre de FR-007), commentés avec leurs exigences ; `Reservation`, `Refusal` et `validate_booking` inchangés (FR-001, FR-007, M2, M3)
- [X] T006 Dans `backend/src/api.rs`, ajouter `ApiError::not_implemented()` (`501`, code `NOT_IMPLEMENTED`, message « Cette demande de modification n'est pas encore prise en charge : rien n'a été modifié. ») et déclarer `PATCH` sur `/reservations/{number}` (`modify_reservation`), `/reservations` et `/reservations/` (`modify_without_number`) ; les deux gestionnaires répondent ce `501` sans toucher au `Store` ; les routes `DELETE` sont inchangées (FR-001, FR-008, `CLAUDE.md` « Branches de fonctionnalité »)
- [X] T007 Point de contrôle : `./check.sh` vert ; contrat validé avec `openapi-spec-validator` installé hors du dépôt (api-changes.md « Vérification » ; si l'outil est indisponible, le consigner) ; essai réel avec `TZ=Europe/Paris cargo run` : `POST` d'une réservation → `201`, `PATCH` sur `/reservations/1`, `/reservations` et `/reservations/` → `501`, consultation inchangée et toujours en `200` après chaque refus, `DELETE /reservations/1` → `200` ; arrêter l'API ; consigner dans `specs/004-modifier-reservation/verification/phase-2-fondations.md`

**Point de contrôle** : 001, 002 et 003 se comportent comme avant ; la modification est annoncée par
le contrat et répond explicitement « pas encore prise en charge ».

---

## Phase 3 : User Story 1 — Modifier une réservation à partir de son numéro (Priorité : P1) 🎯 MVP

**Objectif** : une modification dont le résultat respecte les règles est enregistrée et confirmée,
avec le même numéro et la même salle.

**Test indépendant** : réserver Atlas le 2027-01-15 de 10:00 à 11:00 pour 5, modifier pour 10:30–11:30
et 6 participants ; la réponse porte le même numéro et la consultation affiche cette seule réservation
avec ses nouvelles valeurs.

**Pourquoi les tests de refus du domaine sont ici** : l'API ne peut accepter sans risque de double
réservation que si le domaine applique déjà tous les contrôles (plan.md « Branche utilisable après
chaque phase »). La traduction des refus en réponses HTTP relève de US2.

### Tests du domaine (écrits AVANT l'implémentation) ⚠️

Données : tableau « Domaine » de plan.md ; moment de la demande 2027-01-14 16:00 sauf mention.

- [X] T008 [US1] Dans `backend/src/domain/tests.rs`, créer `mod f004` et y écrire les tests d'acceptation `us1_1_changement_de_creneau`, `us1_2_changement_de_participants`, `us1_3_chevauche_son_ancien_creneau` (chevauchant, inclus et englobant), `us1_4_changement_de_date` et `us1_8_reservation_en_cours` ; chacun vérifie la position **et** la réservation résultante complète (US1-1 à US1-4, US1-8, FR-001 à FR-004, CL1)
- [X] T009 [US1] Dans `backend/src/domain/tests.rs`, `mod f004`, écrire les cas limites acceptés `cl_en_cours_vers_le_futur`, `cl_valeurs_identiques` et `cl_adjacent_et_autre_salle` (CL2, CL3, CL4, CL10, FR-003, FR-004)
- [X] T010 [US1] Dans `backend/src/domain/tests.rs`, `mod f004`, écrire les refus par une règle de 001 : `us2_1_chevauche_une_autre_reservation`, `us2_2_capacite_depassee`, `us2_3_debut_seul_creneau_invalide`, `us2_4_non_aligne`, `us2_5_zero_participant`, `us2_6_creneau_dans_le_passe` et `us2_9_priorite_capacite` (US2-1 à US2-6, US2-9, FR-003, FR-004, FR-007, CL5)
- [X] T011 [US1] Dans `backend/src/domain/tests.rs`, `mod f004`, écrire les refus propres à la modification : `us2_7_reservation_inconnue` (n° 99, avec un contrôle : la même demande sur le n° 1 est acceptée), `us2_8_reservation_terminee` et `cl_priorite_terminee_avant_invalide` (US2-7, US2-8, FR-007, CL9)
- [X] T012 [US1] Dans `backend/src/domain/tests.rs`, `mod f004`, écrire `sc_002_equivalence_nouvelle_reservation` : une grille combine, pour chaque élément, « absent » et plusieurs valeurs ; chaque décision est égale à celle de `validate_booking` sur la réservation résultante composée par le test, sans la réservation modifiée ; le test vérifie aussi que la grille produit au moins une acceptation et chacun des motifs 3 à 8 de FR-007 (SC-002, FR-003, FR-004)

### Tests de l'API (écrits AVANT l'implémentation) ⚠️

- [X] T013 [US1] Dans `backend/tests/api.rs`, créer `mod f004` avec une aide `patch(app, uri, corps)` (JSON, sans aucune identification, FR-009) et ses propres aides de préparation (celles de `mod f002` sont privées et restent inchangées), puis écrire `patch_creneau_200` (corps complet exact) et `patch_element_seul_conserve_les_autres` (un cas par élément) (US1-1, US1-2, FR-001, FR-002, FR-005, FR-009, SC-001)
- [X] T014 [US1] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_change_de_jour`, `patch_libere_et_occupe` (la réservation acceptée après la modification reçoit le n° 2) et `patch_puis_annulation` (US1-4 à US1-7, FR-002, FR-006, SC-001, CL12)
- [X] T015 [US1] Dans `backend/tests/api.rs`, `mod f004`, écrire (complément) `patch_en_cours_libere_le_creneau` avec `horloge_10h12` : la n° 1 (10:00–11:00, en cours) passe au 2027-01-16 → `200`, puis une nouvelle réservation du 2027-01-15 de 10:00 à 11:00 → `201` ; ce test vérifie aussi que l'horloge injectée est utilisée (CL10, FR-003, FR-006)
- [X] T016 [US1] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_salle_ignoree` : `room` et `participants` envoyés ensemble → `200`, seuls les participants changent (FR-002, P4)

### Rouge

- [X] T017 [US1] Dans `backend/src/domain.rs`, ajouter `validate_modification` avec la signature de `data-model.md` §2 et un corps provisoire qui renvoie toujours `Err(ModificationRefusal::UnknownReservation)`, pour que les tests compilent ; l'API ne l'appelle pas encore (principe II)
- [X] T018 [US1] Rouge : lancer `cargo test --locked f004` et constater l'échec de **tous** les tests de T008 à T016 — domaine : `UnknownReservation` au lieu du résultat attendu (pour `us2_7`, échec du contrôle sur le n° 1) ; API : `501` au lieu de `200` ; les tests de 001 à 003 restent verts — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`

### Implémentation

- [X] T019 [US1] Dans `backend/src/domain.rs`, implémenter `validate_modification` selon les quatre étapes de `data-model.md` §2, en appelant `validate_booking` inchangée sur les réservations privées de celle qu'on modifie (FR-001 à FR-004, FR-007, SC-002, M2, M3)
- [X] T020 [US1] Dans `backend/src/api.rs`, ajouter `parse_changes`, qui lit les éléments présents avec `parse_date`, `parse_time` et `participants_to_i64` (`data-model.md` `ReservationChanges.date`, `ReservationChanges.start`, `ReservationChanges.end`, `ReservationChanges.participants`) ; un élément présent mais illisible, `null` compris, n'est **jamais** traité comme absent ; dans cette phase, toute demande illisible ou sans élément est signalée sans message détaillé (FR-001, FR-008, M4)
- [X] T021 [US1] Dans `backend/src/api.rs`, implémenter `modify_reservation` : analyse du corps, `parse_number`, lecture unique de l'horloge, `validate_modification` et remplacement `store.reservations[position]` sous un même verrou, réponse `200` avec `ReservationDto` ; `last_number` jamais modifié ; toute demande illisible ou refusée répond encore `501` sans rien modifier ; compléter les commentaires du module et de `lock_store` (remplacement en une seule affectation) (FR-001, FR-002, FR-005, FR-006, SC-001, M1, M5)
- [X] T022 [US1] Vert : lancer `cargo test --locked` ; tous les tests de T008 à T016 passent, ainsi que ceux de 001, 002 et 003 (SC-006) — fichiers : `backend/`
- [ ] T023 [US1] Point de contrôle : `./check.sh` vert ; essai réel avec `TZ=Europe/Paris cargo run` : dérouler le « Test indépendant » de cette phase à une date future, puis un chevauchement avec une autre réservation, un numéro inconnu et `{"participants":null}` → `501`, la consultation étant identique et en `200` après chacun ; arrêter l'API ; consigner Rouge, Vert et essai dans `specs/004-modifier-reservation/verification/phase-3-us1.md`

**Point de contrôle** : toute modification valide fonctionne ; aucune double réservation n'est
possible ; un refus répond encore `501`, sans effet.

---

## Phase 4 : User Story 2 — Refus des modifications impossibles (Priorité : P1)

**Objectif** : chaque modification impossible ou illisible reçoit son motif unique et ne change rien.

**Test indépendant** : avec Atlas réservée de 10:00 à 11:00 (n° 1) et de 11:00 à 12:00 (n° 2), modifier
la n° 1 pour 10:30–11:30, puis pour 9 participants, puis modifier le n° 99 : `409`, `422`, `404` avec
leur motif, consultation identique.

### Tests de l'API (écrits AVANT l'implémentation) ⚠️

Statuts, codes et messages exacts : `contracts/api-changes.md`. Chaque test de refus compare la
consultation complète avant et après (SC-003).

- [ ] T024 [US2] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_refus_motif_et_etat_inchange` : un cas pour chacun des scénarios US2-1 à US2-6 et US2-9, avec statut, code et message (US2-1 à US2-6, US2-9, FR-004, FR-007, SC-003, CL5, CL11)
- [ ] T025 [US2] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_numero_inconnu_404` (`99`, `abc`, `0`, `007`, numéro annulé : même message) et `patch_terminee_422` (message de la modification ; celui de `DELETE` reste « … ne peut plus être annulée. ») (US2-7, US2-8, FR-007, M3, CL7)
- [ ] T026 [US2] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_illisible_400` (par champ : `null`, `""`, mauvais type, valeur illisible ; plusieurs champs illisibles → premier dans l'ordre date, début, fin, participants ; un champ illisible à côté d'un champ valide → rien n'est appliqué) et `patch_rien_a_modifier_400` (`{}` et `{"room":"Borée"}`) (US2-10, FR-008, SC-003, M4, P4, CL6, CL11)
- [ ] T027 [US2] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_corps_illisible_400` (corps vide, non JSON, tableau), `patch_illisible_avant_inconnue` (corps illisible sur `99` et sur `abc` → `400`) et `patch_sans_numero_400` (`/reservations` et `/reservations/`) (FR-008, M4, CL7, CL8)
- [ ] T028 [US2] Dans `backend/tests/api.rs`, `mod f004`, écrire `patch_ne_consomme_pas_de_numero` : après une modification acceptée puis une refusée (statut `409` ou `422` vérifié), la réservation suivante porte le numéro qu'elle aurait eu sans elles (FR-002, FR-007, CL12)
- [ ] T029 [US2] Rouge : lancer `cargo test --locked f004` et constater l'échec de tous les tests de T024 à T028 sur le statut `501` au lieu de `400`, `404`, `409` ou `422` ; les tests de la phase 3 restent verts — fichier : `backend/tests/api.rs`

### Implémentation

- [ ] T030 [US2] Dans `backend/src/api.rs`, ajouter `From<ModificationRefusal> for ApiError` : `404 RESERVATION_NOT_FOUND` avec le message existant, `422 RESERVATION_ENDED` avec le message de la modification, et `Rule` par la correspondance existante de `Refusal` ; un numéro mal écrit donne aussi `404` (FR-007, SC-003, M3, `data-model.md` `ModificationRefusal`)
- [ ] T031 [US2] Dans `backend/src/api.rs`, faire renvoyer à `parse_changes` les erreurs `400 INVALID_REQUEST` du tableau de `data-model.md` §3 (corps illisible, premier élément illisible, aucun élément), avant l'analyse du numéro, et faire répondre `400` à `modify_without_number` ; les messages existants sont réutilisés, les deux nouveaux viennent de `contracts/api-changes.md` (FR-008, M4)
- [ ] T032 [US2] Dans `backend/src/api.rs`, supprimer `ApiError::not_implemented()` et tout `501` ; `grep -rnE "NOT_IMPLEMENTED|not_implemented" backend/src` ne renvoie rien (api-changes.md « Vérification »)
- [ ] T033 [US2] Vert : lancer `cargo test --locked` ; toute la suite passe, 001 à 003 compris (SC-006) — fichiers : `backend/`
- [ ] T034 [US2] Point de contrôle : `./check.sh` vert ; essai réel avec `TZ=Europe/Paris cargo run` : dérouler les 11 commandes de `quickstart.md` §2 directement sur l'API (`B=http://127.0.0.1:3000`), avec une consultation en `200` et inchangée après chaque refus ; arrêter l'API ; consigner Rouge, Vert et essai dans `specs/004-modifier-reservation/verification/phase-4-us2.md`

**Point de contrôle** : l'API de modification est complète et conforme au contrat `1.3.0` ; l'interface
est inchangée.

---

## Phase 5 : User Story 3 — Modifier une réservation depuis l'interface web (Priorité : P2)

**Objectif** : depuis la vue de la journée, ouvrir une réservation, la corriger, enregistrer ou
renoncer, sans jamais perdre de saisie.

**Test indépendant** : modifier la réservation de 10:00–11:00 pour 14:00–15:00 ; un message rappelle son
numéro et ses nouvelles valeurs, et la vue l'affiche à 14:00 sans autre action.

### Tests (écrits AVANT l'implémentation) ⚠️

- [ ] T035 [US3] Compléter les tests de 003 sans changer aucune autre assertion : `edit: null` dans l'état attendu du test « état initial » de `frontend/src/state.test.ts`, et opération `modify` (espion, `unreachable` par défaut, implémentation fournie par le test) dans `fakeApi` de `frontend/src/App.test.tsx` (SC-006, plan.md « Adaptation des tests existants »)
- [ ] T036 [P] [US3] Dans `frontend/src/api.test.ts`, bloc `f004 — api` : `modify(7, …)` envoie `PATCH /api/reservations/7`, l'en-tête JSON et exactement quatre champs ; résultats `ok`, `refused` avec message intact et `unreachable` (erreur réseau, 5xx, délai de 10 s) (FR-013, FR-014, M1, M6)
- [ ] T037 [P] [US3] Dans `frontend/src/messages.test.ts`, bloc `f004 — messages` : `formatModified` produit le texte de `contracts/ui.md` §3 (FR-012)
- [ ] T038 [US3] Dans `frontend/src/state.test.ts`, bloc `f004 — state` : ouverture préremplie (participants en texte, message effacé), ignorée si une modification est déjà ouverte ou une demande en cours ; `modifyFieldChanged` ne change que le champ visé (FR-010, US3-1, P1)
- [ ] T039 [US3] Dans `frontend/src/state.test.ts`, bloc `f004 — state` : `modifyAbandoned` vide `edit` et efface le refus ou l'indisponibilité de la modification, mais conserve le message d'une autre action (refus d'annulation compris) ; `roomSelected` et `dateSelected` ferment la modification, le test vérifiant d'abord qu'elle est ouverte (FR-011, US3-3, P3, CL14)
- [ ] T040 [US3] Dans `frontend/src/state.test.ts`, bloc `f004 — state` : `modifySubmitted` ne crée qu'une demande et efface le message ; `modifyAccepted`, `modifyRefused` et `modifyUnreachable` donnent les états de `data-model.md` §5 (salle et date conservées, journée relue après acceptation ; `edit` et `day` inchangés sinon) (FR-012 à FR-014, US3-2, US3-4 à US3-6, SC-005)
- [ ] T041 [US3] Dans `frontend/src/state.test.ts`, bloc `f004 — state` : `form` n'est changé par aucun événement de modification ; `edit` n'est changé ni par `bookAccepted` ni par `cancelAccepted`, même pour la réservation en cours de modification ; (complément) les sept événements `modify*` appliqués à l'état initial ne lèvent aucune exception, et `modifyRequested` y ouvre bien la modification (sans quoi le test passerait dès le Rouge) (FR-014, P2)
- [ ] T042 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : « Modifier » ouvre le formulaire de `contracts/ui.md` §1 avec numéro et salle en texte, valeurs préremplies, 49 options par liste d'heures et focus sur « Date », sans aucun appel à `modify` ; (complément) les autres boutons « Modifier » sont alors désactivés et les boutons « Annuler » restent actifs (US3-1, FR-010, FR-014, P1, P2, contracts/ui.md §2)
- [ ] T043 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : acceptée → message complet en `status`, lignes dans l'ordre 12:00 puis 14:00, formulaire fermé ; autre date → vue conservée, ligne disparue, nouvelle date dans le message (US3-2, US3-5, FR-012, SC-001)
- [ ] T044 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : saisie changée puis « Renoncer à la modification » → aucun appel, ligne d'origine ; changement de la salle ou de la date de la vue → formulaire fermé sans appel à `modify` (US3-3, FR-011, CL14)
- [ ] T045 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : refus « créneau déjà réservé » → motif tel quel en `alert`, 10:30 et 11:30 conservés, vue inchangée ; réservation annulée entre-temps → « réservation inconnue » affiché, formulaire toujours ouvert (US3-4, FR-013, SC-005, P2, CL13)
- [ ] T046 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : injoignable → message de `contracts/ui.md` §3, distinct de tout refus, saisie conservée ; second envoi accepté sans ressaisie ; acceptée mais journée injoignable → confirmation conservée et message de vue non mise à jour (US3-6, FR-012, FR-013, SC-005, P5)
- [ ] T047 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : date vidée et participants « abc » transmis tels quels, le refus du système étant affiché ; valeurs identiques transmises avec les quatre champs et acceptées (CL4, CL6, FR-014, M6)
- [ ] T048 [US3] Dans `frontend/src/App.test.tsx`, bloc `f004 — App` : demande en cours → « Enregistrement en cours… », contrôles de `contracts/ui.md` §2 désactivés, un seul appel malgré un second clic, puis contrôles réactivés ; saisie de « Nouvelle réservation » intacte après ouverture, refus et acceptation ; libellés visibles et éléments natifs, recherchés dans le formulaire (FR-014)
- [ ] T049 [US3] Rouge : lancer `cd frontend && npx vitest run -t f004` et constater l'échec de tous les tests de T036 à T048 (`modify` et `formatModified` absents, `edit` absent de l'état, bouton « Modifier » introuvable), ainsi que celui de « état initial » de 003, complété en T035 ; tous les autres tests de 003 restent verts — fichiers : `frontend/src/*.test.ts`, `frontend/src/App.test.tsx`

### Implémentation

- [ ] T050 [P] [US3] Dans `frontend/src/api.ts`, ajouter `modify(number, payload)` à `Api` et à `createHttpApi`, en réutilisant `BookingPayload` et `call` (FR-013, FR-014, M1, M6, data-model.md §4)
- [ ] T051 [P] [US3] Dans `frontend/src/messages.ts`, ajouter `formatModified` (FR-012, contracts/ui.md §3)
- [ ] T052 [US3] Dans `frontend/src/state.ts`, ajouter `edit`, les variantes de `pending` et de `message`, les sept événements `modify*`, et la fermeture par `roomSelected` et `dateSelected`, selon `data-model.md` §5 (`ScreenState.edit`, `ScreenState.pending`, `ScreenState.message`) ; le `switch` reste exhaustif (FR-010 à FR-014, P1 à P3)
- [ ] T053 [US3] Dans `frontend/src/components.tsx`, extraire de `BookingForm` le composant `SlotFields` (deux heures et participants) sans changer le rendu ; les tests `f003` de `App.test.tsx` restent verts (M7)
- [ ] T054 [US3] Dans `frontend/src/components.tsx`, ajouter le bouton « Modifier » avant « Annuler » dans chaque ligne, `ModificationForm` (champ « Date » avec focus à l'ouverture, `SlotFields`, « Enregistrer », « Renoncer à la modification », ni validation côté client ni raccourci `Échap`) et les messages `modified` et `unreachable` de la modification dans `ActionMessage`, sans changer les textes existants (FR-010 à FR-014, M7, contracts/ui.md §1 à §3)
- [ ] T055 [US3] Dans `frontend/src/App.tsx`, afficher `ModificationForm` après la journée et avant les messages, brancher ses événements, et ajouter l'effet qui appelle `api.modify` une seule fois par demande avec les quatre éléments saisis (`toParticipants` pour les participants) (FR-010 à FR-014, M6, plan.md « Architecture »)
- [ ] T056 [US3] Vert : lancer `cd frontend && npm run check` ; tous les tests `f004` et `f003` passent (SC-006) — fichiers : `frontend/src/`
- [ ] T057 [US3] Point de contrôle : `./check.sh` vert ; essai réel de l'agent selon `quickstart.md` §2, à travers le proxy de Vite (page en `200` avec `<div id="root">`, les 11 commandes, consultation après chaque refus) ; arrêter l'API et Vite par leur identifiant de processus ; consigner Rouge, Vert et essai dans `specs/004-modifier-reservation/verification/phase-5-us3.md`

**Point de contrôle** : les trois user stories fonctionnent, par l'API et dans l'interface.

---

## Phase 6 : Finition et vérification finale

**Objectif** : documentation à jour, couverture prouvée, essai réel complet et rapport versionné.

- [ ] T058 [P] Mettre à jour la documentation : `backend/README.md` (opération `PATCH /reservations/{number}`, éléments conservés, refus possibles, lien vers le quickstart de 004), `frontend/README.md` (modification, bloc de tests `f004` et sa commande), `README.md` si sa description des fonctions est incomplète, `CLAUDE.md` (commande `npx vitest run -t f004` et, dans « Essai réel », parcours du relecteur de 004 : les 12 scénarios de `quickstart.md` §3) (principe V, plan.md « Documentation à mettre à jour »)
- [ ] T059 [P] Relire `backend/src/domain.rs`, `backend/src/api.rs` et `frontend/src/*.ts(x)` : chaque ajout cite son exigence, aucune règle métier côté client, aucune abstraction hors plan ; `grep -rnE "todo!|unimplemented!|panic!|NOT_IMPLEMENTED|not_implemented" backend/src frontend/src` ne renvoie rien (principes I et IV)
- [ ] T060 Comparer l'implémentation à `contracts/openapi.yaml` `1.3.0` : statuts, codes, messages et corps de chaque réponse `PATCH`, et appel de `frontend/src/api.ts` ; valider le contrat avec `openapi-spec-validator` ; corriger le code en cas d'écart, ou signaler si le contrat contredit la spec (principe III, FR-001 à FR-009)
- [ ] T061 Lancer `./check.sh` depuis la racine : vert ; vérifier la présence de tous les tests nommés dans T008 à T048 avec `cargo test --locked -- --list` et `cd frontend && npx vitest run -t f004 --reporter=verbose`, tous regroupés sous `f004`, et l'absence de `#[ignore]`, `.skip`, `.only` et `.todo` dans `backend/` et `frontend/src/` (principes II et V)
- [ ] T062 Vérifier les invariants : chaque test de `specs/004-modifier-reservation/verification/tests-reference-avant-004.txt` existe toujours ; par rapport à `git merge-base origin/main HEAD`, `validate_booking` est inchangée, les tests existants n'ont reçu que les compléments de T035, et `check.sh`, `Cargo.toml`, `Cargo.lock`, `backend/Cargo.toml`, `frontend/package.json`, `frontend/package-lock.json` et les autres dossiers de `specs/` n'ont aucune différence (SC-006, principes I et II)
- [ ] T063 Vérifier la couverture avec l'[annexe](#annexe--matrice-de-couverture) : chacun des 24 scénarios, des 14 cas limites, des points P1 à P5 et des critères SC-001 à SC-003, SC-005 et SC-006 a au moins un test présent et vert — fichiers : `backend/src/domain/tests.rs`, `backend/tests/api.rs`, `frontend/src/*.test.ts(x)`
- [ ] T064 Essai réel final (`CLAUDE.md`) et déroulé du quickstart : `quickstart.md` §1, puis §2 en entier sur un stockage vide (11 commandes, état final de la journée, nouvelle réservation en n° 3), puis une annulation, et avec l'API arrêtée un statut 5xx du proxy, l'API relancée répondant de nouveau ; arrêter les processus par leur identifiant ; tout écart est corrigé ou signalé (FR-001 à FR-009, SC-003, SC-006) — fichier : `specs/004-modifier-reservation/quickstart.md`
- [ ] T065 Rédiger `specs/004-modifier-reservation/verification/rapport.md` : résultat de `./check.sh` (date, commit), nombre de tests `f004` de chaque partie, matrice de couverture cochée (T063), invariants (T062), essais réels et quickstart (T064), écarts et leur traitement, points P1 à P5 et leur décision si elle est connue, et les 12 scénarios de `quickstart.md` §3 laissés au relecteur humain, dont la mesure de SC-004

**Point de contrôle** : fonctionnalité prête pour la revue finale. Restent au relecteur humain le
parcours dans un navigateur et la livraison vers `main` (`CLAUDE.md`).

---

## Dépendances et ordre d'exécution

### Entre phases

- **Phase 1** → **phase 2** → **phase 3 (US1)** → **phase 4 (US2)** → **phase 5 (US3)** → **phase 6**.
- US2 dépend de US1 : elle traduit les refus d'un gestionnaire que US1 crée, dans les mêmes fichiers.
- US3 dépend de US1 et de US2 : elle affiche les confirmations et les motifs de l'API. Ses tests
  automatisés utilisent une `Api` simulée, mais son essai réel a besoin des deux.

### Dans une phase

Tests → Rouge → implémentation → Vert → point de contrôle. Côté front-end : `api.ts` et `messages.ts` →
`state.ts` → `components.tsx` → `App.tsx`.

### Parallélisme

Il est limité, car la plupart des tâches d'une story partagent un fichier.

```text
Phase 2 : T004 (README, CLAUDE.md) | T005 domain.rs, pendant T003 openapi.yaml ; puis T006
Phase 3 : T008→T012 domain/tests.rs, en parallèle de T013→T016 tests/api.rs si deux personnes
Phase 4 : aucun (backend/tests/api.rs, puis backend/src/api.rs)
Phase 5 : après T035, T036 api.test.ts | T037 messages.test.ts | T038→T041 state.test.ts | T042→T048 App.test.tsx
          puis T050 api.ts | T051 messages.ts, avant T052 → T053 → T054 → T055
Phase 6 : T058 | T059, puis T060 → T065
```

---

## Stratégie d'implémentation

**MVP** : phases 1 à 3. Une réservation se modifie par l'API sans perdre son numéro ni son créneau.
Les refus y répondent encore `501` : ne pas livrer vers `main` avant la phase 4.

**Livraison incrémentale** dans `feature/004-modifier-reservation` :

| Après la phase | API | Interface |
|----------------|-----|-----------|
| 2 | `PATCH` répond `501`, sans effet | inchangée, aucun bouton « Modifier » |
| 3 (US1) | modifications valides en `200` ; refus et demandes illisibles en `501`, sans effet | inchangée |
| 4 (US2) | complète, plus aucun `501` | inchangée |
| 5 (US3) | complète | complète |

**Conflit possible avec 005** : si 005 est livrée la première et change le contrat, la fusion de `main`
avant la livraison de 004 prend la version suivante et relance `./check.sh` et l'essai réel
(`CLAUDE.md`, plan.md « Risque de conflit avec 005 »).

---

## Annexe : matrice de couverture

### Scénarios d'acceptation

| Scénario | Tests (tâches) |
|----------|----------------|
| US1-1 | `us1_1_changement_de_creneau` (T008), `patch_creneau_200` (T013) |
| US1-2 | `us1_2_changement_de_participants` (T008), `patch_element_seul_conserve_les_autres` (T013) |
| US1-3 | `us1_3_chevauche_son_ancien_creneau` (T008) |
| US1-4 | `us1_4_changement_de_date` (T008), `patch_change_de_jour` (T014) |
| US1-5, US1-6 | `patch_libere_et_occupe` (T014) |
| US1-7 | `patch_puis_annulation` (T014) |
| US1-8 | `us1_8_reservation_en_cours` (T008) |
| US2-1 à US2-6, US2-9 | `us2_1` à `us2_6`, `us2_9` (T010), `patch_refus_motif_et_etat_inchange` (T024) |
| US2-7 | `us2_7_reservation_inconnue` (T011), `patch_numero_inconnu_404` (T025) |
| US2-8 | `us2_8_reservation_terminee` (T011), `patch_terminee_422` (T025) |
| US2-10 | `patch_illisible_400`, `patch_rien_a_modifier_400` (T026) |
| US3-1 | T038, T042 |
| US3-2 | T037, T040, T043 |
| US3-3 | T039, T044 |
| US3-4 | T040, T045 |
| US3-5 | T040, T043 |
| US3-6 | T036, T040, T046 |

### Cas limites (spec, « Edge Cases », dans l'ordre)

| # | Cas limite | Tests (tâches) |
|---|------------|----------------|
| CL1 | Nouveau créneau inclus, englobant ou chevauchant l'ancien | T008 (`us1_3`) |
| CL2 | Adjacent à une autre réservation | T009 (`cl_adjacent_et_autre_salle`) |
| CL3 | Même créneau qu'une réservation d'une autre salle | T009 (`cl_adjacent_et_autre_salle`) |
| CL4 | Valeurs identiques aux valeurs actuelles | T009 (`cl_valeurs_identiques`), T047 |
| CL5 | Un seul élément du créneau indiqué | T010 (`us2_3`), T024 |
| CL6 | Élément vide ou illisible | T026 (`patch_illisible_400`), T047 |
| CL7 | Sans numéro ; numéro mal écrit | T027 (`patch_sans_numero_400`), T025 (`patch_numero_inconnu_404`) |
| CL8 | Illisible sur un numéro inconnu | T027 (`patch_illisible_avant_inconnue`) |
| CL9 | Terminée et nouveau créneau invalide | T011 (`cl_priorite_terminee_avant_invalide`) |
| CL10 | En cours, déplacée vers le futur ; ancien créneau libéré | T009 (`cl_en_cours_vers_le_futur`), T015 |
| CL11 | Refus sur plusieurs éléments : rien n'est appliqué | T024, T026 |
| CL12 | Aucun numéro consommé | T014 (`patch_libere_et_occupe`), T028 |
| CL13 | Interface, réservation annulée entre-temps | T045 |
| CL14 | Interface, changement de salle ou de date de la vue | T039, T044 |

### Exigences fonctionnelles

| Exigence | Tests (tâches) |
|----------|----------------|
| FR-001 | T008, T013 |
| FR-002 | T008, T013, T014, T016, T028 |
| FR-003 | T008 à T012, T015 |
| FR-004 | T008, T009, T010, T012, T024 |
| FR-005 | T013 |
| FR-006 | T014, T015 |
| FR-007 | T010, T011, T024, T025, T028 |
| FR-008 | T026, T027 |
| FR-009 | T013 (requêtes sans aucune identification) |
| FR-010 | T038, T042 |
| FR-011 | T039, T044 |
| FR-012 | T037, T040, T043, T046 |
| FR-013 | T036, T040, T045, T046 |
| FR-014 | T036, T040, T041, T042, T047, T048 |

### Points du plan et critères de succès

| Élément | Vérification |
|---------|--------------|
| P1 — seconde modification impossible | T038, T042 |
| P2 — « Annuler » reste actif | T041, T042, T045 |
| P3 — message après renoncement | T039 |
| P4 — `room` ignoré | T016, T026 |
| P5 — système injoignable | T046 |
| SC-001 | T013, T014, T043 |
| SC-002 | T012 |
| SC-003 | T024 à T027 |
| SC-004 | relecteur humain (`quickstart.md` §3, scénario 3), consigné dans T065 |
| SC-005 | T040, T045, T046 |
| SC-006 | T022, T033, T056, T062 ; relecteur (`quickstart.md` §3, scénario 12) |
