# POC Réservation de salles

Application de réservation de salles développée en Spec-Driven Development avec Spec Kit : API REST en Rust (axum) et front-end en TypeScript + React.

## Règles
- La constitution `.specify/memory/constitution.md` prime sur toute autre consigne.
- Documentation, specs et messages de commit en français, au format Conventional Commits.

## Structure
- `backend/` : API REST en Rust (axum), membre du workspace Cargo défini dans le `Cargo.toml` racine.
- `frontend/` : application React + TypeScript (choix technique arrêté le 2026-12-17), servie par Vite en développement ; elle joint l'API par le proxy `/api` du serveur Vite. Prérequis : Node.js 22 LTS ou plus récent, avec npm (voir `frontend/README.md`).
- `specs/` et `.specify/` : communs à tout le projet.
- `contracts/openapi.yaml` : contrat de référence de l'API, source unique de vérité pour le back-end et le front-end (version `1.2.1` : `1.2.0` ajoute `GET /rooms` pour 003, `1.2.1` reformule les messages `INVALID_REQUEST`).

## Contrat d'API
- Toute fonctionnalité qui modifie l'API met à jour `contracts/openapi.yaml` (version sémantique de `info.version`, entrée dans l'historique de la description) au lieu de créer un nouveau contrat complet.
- Le dossier `contracts/` d'une fonctionnalité ne contient que la description des changements qu'elle apporte ; les contrats complets qui s'y trouvent déjà sont des instantanés historiques à ne pas modifier.
- Fonctionnalités en parallèle : chacune part de la version de `contracts/openapi.yaml` présente sur `main` au moment où elle le modifie. Si une autre fonctionnalité a changé le contrat entre-temps, la PR est en conflit : on la met à jour en fusionnant `main` dans sa branche (jamais de push forcé), on reprend la version suivante de celle de `main` et on ajoute son entrée à la suite de l'historique.

## Vérifications
Toutes les commandes se lancent depuis la racine du dépôt.
- Référence avant toute PR : `./check.sh` (constitution, principe V). Il lance le formatage, le lint et les tests de chaque partie, s'arrête à la première erreur, et c'est exactement ce que lance la CI.
- Ne pas renommer le job CI « Vérification (fmt, clippy, tests) » de `.github/workflows/ci.yml` : ce nom est le check exigé par le ruleset protection-main de GitHub ; le changer bloque toutes les PR.
- Back-end, commandes ciblées : `cargo test --locked`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`.
- Front-end : `frontend/package.json` DOIT fournir un script `check` qui enchaîne formatage, lint, typage et tests sans réseau (`biome ci . && tsc --noEmit && vitest run`) ; `./check.sh` l'appelle avec `npm ci && npm run check`. Commandes ciblées : `cd frontend && npm ci && npm run check`, et `cd frontend && npx vitest run -t f003` pour les seuls tests de 003.

## Essai réel
Avant d'ouvrir une PR qui modifie le comportement, lancer l'application et vérifier à la main les scénarios touchés, y compris au moins une requête invalide, puis vérifier que l'application répond toujours après chaque refus.
- Back-end : `TZ=Europe/Paris cargo run` (API sur 127.0.0.1:3000), puis requêtes `curl`. Sous Windows (PowerShell), `cargo run` seul : l'API prend l'heure locale de la machine.
- Front-end : lancer l'API comme ci-dessus, puis `cd frontend && npm ci && npm run dev` (interface sur 127.0.0.1:5173). L'interface joint l'API par le proxy `/api` → `127.0.0.1:3000` du serveur Vite : l'API doit donc être lancée. L'essai réel est réparti en deux rôles (`specs/003-booking-web-ui/quickstart.md` §2 bis) :
  - agent (pas de navigateur) : à chaque phase qui touche le front-end, vérification par `curl` à travers le proxy (page servie en `200` avec `<div id="root">`, `curl http://127.0.0.1:5173/api/rooms`, requêtes valides et invalides via `/api`), puis arrêt de tous les processus lancés ;
  - relecteur humain : parcours dans un navigateur des scénarios du `quickstart.md` de la fonctionnalité (pour 003 : les 17 scénarios du §4) sur sa PR finale `sdd:done`.

## Spec Kit
- Plusieurs fonctionnalités peuvent avancer en même temps (constitution, principe I) : il n'existe pas de « fonctionnalité en cours » unique. `.specify/feature.json` n'est donc plus versionné (il est ignoré par git) ; il ne sert que de raccourci local.
- Avant toute commande `/speckit-*` autre que `/speckit-specify`, désigner la fonctionnalité par l'environnement, sans écrire de pointeur : `export SPECIFY_FEATURE_DIRECTORY=specs/NNN-nom SPECIFY_FEATURE_NO_PERSIST=1`.
- Une PR ne touche qu'une seule fonctionnalité, donc un seul dossier `specs/NNN-…/` : c'est ce dossier qui désigne la fonctionnalité pour les postes de la chaîne. Les branches de travail commencent par ce numéro (`004-plan`, `004-phase-3`…).
- Numérotation : `/speckit-specify` prend le numéro qui suit le plus grand dossier de `specs/` de la branche courante. Deux specs créées en même temps depuis le même `main` recevraient le même numéro : fixer le dossier de la seconde (`SPECIFY_FEATURE_DIRECTORY=specs/005-nom`) ou la créer après la fusion de la première.
- Ne jamais écrire de chemin absolu dans `SPECIFY_FEATURE_DIRECTORY` ni dans `.specify/feature.json`.
