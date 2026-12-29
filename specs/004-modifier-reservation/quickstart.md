# Guide de validation : Modification d'une réservation

**Fonctionnalité** : `specs/004-modifier-reservation` | **Plan** : [plan.md](./plan.md)

Contrats : [api-changes.md](./contracts/api-changes.md) (API) et [ui.md](./contracts/ui.md) (écran).
Prérequis : ceux de 003 (Rust stable ≥ 1.85, Node.js ≥ 22 avec npm). Commandes lancées depuis la
racine du dépôt.

## 1. Vérifications automatiques

```sh
./check.sh                                  # tout le dépôt
cargo test --locked f004                    # back-end, 004 seule
(cd frontend && npx vitest run -t f004)     # front-end, 004 seule
```

Attendu : tout est vert, y compris les tests de 001, 002 et 003 (SC-006).

## 2. Essai réel de l'agent (sans navigateur)

Lancer l'API et l'interface en arrière-plan, sur un stockage vide :

```sh
TZ=Europe/Paris cargo run                   # 127.0.0.1:3000
(cd frontend && npm ci && npm run dev)      # 127.0.0.1:5173
```

Vérifier d'abord que `http://127.0.0.1:5173/` répond `200` avec `<div id="root">`, puis :

```sh
J=$(TZ=Europe/Paris date -d '+1 day' +%F)
B=http://127.0.0.1:5173/api
reserver() { curl -s -w ' %{http_code}\n' -X POST "$B/rooms/Atlas/reservations" -H 'Content-Type: application/json' -d "$1"; }
modifier() { curl -s -w ' %{http_code}\n' -X PATCH "$B/reservations$1" -H 'Content-Type: application/json' -d "$2"; }
reserver "{\"date\":\"$J\",\"start\":\"10:00\",\"end\":\"11:00\",\"participants\":5}"   # n° 1
reserver "{\"date\":\"$J\",\"start\":\"11:00\",\"end\":\"12:00\",\"participants\":2}"   # n° 2
```

| # | Commande | Attendu | Référence |
|---|----------|---------|-----------|
| 1 | `modifier /1 '{"participants":8}'` | `200`, n° 1, 10:00–11:00, 8 participants | US1-2 |
| 2 | `modifier /1 '{"start":"10:30","end":"11:30"}'` | `409 SLOT_ALREADY_BOOKED` | US2-1 |
| 3 | `modifier /1 '{"start":"09:30","end":"10:30"}'` | `200` (chevauche son ancien créneau) | US1-3 |
| 4 | `modifier /1 '{"participants":9}'` | `422 CAPACITY_EXCEEDED`, 8 au maximum | US2-2 |
| 5 | `modifier /1 '{"start":"10:30"}'` | `422 INVALID_SLOT` | US2-3 |
| 6 | `modifier /1 '{"start":"14:20","end":"16:00"}'` | `422 MISALIGNED_TIMES` | US2-4 |
| 7 | `modifier /99 '{"participants":2}'` | `404 RESERVATION_NOT_FOUND` | US2-7 |
| 8 | `modifier /99 '{"date":"2027-02-30"}'` | `400`, « Indiquez une date valide. » | US2-10, FR-008 |
| 9 | `modifier /1 '{"participants":null}'` | `400`, message des participants | FR-008 |
| 10 | `modifier /1 '{}'` | `400`, « Indiquez au moins un élément à modifier… » | US2-10 |
| 11 | `modifier '' '{"participants":2}'` | `400`, « Indiquez le numéro de la réservation à modifier. » | FR-008 |

Après **chaque** refus, `curl -s "$B/rooms/Atlas/reservations?date=$J"` répond toujours et la
réservation n'a pas changé. À la fin, la journée contient la n° 1 (09:30–10:30, 8 participants) et la
n° 2. Une nouvelle réservation reçoit le n° 3 (FR-002).

Arrêter ensuite l'API et Vite par leur identifiant de processus. « Réservation terminée » et « créneau
dans le passé » dépendent de l'heure : ils sont couverts par les tests à horloge fixée.

## 3. Parcours du relecteur humain (navigateur)

Sur la branche de la fonctionnalité, après la fusion de la PR `sdd:done` et avant la livraison. **J**
est une date future. Au départ : Atlas, date J, réservations 10:00–11:00 pour 5 et 12:00–13:00 pour 2.

| # | Action | Résultat attendu | Référence |
|---|--------|------------------|-----------|
| 1 | Saisir 16:00 dans « Nouvelle réservation », puis « Modifier » la ligne de 10:00 | Formulaire avec numéro, salle, J, 10:00, 11:00 et 5 ; focus sur « Date » ; autres boutons « Modifier » désactivés | US3-1 |
| 2 | Choisir 15:00–16:00, puis « Renoncer à la modification » | Formulaire fermé, aucune requête (onglet Réseau), ligne inchangée | US3-3 |
| 3 | Modifier de nouveau pour 14:00–15:00 et « Enregistrer », en chronométrant | Message « Réservation n° … modifiée… » ; ordre 12:00, 14:00 ; moins de 30 s ; le 16:00 du scénario 1 est toujours saisi | US3-2, SC-004, FR-014 |
| 4 | Modifier la même pour 12:30–13:30 | « Créneau déjà réservé… » ; formulaire ouvert avec 12:30 et 13:30 ; vue inchangée | US3-4 |
| 5 | Mettre 9 participants et un créneau libre | « Capacité dépassée… 8 participants » ; saisie conservée | US2-2, FR-013 |
| 6 | Vider la date, enregistrer | « Indiquez une date valide. » ; saisie conservée | Cas limite |
| 7 | Choisir le lendemain de J, 5 participants, enregistrer | Vue toujours sur J, ligne disparue, message avec la nouvelle date | US3-5 |
| 8 | Ouvrir une modification, puis changer la salle de la vue | Modification fermée, aucune requête `PATCH` | FR-011 |
| 9 | Revenir sur Atlas et J, modifier la réservation de 12:00, arrêter l'API, enregistrer | Message « injoignable… la modification n'a pas pu être confirmée… » ; saisie conservée | US3-6 |
| 10 | Relancer l'API (stockage vide), enregistrer de nouveau | « Réservation inconnue… » ; saisie conservée | Cas limite |
| 11 | Refaire une modification au clavier seul | Tous les contrôles atteints par Tab ; Entrée enregistre | FR-014 |
| 12 | Réserver, puis annuler une réservation | Comme avant | SC-006 |
