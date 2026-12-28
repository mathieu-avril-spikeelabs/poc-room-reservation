# Guide de validation : Interface web de réservation de salles

**Fonctionnalité** : `specs/003-booking-web-ui` | **Plan** : [plan.md](./plan.md)

Ce guide décrit comment vérifier la fonctionnalité de bout en bout une fois implémentée. Il ne
contient pas de code d'implémentation. Contrats : [api-changes.md](./contracts/api-changes.md)
(API) et [ui.md](./contracts/ui.md) (écran).

## Prérequis

- Rust stable (`rust-version = "1.85"`), comme pour 001 et 002.
- Node.js 22 LTS ou plus récent, avec npm.
- Toutes les commandes se lancent depuis la racine du dépôt.

## 1. Vérifications automatiques

```sh
./check.sh
```

Attendu : formatage, lint et tests du back-end, puis `npm ci && npm run check` dans `frontend/`
(Biome, `tsc --noEmit`, Vitest), et « Toutes les vérifications passent ». Aucune étape ne joint le
réseau hormis l'installation des dépendances (`npm ci`, téléchargement des crates).

## 2. Démarrage pour l'essai réel

Deux terminaux :

```sh
# Terminal 1 : API sur 127.0.0.1:3000
TZ=Europe/Paris cargo run

# Terminal 2 : interface sur http://127.0.0.1:5173 (relaie /api vers l'API)
cd frontend && npm ci && npm run dev
```

Ouvrir `http://127.0.0.1:5173` dans un navigateur récent. Les dates ci-dessous sont des exemples :
utiliser une date future réelle (notée **J**) et la date du jour (notée **A**).

## 2 bis. Répartition de l'essai réel

L'agent d'implémentation n'a pas de navigateur dans sa session cloud. L'essai réel du front-end
est donc réparti en deux rôles ; la section « Essai réel » de `CLAUDE.md` sera rédigée dans ce
sens à l'implémentation.

| Rôle | Quand | Quoi |
|------|-------|------|
| Agent d'implémentation | À chaque phase qui touche le front-end | Vérification sans navigateur, à travers le proxy (ci-dessous), puis arrêt de tous les processus lancés |
| Relecteur humain | Sur la PR finale `sdd:done` | Parcours complet dans un navigateur : les 17 scénarios du §4, y compris le chronométrage de SC-001 |

Vérification par l'agent, l'API et le serveur Vite étant lancés comme au §2 (en arrière-plan) :

```sh
J=$(date -d '+1 day' +%F)   # une date future

# La page est servie par Vite
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:5173/
# Attendu : 200 (et le corps contient <div id="root">)

# L'API répond à travers le proxy
curl -s http://127.0.0.1:5173/api/rooms
# Attendu : [{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]

# Une réservation acceptée via /api
curl -s -X POST http://127.0.0.1:5173/api/rooms/Atlas/reservations \
  -H 'Content-Type: application/json' \
  -d "{\"date\":\"$J\",\"start\":\"10:00\",\"end\":\"11:00\",\"participants\":5}"
# Attendu : 201, réservation avec son numéro

# Un refus via /api, puis l'API répond toujours
curl -s -X POST http://127.0.0.1:5173/api/rooms/Atlas/reservations \
  -H 'Content-Type: application/json' \
  -d "{\"date\":\"$J\",\"start\":\"10:30\",\"end\":\"11:30\",\"participants\":3}"
# Attendu : 409 {"code":"SLOT_ALREADY_BOOKED", …}
curl -s "http://127.0.0.1:5173/api/rooms/Atlas/reservations?date=$J"
# Attendu : 200, la seule réservation de 10:00–11:00
```

Arrêter ensuite le serveur Vite et l'API (par leur identifiant de processus).

## 3. Contrôle de l'API ajoutée (FR-001)

```sh
curl -s http://127.0.0.1:3000/rooms
# Attendu : [{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]
```

## 4. Scénarios à vérifier à la main (relecteur humain, PR finale `sdd:done`)

| # | Action | Résultat attendu | Référence |
|---|--------|------------------|-----------|
| 1 | Ouvrir l'interface | « Atlas (8 places) » sélectionnée, date = A, journée d'Atlas pour A affichée sans autre action ; la liste des salles contient exactement Atlas et Borée | US1-1, US1-2 |
| 2 | Choisir J (sans réservation) | « Aucune réservation pour cette salle ce jour-là. » | US1-4 |
| 3 | Réserver 14:00–15:00, 2 participants, puis 09:00–10:00, 4 participants | Deux confirmations successives avec numéro ; vue dans l'ordre 09:00, 14:00 ; champs remis à « non choisi » / vide, Atlas et J toujours sélectionnés | US2-1, US2-2 |
| 4 | Demander 09:30–10:30, 3 participants | Motif « Créneau déjà réservé… » du système ; champs toujours 09:30, 10:30, 3 ; vue inchangée | US4-1 |
| 5 | Corriger en 10:00–11:00 et réserver | Le refus disparaît, la confirmation le remplace | US4-10 |
| 6 | Demander 11:00–12:00, 9 participants | Motif « Capacité dépassée… 8 participants » ; saisie conservée | US4-2 |
| 7 | Demander début 14:00, fin 13:00 ; puis participants `0` ; puis participants vide | Motifs « Créneau invalide… », « Nombre de participants invalide… », « Indiquez le nombre de participants (un nombre entier). » du système, aucun motif technique (clarification du 2026-12-28) ; aucune demande bloquée par l'interface | US4-5, cas limites |
| 8 | Ouvrir la liste « Heure de début » | « non choisi » puis 00:00 … 23:30, aucune autre valeur | US4-3, FR-015 |
| 9 | Choisir A et demander un créneau déjà passé aujourd'hui | Motif « Créneau dans le passé… » | US4-4 |
| 10 | Cliquer « Annuler » sur 09:00–10:00, puis « Renoncer » | Panneau rappelant numéro et horaires ; après « Renoncer », la réservation est toujours là (aucune requête : vérifier dans l'onglet Réseau) | US3-1, US3-2 |
| 11 | Recommencer et « Confirmer l'annulation » | Message « Réservation n° … annulée… » ; la ligne disparaît | US3-3, US3-4 |
| 12 | Choisir Borée sans changer la date | Plus aucune réservation d'Atlas affichée ; message précédent effacé | US1-5, FR-012 |
| 13 | Double-cliquer rapidement sur « Réserver » | Une seule réservation créée ; bouton « Réservation en cours… » désactivé pendant la demande | FR-013 |
| 14 | Arrêter l'API (Ctrl+C dans le terminal 1), puis réserver | Message « injoignable… la réservation n'a pas pu être confirmée… » ; saisie conservée ; aucun message de succès | US4-8 |
| 15 | API toujours arrêtée : changer de date, puis recharger la page | Message d'indisponibilité de la journée, puis de la liste des salles, avec « Réessayer » ; ni liste vide, ni « Aucune réservation » | US4-9, SC-005 |
| 16 | Relancer l'API, cliquer « Réessayer », puis renvoyer la réservation | La liste et la journée réapparaissent ; la réservation aboutit sans ressaisie | Cas limite « le système revient » |
| 17 | Parcourir tout l'écran au clavier (Tab, flèches, Entrée, Échap) | Chaque contrôle est atteignable et a un libellé visible ; Échap ferme le panneau d'annulation | FR-014 |

Après chaque refus (scénarios 4, 6, 7, 9), vérifier que l'interface et l'API répondent toujours
(action suivante possible), comme le demande la section « Essai réel » de `CLAUDE.md`.

Le délai de 10 s (FR-011) et l'ignorance d'une réponse tardive sont vérifiés par les tests
automatiques avec minuteries simulées ; ils ne sont pas reproduits à la main.
