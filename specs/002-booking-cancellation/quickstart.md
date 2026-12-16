# Guide de validation rapide : Annulation d'une réservation

**Fonctionnalité** : `specs/002-booking-cancellation` | **Plan** : [plan.md](./plan.md)

Ce guide décrit comment prouver, une fois l'implémentation faite, que l'annulation fonctionne de
bout en bout et que la fonctionnalité 001 n'a pas régressé. Il ne contient pas de code
d'application. Formats et codes d'erreur : [contracts/openapi.yaml](./contracts/openapi.yaml) ;
règles : [data-model.md](./data-model.md).

## Prérequis

Identiques à 001 : Rust stable ≥ 1.85, aucune base de données ni service externe.

## 1. Validation automatisée (commande unique, principe V)

Depuis la racine du dépôt :

```bash
cargo test --locked
```

Résultat attendu : tous les tests passent, dont :

- les tests du domaine de 001, adaptés au nouveau paramètre `number` de `validate_booking`
  (SC-004 : leurs résultats attendus ne changent pas, hormis le numéro) ;
- les nouveaux tests du domaine de 002 (`validate_cancellation`, numéro dans la confirmation et la
  consultation), nommés avec leur référence (`us2_4_…`, `cl_…`) ;
- les tests d'intégration de l'API, dont ceux de `DELETE /reservations/{number}`, exécutés en
  mémoire, sans port réseau, avec une horloge fixée.

Vérifications de la CI, toujours depuis la racine :

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
```

## 2. Validation manuelle (facultative)

Démarrer le serveur :

```bash
TZ=Europe/Paris cargo run
```

Dans un second terminal (date future : 2027-01-15).

**Recevoir un numéro (US1-1, US1-2)** — réserver Atlas deux fois :

```bash
curl -i -X POST http://127.0.0.1:3000/rooms/Atlas/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"10:00","end":"11:00","participants":5}'
curl -i -X POST http://127.0.0.1:3000/rooms/Atlas/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"09:00","end":"10:00","participants":3}'
```

Attendu : deux `201 Created`, avec `"number": 1` puis `"number": 2` (serveur fraîchement démarré).

**Un refus n'a pas de numéro (US1-5)** — rejouer la première requête : `409`,
`"code": "SLOT_ALREADY_BOOKED"`, corps sans champ `number`. La réservation suivante recevra
quand même `3` (aucun numéro consommé par le refus).

**Retrouver le numéro (US1-3)** :

```bash
curl -s 'http://127.0.0.1:3000/rooms/Atlas/reservations?date=2027-01-15'
```

Attendu : réservations dans l'ordre 09:00 (`number` 2), 10:00 (`number` 1).

**Annuler (US2-1, US2-2)** :

```bash
curl -i -X DELETE http://127.0.0.1:3000/reservations/1
```

Attendu : `200 OK`, corps reprenant `number` 1, salle, date, horaires et participants. La
consultation ne montre plus que la réservation de 09:00.

**Le créneau est libéré, avec un nouveau numéro (US2-3)** — rejouer la réservation 10:00–11:00 :
`201`, avec un numéro différent de 1.

**Double annulation et numéro inconnu (US3-1, US3-2)** :

```bash
curl -i -X DELETE http://127.0.0.1:3000/reservations/1
curl -i -X DELETE http://127.0.0.1:3000/reservations/999
curl -i -X DELETE http://127.0.0.1:3000/reservations/abc
```

Attendu : trois `404`, `"code": "RESERVATION_NOT_FOUND"`, même message.

**Numéro absent (US3-5)** :

```bash
curl -i -X DELETE http://127.0.0.1:3000/reservations/
```

Attendu : `400`, `"code": "INVALID_REQUEST"`.

**Réservation terminée (US3-3, US3-4)** : non reproductible manuellement sans attendre la fin
d'un créneau (le serveur refuse de créer une réservation déjà terminée). Ce cas est couvert par
les tests automatisés, avec une horloge fixée et un stockage pré-rempli (research.md N8).

Les réservations et le compteur de numéros sont en mémoire : à l'arrêt du serveur, tout
disparaît et la numérotation repart de 1.
