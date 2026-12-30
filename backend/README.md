# POC — Réservation de salles de réunion

Preuve de concept pédagogique : une API REST JSON, écrite en Rust, qui permet de réserver une
salle de réunion prédéfinie sur un créneau aligné sur 30 minutes, de consulter les
réservations d'une salle pour une journée, et de modifier ou d'annuler une réservation à partir de
son numéro.
Le développement est piloté par la spécification (Spec Kit) : voir
[`specs/001-room-booking/`](../specs/001-room-booking/) (réservation et consultation),
[`specs/002-booking-cancellation/`](../specs/002-booking-cancellation/) (numéro de réservation
et annulation) et
[`specs/004-modifier-reservation/`](../specs/004-modifier-reservation/) (modification).

## Prérequis

- Rust stable ≥ 1.85 (`cargo`).
- Aucune dépendance système, aucune base de données, aucun service externe.

## Installer et tester

La commande de référence est `./check.sh`, à la racine du dépôt (voir le [README racine](../README.md)) :
elle vérifie toutes les parties du projet. Pour le back-end seul :

```bash
cargo test --locked
```

À lancer depuis la racine du dépôt (workspace Cargo). Cette commande télécharge les dépendances, compile le projet et exécute toute la suite de
tests (domaine et API, en mémoire, sans ouvrir de port réseau).

## Démarrer le serveur

```bash
TZ=Europe/Paris cargo run
```

Le serveur écoute sur `http://127.0.0.1:3000` avec les salles **Atlas** (8 places) et
**Borée** (4 places). La variable `TZ` fixe le fuseau du lieu des salles, utilisé pour refuser
les créneaux déjà terminés et l'annulation ou la modification des réservations déjà terminées. Les réservations et
le compteur de numéros sont gardés en mémoire et disparaissent à l'arrêt : la numérotation
repart alors de 1.

Points d'accès :

- `GET /rooms` : consulter la liste des salles (`200`, tableau `[{"name", "capacity"}]`, dans
  l'ordre fixé par le système : Atlas puis Borée) ; aucun paramètre, aucune erreur métier
  ([`specs/003-booking-web-ui/`](../specs/003-booking-web-ui/)) ;
- `GET /available-rooms?date=AAAA-MM-JJ&start=HH:MM&end=HH:MM&participants=N` : rechercher les
  salles libres sur tout le créneau et assez grandes, sans rien réserver
  ([`specs/005-trouver-salle-libre/`](../specs/005-trouver-salle-libre/)). Les quatre paramètres
  sont obligatoires. Réponse `200` : `{"rooms": [{"name", "capacity"}]}`, par capacité croissante ;
  si aucune salle ne convient, `rooms` est vide et `message` en donne la raison (aucune salle
  assez grande, ou toutes déjà réservées). Refus possibles, un seul motif renvoyé (le premier
  applicable) :
  - `400 INVALID_REQUEST` : paramètre absent, vide ou illisible ; le message désigne le premier
    champ à corriger ;
  - `422 INVALID_SLOT`, `422 MISALIGNED_TIMES`, `422 INVALID_PARTICIPANTS`, puis
    `422 SLOT_IN_PAST` : mêmes règles et mêmes messages que pour une réservation ;
- `POST /rooms/{roomName}/reservations` : réserver une salle (corps JSON `date`, `start`,
  `end`, `participants`). La confirmation (`201`) contient le **numéro de réservation**
  (`number`), entier attribué en ordre croissant, unique toutes salles confondues et jamais
  réattribué ; un refus n'en attribue aucun ;
- `GET /rooms/{roomName}/reservations?date=AAAA-MM-JJ` : consulter les réservations d'une
  salle pour une journée, triées par heure de début, chacune avec son numéro ;
- `DELETE /reservations/{number}` : annuler une réservation à partir de son seul numéro, sans
  authentification. En cas de succès (`200`), la réservation annulée est renvoyée en
  confirmation, disparaît de la consultation et son créneau redevient réservable. Refus
  possibles, un seul motif renvoyé (le premier applicable) :
  - `404 RESERVATION_NOT_FOUND` : aucune réservation ne porte ce numéro (jamais attribué, mal
    recopié ou déjà annulé) ; le message est le même dans tous les cas ;
  - `422 RESERVATION_ENDED` : la réservation est déjà terminée ; elle est conservée ;
  - `400 INVALID_REQUEST` : demande sans numéro (`DELETE /reservations` ou
    `DELETE /reservations/`) ;
- `PATCH /reservations/{number}` : modifier une réservation non terminée à partir de son seul
  numéro, sans authentification (corps JSON avec au moins un élément parmi `date`, `start`, `end`,
  `participants`). Les éléments absents gardent leur valeur ; le numéro et la salle sont toujours
  conservés, et `room` est ignoré comme tout champ inconnu. En cas de succès (`200`), la
  réservation résultante est renvoyée et l'ancien créneau est libéré. Un refus ne modifie rien ;
  un seul motif est renvoyé, le premier applicable :
  - `400 INVALID_REQUEST` : corps illisible, élément vide (`null` compris) ou illisible, aucun
    élément à modifier, ou demande sans numéro (`PATCH /reservations` ou `PATCH /reservations/`) ;
  - `404 RESERVATION_NOT_FOUND` : aucune réservation ne porte ce numéro ;
  - `422 RESERVATION_ENDED` : la réservation est déjà terminée ;
  - `422` ou `409` : la réservation résultante enfreint une règle d'une nouvelle réservation, dans
    l'ordre `INVALID_SLOT`, `MISALIGNED_TIMES`, `INVALID_PARTICIPANTS`, `SLOT_IN_PAST`,
    `CAPACITY_EXCEEDED` (`422`), `SLOT_ALREADY_BOOKED` (`409`, face aux autres réservations).

## Pour aller plus loin

- Contrat de référence de l'API (OpenAPI, version `1.4.0`) :
  [`contracts/openapi.yaml`](../contracts/openapi.yaml).
  Les contrats des dossiers `specs/*/contracts/` sont des instantanés historiques.
- Guides de validation pas à pas, avec les commandes `curl` :
  [`specs/001-room-booking/quickstart.md`](../specs/001-room-booking/quickstart.md) (réservation
  et consultation),
  [`specs/002-booking-cancellation/quickstart.md`](../specs/002-booking-cancellation/quickstart.md)
  (numéro et annulation) et
  [`specs/004-modifier-reservation/quickstart.md`](../specs/004-modifier-reservation/quickstart.md)
  (modification).
