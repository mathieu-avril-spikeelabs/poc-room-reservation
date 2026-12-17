# POC Réservation de salles

Application de réservation de salles développée en Spec-Driven Development avec Spec Kit : API REST en Rust (axum) et, à venir, un front-end en TypeScript + React.

## Règles
- La constitution `.specify/memory/constitution.md` prime sur toute autre consigne.
- Documentation, specs et messages de commit en français, au format Conventional Commits.

## Structure
- `backend/` : API REST en Rust (axum), membre du workspace Cargo défini dans le `Cargo.toml` racine.
- `frontend/` : à venir, en TypeScript + React (choix technique arrêté le 2026-12-17).
- `specs/` et `.specify/` : communs à tout le projet.
- `contracts/openapi.yaml` : contrat de référence de l'API, source unique de vérité pour le back-end et le front-end.

## Contrat d'API
- Toute fonctionnalité qui modifie l'API met à jour `contracts/openapi.yaml` (version sémantique de `info.version`, entrée dans l'historique de la description) au lieu de créer un nouveau contrat complet.
- Le dossier `contracts/` d'une fonctionnalité ne contient que la description des changements qu'elle apporte ; les contrats complets qui s'y trouvent déjà sont des instantanés historiques à ne pas modifier.

## Vérifications
Toutes les commandes se lancent depuis la racine du dépôt.
- Référence avant toute PR : `./check.sh` (constitution, principe V). Il lance le formatage, le lint et les tests de chaque partie, s'arrête à la première erreur, et c'est exactement ce que lance la CI.
- Back-end, commandes ciblées : `cargo test --locked`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`.
- Front-end (convention, dès qu'il existe) : `frontend/package.json` DOIT fournir un script `check` qui enchaîne formatage, lint, typage et tests sans réseau ; `./check.sh` l'appelle avec `npm ci && npm run check`.

## Essai réel
Avant d'ouvrir une PR qui modifie le comportement, lancer l'application et vérifier à la main les scénarios touchés, y compris au moins une requête invalide, puis vérifier que l'application répond toujours après chaque refus.
- Back-end : `TZ=Europe/Paris cargo run` (API sur 127.0.0.1:3000), puis requêtes `curl`.
- Front-end : à documenter ici par la fonctionnalité qui le crée (commande de démarrage, façon de joindre l'API).

## Spec Kit
- La fonctionnalité en cours est désignée par `.specify/feature.json` (champ `feature_directory`, chemin relatif). Ce fichier est versionné : quand une commande Spec Kit le modifie, committe-le avec les artefacts.
- Ne jamais écrire de chemin absolu dans `.specify/feature.json`.