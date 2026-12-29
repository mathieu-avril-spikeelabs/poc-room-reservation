# Compte rendu : phases 1 et 2 (Setup et Fondations)

Date : 2026-12-29. Branche de travail partie de `feature/004-modifier-reservation` `a701d99`. Lu par
T065 (rapport final). La phase 1 ne modifie aucun fichier de code : elle est traitée avec la phase 2.

## Phase 1 (T001, T002)

- `./check.sh` sur la branche de la fonctionnalité : vert (49 tests de domaine, 36 d'API, 52 de
  front-end).
- Liste de référence : [`tests-reference-avant-004.txt`](./tests-reference-avant-004.txt) (85 tests
  back-end, 52 front-end ; lignes `Running target/…` retirées, elles changent à chaque compilation).

## Étape Rouge

Sans objet : ces phases n'ajoutent ni règle métier ni test. Le `501` est transitoire et vérifié par
`curl`, sans test automatisé (`tasks.md`, « Branche utilisable »). Le premier Rouge est T018.

## Décisions d'implémentation

- Les deux gestionnaires `PATCH` n'ont aucun paramètre : ils ne lisent ni le corps ni le numéro et
  n'accèdent pas au `Store`. Toute demande, même illisible, répond donc `501` dans cette phase.
- `ApiError::not_implemented()` est privée au module `api` ; T032 la supprime.
- `ReservationChanges` et `ModificationRefusal` sont déclarés mais pas encore utilisés.

## Point de contrôle (T007)

- `./check.sh` : vert, mêmes nombres de tests qu'en phase 1.
- `openapi-spec-validator contracts/openapi.yaml` (installé hors du dépôt) : OK (contrat `1.3.0`).
- Comparaison avec `contracts/api-changes.md` : les deux opérations `patch` et `ReservationChanges`
  sont identiques au fragment ; les autres opérations et composants sont inchangés, sauf
  `Reservation.number`, dont la description change comme prévu.
- `grep -rnE "todo!|unimplemented!|panic!" backend/src frontend/src` : aucune occurrence.
- Essai réel (`TZ=Europe/Paris cargo run`, J = 2026-12-30), chaque refus étant suivi d'une consultation
  d'Atlas pour J en `200`, inchangée :

| Requête | Résultat |
|---------|----------|
| `POST /rooms/Atlas/reservations` (J, 10:00–11:00, 5) | `201`, `number: 1` |
| `PATCH /reservations/1` `{"participants":8}` | `501 NOT_IMPLEMENTED`, message annoncé |
| `PATCH /reservations` `{"participants":8}` | `501 NOT_IMPLEMENTED` |
| `PATCH /reservations/` `{"participants":8}` | `501 NOT_IMPLEMENTED` |
| `PATCH /reservations/1` corps `{pas du json` | `501 NOT_IMPLEMENTED` |
| `POST /rooms/Atlas/reservations` avec `start: ""` | `400 INVALID_REQUEST` |
| `DELETE /reservations` | `400 INVALID_REQUEST` |
| `DELETE /reservations/1` | `200`, puis journée vide |

L'API a été arrêtée. Le front-end n'est pas touché (seule la version du contrat change dans son
README) : pas d'essai par le proxy dans cette phase.
