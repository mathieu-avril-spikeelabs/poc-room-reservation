# Compte rendu : phase 3 (US1, voir les salles libres et assez grandes)

Date : 2026-12-29. Branche de travail `sdd/005-trouver-salle-libre-phase-3`, partie de
`feature/005-trouver-salle-libre` `fb3b932`. Lu par T057 et T059.

## Étape Rouge (T030)

`(cd frontend && npx vitest run -t f005)` : 17 tests en échec, 1 réussi, `search.test.ts` non chargé.

| Fichier | Échec attendu | Échec constaté |
|---------|---------------|----------------|
| `api.test.ts` | `searchRooms` absent | 5 sur 5 : `searchRooms is not a function` |
| `messages.test.ts` | texte d'indisponibilité absent | 1 sur 1 : `undefined` au lieu du texte |
| `search.test.ts` | module introuvable | fichier entier : `Failed to resolve import "./search"` (13 tests) |
| `App.test.tsx` | zone de recherche introuvable | 11 sur 12 : titre « Trouver une salle libre » ou libellé « Date de la réunion » introuvable |

Seul test déjà vert : « Q2 : zone absente tant que les salles ne sont pas chargées », garde-fou admis.

## Vert (T035)

- 83 tests front-end : les 52 de référence, tous présents, et 31 de `f005`.
- Aucune assertion de 003 modifiée. Dans `App.test.tsx`, seuls `fakeApi` (paramètre et espion
  `searchRooms`) et les imports changent.

## Essai réel (T036)

API (`TZ=Europe/Paris cargo run`) et serveur Vite lancés, J = 2026-12-30, à travers le proxy.
`http://127.0.0.1:5173/` : `200`, avec `<div id="root">`. Commandes de `quickstart.md` §2 :

| # | Résultat |
|---|----------|
| 1 | `200`, Borée (4) puis Atlas (8), sans `message` |
| 2 | `200`, Atlas seule |
| 3 | `200`, `rooms` vide, « Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8. » |
| 4 | `201`, Borée, `number: 1` |
| 5 | `200`, Atlas seule |
| 6 | `200`, Borée puis Atlas |
| 7 | `422 INVALID_SLOT` |
| 8 | `422 MISALIGNED_TIMES` |
| 9 | `422 INVALID_PARTICIPANTS` |
| 10 | `422 SLOT_IN_PAST` |
| 11 | `400 INVALID_REQUEST`, « Choisissez une heure de début. » |
| 12 | `400 INVALID_REQUEST`, « Indiquez le nombre de participants (un nombre entier). » |

Commande 6 relancée après chacun des refus 7 à 12 : toujours `200`, même résultat.

**Complément, hors protocole de l'agent** : un Chromium sans affichage étant disponible, l'interface
a été pilotée par un script non versionné. Cela ne remplace pas le parcours du relecteur
(`quickstart.md` §3).

- Ouverture : date du jour, ni résultat ni message, aucun appel.
- Résultat avec rappel des critères ; conservé quand la salle de la vue change, retiré quand un
  critère change.
- 9 participants, fin avant début, heure de début absente : texte du système tel quel, puis une
  recherche valide aboutit.
- API arrêtée : message d'indisponibilité, saisie conservée ; API relancée : la recherche aboutit
  sans recharger la page.
- SC-004 : 71 ms entre le clic et l'affichage du résultat (une mesure).
- Deux colonnes à 1200 px de large, une seule à 700 px.

Tous les processus ont ensuite été arrêtés.

## Décisions d'implémentation

- `SearchState` n'a pas encore `bookedNumber`, ni les variantes `book` de `pending` et `message` :
  elles arrivent avec T041. « Retirer la confirmation » dans `searchFieldChanged` aussi.
- Une réponse de recherche reçue sans recherche en cours est ignorée, comme pour les réponses de
  003 (CL9). `data-model.md` §3 ne le précise pas.
- Le rappel des critères affiche le nombre de participants tel qu'il a été transmis (« ` 3 ` » donne
  « 3 »).
- Largeur maximale de la page portée de 48 à 72 rem pour les deux colonnes, à partir de 60 rem.
- Texte provisoire sous une liste non vide, à retirer par T042 : « La réservation directe d'une salle
  proposée arrivera dans une prochaine version. En attendant, utilisez « Nouvelle réservation » pour
  réserver la salle de votre choix. » Aucun test ne porte dessus.

## Point de contrôle

- `./check.sh` : vert (105 tests back-end, 83 tests front-end).
- Aucun `throw` « pas implémenté » ni test désactivé dans `frontend/src`.
