#!/usr/bin/env bash
# Vérifications complètes du dépôt (constitution, principe V) : formatage, lint et tests
# de chaque partie. La CI exécute ce même script. Il s'arrête à la première erreur.
set -euo pipefail
cd "$(dirname "$0")"

echo "==> Back-end (Rust)"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked

# Front-end : vérifié dès qu'il existe. Convention : le script npm « check » enchaîne
# formatage, lint, typage et tests (voir CLAUDE.md).
if [ -f frontend/package.json ]; then
  echo "==> Front-end (TypeScript/React)"
  (cd frontend && npm ci && npm run check)
fi

echo "==> Toutes les vérifications passent"
