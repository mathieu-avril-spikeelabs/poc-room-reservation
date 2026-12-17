# POC — Réservation de salles de réunion

Monorepo de la preuve de concept de réservation de salles, développée en Spec-Driven
Development avec Spec Kit.

## Structure

- [`backend/`](backend/) : API REST JSON en Rust (axum). Voir [`backend/README.md`](backend/README.md)
  pour l'installation, les tests et le démarrage du serveur.
- `frontend/` : à venir.
- [`specs/`](specs/) : spécifications, plans et contrats, communs à tout le projet.
- [`contracts/openapi.yaml`](contracts/openapi.yaml) : contrat de référence de l'API, partagé
  par le back-end et le front-end.

## Vérifier le projet

Une seule commande, à la racine, lance le formatage, le lint et les tests de chaque partie
(c'est aussi ce que lance la CI) :

```sh
./check.sh
```

Sous Windows, lancez-la depuis Git Bash (`bash check.sh`). Le dépôt est un workspace Cargo :
les commandes `cargo` (`cargo test --locked`, `cargo run`…) se lancent aussi depuis la racine.
