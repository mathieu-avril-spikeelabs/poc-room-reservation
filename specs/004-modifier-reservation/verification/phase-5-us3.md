# Compte rendu : phase 5 (User Story 3, T035 à T057)

Date : 2026-12-29. Branche de travail partie de `feature/004-modifier-reservation` `4eafc09`. Lu par
T065 (rapport final).

## Étape Rouge (T049)

`npx vitest run` : les 33 tests `f004` échouent, ainsi que « état initial » de 003 (complété en T035) ;
les 51 autres tests de 003 restent verts.

| Fichier | Tests en échec | Raison constatée |
|---------|----------------|------------------|
| `api.test.ts` (T036) | 5 | `createHttpApi(...).modify is not a function` |
| `messages.test.ts` (T037) | 1 | `formatModified is not a function` |
| `state.test.ts` (T038 à T041) | 11 | `edit` absent de l'état |
| `state.test.ts`, « état initial » de 003 (T035) | 1 | `edit: null` absent de l'état |
| `App.test.tsx` (T042 à T048) | 16 | bouton « Modifier la réservation n° 1 » introuvable |

Un test s'arrête à sa première assertion en échec : les suivantes n'ont pas été constatées en échec une
par une. Tous les tests d'`App` butent sur l'ouverture de la modification.

## Étape Vert (T056)

`npm run check` : 85 tests verts (52 de 003, 33 de 004). Les tests existants n'ont reçu que les deux
compléments de T035 et l'import de `formatModified`.

## Décisions d'implémentation

- Le panneau de confirmation d'annulation reçoit une propriété `disabled` : `contracts/ui.md` §2
  demande que tous les autres contrôles soient désactivés pendant une demande. Jusqu'ici, ses boutons
  restaient actifs s'il était ouvert pendant une réservation (un clic sur « Confirmer » était sans
  effet). Un test `f004` le couvre ; aucun test de 003 ne change.
- Les textes d'indisponibilité de `ActionMessage` sont rangés dans une table par action, sans changer
  ceux de 003.
- Le formulaire de modification est placé après la journée et le panneau d'annulation, avant les
  messages.
- Points P1 à P5 du plan : appliqués tels que proposés ; leur validation revient au relecteur.

## Point de contrôle (T057)

- `./check.sh` : vert (68 tests de domaine, 52 d'API, 85 de front-end).
- `grep -rnE "todo!|unimplemented!|panic!" backend/src frontend/src` : aucune occurrence.
- Essai réel à travers le proxy de Vite (`TZ=Europe/Paris`, J = 2026-12-30) : page en `200` avec
  `<div id="root">`. Départ : n° 1 10:00–11:00 pour 5, n° 2 11:00–12:00 pour 2. Chaque refus est suivi
  d'une consultation en `200`, strictement identique :

| # | Requête `PATCH /api/reservations…` | Résultat |
|---|------------------------------------|----------|
| 1 | `/1` `{"participants":8}` | `200`, 10:00–11:00, 8 |
| 2 | `/1` 10:30–11:30 | `409 SLOT_ALREADY_BOOKED` |
| 3 | `/1` 09:30–10:30 | `200` |
| 4 | `/1` `{"participants":9}` | `422 CAPACITY_EXCEEDED`, 8 au maximum |
| 5 | `/1` `{"start":"10:30"}` | `422 INVALID_SLOT` |
| 6 | `/1` 14:20–16:00 | `422 MISALIGNED_TIMES` |
| 7 | `/99` `{"participants":2}` | `404 RESERVATION_NOT_FOUND` |
| 8 | `/99` `{"date":"2027-02-30"}` | `400`, « Indiquez une date valide. » |
| 9 | `/1` `{"participants":null}` | `400`, message des participants |
| 10 | `/1` `{}` | `400`, « Indiquez au moins un élément à modifier… » |
| 11 | (sans numéro) `{"participants":2}` | `400`, « Indiquez le numéro de la réservation à modifier. » |

  Compléments, au format envoyé par l'interface : date `""` et participants `"abc"` → `400` ; valeurs
  identiques → `200`, vue inchangée. État final conforme au quickstart ; la nouvelle réservation reçoit
  le n° 3. API arrêtée → `502` du proxy ; API relancée (stockage vide) → `404`, puis consultation en
  `200`.

- Complément non demandé, dans Chromium sans affichage : scénarios 1 à 9 de `quickstart.md` §3 (sans le
  chronométrage du 3), avec leurs résultats attendus, dont le focus sur « Date », l'envoi par Entrée et
  l'absence de requête `PATCH` après un renoncement ou un changement de la vue. Il **ne remplace pas**
  le parcours du relecteur : SC-004 et les scénarios 10 à 12 n'ont pas été joués dans un navigateur.

L'API et Vite ont été arrêtés par leur identifiant de processus ; les ports 3000 et 5173 ne répondent
plus.
