# POC Réservation de salles

API REST en Rust (axum) développée en Spec-Driven Development avec Spec Kit.

## Règles
- La constitution `.specify/memory/constitution.md` prime sur toute autre consigne.
- Documentation, specs et messages de commit en français, au format Conventional Commits.

## Structure
- `backend/` : API REST en Rust (axum), membre du workspace Cargo défini dans le `Cargo.toml` racine.
- `frontend/` : à venir.
- `specs/` et `.specify/` : communs à tout le projet.

## Commandes
Toutes les commandes se lancent depuis la racine du dépôt.
- Tests : `cargo test --locked`
- Vérifications de la CI : `cargo fmt --check` et `cargo clippy --all-targets --locked -- -D warnings`
- Serveur : `cargo run` (127.0.0.1:3000)

## Spec Kit
- La fonctionnalité en cours est désignée par `.specify/feature.json` (champ `feature_directory`, chemin relatif). Ce fichier est versionné : quand une commande Spec Kit le modifie, committe-le avec les artefacts.
- Ne jamais écrire de chemin absolu dans `.specify/feature.json`.