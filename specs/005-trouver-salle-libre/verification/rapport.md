# Rapport final : trouver une salle libre (005)

Date : 2026-12-29. Branche de travail `sdd/005-trouver-salle-libre-phase-6`, partie de
`feature/005-trouver-salle-libre` `d6a9bb5`. Tâches T053 à T059. La phase 6 ne modifie aucun code :
documentation et vérifications seulement. Les étapes Rouge sont consignées dans les comptes rendus
des phases 2 à 5 de ce dossier ; cette phase n'en comporte pas.

> Rapport antérieur à la livraison de 004. Intégration de `main` et contrat `1.4.0` :
> [phase-7-integration.md](./phase-7-integration.md).

## Absence d'échafaudage (T054)

- `todo!`, `unimplemented!`, `throw new Error` : aucune occurrence dans `backend/src/` et
  `frontend/src/`.
- « prochaine version » : aucune occurrence dans le code de production. Une seule dans
  `frontend/src/App.test.tsx`, dans une assertion de 005 qui vérifie justement que ce texte n'est
  pas affiché (`queryByText(/prochaine version/)` vaut `null`).
- `#[ignore]`, `.skip`, `.only`, `.todo` : aucun test concerné dans `backend/` et `frontend/src/`.

## Matrice de couverture (T055)

Noms relevés par `cargo test --locked -- --list` et `npx vitest run -t f005 --reporter=verbose`
(`npx vitest list` n'affiche pas les titres paramétrés). Résultat : 20 tests back-end et 56 tests
front-end, tous verts ; **aucune ligne sans test, aucun test à ajouter**.

Préfixes : **D** `domain::tests::f005::` ; **H** `f005::` de `backend/tests/api.rs` ;
**App**, **api**, **messages**, **search** : bloc `f005 — …` du fichier de test correspondant. Les
titres du front-end sont abrégés après leurs références lorsqu'ils restent sans ambiguïté.

### Scénarios d'acceptation

| Scénario | Tests |
|----------|-------|
| US1-1 | D `us1_1_a_us1_3_salles_assez_grandes` ; H `us1_1_salles_proposees_200` ; App « US1-1, FR-007 : un seul appel, rappel des critères, salles avec nom et capacité » |
| US1-2, US1-3 | D `us1_1_a_us1_3_salles_assez_grandes` |
| US1-4 | D `us1_4_cl1_salle_prise_sur_une_partie_du_creneau` |
| US1-5 | D `us1_5_creneaux_adjacents` |
| US1-6 | H `us1_6_salle_de_nouveau_proposee_apres_annulation` |
| US1-7 | search « US1-7, FR-006 : état initial, date du jour et rien d'autre » ; App « US1-7, FR-006 : à l'ouverture, date du jour, reste vide, ni résultat ni message » |
| US2-1 | App « US2-1, FR-008, SC-003 : « Réserver » envoie une seule demande, critères exacts, sans confirmation » |
| US2-2, US2-3 | search « US2-2, US2-3, FR-009, Q3 : foundRoomAccepted confirme… » ; App « US2-2, US2-3, US2-5, FR-009, FR-012 : vue sur la salle réservée, recherche vidée, puis Atlas seule » |
| US2-4 | search « FR-010, FR-012, US2-4 : searchFieldChanged change le critère, retire résultat et message » ; App « US2-4, FR-010 : un critère modifié retire les salles proposées » et « US2-4 : un critère modifié retire tout bouton « Réserver la salle … » » |
| US2-5 | App « US2-2, US2-3, US2-5, FR-009, FR-012 : … puis Atlas seule » ; D `us1_4_cl1_salle_prise_sur_une_partie_du_creneau` (salle prise non proposée) |
| US3-1 | D `us3_1_cl3_aucune_salle_assez_grande` ; H `us3_1_aucune_salle_assez_grande_200` ; App « US3-1, FR-005, FR-007 : aucune salle, message du système tel quel… » et « US3-1, US3-2, FR-005, SC-005 : aucune salle assez grande, puis salles déjà réservées, jamais ensemble » |
| US3-2 | D `us3_2_salles_assez_grandes_deja_reservees` ; H `us3_2_salles_deja_reservees_200` ; App « US3-1, US3-2, FR-005, SC-005 : … » |
| US3-3 | D `fr004_chaque_refus_seul` ; H `us3_3_a_us3_5_refus_422` ; App « US3-3, FR-011 : recherche refusée, motif tel quel… » et « US3-3 à US3-6, CL4, CL5, FR-011 : créneau invalide… » |
| US3-4 | D `fr004_chaque_refus_seul` ; H `us3_3_a_us3_5_refus_422` ; App « US3-3 à US3-6, … : participants invalides… » |
| US3-5 | D `us3_5_creneau_passe_ou_en_cours` ; H `us3_3_a_us3_5_refus_422` ; App « US3-3 à US3-6, … : créneau passé… » |
| US3-6 | H `us3_6_demande_illisible_400` ; App « US3-3 à US3-6, … : heure de début non choisie… » |
| US3-7 | search « FR-011, FR-012, CL10 : foundRoomRefused et foundRoomUnreachable gardent critères, résultat et journée » ; App « US3-7, FR-011 : réservation refusée… » et « US3-7, CL7, FR-011 : créneau déjà réservé… puis Atlas réservée depuis la même liste » |
| US3-8 | api « FR-012, CL9 : searchRooms sans résultat après 10 s → unreachable, réponse tardive ignorée » ; search « FR-011, FR-012 : searchRefused et searchUnreachable gardent les critères, sans résultat » ; App « US3-8, FR-012 : recherche injoignable, puis relancée avec succès sans recharger » et « US3-8, CL9, FR-012 : recherche sans réponse en 10 s… » |

### Cas limites

| # | Tests |
|---|-------|
| CL1 | D `us1_4_cl1_salle_prise_sur_une_partie_du_creneau` |
| CL2 | D `cl2_autre_date_ou_autre_salle_sans_effet` |
| CL3 | D `us3_1_cl3_aucune_salle_assez_grande` |
| CL4 | D `cl4_priorite_des_refus` ; H `us3_3_a_us3_5_refus_422` ; App « US3-3 à US3-6, CL4, CL5, FR-011 : … » |
| CL5 | D `fr004_chaque_refus_seul` ; H `us3_3_a_us3_5_refus_422` ; App « US3-3 à US3-6, CL4, CL5, FR-011 : horaires non alignés… » |
| CL6 | H `cl6_recherche_repetee_sans_effet` |
| CL7 | App « US3-7, CL7, FR-011 : créneau devenu passé, refus pour Borée… » |
| CL8 | search « FR-010, CL8 : bookAccepted et cancelAccepted retirent le résultat, gardent les critères » ; App « FR-010, CL8 : réservation puis annulation acceptées dans la vue retirent les salles » |
| CL9 | api « FR-012, CL9 : … » ; search « FR-012, CL9 : searchFieldChanged et searchSubmitted ignorés si l'une des zones est occupée » et les deux « CL9 : (complément) … » ; App « FR-012, Q3 : « Recherche en cours… », contrôles… désactivés » et « US3-8, CL9, FR-012 : … » |
| CL10 | messages « FR-012, CL10 : réservation injoignable, avec la salle et la date » ; search « FR-011, FR-012, CL10 : … » ; App « CL10, FR-012 : réservation injoignable… » et « CL10, Q1, FR-012 : réservation sans réponse en 10 s… » |
| CL11 | App « CL11, FR-009 : réservation acceptée mais journée non relue, confirmation et panne ensemble » |

SC-002 : D `sc002_equivalence_avec_la_reservation` et H `sc002_salles_proposees_reservables`.
SC-005 : api « FR-005, SC-005 : résultat conforme → ok, liste vide sans message → unreachable » et
les tests App de US3.

## Concordance du contrat (T056)

- `openapi-spec-validator contracts/openapi.yaml` : `OK`.
- Le fragment de `contracts/api-changes.md` et `contracts/openapi.yaml` ont été comparés après
  lecture YAML : opération `/available-rooms` et schéma `AvailableRooms` identiques, texte de la
  section « Erreurs » identique, version `1.3.0`.
- `backend/src/api.rs` : même chemin, mêmes paramètres (`date`, `start`, `end`, `participants`), mêmes
  champs (`rooms`, `message` présent seulement si la liste est vide). Les constantes de messages
  se retrouvent à l'identique dans le contrat ; le message « aucune salle assez grande » observé
  à l'essai réel est celui de l'exemple.
- `frontend/src/api.ts` : même chemin derrière le préfixe `/api`, mêmes paramètres et champs. Une
  liste vide sans `message` est hors contrat, donc traitée comme une indisponibilité (SC-005).
- `contracts/ui.md` §2 : les deux textes d'indisponibilité de `frontend/src/messages.ts` sont
  identiques.

## Non-régression de 001 à 003 (T057, SC-006)

- Listes régénérées, puis `LC_ALL=C comm -23 <référence> <nouvelle liste>` : aucune ligne, ni pour le
  back-end (85 tests de référence, 105 lignes aujourd'hui) ni pour le front-end (52 de référence,
  103 aujourd'hui, un titre paramétré comptant pour une seule ligne ; 108 tests exécutés).
- Différence avec `910b6a5` (`git merge-base origin/main HEAD`) : `backend/tests/api.rs` et
  `backend/src/domain/tests.rs` ne reçoivent que des ajouts (`mod f005`). Dans le front-end, les
  seules lignes de test remplacées sont des imports et le `return` de `fakeApi`, qui reçoit
  `searchRooms`. Aucune assertion de 001 à 003 n'a changé.
- `main` n'a pas avancé depuis la création de la branche : aucune fusion n'est nécessaire à ce jour.

## Essai réel complet (T058)

API (`TZ=Europe/Paris cargo run`) et serveur Vite (`npm run dev`) lancés, J = 2026-12-30, toutes les
requêtes à travers le proxy. `http://127.0.0.1:5173/` : `200`, avec `<div id="root">`.
`cargo test --locked f005` : 20 réussis ; `npx vitest run -t f005` : 56 réussis.

| # (`quickstart.md` §2) | Résultat |
|---|----------|
| 1 | `200`, Borée (4) puis Atlas (8), sans `message` |
| 2 | `200`, Atlas seule |
| 3 | `200`, `rooms` vide, « Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8. » |
| 4 | `201`, Borée, `number: 1` |
| 5 | `200`, Atlas seule |
| 6 | `200`, Borée puis Atlas |
| 7 | `422 INVALID_SLOT` |
| 8 | `422 MISALIGNED_TIMES` |
| 9 | `422 INVALID_PARTICIPANTS` |
| 10 | `422 SLOT_IN_PAST` |
| 11 | `400 INVALID_REQUEST`, « Choisissez une heure de début. » |
| 12 | `400 INVALID_REQUEST`, « Indiquez le nombre de participants (un nombre entier). » |

Fonctions de 001 à 003 :

| Requête | Résultat |
|---------|----------|
| Liste des salles | `200`, Atlas puis Borée |
| Réserver Atlas J 14:00–15:00 pour 5 | `201`, `number: 2` |
| Journée d'Atlas | `200`, la réservation 2 |
| Même demande une seconde fois | `409 SLOT_ALREADY_BOOKED` |
| Borée pour 5 | `422 CAPACITY_EXCEEDED` |
| Date vide | `400 INVALID_REQUEST`, « Indiquez une date valide. » |
| Annuler la réservation 2 | `200` ; la journée d'Atlas est vide et Atlas de nouveau proposée |
| L'annuler encore | `404 RESERVATION_NOT_FOUND` |

Commande 6 relancée après **chacun** des dix refus : toujours `200`, même résultat. SC-004 : chaque
recherche a répondu en moins de 0,1 s (temps de l'API à travers le proxy, sans l'affichage).
Les deux processus ont ensuite été arrêtés, ports 3000 et 5173 fermés.

## Vérification de référence (T059)

`./check.sh` : vert (formatage, lint, typage ; 105 tests back-end, 108 tests front-end).

## Choix Q1 à Q4 du plan, appliqués et à confirmer par le relecteur

- **Q1** : toute demande envoyée depuis l'une des deux zones efface les messages des deux. Changer la
  salle ou la date de la vue de la journée efface la confirmation d'une réservation issue de la
  recherche, pas un refus ni une panne affichés dans la zone de recherche.
- **Q2** : la zone de recherche est absente tant que la liste des salles n'est pas chargée.
- **Q3** : le panneau d'annulation ouvert est désactivé pendant toute demande, et fermé quand une
  réservation issue de la recherche est acceptée.
- **Q4** : un paramètre répété dans l'appel à l'API prend sa dernière valeur
  (H `q4_parametre_repete_derniere_valeur`).

## Reste à faire avant la livraison, **non réalisé par l'agent**

- Le parcours du relecteur dans un navigateur : les 14 étapes de `quickstart.md` §3, sur
  `feature/005-trouver-salle-libre` après la fusion de la PR `sdd:done`. L'étape 14 porte **SC-001** :
  étapes 2 et 5 refaites au clavier seul et chronométrées, en moins de 30 secondes.
- Si `main` a avancé d'ici là (par exemple avec 004), fusionner `main` dans la branche, prendre la
  version de contrat suivante en cas de conflit, puis relancer `./check.sh` et l'essai réel
  (`CLAUDE.md`).
- La PR vers `main`, ouverte et fusionnée par l'humain.
