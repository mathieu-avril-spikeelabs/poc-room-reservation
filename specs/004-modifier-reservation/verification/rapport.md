# Rapport de vérification finale : 004 — Modification d'une réservation

Date : 2026-12-29. Phase 6 (T058 à T065), branche de travail partie de
`feature/004-modifier-reservation` `bdc0fd3`. État durable lu par le relecteur de la PR `sdd:done`.
Comptes rendus des phases précédentes : [phase 2](./phase-2-fondations.md), [phase 3](./phase-3-us1.md),
[phase 4](./phase-4-us2.md), [phase 5](./phase-5-us3.md).

Environnement : Node.js 22.24.0, cargo 1.100.1.

**Résultat** : aucun écart fonctionnel, aucun code modifié dans cette phase. Restent au relecteur les
12 scénarios du navigateur (§7), dont la mesure de SC-004.

## 1. `./check.sh` et tests (T061)

`./check.sh` le 2026-12-29 sur le commit `e955211` : **vert**. Back-end : 68 tests de domaine et 52
d'API ; front-end : 85 tests ; formatage, lint et typage sans erreur.

| Partie | Tests `f004` | Détail |
|--------|--------------|--------|
| Back-end | 35 | domaine 19, API 16 (`cargo test --locked f004`) |
| Front-end | 33 | `api` 5, `messages` 1, `state` 11, `App` 16 (`npx vitest run -t f004`) |

- Tous les tests nommés dans T008 à T016 et T024 à T028 sont dans `cargo test --locked -- --list`, sous
  `f004`. Les cas de T036 à T048 sont tous présents, sous `f004 — <fichier>`.
- `#[ignore]`, `.skip`, `.only`, `.todo` dans `backend/` et `frontend/src/` : aucune occurrence.

## 2. Matrice de couverture (T063)

Chaque test cité par l'[annexe de tasks.md](../tasks.md#annexe--matrice-de-couverture) est présent et
vert ; le contenu des tests a été relu face à la spec.

- [x] US1-1 à US1-8 (8/8)
- [x] US2-1 à US2-10 (10/10)
- [x] US3-1 à US3-6 (6/6)
- [x] Cas limites CL1 à CL14 (14/14)
- [x] FR-001 à FR-014 (14/14)
- [x] Points P1 à P5
- [x] SC-001, SC-002, SC-003, SC-005, SC-006
- [ ] SC-004 : à mesurer par le relecteur (§7, scénario 3)

## 3. Invariants (T062)

Comparaison avec `git merge-base origin/main HEAD` = `910b6a5`, qui est aussi la tête de `main` :

- Les 137 tests de [tests-reference-avant-004.txt](./tests-reference-avant-004.txt) (85 au back-end, 52
  au front-end) existent toujours et sont verts.
- `validate_booking` est identique, ligne pour ligne.
- Tests existants du back-end : aucune ligne changée. Front-end : les deux compléments de T035 et
  l'import de `formatModified` dans `App.test.tsx` et `messages.test.ts` (§6).
- `check.sh`, `Cargo.toml`, `Cargo.lock`, `backend/Cargo.toml`, `frontend/package.json`,
  `frontend/package-lock.json` et les autres dossiers de `specs/` : aucune différence.

## 4. Documentation, relecture et contrat (T058, T059, T060)

- **T058** : `backend/README.md`, `frontend/README.md`, `README.md` et `CLAUDE.md` complétés.
- **T059** : chaque ajout de `domain.rs`, `api.rs` et `frontend/src/` cite son exigence ; aucune règle
  métier côté client ; aucune abstraction hors plan. Le `grep` de T059 (`todo!`, `unimplemented!`,
  `panic!`, `NOT_IMPLEMENTED`) ne renvoie rien : plus aucun `501`.
- **T060** : `contracts/openapi.yaml` `1.3.0` est valide (`openapi-spec-validator` 0.9.0). Statuts,
  codes et messages de `PATCH` conformes : comparaison par relecture et par les tests d'API, qui
  vérifient le corps exact. Lors de l'essai réel, chaque réponse de l'API à une demande `PATCH` du
  tableau du §5 a aussi été validée par rapport au schéma déclaré pour son statut. `api.ts` envoie
  `PATCH /reservations/{number}` avec les quatre éléments de `ReservationChanges`.

## 5. Essai réel et quickstart (T064)

`quickstart.md` §1 : vert (§1 ci-dessus). §2, sur un stockage vide, à travers le proxy de Vite
(`TZ=Europe/Paris`, J = 2026-12-30), par un script HTTP qui rejoue les commandes `curl` : page en `200`
avec `<div id="root">`. Après chaque refus, la consultation répond `200` et est strictement identique.

| # | `PATCH /api/reservations…` | Résultat |
|---|----------------------------|----------|
| 1 | `/1` `{"participants":8}` | `200`, 10:00–11:00, 8 |
| 2 | `/1` 10:30–11:30 | `409 SLOT_ALREADY_BOOKED` |
| 3 | `/1` 09:30–10:30 | `200` |
| 4 | `/1` `{"participants":9}` | `422 CAPACITY_EXCEEDED`, 8 au maximum |
| 5 | `/1` `{"start":"10:30"}` | `422 INVALID_SLOT` |
| 6 | `/1` 14:20–16:00 | `422 MISALIGNED_TIMES` |
| 7 | `/99` `{"participants":2}` | `404 RESERVATION_NOT_FOUND` |
| 8 | `/99` `{"date":"2027-02-30"}` | `400`, « Indiquez une date valide. » |
| 9 | `/1` `{"participants":null}` | `400`, message des participants |
| 10 | `/1` `{}` | `400`, « Indiquez au moins un élément à modifier… » |
| 11 | (sans numéro) `{"participants":2}` | `400`, « Indiquez le numéro de la réservation à modifier. » |
| + | `/1`, corps non JSON | `400`, « La demande n'a pas pu être lue… » |
| + | `/1` `{"date":"2020-01-01"}` | `422 SLOT_IN_PAST` |
| + | `/1` `{"participants":0}` | `422 INVALID_PARTICIPANTS` |

État final : n° 1 09:30–10:30 pour 8, n° 2 11:00–12:00 pour 2 ; la nouvelle réservation reçoit le n° 3.
`DELETE /1` → `200` avec les valeurs modifiées, puis `PATCH /1` → `404`. API arrêtée → `502` du proxy ;
API relancée (stockage vide) → `PATCH /2` `404`, consultation en `200`. L'API et Vite ont été arrêtés
par leur identifiant de processus ; les ports 3000 et 5173 ne répondent plus.

`RESERVATION_ENDED` dépend de l'heure : il n'est couvert que par les tests à horloge fixée
(`us2_8_reservation_terminee`, `patch_terminee_422`).

## 6. Écarts et points du plan

- T062 n'autorise que les compléments de T035 dans les tests existants. S'y ajoute l'import de
  `formatModified`, nécessaire aux tests `f004` des mêmes fichiers ; aucune assertion n'est touchée.
  Conservé.

Points P1 à P5 de `plan.md`, appliqués tels que proposés. Aucune décision explicite du relecteur n'a été
trouvée dans le dépôt : elle reste à confirmer.

| Point | Comportement livré |
|-------|--------------------|
| P1 | « Modifier » désactivé tant qu'une modification est ouverte |
| P2 | « Annuler » reste actif ; le formulaire reste ouvert même si sa réservation est annulée |
| P3 | Renoncer n'efface que le message de cette modification |
| P4 | `room` ignoré ; `room` seul → `400` « rien à modifier » |
| P5 | Après une indisponibilité, la journée n'est pas relue d'elle-même |

## 7. À faire par le relecteur humain

Dans un navigateur, sur `feature/004-modifier-reservation` après la fusion de la PR `sdd:done`, dérouler
[quickstart.md §3](../quickstart.md#3-parcours-du-relecteur-humain-navigateur) :

- [ ] 1. Ouverture : formulaire prérempli, focus sur « Date » (US3-1)
- [ ] 2. Renoncer : aucune requête, ligne inchangée (US3-3)
- [ ] 3. Modifier le créneau et enregistrer (US3-2, FR-014) — **SC-004 : moins de 30 s, durée à consigner**
- [ ] 4. Chevauchement : motif affiché, saisie conservée (US3-4)
- [ ] 5. Capacité dépassée (US2-2, FR-013)
- [ ] 6. Date vidée (cas limite)
- [ ] 7. Changement de date : vue conservée, ligne disparue (US3-5)
- [ ] 8. Changement de la salle de la vue : modification abandonnée (FR-011)
- [ ] 9. API arrêtée : message « injoignable », saisie conservée (US3-6)
- [ ] 10. API relancée : « Réservation inconnue… » (cas limite)
- [ ] 11. Parcours au clavier seul (FR-014)
- [ ] 12. Réserver puis annuler, comme avant (SC-006)

Ensuite, livraison vers `main` selon `CLAUDE.md` ; si `main` a avancé (005 par exemple), la fusionner
d'abord et relancer `./check.sh` et l'essai réel.
