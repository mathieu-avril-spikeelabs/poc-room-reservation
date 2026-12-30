# POC — Réservation de salles de réunion

Monorepo de la preuve de concept de réservation de salles, développée en Spec-Driven
Development avec Spec Kit : consulter la journée d'une salle, réserver, modifier et annuler une
réservation, trouver une salle libre, par l'API ou dans l'interface web.

## Structure

- [`backend/`](backend/) : API REST JSON en Rust (axum). Voir [`backend/README.md`](backend/README.md)
  pour l'installation, les tests et le démarrage du serveur.
- [`frontend/`](frontend/) : interface web en TypeScript + React (Vite). Voir
  [`frontend/README.md`](frontend/README.md) pour le démarrage et les vérifications.
- [`specs/`](specs/) : spécifications, plans et contrats, communs à tout le projet.
- [`contracts/openapi.yaml`](contracts/openapi.yaml) : contrat de référence de l'API (version
  `1.4.0`), partagé par le back-end et le front-end.

## Prérequis

- Rust stable ≥ 1.85 (`cargo`) pour le back-end.
- Node.js 22 LTS ou plus récent, avec npm, pour le front-end.

## Vérifier le projet

Une seule commande, à la racine, lance le formatage, le lint et les tests de chaque partie —
le back-end (rustfmt, clippy, tests) puis le front-end (`npm ci && npm run check` : Biome,
`tsc --noEmit`, Vitest) — et s'arrête à la première erreur (c'est aussi ce que lance la CI) :

```sh
./check.sh
```

Sous Windows, lancez-la depuis Git Bash (`bash check.sh`). Le dépôt est un workspace Cargo :
les commandes `cargo` (`cargo test --locked`, `cargo run`…) se lancent aussi depuis la racine.

## Essayer l'application

Démarrer l'API (`TZ=Europe/Paris cargo run`) puis l'interface (`cd frontend && npm ci && npm run dev`)
et ouvrir `http://127.0.0.1:5173`. Guide pas à pas :
[`specs/003-booking-web-ui/quickstart.md`](specs/003-booking-web-ui/quickstart.md), et
[`specs/004-modifier-reservation/quickstart.md`](specs/004-modifier-reservation/quickstart.md) pour
la modification d'une réservation et
[`specs/005-trouver-salle-libre/quickstart.md`](specs/005-trouver-salle-libre/quickstart.md) pour la
recherche d'une salle libre. L'essai réel
avant une PR est réparti entre l'agent (vérification par `curl` à travers le proxy `/api`) et le
relecteur humain (parcours dans un navigateur) : voir la section « Essai réel » de
[`CLAUDE.md`](CLAUDE.md).
