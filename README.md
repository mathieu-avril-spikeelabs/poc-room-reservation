# POC — Réservation de salles de réunion

Preuve de concept pédagogique : une API REST JSON, écrite en Rust, qui permet de réserver une
salle de réunion prédéfinie sur un créneau aligné sur 30 minutes et de consulter les
réservations d'une salle pour une journée. Le développement est piloté par la spécification
(Spec Kit) : voir `specs/001-room-booking/`.

## Prérequis

- Rust stable ≥ 1.85 (`cargo`).
- Aucune dépendance système, aucune base de données, aucun service externe.

## Installer et tester (commande unique)

```bash
cargo test
```

Cette commande télécharge les dépendances, compile le projet et exécute toute la suite de
tests (domaine et API, en mémoire, sans ouvrir de port réseau).

## Pour aller plus loin

- Guide de validation pas à pas : [`specs/001-room-booking/quickstart.md`](specs/001-room-booking/quickstart.md).
