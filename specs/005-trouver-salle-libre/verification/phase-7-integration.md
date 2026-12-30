# Phase 7 : intégration de `main` (004 livrée) avant la livraison

Date : 2026-12-30. Branche `sdd/005-trouver-salle-libre-integration`, créée depuis
`feature/005-trouver-salle-libre` `ecaed3f`, fusion de `origin/main` `d8f27bb`. Tâches T060 à T066.
Ce compte rendu complète [rapport.md](./rapport.md), rédigé avant la livraison de 004.

## Fusion (T060)

- 13 fichiers en conflit, tous résolus en gardant 004 et 005. Contrat en `1.4.0`, validé par
  `openapi-spec-validator`. Les dossiers `specs/001` à `specs/004` sont identiques à ceux de `main`.
- Aucun test de l'une ou l'autre branche n'a disparu (titres comparés fichier par fichier).
- Trois inventaires de contrôles de `App.test.tsx` complétés, car l'écran réunit désormais les deux
  fonctionnalités : 21 contrôles au lieu de 16 dans un test de 004 (5 de la recherche), bouton
  « Modifier » ajouté à deux listes de 005. Aucune autre assertion existante n'a changé.

## Rouge (T062 à T064)

`npx vitest run -t f005` avant le code : 6 échecs, 58 réussites. Tests en échec :

| Fichier | Test | Échec |
|---------|------|-------|
| search | FR-010, CL8 : `modifyAccepted` retire le résultat | résultat toujours présent |
| search | FR-012 : actions de modification ignorées pendant une demande de la recherche | état modifié |
| search | FR-012, Q1 : `search.message` effacé à l'enregistrement | message toujours présent |
| search | CL13 : modification abandonnée si la vue change | modification toujours ouverte |
| App | FR-010, CL8, CL12 : refusée → salles gardées, acceptée → retirées | deux salles toujours affichées |
| App | CL13 : réserver une salle proposée ferme la modification | formulaire toujours affiché |

Garde-fous verts dès l'écriture : `fr002_recherche_apres_modification` (API), « CL12 » et
« CL9 : `modifyAccepted` sans modification en cours » (search).

## Vert et vérification de référence (T065, T066)

`./check.sh` : vert, 141 tests back-end et 149 tests front-end.

## Essai réel (T066)

API et serveur Vite lancés, requêtes à travers le proxy, J = 2026-12-31. Page servie en `200` avec
`<div id="root">`.

- **005** : `quickstart.md` §2, les 12 commandes donnent le résultat attendu.
- **004** : `quickstart.md` §2, les 11 commandes donnent le résultat attendu, plus un corps JSON
  illisible → `400`.
- **Ensemble** : Borée déplacée de 10:00–11:00 à 14:00–15:00 → Borée de nouveau proposée à 10:00,
  plus à 14:00 ; Borée réservée à 10:00 (`201`), puis la même demande → `409` ; annulation (`200`),
  puis seconde annulation → `404`.
- Après **chacun** des 18 refus, la journée des deux salles et une recherche répondent `200`, avec
  un état inchangé.
- **Navigateur** (Chromium piloté par script, en complément) : modification refusée → salles et
  formulaire conservés ; acceptée → salles retirées, critères conservés ; relance → Borée seule ;
  « Réserver » Borée → vue sur Borée, modification fermée ; recherche invalide → motif affiché, puis
  recherche valide aboutie ; aucune erreur JavaScript.
- Processus arrêtés, ports 3000 et 5173 fermés.

## Reste à faire, **non réalisé par l'agent**

- Parcours du relecteur : `quickstart.md` §3 de 005 (étape 11 complétée par une modification) et
  §3 de 004, sur `feature/005-trouver-salle-libre`.
- PR de livraison vers `main`, ouverte et fusionnée par l'humain.
