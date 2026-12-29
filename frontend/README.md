# Front-end — Interface web de réservation de salles

Interface web en TypeScript + React, servie par Vite en développement
([`specs/003-booking-web-ui/`](../specs/003-booking-web-ui/)) : vue de la journée d'une salle,
réservation, annulation, et recherche d'une salle libre
([`specs/005-trouver-salle-libre/`](../specs/005-trouver-salle-libre/)). Elle ne contient aucune règle
métier : toutes les décisions viennent de l'API ([`contracts/openapi.yaml`](../contracts/openapi.yaml),
version `1.3.0`).

## Prérequis

- Node.js 22 LTS ou plus récent, avec npm.
- L'API lancée depuis la racine du dépôt : `TZ=Europe/Paris cargo run` (127.0.0.1:3000).

## Démarrer

```sh
cd frontend
npm ci
npm run dev
```

L'interface est servie sur `http://127.0.0.1:5173`. Le navigateur appelle l'API par des URL
relatives préfixées par `/api` ; le serveur Vite les relaie vers `http://127.0.0.1:3000` en
retirant ce préfixe (`vite.config.ts`) : même origine, donc aucun CORS. Si l'API est arrêtée,
l'interface affiche que le système de réservation est injoignable.

## Vérifier

```sh
npm ci
npm run check   # biome ci . && tsc --noEmit && vitest run
```

`./check.sh`, à la racine, lance aussi cette vérification (c'est la référence avant toute PR).

## Organisation des tests

Les tests sont placés à côté du code (`src/*.test.ts(x)`) et s'exécutent dans jsdom, sans
navigateur ni réseau : l'API et la date du jour sont injectées dans `App` (simulées en test).
Chaque fichier de test regroupe ses tests par fonctionnalité, dans un bloc
`describe("f003 — <fichier>", …)` ou `describe("f005 — <fichier>", …)` ; une fonctionnalité
future ajoutera son propre bloc `describe("f00N — …")`. Pour ne lancer que les tests d'une
fonctionnalité :

```sh
npx vitest run -t f003   # interface web (003)
npx vitest run -t f005   # recherche d'une salle libre (005)
```

## Essai réel

Avant une PR qui modifie le comportement (section « Essai réel » de [`CLAUDE.md`](../CLAUDE.md)),
l'API et le serveur Vite étant lancés, l'essai est réparti en deux rôles
([`quickstart.md` §2 bis](../specs/003-booking-web-ui/quickstart.md)) :

- **agent** (sans navigateur) : vérification par `curl` à travers le proxy — page servie en `200`
  avec `<div id="root">`, `curl http://127.0.0.1:5173/api/rooms`, requêtes valides et invalides
  via `/api` —, puis arrêt de tous les processus lancés ;
- **relecteur humain** : parcours dans un navigateur des 17 scénarios de
  [`quickstart.md` §4](../specs/003-booking-web-ui/quickstart.md) sur la PR finale `sdd:done` ;
  pour la recherche, les 14 étapes de
  [`quickstart.md` §3 de 005](../specs/005-trouver-salle-libre/quickstart.md).
