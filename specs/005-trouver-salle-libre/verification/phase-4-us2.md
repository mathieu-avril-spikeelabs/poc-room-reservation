# Compte rendu : phase 4 (US2, réserver directement une salle proposée)

Date : 2026-12-29. Branche de travail `sdd/005-trouver-salle-libre-phase-4`, partie de
`feature/005-trouver-salle-libre` `cb8096e`. Lu par T057 et T059.

## Étape Rouge (T040)

`(cd frontend && npx vitest run -t f005)` : 13 tests en échec, 32 réussis (les 31 de la phase 3 et
un garde-fou). Les 52 tests de `f003` restent verts.

| Fichier | Échec attendu | Échec constaté |
|---------|---------------|----------------|
| `messages.test.ts` | texte absent | 1 sur 1 : `formatFoundRoomUnreachable is not a function` |
| `search.test.ts` | événements `foundRoom…` sans effet | 7 sur 7 : état inchangé, `pending` et `message` à `null`, résultat conservé |
| `App.test.tsx` | bouton « Réserver la salle Borée » introuvable | 5 sur 6 : bouton introuvable, ou liste de boutons vide |

Seul test déjà vert : « US2-4 : un critère modifié retire tout bouton », garde-fou admis par T040.

Au premier lancement, trois tests « événement ignoré » de `search.test.ts` passaient aussi, faute
d'effet des événements inconnus. Ils ont reçu un témoin positif (le même événement agit quand il est
recevable), puis ont été constatés en échec.

## Vert (T043)

- 97 tests front-end : les 52 de référence, tous présents, et 45 de `f005`.
- Aucune assertion de 001 à 003 modifiée, aucune assertion de la phase 3 non plus. Dans
  `App.test.tsx`, deux aides de `f005` changent : `fillSearch` accepte une date, et `foundRooms` lit
  le texte des lignes sans celui de leur bouton.

## Essai réel (T044)

API (`TZ=Europe/Paris cargo run`) et serveur Vite lancés, J = 2026-12-30, à travers le proxy.
`http://127.0.0.1:5173/` : `200`, avec `<div id="root">`. Commandes de `quickstart.md` §2 :

| # | Résultat |
|---|----------|
| 1 | `200`, Borée (4) puis Atlas (8), sans `message` |
| 2 | `200`, Atlas seule |
| 3 | `200`, `rooms` vide, « Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8. » |
| 4 | `201`, Borée, `number: 1` (US2-1) |
| 5 | `200`, Atlas seule |
| 6 | `200`, Borée puis Atlas |
| 7 | `422 INVALID_SLOT` |
| 8 | `422 MISALIGNED_TIMES` |
| 9 | `422 INVALID_PARTICIPANTS` |
| 10 | `422 SLOT_IN_PAST` |
| 11 | `400 INVALID_REQUEST`, « Choisissez une heure de début. » |
| 12 | `400 INVALID_REQUEST`, « Indiquez le nombre de participants (un nombre entier). » |
| Borée une seconde fois, même créneau | `409 SLOT_ALREADY_BOOKED` (US3-7) ; la journée de Borée ne contient toujours qu'une réservation |
| `chercher $J 10:00 11:00 3` ensuite | `200`, Atlas seule (US2-5) |

Commande 6 relancée après chacun des refus 7 à 12 et après le `409` : toujours `200`, même résultat.

**Complément, hors protocole de l'agent** : comme en phase 3, l'interface a été pilotée dans un
Chromium sans affichage par un script non versionné. Cela ne remplace pas le parcours du relecteur
(`quickstart.md` §3).

- « Réserver » sur Borée : un seul `POST`, critères exacts ; confirmation avec numéro ; vue sur Borée
  à la date réservée, avec la réservation ; recherche vidée sauf la date ; « Nombre de participants »
  de la journée intact.
- Recherche relancée : Atlas seule, confirmation disparue.
- Borée réservée entre-temps par un autre client : motif du système, liste en place ; « Réserver »
  sur Atlas aboutit et le refus disparaît.
- Fin avant début : motif du système.
- API arrêtée avant « Réserver » : « … la réservation de la salle Borée n'a pas pu être
  confirmée… », avec la date ; liste en place.
- Aucune erreur JavaScript dans la page.

Tous les processus ont ensuite été arrêtés.

## Décisions d'implémentation

- Une réponse `foundRoom…` reçue sans réservation en cours est ignorée, comme pour la recherche
  (décision de la phase 3, CL9). `data-model.md` §3 ne le précise pas.
- La date du message « non confirmée » est lue dans `search.form` et non stockée dans le message :
  tout changement de critère retire ce message, elle reste donc celle de la demande.
- La confirmation n'est retirée par `searchFieldChanged` que si elle est de type `booked` et porte
  `bookedNumber` ; celle d'une réservation faite dans la vue de la journée, ou d'une annulation,
  reste (`data-model.md` §3).
- Le texte provisoire « prochaine version » de T034 est retiré.

## Point de contrôle

- `./check.sh` : vert (105 tests back-end, 97 tests front-end).
- Aucun `throw` « pas implémenté » ni test désactivé dans `frontend/src`.
