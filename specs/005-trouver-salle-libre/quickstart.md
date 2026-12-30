# Guide de validation : Trouver une salle libre

**Fonctionnalité** : `specs/005-trouver-salle-libre` | **Plan** : [plan.md](./plan.md)

Contrats : [api-changes.md](./contracts/api-changes.md) et [ui.md](./contracts/ui.md). Prérequis et
démarrage : [quickstart.md de 003](../003-booking-web-ui/quickstart.md) (§ Prérequis et §2).
Commandes à lancer depuis la racine du dépôt.

## 1. Vérifications automatiques

```sh
./check.sh                                    # référence
cargo test --locked f005                      # back-end, 005 seulement
(cd frontend && npx vitest run -t f005)       # front-end, 005 seulement
```

## 2. Essai réel par l'agent (sans navigateur)

API et serveur Vite lancés (`TZ=Europe/Paris cargo run` ; `cd frontend && npm ci && npm run dev`),
sans réservation préalable :

```sh
J=$(TZ=Europe/Paris date -d '+1 day' +%F)
HIER=$(TZ=Europe/Paris date -d '-1 day' +%F)
B=http://127.0.0.1:5173/api       # à travers le proxy ; http://127.0.0.1:3000 en direct
chercher() { curl -s -w ' [%{http_code}]\n' "$B/available-rooms?date=$1&start=$2&end=$3&participants=$4"; }
```

| # | Commande | Attendu | Référence |
|---|----------|---------|-----------|
| 1 | `chercher $J 10:00 11:00 3` | `200`, Borée (4) puis Atlas (8), sans `message` | US1-1 |
| 2 | `chercher $J 10:00 11:00 8` | `200`, Atlas seule | US1-3 |
| 3 | `chercher $J 10:00 11:00 9` | `200`, `rooms` vide, « … 9 personnes : la plus grande en accueille 8. » | US3-1 |
| 4 | réserver Borée (ci-dessous) | `201` | US2-1 |
| 5 | `chercher $J 10:30 11:30 3` | `200`, Atlas seule | US1-4 |
| 6 | `chercher $J 11:00 12:00 3` | `200`, Borée puis Atlas | US1-5 |
| 7 | `chercher $J 14:00 13:00 0` | `422 INVALID_SLOT` | FR-004 |
| 8 | `chercher $J 10:15 11:00 3` | `422 MISALIGNED_TIMES` | FR-004 |
| 9 | `chercher $J 10:00 11:00 0` | `422 INVALID_PARTICIPANTS` | US3-4 |
| 10 | `chercher $HIER 09:00 10:00 9` | `422 SLOT_IN_PAST` | cas limite |
| 11 | `chercher $J "" 11:00 3` | `400 INVALID_REQUEST`, « Choisissez une heure de début. » | US3-6 |
| 12 | `chercher $J 10:00 11:00 abc` | `400 INVALID_REQUEST`, message sur les participants | FR-004 |

```sh
curl -s -X POST "$B/rooms/Bor%C3%A9e/reservations" -H 'Content-Type: application/json' \
  -d "{\"date\":\"$J\",\"start\":\"10:00\",\"end\":\"11:00\",\"participants\":3}"
```

Effet d'une modification (004) sur la recherche, `N` étant le numéro renvoyé à la commande 4 :

```sh
curl -s -X PATCH "$B/reservations/N" -H 'Content-Type: application/json' \
  -d '{"start":"14:00","end":"15:00"}'
```

`chercher $J 10:00 11:00 3` propose de nouveau Borée puis Atlas ; `chercher $J 14:00 15:00 3`, Atlas
seule. À faire après la commande 12, car cette modification change le résultat de la commande 5.

Après **chaque** refus (7 à 12), relancer la commande 6 : l'API répond toujours, avec le même
résultat. Vérifier aussi que `http://127.0.0.1:5173/` répond `200` avec `<div id="root">`, puis
arrêter les processus lancés.

## 3. Parcours du relecteur (navigateur, sur la branche de la fonctionnalité)

Relancer l'API pour partir sans réservation. **J** : une date future ; **A** : aujourd'hui.

| # | Action | Résultat attendu | Référence |
|---|--------|------------------|-----------|
| 1 | Ouvrir l'interface | Vue de la journée inchangée ; zone « Trouver une salle libre » avec la date A, le reste vide, ni résultat ni message | US1-7 |
| 2 | Rechercher J, 10:00–11:00, 3 participants | Rappel des critères ; Borée (4 places) puis Atlas (8 places) | US1-1 |
| 3 | Modifier un critère, puis le rétablir | Les salles disparaissent dès la modification et ne reviennent qu'après une nouvelle recherche | US2-4 |
| 4 | Choisir une autre salle ou date dans la vue de la journée, un résultat étant affiché | Le résultat reste en place | FR-010 |
| 5 | Commencer une saisie dans « Nouvelle réservation », puis « Réserver » sur Borée dans le résultat | Confirmation avec numéro ; la vue passe à Borée et J avec la réservation ; résultat retiré, heures et participants de la recherche vides, date J gardée ; saisie de « Nouvelle réservation » intacte | US2-1 à US2-3, FR-009 |
| 6 | Relancer la même recherche | Atlas seule ; la confirmation précédente a disparu | US2-5, FR-012 |
| 7 | Rechercher pour 9 participants | « Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8. » ; saisie conservée | US3-1 |
| 8 | Réserver Atlas J 10:00–11:00, puis rechercher ce créneau pour 5 | « Toutes les salles assez grandes sont déjà réservées… » | US3-2 |
| 9 | Rechercher sans heure de début ; puis fin avant début ; puis 0 participant ; puis A sur un créneau terminé | Quatre motifs distincts, saisie conservée, recherche toujours possible | US3-3 à US3-6 |
| 10 | Afficher un résultat avec Borée ; réserver Borée sur ce créneau depuis une autre fenêtre ; revenir et « Réserver » Borée | « Créneau déjà réservé… » ; liste et saisie en place ; « Réserver » sur Atlas aboutit | US3-7 |
| 11 | Afficher un résultat, puis modifier une réservation dans la vue de la journée ; relancer la recherche, puis annuler une réservation | Les salles proposées disparaissent à chaque fois, les critères restent | FR-010 |
| 12 | Afficher un résultat, arrêter l'API, « Réserver » une salle ; puis lancer une recherche | Message « … n'a pas pu être confirmée… », puis « … la recherche n'a pas pu aboutir… » ; aucune salle affichée après la recherche | US3-8, cas limite |
| 13 | Relancer l'API et relancer la recherche | Le résultat s'affiche sans recharger la page | US3-8 |
| 14 | Refaire 2 et 5 au clavier seul, en chronométrant | Tout est atteignable ; moins de 30 secondes | SC-001, FR-012 |
