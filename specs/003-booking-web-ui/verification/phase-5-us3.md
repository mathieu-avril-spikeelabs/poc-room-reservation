# Compte rendu : phase 5 (User Story 3 — annuler une réservation affichée, après confirmation)

Date : 2026-12-17. Branche de travail partie de `main` `5e4010f`. Lu par T106 (rapport final).

## Étape Rouge (T067)

Commande : `cd frontend && npx vitest run -t f003` (tests T062 à T066 et T064b écrits, aucun
code) : 6 tests en échec, 28 verts (toutes les phases précédentes).

| Tests | Échec attendu | Échec constaté |
|-------|---------------|----------------|
| T062 `formatCancelled` | export absent | `TypeError: formatCancelled is not a function` |
| T063 « renoncer à annuler » | état inchangé | `expected null to deeply equal { number: 7, room: 'Atlas', …(4) }` (`confirmCancel` resté `null`) |
| T064 « annulation acceptée » | état inchangé | `expected null to deeply equal { action: 'cancel', number: 7 }` |
| T064b « refus ou panne d'annulation » | `pending` resté `{action: "cancel", …}` | `expected null to deeply equal { action: 'cancel', number: 7 }` : l'échec survient un cran plus tôt, `cancelConfirmed` n'étant pas encore implémenté (`pending` jamais passé à `cancel`). Même cause : transitions d'annulation absentes. |
| T065 « US3-1, US3-2 » | bouton introuvable | `Unable to find an accessible element with the role "button" and name "Annuler la réservation n° 7"` |
| T066 « US3-3, US3-4 » | bouton introuvable | idem |

Pour pouvoir simuler `api.cancel`, `fakeApi` d'`App.test.tsx` reçoit un troisième paramètre
facultatif `cancelImpl` et renvoie l'espion `cancel` (sans effet sur les tests existants).

## Vert

- Après T068, T069 : `state` 10/10, `messages` 2/2.
- Après T070, T071 : front-end 34 tests verts (`slots` 3, `messages` 2, `api` 6, `state` 10,
  `App` 12) ; `npm run check` vert.

## Décisions d'implémentation

- `cancelConfirmed` n'agit que si aucune demande n'est en cours et qu'un panneau est ouvert
  (`confirmCancel != null`) ; il prend le numéro dans `confirmCancel`.
- `cancelRefused` / `cancelUnreachable` remettent seulement `pending` à `null` si la demande en
  cours est une annulation (provisoire jusqu'à US4, T064b).
- `App` appelle `api.cancel(number)` dans un effet déclenché par le numéro de `pending = cancel`
  (un seul appel par demande) ; la relecture part de `cancelAccepted` (effet de journée existant).
- `CancelConfirmation` est rendu sous la journée ; c'est un `<div role="group">` nommé par son
  texte (`aria-labelledby`), comme l'impose contracts/ui.md §1. La règle Biome
  `lint/a11y/useSemanticElements` (qui propose `<fieldset>`) est désactivée sur cette seule ligne
  avec un commentaire citant le contrat.
- `Échap` est traité par `onKeyDown` sur le panneau (le focus y est, sur « Renoncer »).
- Le bouton « Annuler » de chaque ligne est désactivé tant qu'une demande est en cours (P3) ; le
  panneau, fermé par `cancelConfirmed`, n'est pas affiché pendant la demande d'annulation.

## Point de contrôle (T072)

- `cd frontend && npx vitest run -t f003` : 34 tests verts (T062 à T066 et T064b compris).
- `./check.sh` : vert (back-end 49 + 33 tests ; front-end 34 tests), « Toutes les
  vérifications passent ».
- `grep -rnE "todo!|unimplemented!" backend/src frontend/src` : aucune occurrence.
- Essai réel, rôle de l'agent (API `TZ=Europe/Paris cargo run`, interface `npm run dev`,
  J+1 = 2026-12-18), à travers le proxy `http://127.0.0.1:5173/api/…` :

| Requête | Résultat |
|---------|----------|
| `GET :5173/` | `200`, `<div id="root">` |
| `GET :5173/api/rooms` | `200` Atlas (8), Borée (4) |
| `POST …/Atlas/reservations` J+1 10:00–11:00, 5 | `201` n° 1 |
| `POST …/Atlas/reservations` J+1 10:30–11:30, 3 | `409 SLOT_ALREADY_BOOKED` |
| `GET …/Atlas/reservations?date=J+1` | `200`, n° 1 seule |
| `POST …/Atlas/reservations` J+1 14:00–15:00, 2 | `201` n° 2 |
| `DELETE /api/reservations/` (numéro vide) | `400 INVALID_REQUEST` |
| `DELETE /api/reservations/9999` | `404 RESERVATION_NOT_FOUND` |
| `DELETE /api/reservations/abc` | `404 RESERVATION_NOT_FOUND` |
| `GET …/Atlas/reservations?date=J+1` après les refus | `200`, n° 1 et n° 2 |
| `GET /api/rooms` après les refus | `200` |
| `DELETE /api/reservations/2` | `200`, réservation n° 2 renvoyée |
| `DELETE /api/reservations/2` de nouveau | `404 RESERVATION_NOT_FOUND` |
| `GET …/Atlas/reservations?date=J+1` | `200`, n° 1 seule |

- Chromium headless (complément) : date J+1 ; bouton de texte « Annuler » et de nom
  « Annuler la réservation n° 1 » ; panneau « Annuler la réservation n° 1 (10:00–11:00) ? »,
  focus sur « Renoncer » ; `Échap` ferme le panneau. **Annulation refusée** : panneau rouvert,
  n° 1 supprimée par ailleurs (`DELETE` direct sur l'API), « Confirmer l'annulation » → `404` ;
  aussitôt après, panneau fermé, ligne n° 1 conservée, bouton « Annuler » et « Réserver »
  actifs, aucun message (attendu jusqu'à US4). **Annulation acceptée** : 16:00–17:00 pour 3
  réservé (« Réservation n° 3 confirmée … »), puis annulé → « Réservation n° 3 annulée : salle
  Atlas, le 2026-12-18, de 16:00 à 17:00, pour 3 participant(s). », journée relue sans action :
  « Aucune réservation pour cette salle ce jour-là. ». Aucune erreur JavaScript de page.
  `GET /api/rooms` `200` ensuite.

Tous les processus lancés (API, Vite) ont été arrêtés.
