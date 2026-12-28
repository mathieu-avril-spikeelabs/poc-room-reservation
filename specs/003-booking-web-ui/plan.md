# Plan d'implémentation : Interface web de réservation de salles

**Branch**: `claude/stoic-brown-tv64pl` | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

**Input**: Spécification fonctionnelle de `specs/003-booking-web-ui/spec.md`

**Note** : ce plan est produit par `/speckit-plan`. Il s'arrête à la conception (phase 1) :
aucun code d'application n'est écrit à cette étape. Les chemins sont relatifs à la racine du dépôt.

## Résumé

Créer le front-end `frontend/` (TypeScript + React, choix arrêté) : un écran unique qui liste les
salles, affiche la journée d'une salle, permet de réserver et d'annuler après confirmation, et
présente chaque décision du système sans la redéfinir. Côté back-end, ajouter la seule capacité
manquante : `GET /rooms` (FR-001), qui renvoie les salles dans l'ordre de `default_rooms()` ; le
contrat `contracts/openapi.yaml` passe en `1.2.0`.

Le navigateur joint l'API par le proxy du serveur de développement Vite (`/api` →
`127.0.0.1:3000`) : pas de CORS, aucune dépendance Rust ajoutée. La logique de l'écran est un
réducteur pur ; l'API et la date du jour sont injectées ; un client HTTP classe chaque réponse en
« accepté », « refusé » (motif du système affiché tel quel) ou « injoignable » (erreur réseau,
délai de 10 s, réponse hors contrat). Tout se teste sans réseau : `cargo test` pour le back-end,
Vitest + jsdom pour le front-end, le tout lancé par `./check.sh`.

## Technical Context

**Language/Version** : back-end inchangé — Rust, édition 2024, `rust-version = "1.85"` (R1 de 001).
Front-end — TypeScript (mode `strict`), Node.js 22 LTS ou plus récent (research.md W3).

**Primary Dependencies** : back-end inchangé (`axum` 0.8, `tokio`, `serde`, `serde_json`,
`chrono` ; `tower` en test) — **aucune dépendance Rust ajoutée**. Front-end : `react`,
`react-dom` ; en développement `typescript`, `vite`, `vitest`, `jsdom`, `@testing-library/react`,
`@testing-library/dom`, `@types/react`, `@types/react-dom`, `@biomejs/biome` — chacune justifiée
dans research.md W3.

**Storage** : back-end inchangé (mémoire). Front-end : aucun stockage (ni `localStorage`, ni
cookie) ; l'état de l'écran vit en mémoire de la page.

**Testing** : back-end `cargo test --locked` (1 test d'intégration ajouté). Front-end
`vitest run` sous jsdom : fonctions pures, réducteur, client HTTP avec `fetch` simulé, composants
avec `Api` simulée et minuteries simulées. Aucun test n'ouvre de port ni ne joint le réseau.

**Target Platform** : API sous Linux (inchangé) ; interface dans un navigateur récent sur
ordinateur (hypothèse de la spec), servie par `vite` en développement.

**Project Type** : application web — API REST JSON (`backend/`) + application monopage
(`frontend/`).

**Performance Goals** : SC-003 — vue mise à jour et confirmation affichée en moins de 2 s après une
action acceptée, en local ; atteint sans optimisation (2 requêtes locales).

**Constraints** : délai d'indisponibilité de 10 s (FR-011, clarification) ; logique d'écran pure,
date du jour et API injectées ; aucune règle métier côté client hormis la liste d'heures par
30 minutes (FR-010, FR-015) ; textes de refus affichés tels que fournis ; interface en français,
libellés visibles, clavier (FR-014).

**Scale/Scope** : 1 endpoint ajouté ; 1 écran ; 2 salles ; un utilisateur à la fois.

Aucune inconnue ne subsiste : les choix nouveaux sont justifiés dans [research.md](./research.md)
(W1 à W10).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Vérification initiale (avant la phase 0), sur la base de la spec et du contexte technique :

| Principe | Exigence | Statut | Comment le plan la respecte |
|----------|----------|--------|-----------------------------|
| I. Simplicité | Dépendances minimales et justifiées | ✅ | Aucune dépendance Rust ; côté front-end, un outil par étape du script `check` (W3), alternatives plus lourdes écartées (ESLint+Prettier, plugin React, user-event, jest-dom, bibliothèques d'état ou de requêtes, CSS). |
| I. Simplicité | Pas d'abstraction « au cas où » | ✅ | Pas de CORS ni de service de fichiers statiques (W2), pas de routeur client (un seul écran), pas de fonction de domaine pour lister les salles (W1). |
| I. Simplicité | Une fonctionnalité à la fois | ✅ | 001 et 002 sont livrées sur `main` ; seule 003 est en cours. |
| II. Tests d'abord | Chaque règle testée, tests avant le code | ✅ | Le front-end n'ajoute aucune règle métier ; chaque exigence d'affichage (FR-001 à FR-015) et chaque scénario US1-1 à US4-10 a son test (stratégie ci-dessous). `/speckit-tasks` placera les tests avant le code. |
| III. Spec source de vérité | Aucun comportement absent de la spec | ✅ | Tout comportement découle de la spec. Les points P1 à P4 ci-dessous, d'abord absents de la spec, ont été validés par le relecteur et consignés dans sa section Clarifications ; aucun n'ajoute ni ne modifie de règle métier. |
| IV. Traçabilité | Tâches et commits référencent les exigences | ✅ | Chaque test porte sa référence (US/FR/cas limite) ; contrats et data-model citent les FR. |
| V. Exécutable partout | `./check.sh`, aucun service externe | ✅ | `./check.sh` inchangé (appelle déjà `npm ci && npm run check`) ; tests sans réseau ni port ; CI : ajout de `actions/setup-node` avant l'étape unique `./check.sh` (W10). |

**Résultat** : porte franchie.
Aucune violation à justifier (« Complexity Tracking » vide).

### Points remontés (principe III) — interprétations validées

**Statut** : les quatre points ci-dessous, absents de la spec au moment du plan, ont été
**validés** par le relecteur sur la PR #25 et consignés dans la section Clarifications de la spec
(session 2026-12-17). Ce plan ne modifie pas la spec.

- **P1. Refus d'une consultation** : la spec décrit l'affichage des refus pour la réservation et
  l'annulation (FR-009), pas pour la consultation d'une journée. Or la consultation peut être
  refusée par le système (date vidée dans le champ → `400 INVALID_REQUEST`). Le plan affiche alors
  le motif du système dans la zone de la journée, sans liste (data-model.md `DayView.refused`).
  Alternative : ne pas interroger le système tant que la date est vide (restriction côté client,
  écartée au nom de FR-010).
- **P2. Réponse hors contrat = injoignable** : avec le proxy de développement (W2), l'arrêt de
  l'API produit une réponse 5xx du proxy, pas une erreur réseau. Le plan classe comme
  « injoignable » toute réponse 5xx ou dont le corps n'est pas conforme au contrat (W6). La spec ne
  parle que d'un système « injoignable ou qui ne répond pas dans les 10 s » ; c'est une
  interprétation de ce terme.
- **P3. Contrôles désactivés pendant une action** : FR-013 n'exige que l'impossibilité de
  soumettre deux fois. Le plan désactive **tous** les contrôles (choix de salle et de date,
  formulaire, boutons d'annulation) pendant une demande de réservation ou d'annulation, pour au
  plus 10 s. Sans cela, une confirmation arrivant après un changement de salle porterait sur une
  autre salle que celle affichée, cas que la spec ne décrit pas. Alternative : laisser les choix
  actifs et afficher la confirmation telle quelle, en rechargeant la journée courante.
- **P4. Bouton « Réessayer »** : FR-011 exige de pouvoir réessayer sans recharger l'interface. Pour
  une réservation ou une annulation, réessayer consiste à renvoyer la demande (saisie conservée).
  Pour la liste des salles et la journée, qui se chargent sans action de l'utilisateur, le plan
  ajoute un bouton « Réessayer » à côté du message d'indisponibilité (changer de salle ou de date
  relance aussi la consultation).
- **P5. Motifs `INVALID_REQUEST` en langage courant** (clarification du 2026-12-28, parcours du
  relecteur, scénario 7 de quickstart.md §4) : l'interface affichant les motifs tels quels
  (FR-009), les messages `INVALID_REQUEST` de l'API (`backend/src/api.rs`) sont reformulés sans
  mention de JSON, de corps, de paramètre ni de format, et désignent le premier champ en cause
  (date, début, fin, participants) ; un corps illisible garde un message générique. Statuts,
  codes et ordre de priorité (FR-012 avant FR-007) inchangés ; aucune règle métier touchée.
  Contrat `1.2.1` (tâche T107).

Choix de présentation sans effet sur le comportement, cités pour mémoire : textes des messages
produits par l'interface ([contracts/ui.md](./contracts/ui.md) §2–3), confirmation d'annulation
dans un panneau en ligne avec focus sur « Renoncer » et `Échap` (W8), dates affichées au format
`YYYY-MM-DD` fourni par le système.

### Effet sur la documentation existante

- `contracts/openapi.yaml` : passage en `1.2.0` selon [contracts/api-changes.md](./contracts/api-changes.md),
  **première tâche de l'implémentation**.
- `CLAUDE.md` : section Structure (« `frontend/` : application React… » au lieu de « à venir ») et
  section Essai réel, ligne Front-end : commande de démarrage (`cd frontend && npm ci && npm run
  dev`, interface sur `127.0.0.1:5173`) et façon de joindre l'API (proxy `/api` →
  `127.0.0.1:3000`, l'API devant être lancée) ; vérifications ciblées du front-end. Cette section
  répartit l'essai réel du front-end en deux rôles (l'agent d'implémentation n'a pas de
  navigateur dans sa session cloud), détaillés dans [quickstart.md](./quickstart.md) §2 bis :
  - **agent d'implémentation**, à chaque phase qui touche le front-end : lancer l'API
    (`TZ=Europe/Paris cargo run`) et le serveur Vite, vérifier avec `curl` que la page est servie
    (`127.0.0.1:5173/`) et que l'API répond à travers le proxy (`127.0.0.1:5173/api/rooms`, une
    réservation acceptée et un refus via `/api`), puis tout arrêter ;
  - **relecteur humain**, sur la PR finale `sdd:done` : parcours complet de l'interface dans un
    navigateur (les 17 scénarios de quickstart.md §4, dont SC-001).
- `README.md` racine : `frontend/` n'est plus « à venir » ; prérequis Node.js.
- `backend/README.md` : mention de `GET /rooms`.
- `.github/workflows/ci.yml` (fichier existant) : étape `actions/setup-node` (W10).
- `.gitignore` : `frontend/node_modules/`, `frontend/dist/`.

## Conception

### Architecture

```text
Navigateur (http://127.0.0.1:5173)                 Vite (dév.)            API axum (127.0.0.1:3000)
──────────────────────────────────────────────    ────────────────       ─────────────────────────
main.tsx : App({ api: createHttpApi(fetch),
                 today: () => localDate(new Date()) })
App.tsx
  useReducer(reduce, initial(today()))            /api/* ──proxy──►      GET    /rooms           (nouveau)
  effets : api.listRooms / listDay / book / cancel                        GET    /rooms/{r}/reservations
  rendu : RoomDayPicker, DayView, BookingForm,                            POST   /rooms/{r}/reservations
          CancelConfirmation, ActionMessage                               DELETE /reservations/{n}
state.ts   : reduce (pur)          ◄── tests unitaires
api.ts     : createHttpApi(fetch) → ApiResult (ok | refused | unreachable), délai 10 s
slots.ts   : halfHourSlots, toParticipants, localDate (purs)
messages.ts: formatBooked, formatCancelled (purs)
```

- **Back-end** (`backend/src/api.rs`) : route `GET /rooms`, gestionnaire `list_rooms` qui convertit
  `state.rooms` en `Vec<RoomDto>`. Rien d'autre ne change (domaine, stockage, horloge, `main.rs`).
- **Front-end** : détail des types, de l'état et des transitions dans
  [data-model.md](./data-model.md) ; écran dans [contracts/ui.md](./contracts/ui.md).

### Exigences de conception établies (rappel → réponse pour 003)

| # | Exigence | Réponse |
|---|----------|---------|
| 1 | Logique = fonctions pures, effets à la périphérie | Back-end : aucune règle ajoutée, `GET /rooms` est une lecture. Front-end : `reduce` pur, utilitaires purs (`slots.ts`, `messages.ts`) ; effets confinés à `App` et `api.ts` (W4). |
| 2 | Horloge injectée | Back-end inchangé. Front-end : `today` injecté ; délai de 10 s piloté par `vi.useFakeTimers()` (W5). |
| 3 | Codes d'erreur stables, messages en français | Aucun code ajouté ; `GET /rooms` n'a pas d'erreur métier. Le front-end affiche le `message` français du système tel quel et n'utilise jamais le `code` pour choisir un texte (W6). Textes propres à l'interface en français (contracts/ui.md). |
| 4 | Contrat de référence unique | `contracts/openapi.yaml` → `1.2.0` ; le front-end n'appelle que des opérations du contrat ; le préfixe `/api` reste hors contrat (W2). |
| 5 | Tests sans réseau | `cargo test` en mémoire (`oneshot`) ; Vitest + jsdom avec `Api` ou `fetch` simulés. `npm ci` (installation) précède `npm run check` et n'en fait pas partie. |

### Contrat d'API (résumé)

| Endpoint | Succès | Erreurs |
|----------|--------|---------|
| `GET /rooms` (nouveau) | `200` + `[{name, capacity}]` dans l'ordre du système | aucune |
| Autres opérations | inchangées | inchangées |

## Stratégie de test

Principe II : chaque test est écrit et constaté en échec avant le code qui le satisfait. Jeu de
données : Atlas (8) et Borée (4) ; date du jour simulée 2027-01-15 (`today` injecté).

### Back-end (`backend/tests/api.rs`)

| Test | Référence | Vérification |
|------|-----------|--------------|
| `get_rooms_liste_ordonnee` | FR-001, US1-1 | `GET /rooms` → `200`, corps exactement `[{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]` |

La suite de 001 et 002 est conservée sans changement (aucune règle touchée).

### Front-end — fonctions pures (`frontend/src/*.test.ts`)

| Test | Référence | Entrée → résultat attendu |
|------|-----------|---------------------------|
| `halfHourSlots` : 48 heures | FR-015, US4-3 | longueur 48, premier `00:00`, dernier `23:30`, pas de 30 min, pas de `14:20` |
| `toParticipants` | FR-010, cas limite champ vide | `"5"`→5, `" 9 "`→9, `"0"`→0, `"-3"`→-3, `"2.5"`→2.5, `""`→`""`, `"abc"`→`"abc"` |
| `localDate` | FR-003 | `new Date(2027, 0, 15, 0, 30)` → `"2027-01-15"` (composantes locales) |
| `formatBooked`, `formatCancelled` | FR-008 | texte de contracts/ui.md §3 avec n°, salle, date, horaires, participants |

### Front-end — réducteur (`frontend/src/state.test.ts`)

| Test | Référence | Enchaînement → attendu |
|------|-----------|-----------------------|
| première salle sélectionnée | FR-002, US1-2 | `roomsLoaded([Atlas, Borée])` → `room = "Atlas"`, `day = loading` |
| réponse périmée ignorée | cas limite | `roomSelected(Borée)` puis `dayLoaded(seq Atlas, …)` → `day` toujours `loading` |
| changement de choix efface le message, garde la saisie | FR-012, FR-004 | message présent, `dateSelected` → `message = null`, `form` inchangé |
| demande unique | FR-013 | `bookSubmitted` ×2 → un seul passage à `pending` (le second est ignoré) |
| réservation acceptée | FR-008, clarification | `bookAccepted(r)` → message `booked`, `form` vide, `room`/`date` conservés, `day = loading (afterAction)` |
| refus | FR-009 | `bookRefused(m)` → message `refused(m)`, `form` et `day` inchangés |
| injoignable | FR-011 | `bookUnreachable` → message `unreachable(book)`, `form` inchangé |
| refus puis succès | US4-10, FR-012 | `bookRefused` puis `bookSubmitted` → `message = null` ; puis `bookAccepted` → `booked` |
| renoncer à annuler | US3-2 | `cancelRequested(r)`, `cancelAbandoned` → `confirmCancel = null`, `pending = null` |
| annulation acceptée | US3-3 | `cancelConfirmed`, `cancelAccepted(r)` → message `cancelled`, `day = loading (afterAction)` |
| vue non mise à jour | cas limite | `bookAccepted`, `dayUnreachable(seq)` → message `booked` conservé, `day = unreachable(afterAction)` |

### Front-end — client HTTP (`frontend/src/api.test.ts`, `fetch` simulé)

| Test | Référence | Vérification |
|------|-----------|--------------|
| URL et corps | W2, W7 | `listDay("Borée", "2027-01-15")` → `GET /api/rooms/Bor%C3%A9e/reservations?date=2027-01-15` ; `book` → `POST` JSON `{date,start,end,participants}` ; `cancel(7)` → `DELETE /api/reservations/7` |
| 2xx conforme → `ok` | W6 | corps du contrat → `{kind:"ok", value}` |
| 4xx `{code,message}` → `refused` | FR-009 | `409 SLOT_ALREADY_BOOKED` → `refused` avec le message intact |
| erreur réseau → `unreachable` | FR-011 | `fetch` rejeté |
| 5xx ou corps non conforme → `unreachable` | P2, SC-005 | `502` texte HTML ; `200` avec `{}` |
| délai de 10 s | FR-011 | `fetch` qui ne répond pas ; `vi.advanceTimersByTime(10_000)` → `unreachable` et signal annulé ; à 9 999 ms, toujours en attente |

### Front-end — composants (`frontend/src/App.test.tsx`, `Api` simulée, jsdom)

Recherche des éléments par les libellés et rôles de [contracts/ui.md](./contracts/ui.md).

| Test | Référence |
|------|-----------|
| liste des salles avec nom et capacité, Atlas et date du jour présélectionnées, journée chargée sans action | US1-1, US1-2, FR-002, FR-003 |
| trois réservations affichées dans l'ordre fourni, avec début, fin, participants, numéro | US1-3, FR-004 |
| journée vide : texte explicite, distinct de « Chargement… » | US1-4, FR-005 |
| changement de salle : seules les réservations de Borée | US1-5 |
| date passée consultable | US1-6, FR-003 |
| réservation acceptée : confirmation avec n°, vue relue, champs remis à vide, salle et date conservées | US2-1, US2-2, FR-008 |
| la demande porte sur la salle et la date affichées | US2-3, FR-006 |
| annulation : panneau avec n° et horaires ; « Renoncer » → aucun appel à `api.cancel` | US3-1, US3-2, FR-007 |
| annulation confirmée : message avec n°, ligne disparue | US3-3, US3-4 |
| refus « créneau déjà réservé » : motif tel quel, champs 10:30 / 11:30 / 3 conservés, vue inchangée | US4-1, FR-009 |
| refus capacité, créneau passé, créneau invalide, participants invalides : motif tel quel, saisie conservée | US4-2, US4-4, US4-5 |
| listes d'heures : 49 options (« non choisi » + 48), identiques, aucune saisie libre | US4-3, FR-015 |
| refus « réservation terminée » / « réservation inconnue » à l'annulation : motif, ligne conservée | US4-6, US4-7 |
| injoignable à la réservation : message distinct, saisie conservée, aucun succès | US4-8 |
| injoignable à l'ouverture et au changement de date : message, ni liste vide ni « aucune réservation » ; « Réessayer » relance | US4-9, P4, SC-005 |
| refus puis succès : le refus disparaît | US4-10, FR-012 |
| demande en cours : bouton « Réservation en cours… » désactivé, un seul appel malgré deux clics | FR-013, P3 |
| délai de 10 s dépassé (minuteries simulées) : message d'indisponibilité « non confirmé », réponse tardive sans effet | FR-011, cas limite |
| vue non mise à jour après succès : confirmation conservée + message dédié | cas limite |
| champ vide transmis, refus du système affiché | cas limite, FR-010 |
| chaque contrôle a un libellé visible (trouvé par `getByLabelText` / `getByRole` avec nom) | FR-014 |

### Correspondance avec les critères de succès

- **SC-001** (moins de 2 minutes) : vérifié à l'essai réel (quickstart.md §4, scénarios 1, 3, 11).
- **SC-002** : tests de composants couvrant consulter, réserver, annuler ; aucun champ d'adresse ni
  de nom de salle à saisir.
- **SC-003** : tests « réservation acceptée » et « annulation confirmée » (vue relue sans action) ;
  délai mesuré à l'essai réel.
- **SC-004** : tests de refus du composant (motif tel quel, saisie intacte), pour chaque motif
  provoquable.
- **SC-005** : tests « injoignable » (ouverture, changement de date, réservation, annulation,
  délai), client HTTP (5xx, corps non conforme).
- **SC-006** : test « trois réservations dans l'ordre fourni » et test « changement de salle »,
  avec réponses périmées ignorées (réducteur).

## Project Structure

### Documentation (this feature)

```text
specs/003-booking-web-ui/
├── spec.md              # Spécification (entrée)
├── plan.md              # Ce fichier
├── research.md          # Phase 0 : décisions nouvelles (W1 à W10)
├── data-model.md        # Phase 1 : RoomDto, types et état du front-end
├── quickstart.md        # Phase 1 : guide de validation et essai réel
├── contracts/
│   ├── api-changes.md   # Phase 1 : changements du contrat (1.1.0 → 1.2.0)
│   └── ui.md            # Phase 1 : écran, libellés et textes de l'interface
├── checklists/
│   └── requirements.md  # Checklist qualité de la spec
└── tasks.md             # Phase 2 (/speckit-tasks, non créé ici)
```

### Source Code (racine du dépôt)

```text
Cargo.toml                  # workspace (inchangé)
check.sh                    # inchangé (appelle déjà npm ci && npm run check)
contracts/openapi.yaml      # 1.2.0 : GET /rooms, schéma Room
.github/workflows/ci.yml    # + actions/setup-node avant ./check.sh
.gitignore                  # + frontend/node_modules/, frontend/dist/
CLAUDE.md, README.md        # front-end documenté (structure, essai réel)
backend/
├── README.md               # + GET /rooms
├── src/api.rs              # + route GET /rooms, RoomDto, list_rooms
└── tests/api.rs            # + get_rooms_liste_ordonnee
frontend/
├── package.json            # scripts dev, check ; engines node >= 22
├── package-lock.json
├── tsconfig.json           # strict, jsx react-jsx
├── vite.config.ts          # serveur 127.0.0.1:5173, proxy /api → 127.0.0.1:3000, test jsdom
├── biome.json
├── index.html
├── README.md               # démarrage, vérifications
└── src/
    ├── main.tsx            # assemblage : createHttpApi(fetch), today réel
    ├── App.tsx             # useReducer + effets + rendu de l'écran
    ├── App.test.tsx
    ├── components.tsx      # RoomDayPicker, DayView, BookingForm, CancelConfirmation, ActionMessage
    ├── state.ts            # ScreenState, ScreenEvent, reduce (pur)
    ├── state.test.ts
    ├── api.ts              # Api, ApiResult, createHttpApi (délai 10 s, classement)
    ├── api.test.ts
    ├── slots.ts            # halfHourSlots, toParticipants, localDate
    ├── slots.test.ts
    ├── messages.ts         # formatBooked, formatCancelled
    ├── messages.test.ts
    └── styles.css          # mise en page minimale
```

**Structure Decision** : application web en deux parties, conformément à la section Structure de
`CLAUDE.md` : `backend/` (membre du workspace Cargo) reçoit un seul gestionnaire dans le module
`api` existant ; `frontend/` est un paquet npm autonome, sans sous-dossiers par type de fichier
(un seul écran, une dizaine de fichiers : principe I). Les tests sont placés à côté du code qu'ils
vérifient.

## Re-vérification de la Constitution Check (après la phase 1)

| Principe | Statut | Constat après conception |
|----------|--------|--------------------------|
| I. Simplicité | ✅ | Aucune dépendance Rust ; 2 dépendances d'exécution et 9 de développement côté front-end, chacune liée à une étape de `check` ou au choix React (W3) ; un seul écran, un réducteur, un client HTTP. |
| II. Tests d'abord | ✅ | 1 test back-end ; tests unitaires (utilitaires, réducteur, client HTTP) et tests de composants couvrant les 23 scénarios d'acceptation (US1-1 à US4-10) et les cas limites. |
| III. Spec source de vérité | ✅ | Conception conforme à la spec ; les quatre choix d'interface P1 à P4 sont désormais inscrits dans les Clarifications de la spec. |
| IV. Traçabilité | ✅ | Tests référencés (US/FR/cas limite) ; contrats et data-model citent les FR. |
| V. Exécutable partout | ✅ | `./check.sh` inchangé et unique ; tests sans réseau ; CI : une étape d'installation de Node ajoutée, pas de vérification dupliquée. |

**Résultat** : conforme. Aucune dérogation à justifier.

## Décisions prises

| # | Décision | Justification | Détail |
|---|----------|---------------|--------|
| D1 | `GET /rooms` → tableau `[{name, capacity}]` dans l'ordre de `default_rooms()`, contrat `1.2.0` | FR-001, FR-002 ; ajout compatible | W1 |
| D2 | Proxy Vite `/api` → `127.0.0.1:3000` ; ni CORS ni fichiers statiques côté Rust | Même origine, aucune dépendance Rust | W2 |
| D3 | Outillage : Vite, Vitest + jsdom + Testing Library, Biome, TypeScript strict | Un outil par étape de `check` | W3 |
| D4 | Réducteur pur pour l'état de l'écran ; effets dans `App` | Logique pure, testable sans DOM | W4 |
| D5 | `Api` et `today` injectés ; délai de 10 s par `AbortController` | Tests sans réseau ni date réelle | W5 |
| D6 | Résultat `ok` / `refused` / `unreachable` ; 5xx et corps hors contrat = injoignable ; message du système tel quel | FR-009, FR-011, SC-005 | W6 |
| D7 | Saisies transmises sans règle client ; participants en champ texte | FR-010, FR-009 | W7 |
| D8 | Confirmation d'annulation dans un panneau en ligne | FR-007, FR-014, testable | W8 |
| D9 | Journée relue après chaque action acceptée | SC-006 | W9 |
| D10 | `./check.sh` inchangé ; CI + `setup-node` | Principe V | W10 |

## Complexity Tracking

Aucune violation de la constitution : section sans objet.
