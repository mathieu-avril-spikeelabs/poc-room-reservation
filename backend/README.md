# POC — Réservation de salles de réunion

Preuve de concept pédagogique : une API REST JSON, écrite en Rust, qui permet de réserver une
salle de réunion prédéfinie sur un créneau aligné sur 30 minutes et de consulter les
réservations d'une salle pour une journée. Le développement est piloté par la spécification
(Spec Kit) : voir [`specs/001-room-booking/`](../specs/001-room-booking/).

## Prérequis

- Rust stable ≥ 1.85 (`cargo`).
- Aucune dépendance système, aucune base de données, aucun service externe.

## Installer et tester (commande unique)

```bash
cargo test
```

Cette commande télécharge les dépendances, compile le projet et exécute toute la suite de
tests (domaine et API, en mémoire, sans ouvrir de port réseau).

## Démarrer le serveur

```bash
TZ=Europe/Paris cargo run
```

Le serveur écoute sur `http://127.0.0.1:3000` avec les salles **Atlas** (8 places) et
**Borée** (4 places). La variable `TZ` fixe le fuseau du lieu des salles, utilisé pour refuser
les créneaux déjà terminés. Les réservations sont gardées en mémoire et disparaissent à l'arrêt.

Points d'accès :

- `POST /rooms/{roomName}/reservations` : réserver une salle (corps JSON `date`, `start`,
  `end`, `participants`) ;
- `GET /rooms/{roomName}/reservations?date=AAAA-MM-JJ` : consulter les réservations d'une
  salle pour une journée, triées par heure de début.

## Pour aller plus loin

- Contrat de l'API (OpenAPI) : [`specs/001-room-booking/contracts/openapi.yaml`](../specs/001-room-booking/contracts/openapi.yaml).
- Guide de validation pas à pas, avec les commandes `curl` : [`specs/001-room-booking/quickstart.md`](../specs/001-room-booking/quickstart.md).
