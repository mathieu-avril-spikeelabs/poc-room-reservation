# Compte rendu : phase 4 (User Story 2, T024 à T034)

Date : 2026-12-29. Branche de travail partie de `feature/004-modifier-reservation` `64911a0`. Lu par
T065 (rapport final).

## Étape Rouge (T029)

`cargo test --locked --no-fail-fast` : les 9 nouveaux tests d'API échouent, tous avec `left: 501`.

| Test | Statut attendu par la première assertion en échec |
|------|-----------------------------|
| `patch_refus_motif_et_etat_inchange` (T024) | `409` |
| `patch_numero_inconnu_404` (T025) | `404` |
| `patch_terminee_422` (T025) | `422` |
| `patch_illisible_400`, `patch_rien_a_modifier_400` (T026) | `400` |
| `patch_corps_illisible_400`, `patch_illisible_avant_inconnue`, `patch_sans_numero_400` (T027) | `400` |
| `patch_ne_consomme_pas_de_numero` (T028) | `422` |

Un test s'arrête à son premier cas en échec : les cas suivants d'un même test n'ont pas été constatés
en échec un par un. Les 68 tests de domaine et les 43 tests d'API antérieurs, dont les 7 de la phase 3,
restaient verts.

## Étape Vert (T033)

- Après T030 seule : 4 des 9 tests passent (motifs de FR-007) ; les 5 tests de demandes illisibles
  échouent encore.
- Après T031 et T032 : 68 tests de domaine et 52 d'API (43 + 9), tous verts. Aucun test existant n'a
  été modifié.

## Décisions d'implémentation

- « Réservation inconnue » réutilise la réponse de l'annulation (`CancellationRefusal`) et les motifs 3
  à 8 celle de `Refusal` : aucun texte existant n'est recopié dans `api.rs`.
- Trois messages nouveaux, repris de `contracts/api-changes.md` : réservation terminée (modification),
  numéro absent (modification), rien à modifier.
- `parse_present` reçoit le message du champ, comme prévu en phase 3.
- Les tests de refus comparent la consultation des deux salles le 2027-01-15 et le 2027-01-16.
- `patch_terminee_422` part d'un stockage pré-rempli : à 11:00, le créneau 10:00–11:00 ne peut plus
  être réservé par l'API.

## Point de contrôle (T034)

- `./check.sh` : vert (68 tests de domaine, 52 d'API, 52 de front-end).
- `grep -rnE "NOT_IMPLEMENTED|not_implemented" backend/src` et
  `grep -rnE "todo!|unimplemented!|panic!" backend/src frontend/src` : aucune occurrence.
- Essai réel (`TZ=Europe/Paris`, binaire de `cargo run`, directement sur l'API, J = 2026-12-30). Départ : n° 1
  10:00–11:00 pour 5, n° 2 11:00–12:00 pour 2. Chaque refus est suivi d'une consultation en `200`,
  strictement identique :

| # | Requête `PATCH /reservations…` | Résultat |
|---|--------------------------------|----------|
| 1 | `/1` `{"participants":8}` | `200`, n° 1, 10:00–11:00, 8 |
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

  Compléments : `/` sans numéro → `400` ; corps non JSON → `400`, message générique ; `/007` → `404` ;
  date 2020-01-01 → `422 SLOT_IN_PAST` ; 0 participant → `422 INVALID_PARTICIPANTS`. État final : n° 1
  09:30–10:30 pour 8 et n° 2 ; la nouvelle réservation reçoit le n° 3 ; `DELETE /reservations/1` →
  `200`, puis `PATCH /reservations/1` → `404`.

L'API a été arrêtée. « Réservation terminée » dépend de l'heure : seul le test à horloge fixée la
couvre. Le front-end n'est pas touché : pas d'essai par le proxy dans cette phase.
