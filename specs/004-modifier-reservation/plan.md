# Plan d'implémentation : Modification d'une réservation

**Branch**: `feature/004-modifier-reservation` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Input**: Spécification fonctionnelle de `specs/004-modifier-reservation/spec.md`

**Note** : ce plan est produit par `/speckit-plan`. Il s'arrête à la conception (phase 1) : aucun code
n'est écrit et `contracts/openapi.yaml` n'est pas encore modifié.

## Résumé

Ajouter `PATCH /reservations/{number}` : le corps indique un à quatre éléments (date, début, fin,
participants), les autres sont conservés, ainsi que le numéro et la salle.

Une fonction pure `validate_modification` compose la réservation résultante et la soumet à la fonction
`validate_booking` existante, face aux **autres** réservations. Les règles de 001 ne sont donc ni
dupliquées ni modifiées. Dans l'interface, un bouton « Modifier » par ligne ouvre un formulaire
prérempli, dont l'état est séparé de celui de la nouvelle réservation.

## Technical Context

**Language/Version** : inchangé — Rust, édition 2024, `rust-version = "1.85"` ; TypeScript `strict`,
Node.js 22 LTS ou plus récent.

**Primary Dependencies** : inchangées. **Aucune dépendance ajoutée**, ni Rust ni npm.

**Storage** : inchangé, en mémoire (`Mutex<Store>`) ; remplacement en place (research.md M5).

**Testing** : `cargo test --locked` et `vitest run` ; horloge, date du jour et `Api` injectées ; ni
réseau ni port.

**Target Platform** : API sous Linux ; interface dans un navigateur récent sur ordinateur.

**Project Type** : application web (`backend/` et `frontend/`).

**Performance Goals** : aucun nouvel objectif technique. SC-004 (moins de 30 s) est un objectif
d'usage, vérifié par le relecteur.

**Constraints** : logique pure ; un refus ne modifie rien ; codes stables, messages en français ; aucune
règle métier côté client.

**Scale/Scope** : une opération d'API, un formulaire ; 2 salles, un utilisateur à la fois.

Aucune inconnue ne subsiste. Les choix nouveaux sont justifiés dans [research.md](./research.md)
(M1 à M7).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principe | Statut | Comment le plan le respecte |
|----------|--------|-----------------------------|
| I. Simplicité | ✅ | Aucune dépendance ; `validate_booking` réutilisée telle quelle (M2) ; un seul composant extrait, `SlotFields`, qui a deux usages dès cette fonctionnalité (M7). |
| I. Une fonctionnalité par PR | ✅ | Seul `specs/004-modifier-reservation/` est touché. 005 avance en parallèle : voir « Risque de conflit » ci-dessous. |
| II. Tests d'abord | ✅ | Chaque règle et chaque scénario a son test, écrit et constaté en échec avant le code (stratégie ci-dessous). |
| III. Spec source de vérité | ✅ avec points à valider | Aucune règle métier ajoutée. Les points P1 à P5 précisent des comportements que la spec ne tranche pas. |
| IV. Traçabilité | ✅ | Contrats, modèle et tests citent leurs exigences. |
| V. Exécutable partout | ✅ | `./check.sh` et la CI sont inchangés. |

**Résultat** : porte franchie, aucune violation à justifier.

### Points à valider par le relecteur (principe III)

Aucun n'empêche de découper les tâches. La spec n'est pas modifiée par ce plan.

- **P1. Ouvrir une seconde modification** : la spec impose une seule modification ouverte (FR-010), sans
  dire ce que devient la première. Le plan désactive les boutons « Modifier » tant qu'une modification
  est ouverte : la saisie n'est jamais perdue sans que l'utilisateur y renonce. *Alternative* :
  remplacer la première par la seconde.
- **P2. Annuler pendant une modification** : « Annuler » reste actif (002 et 003 inchangées), y compris
  sur la réservation en cours de modification. Le formulaire reste alors ouvert, et l'enregistrement
  affiche « réservation inconnue » (cas limite de la spec). *Alternative* : fermer la modification quand
  sa réservation est annulée.
- **P3. Message après renoncement** : renoncer efface le refus ou l'indisponibilité **de cette
  modification**, devenu caduc (FR-012 de 003). Un message sur une autre action reste affiché.
- **P4. Salle dans la demande** : un champ `room` envoyé à l'API est ignoré, comme tout champ inconnu à
  la réservation. La réponse montre la salle conservée ; `room` seul équivaut à « rien à modifier »
  (`400`). *Alternative* : refuser toute demande contenant `room`.
- **P5. Vérifier la journée après une indisponibilité** : le message invite à vérifier la journée
  (US3-6), mais l'interface ne la relit pas d'elle-même, comme en 003, et changer la date de la vue
  ferme la modification (FR-011). Renvoyer la demande est sans danger, car elle porte des valeurs
  absolues (M6). *Alternative* : relire la journée après une indisponibilité.

## Conception

### Architecture

```text
frontend                                        backend
DayView « Modifier » ─► reduce(modifyRequested)
ModificationForm     ─► reduce(modifySubmitted)
App (effet)          ─► api.modify ──PATCH──►   modify_reservation (api.rs)
                                                  1. parse_changes      → 400
                                                  2. parse_number       → 404
                                                  3. validate_modification (domaine pur)
                                                       └─ validate_booking (inchangée)
                                                  4. remplacement en place → 200
reduce(modifyAccepted) ─► journée relue ◄────── ReservationDto
```

Détails : [data-model.md](./data-model.md) (types, décision, état de l'écran),
[contracts/api-changes.md](./contracts/api-changes.md) (API), [contracts/ui.md](./contracts/ui.md)
(écran).

### Exigences de conception établies

| Exigence | Réponse pour 004 |
|----------|------------------|
| Logique métier pure | `validate_modification` et `reduce` sont purs ; effets dans `api.rs` et `App`. |
| Horloge injectée | `now` lu une fois par requête et passé au domaine. |
| Codes stables, messages en français | Aucun code ajouté ; trois messages nouveaux (M3, M4). |
| Contrat unique | `contracts/openapi.yaml` passe en `1.3.0` à l'implémentation. |
| Tests sans réseau | Requêtes en mémoire (`oneshot`), `Api` et `fetch` simulés. |

### Branche utilisable après chaque phase

`CLAUDE.md` exige une erreur explicite pour tout comportement pas encore implémenté. Ordre conseillé à
`/speckit-tasks` :

1. **Fondations** : contrat `1.3.0`, types du domaine, routes `PATCH` répondant `501 NOT_IMPLEMENTED`.
2. **US1** : domaine complet, avec **tous** ses tests (US1 et US2) écrits d'abord ; l'API applique les
   acceptations et répond encore `501` à toute demande refusée ou illisible. Livrer les acceptations
   sans les contrôles du domaine permettrait une double réservation.
3. **US2** : l'API traduit les refus et les demandes illisibles. Ses tests échouent d'abord sur le `501`.
4. **US3** : interface. Avant cette phase, aucun bouton « Modifier » n'est affiché.
5. **Finition** : documentation, absence de `501` et de `todo!()`, essai réel, rapport versionné dans
   `specs/004-modifier-reservation/verification/`.

### Documentation à mettre à jour à l'implémentation

- `CLAUDE.md` : version du contrat (section Structure) ; parcours du relecteur de 004 (Essai réel).
- `README.md`, `backend/README.md`, `frontend/README.md` : version du contrat, opération `PATCH`.

### Risque de conflit avec 005

005 (recherche d'une salle libre) avance en parallèle et pourrait aussi modifier
`contracts/openapi.yaml`, `api.rs` et `App.tsx`. La fonctionnalité livrée en second fusionne `main` dans
sa branche, prend la version suivante du contrat et relance `./check.sh` et l'essai réel (`CLAUDE.md`).

## Stratégie de test

Salles Atlas (8) et Borée (4), date 2027-01-15 ; sauf mention, moment de la demande 2027-01-14 16:00.
« n° 1 » désigne Atlas 10:00–11:00 pour 5. Les tests sont regroupés sous `f004`.

### Adaptation des tests existants (SC-006)

Aucun résultat attendu de 001 et 002 ne change. Dans les tests de 003, deux compléments sont
nécessaires, sans retirer ni affaiblir d'assertion :

- `state.test.ts`, « état initial » : le champ `edit: null` s'ajoute à l'état attendu ;
- `App.test.tsx`, `fakeApi` : l'opération `modify` s'ajoute à l'`Api` simulée.

### Domaine (`backend/src/domain/tests.rs`)

| Test | Référence | Entrée → résultat attendu |
|------|-----------|---------------------------|
| `us1_1_changement_de_creneau` | US1-1, FR-002 | n° 1 → 14:00–15:00 : `Ok`, même numéro, même salle, 5 participants |
| `us1_2_changement_de_participants` | US1-2, FR-001 | 8 seul : `Ok`, créneau conservé |
| `us1_3_chevauche_son_ancien_creneau` | US1-3, FR-004 | 10:30–11:30 : `Ok` ; de même inclus (10:00–10:30) et englobant (09:30–11:30) |
| `us1_4_changement_de_date` | US1-4 | 2027-01-16 seul : `Ok`, 10:00–11:00 |
| `us1_8_reservation_en_cours` | US1-8 | now 01-15 10:12, 10:00–11:30 : `Ok` |
| `cl_en_cours_vers_le_futur` | cas limite | now 10:12, vers le 2027-01-16 : `Ok` |
| `cl_valeurs_identiques` | cas limite | mêmes valeurs : `Ok`, réservation identique |
| `cl_adjacent_et_autre_salle` | cas limites | n° 2 Atlas 11:00–12:00, Borée 14:00–15:00 ; n° 1 → 10:30–11:00, puis 14:00–15:00 : `Ok` |
| `us2_1_chevauche_une_autre_reservation` | US2-1 | n° 2 à 11:00–12:00 ; 10:30–11:30 : `Rule(SlotAlreadyBooked)` |
| `us2_2_capacite_depassee` | US2-2 | 9 : `Rule(CapacityExceeded { capacity: 8 })` |
| `us2_3_debut_seul_creneau_invalide` | US2-3 | début 11:00 seul : `Rule(InvalidSlot)` |
| `us2_4_non_aligne` | US2-4 | 14:20–16:00 : `Rule(MisalignedTimes)` |
| `us2_5_zero_participant` | US2-5 | 0 : `Rule(InvalidParticipants)` |
| `us2_6_creneau_dans_le_passe` | US2-6 | now 10:40, 10:00–10:30 : `Rule(SlotInPast)` |
| `us2_7_reservation_inconnue` | US2-7 | n° 99 : `UnknownReservation` |
| `us2_8_reservation_terminee` | US2-8 | now 11:00 exactement, vers le 2027-01-16 : `ReservationEnded` |
| `us2_9_priorite_capacite` | US2-9 | 10:30–11:30 et 12 participants : `Rule(CapacityExceeded)` |
| `cl_priorite_terminee_avant_invalide` | cas limite, FR-007 | terminée, fin avant début : `ReservationEnded` |
| `sc_002_equivalence_nouvelle_reservation` | SC-002 | grille de modifications : même décision que `validate_booking` sans la réservation modifiée |

### API (`backend/tests/api.rs`)

| Test | Référence | Vérification |
|------|-----------|--------------|
| `patch_creneau_200` | US1-1, FR-005 | corps complet exact ; la consultation montre une seule réservation |
| `patch_element_seul_conserve_les_autres` | US1-2, FR-001 | un cas pour chacun des quatre éléments |
| `patch_change_de_jour` | US1-4, FR-006 | absente du 15, présente le 16, n° 1 |
| `patch_libere_et_occupe` | US1-5, US1-6 | nouvelle réservation : 10:00–11:00 → `201`, 14:30–15:30 → `409` |
| `patch_puis_annulation` | US1-7 | l'annulation renvoie les valeurs modifiées |
| `patch_ne_consomme_pas_de_numero` | FR-002 | après acceptation et refus, la réservation suivante porte le n° 2 |
| `patch_refus_motif_et_etat_inchange` | US2-1 à US2-6, US2-9, SC-003 | statut, code, message ; consultation strictement identique avant et après |
| `patch_numero_inconnu_404` | US2-7 | `99`, `abc`, `0`, `007`, numéro annulé : même message |
| `patch_terminee_422` | US2-8 | message « … ne peut plus être modifiée. » ; celui de `DELETE` reste « … annulée. » |
| `patch_illisible_400` | US2-10, FR-008 | par champ : `null`, `""`, mauvais type, `25:00`, `2027-02-30`, `"abc"` ; plusieurs champs illisibles → premier dans l'ordre ; état inchangé |
| `patch_rien_a_modifier_400` | US2-10 | `{}`, `{"room":"Borée"}` : message dédié |
| `patch_corps_illisible_400` | FR-008 | corps vide, non JSON, tableau : message générique |
| `patch_illisible_avant_inconnue` | cas limite | illisible sur `99` et sur `abc` → `400` |
| `patch_sans_numero_400` | FR-008 | `/reservations` et `/reservations/` : message dédié |
| `patch_salle_ignoree` | FR-002, P4 | `room` et `participants` : seuls les participants changent |

### Front-end

| Fichier | Test | Référence |
|---------|------|-----------|
| `api.test.ts` | `modify(7, …)` → `PATCH /api/reservations/7`, en-tête JSON, quatre champs | M6 |
| `api.test.ts` | `modify` : `ok`, `refused` avec message intact, `unreachable` (réseau, 5xx, 10 s) | FR-013, FR-014 |
| `messages.test.ts` | `formatModified` : texte de contracts/ui.md §3 | FR-012 |
| `state.test.ts` | ouverture préremplie ; ignorée si une modification est ouverte ou une demande en cours | FR-010, P1 |
| `state.test.ts` | renoncer : `edit` vidé ; message de la modification effacé, message d'une autre action conservé | FR-011, P3 |
| `state.test.ts` | `roomSelected` et `dateSelected` ferment la modification | FR-011 |
| `state.test.ts` | demande unique ; acceptée, refusée, injoignable (data-model.md §5) | FR-012 à FR-014 |
| `state.test.ts` | `form` inchangé par tout événement de modification ; `edit` inchangé par réservation et annulation acceptées | FR-014, P2 |
| `App.test.tsx` | valeurs préremplies, numéro et salle affichés, focus sur « Date », aucun appel | US3-1 |
| `App.test.tsx` | acceptée : message, ordre 12:00 puis 14:00, formulaire fermé | US3-2 |
| `App.test.tsx` | renoncer : aucun appel à `modify`, ligne d'origine | US3-3 |
| `App.test.tsx` | refus : motif tel quel, 10:30 et 11:30 conservés, vue inchangée | US3-4 |
| `App.test.tsx` | autre date : vue conservée, ligne disparue, nouvelle date dans le message | US3-5 |
| `App.test.tsx` | injoignable : message distinct, saisie conservée ; second envoi accepté | US3-6, SC-005 |
| `App.test.tsx` | date vidée et participants « abc » transmis tels quels ; valeurs identiques transmises | cas limites, M6 |
| `App.test.tsx` | demande en cours : « Enregistrement en cours… », tout désactivé, un seul appel | FR-014 |
| `App.test.tsx` | changement de salle ou de date de la vue : fermeture sans appel | FR-011 |
| `App.test.tsx` | annulée entre-temps : « réservation inconnue » affiché, formulaire ouvert | cas limite, P2 |
| `App.test.tsx` | acceptée mais journée injoignable : confirmation conservée et message de vue non mise à jour | FR-012 |
| `App.test.tsx` | saisie de nouvelle réservation intacte ; libellés visibles, éléments natifs | FR-014 |

### Critères de succès

| Critère | Vérification |
|---------|--------------|
| SC-001 | `patch_creneau_200`, `patch_change_de_jour`, `patch_libere_et_occupe` |
| SC-002 | `sc_002_equivalence_nouvelle_reservation` |
| SC-003 | `patch_refus_motif_et_etat_inchange`, `patch_*_400`, `patch_*_404`, `patch_terminee_422` |
| SC-004 | relecteur, quickstart.md §3, scénario 3 |
| SC-005 | tests « refus » et « injoignable » de `App.test.tsx` |
| SC-006 | suites de 001, 002 et 003 vertes |

## Project Structure

### Documentation (this feature)

```text
specs/004-modifier-reservation/
├── spec.md
├── plan.md              # Ce fichier
├── research.md          # Décisions nouvelles (M1 à M7)
├── data-model.md        # Domaine, API, état de l'écran
├── quickstart.md        # Validation : automatique, agent, relecteur
├── contracts/
│   ├── api-changes.md   # Contrat 1.2.1 → 1.3.0
│   └── ui.md            # Libellés et messages ajoutés
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks, non créé ici
```

### Source Code (racine du dépôt)

```text
contracts/openapi.yaml      # 1.3.0
backend/
├── src/domain.rs           # + ReservationChanges, ModificationRefusal, validate_modification
├── src/domain/tests.rs     # + module f004
├── src/api.rs              # + routes PATCH, parse_changes, modify_reservation, messages
└── tests/api.rs            # + module f004
frontend/src/
├── api.ts                  # + modify
├── messages.ts             # + formatModified
├── state.ts                # + edit et événements modify*
├── components.tsx          # + bouton « Modifier », ModificationForm, SlotFields
├── App.tsx                 # + effet de modification, rendu du formulaire
└── *.test.ts(x)            # + blocs f004
```

**Structure Decision** : structure existante conservée ; aucun fichier source ni module nouveau.

## Re-vérification de la Constitution Check (après la phase 1)

| Principe | Statut | Constat |
|----------|--------|---------|
| I | ✅ | Une fonction de domaine, un gestionnaire (plus la demande sans numéro), un formulaire ; aucune dépendance. |
| II | ✅ | Les 24 scénarios d'acceptation et tous les cas limites ont un test ; l'ordre des phases permet de constater chaque échec. |
| III | ✅ | Conforme à la spec ; P1 à P5 signalés au relecteur. |
| IV | ✅ | Références présentes dans tous les artefacts. |
| V | ✅ | Commande unique inchangée. |

**Résultat** : conforme, aucune dérogation.

## Complexity Tracking

Aucune violation de la constitution : section sans objet.
