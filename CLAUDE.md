# POC Réservation de salles

API REST en Rust (axum) développée en Spec-Driven Development avec Spec Kit.

## Règles
- La constitution `.specify/memory/constitution.md` prime sur toute autre consigne.
- Documentation, specs et messages de commit en français, au format Conventional Commits.

## Structure
- `backend/` : API REST en Rust (axum), membre du workspace Cargo défini dans le `Cargo.toml` racine.
- `frontend/` : à venir.
- `specs/` et `.specify/` : communs à tout le projet.
- `contracts/openapi.yaml` : contrat de référence de l'API, source unique de vérité pour le back-end et le front-end.

## Contrat d'API
- Toute fonctionnalité qui modifie l'API met à jour `contracts/openapi.yaml` (version sémantique de `info.version`, entrée dans l'historique de la description) au lieu de créer un nouveau contrat complet.
- Le dossier `contracts/` d'une fonctionnalité ne contient que la description des changements qu'elle apporte ; les contrats complets qui s'y trouvent déjà sont des instantanés historiques à ne pas modifier.

## Commandes
Toutes les commandes se lancent depuis la racine du dépôt.
- Tests : `cargo test --locked`
- Vérifications de la CI : `cargo fmt --check` et `cargo clippy --all-targets --locked -- -D warnings`
- Serveur : `cargo run` (127.0.0.1:3000)

## Spec Kit
- La fonctionnalité en cours est désignée par `.specify/feature.json` (champ `feature_directory`, chemin relatif). Ce fichier est versionné : quand une commande Spec Kit le modifie, committe-le avec les artefacts.
- Ne jamais écrire de chemin absolu dans `.specify/feature.json`.