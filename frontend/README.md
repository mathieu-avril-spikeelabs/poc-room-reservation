# Front-end — Interface web de réservation de salles

Interface web en TypeScript + React, servie par Vite en développement
([`specs/003-booking-web-ui/`](../specs/003-booking-web-ui/)). Elle ne contient aucune règle
métier : toutes les décisions viennent de l'API ([`contracts/openapi.yaml`](../contracts/openapi.yaml)).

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
Chaque fichier de test enveloppe ses tests dans un bloc `describe("f003 — <fichier>", …)` ;
une fonctionnalité future ajoutera son propre bloc `describe("f00N — …")`. Pour ne lancer que
les tests de 003 :

```sh
npx vitest run -t f003
```
