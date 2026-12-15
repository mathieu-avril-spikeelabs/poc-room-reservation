# Guide de validation rapide : Réservation de salles de réunion

**Fonctionnalité** : `specs/001-room-booking` | **Plan** : [plan.md](./plan.md)

Ce guide décrit comment prouver, une fois l'implémentation faite, que la fonctionnalité marche
de bout en bout. Il ne contient pas de code d'application. Les formats et codes d'erreur sont
définis dans [contracts/openapi.yaml](./contracts/openapi.yaml) et les règles dans
[data-model.md](./data-model.md).

## Prérequis

- Linux (ou tout système où Rust fonctionne), toolchain Rust **stable ≥ 1.85** (édition 2024).
- Aucune base de données, aucun service externe, aucune bibliothèque système à installer.

## 1. Validation automatisée (commande unique, principe V)

Depuis la racine du dépôt :

```bash
cargo test
```

Résultat attendu : tous les tests passent, dont :

- les tests unitaires du domaine (`src/domain/tests.rs`) : un test par scénario d'acceptation
  US1-1 à US1-7, US2-1 à US2-11, US3-1 à US3-4 et par cas limite, nommés avec leur référence ;
- le test des salles prédéfinies (FR-001) ;
- les tests d'intégration de l'API (`tests/api.rs`), exécutés en mémoire, sans port réseau ouvert,
  avec une horloge fixée.

Les tests ne dépendent pas de la date réelle : on peut les exécuter en 2026, 2027 ou plus tard
avec le même résultat.

## 2. Validation manuelle (facultative)

Démarrer le serveur dans le fuseau des salles (exemple : Paris) :

```bash
TZ=Europe/Paris cargo run
```

Le serveur écoute sur `http://127.0.0.1:3000` avec les salles **Atlas** (8 places) et
**Borée** (4 places). Les réservations sont en mémoire et disparaissent à l'arrêt.

Dans un second terminal, utiliser une date future (les exemples prennent le 2027-01-15).

Réserver Atlas de 10:00 à 11:00 pour 5 personnes (US1-1) :

```bash
curl -i -X POST http://127.0.0.1:3000/rooms/Atlas/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"10:00","end":"11:00","participants":5}'
```

Attendu : `201 Created`, corps reprenant salle, date, horaires et participants.

Tenter un chevauchement (US2-1) :

```bash
curl -i -X POST http://127.0.0.1:3000/rooms/Atlas/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"10:30","end":"11:30","participants":5}'
```

Attendu : `409 Conflict`, `"code": "SLOT_ALREADY_BOOKED"`.

Tenter une capacité dépassée sur ce même chevauchement (US2-9) :

```bash
curl -i -X POST http://127.0.0.1:3000/rooms/Atlas/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"10:30","end":"11:30","participants":12}'
```

Attendu : `422`, `"code": "CAPACITY_EXCEEDED"` (prioritaire sur le chevauchement), message
mentionnant la capacité 8.

Tenter des horaires non alignés (US2-7) :

```bash
curl -i -X POST http://127.0.0.1:3000/rooms/Atlas/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"14:20","end":"16:00","participants":3}'
```

Attendu : `422`, `"code": "MISALIGNED_TIMES"`.

Réserver la salle Borée (nom accentué encodé dans l'URL) sur le même créneau qu'Atlas (US1-4) :

```bash
curl -i -X POST http://127.0.0.1:3000/rooms/Bor%C3%A9e/reservations -H 'Content-Type: application/json' -d '{"date":"2027-01-15","start":"10:00","end":"11:00","participants":3}'
```

Attendu : `201 Created`.

Consulter la journée d'Atlas (US3-1) :

```bash
curl -i 'http://127.0.0.1:3000/rooms/Atlas/reservations?date=2027-01-15'
```

Attendu : `200 OK`, une seule réservation (10:00–11:00) ; les demandes refusées n'ont rien
enregistré.

Consulter une journée vide (US3-2) puis une salle inconnue (US3-4) :

```bash
curl -i 'http://127.0.0.1:3000/rooms/Atlas/reservations?date=2027-01-20'
```

```bash
curl -i 'http://127.0.0.1:3000/rooms/Zephyr/reservations?date=2027-01-15'
```

Attendu : `200 OK` avec `reservations: []` et un `message`, puis `404` avec
`"code": "ROOM_NOT_FOUND"`.

## 3. Critères de réussite

| Critère | Vérifié par |
|---------|-------------|
| SC-001 (refus à 100 %) | tests US2-* et cas limites du domaine ; tests de refus de l'API |
| SC-002 (acceptation à 100 %) | tests US1-* du domaine et de l'API |
| SC-003 (un seul motif, le prioritaire ; demandes illisibles rejetées) | tests de priorité du domaine ; chaque test de refus vérifie le `code` exact ; tests `INVALID_REQUEST` de l'API (FR-012, US2-12) |
| SC-004 (consultation exacte et triée) | tests US3-* du domaine et de l'API |
