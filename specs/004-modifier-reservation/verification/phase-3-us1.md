# Compte rendu : phase 3 (User Story 1, T008 à T023)

Date : 2026-12-29. Branche de travail partie de `feature/004-modifier-reservation` `7fba442`. Lu par
T065 (rapport final).

## Étape Rouge (T018)

`cargo test --locked --no-fail-fast`, avec le corps provisoire de `validate_modification` (T017) :

| Suite | Attendu | Constaté |
|-------|---------|----------|
| Domaine, `f004` (T008 à T012) | 19 échecs, `UnknownReservation` au lieu du résultat | 19 échecs, tous avec `left: Err(UnknownReservation)` |
| `us2_7_reservation_inconnue` | échec du contrôle sur le n° 1 | conforme (le refus du n° 99 passe, le contrôle échoue) |
| API, `f004` (T013 à T016) | 7 échecs, `501` au lieu de `200` | 7 échecs, tous avec `left: 501`, `right: 200` |
| Tests de 001 à 003 (back-end) | verts | 49 de domaine et 36 d'API verts |

## Étape Vert (T022)

`cargo test --locked` : 68 tests de domaine (49 + 19) et 43 d'API (36 + 7), tous verts. Aucun test
existant n'a été modifié.

## Décisions d'implémentation

- `parse_changes` renvoie déjà `Result<ReservationChanges, ApiError>` ; dans cette phase, toute erreur
  est `ApiError::not_implemented()`. T031 n'a donc qu'à y mettre les erreurs `400`.
- `parse_present` lit un élément : clé absente → conservé, clé présente mais illisible → erreur. T031
  devra lui passer le message du champ. L'ordre date, début, fin, participants est déjà en place.
- Le corps est analysé avant le numéro (research.md M4) ; en phase 3, ce n'est pas observable, les
  deux cas répondant `501`.
- `modify_without_number` est inchangée et répond `501` jusqu'à T031.
- La grille de SC-002 combine 720 demandes, à un moment où la n° 1 est en cours (10:40), pour
  atteindre aussi « créneau dans le passé ».

## Point de contrôle (T023)

- `./check.sh` : vert (68 tests de domaine, 43 d'API, 52 de front-end).
- `grep -rnE "todo!|unimplemented!|panic!" backend/src frontend/src` : aucune occurrence.
- Essai réel (`TZ=Europe/Paris cargo run`, le 2026-12-29). Chaque `501` est suivi d'une consultation
  d'Atlas du 2027-01-15 en `200`, strictement identique :

| Requête | Résultat |
|---------|----------|
| `POST /rooms/Atlas/reservations` (2027-01-15, 10:00–11:00, 5) | `201`, n° 1 |
| `PATCH /reservations/1` 10:30–11:30, 6 participants | `200`, n° 1, Atlas ; seule réservation de la journée |
| `POST /rooms/Atlas/reservations` (2027-01-15, 12:00–13:00, 4) | `201`, n° 2 |
| `PATCH /reservations/1` 12:30–13:30 (chevauche la n° 2) | `501` |
| `PATCH /reservations/1` `{"participants":9}` | `501` |
| `PATCH /reservations/99` et `/reservations/abc` `{"participants":3}` | `501` |
| `PATCH /reservations/1` `{"participants":null}` | `501` |
| `PATCH /reservations/1` `{"date":"2027-02-30","participants":3}` | `501`, participants non modifiés |
| `PATCH /reservations/1` `{}`, puis `{pas du json` | `501` |
| `PATCH /reservations` `{"participants":3}` | `501` |
| `PATCH /reservations/1` `{"date":"2027-01-16"}` | `200`, n° 1 |
| `POST /rooms/Atlas/reservations` (2027-01-15, 10:30–11:30, 2) | `201`, n° 3 (créneau libéré) |
| `DELETE /reservations/1` | `200`, valeurs modifiées |

L'API a été arrêtée. Le front-end n'est pas touché : pas d'essai par le proxy dans cette phase.
