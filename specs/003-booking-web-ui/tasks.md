---

description: "Liste des tâches d'implémentation de l'interface web de réservation de salles (003)"
---

# Tâches : Interface web de réservation de salles

**Entrée** : documents de conception de `specs/003-booking-web-ui/`

**Prérequis** : [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/api-changes.md](./contracts/api-changes.md),
[contracts/ui.md](./contracts/ui.md), [quickstart.md](./quickstart.md)

**Tests** : OBLIGATOIRES (constitution, principe II, non négociable). Dans chaque phase, les
tâches de test précèdent les tâches d'implémentation, et une tâche explicite « Rouge : lancer les
tests et constater l'échec » sépare les deux. Chaque test de la stratégie de test du plan (1 test
back-end, 4 groupes de tests de fonctions pures, 11 tests du réducteur, 6 tests du client HTTP,
21 tests de composants) apparaît dans une tâche ; quelques tests **complémentaires**, signalés
« (complément) », couvrent des exigences que la stratégie du plan ne cite pas explicitement
(clarifications P1 et P4, annulation injoignable de SC-005). La correspondance scénario → test est
donnée en [annexe](#annexe--matrice-de-couverture).

**Traçabilité** (principe IV) : chaque tâche cite les exigences couvertes (FR-xxx de 003, USx-n,
cas limite « CL », SC-xxx, points P1 à P4 de plan.md, décisions Wx de research.md) et le chemin
exact des fichiers concernés. Les champs contraints renvoient à leur définition canonique dans
`data-model.md` (`Entité.champ`), sans la recopier ; les textes affichés renvoient à
`contracts/ui.md` (§n). Les références « FR-xxx de 001 » désignent la spec de 001.

**Organisation** : Setup → Fondations → une phase par user story → Finition et vérification
finale. Les user stories sont traitées dans l'ordre US1 (P1), US2 (P1), US3 (P2), US4 (P1) :
US4 couvre aussi les refus et pannes de l'**annulation** (US4-6, US4-7, SC-005), elle dépend
donc de US3 et vient en dernier (voir « Dépendances »).

**Aucun code n'est écrit par cette étape** : ce fichier décrit le travail de
`/speckit-implement`.

## Format : `[ID] [P?] [Story] Description`

- **[P]** : parallélisable (fichier différent, aucune dépendance sur une tâche non terminée).
  Les tâches qui écrivent dans un même fichier (`frontend/src/App.test.tsx`,
  `frontend/src/state.test.ts`, `frontend/src/api.test.ts`…) sont séquentielles.
- **[Story]** : user story concernée (US1 à US4).
- **CL** : cas limite de la section « Edge Cases » de la spec 003, numérotés dans l'ordre de la
  spec (CL1 à CL11, voir l'annexe).

## Conventions de chemins

Toutes les commandes se lancent depuis la racine du dépôt, sauf mention `cd frontend`.

```text
contracts/openapi.yaml   .github/workflows/ci.yml   .gitignore   CLAUDE.md   README.md
backend/src/api.rs       backend/tests/api.rs       backend/README.md
frontend/package.json    frontend/package-lock.json frontend/tsconfig.json  frontend/vite.config.ts
frontend/biome.json      frontend/index.html        frontend/README.md
frontend/src/main.tsx    frontend/src/App.tsx       frontend/src/App.test.tsx
frontend/src/components.tsx  frontend/src/state.ts  frontend/src/state.test.ts
frontend/src/api.ts      frontend/src/api.test.ts   frontend/src/slots.ts  frontend/src/slots.test.ts
frontend/src/messages.ts frontend/src/messages.test.ts  frontend/src/styles.css
specs/003-booking-web-ui/verification/   (état durable produit par l'implémentation)
```

`check.sh`, `Cargo.toml`, `Cargo.lock`, `backend/Cargo.toml`, `backend/src/domain.rs`,
`backend/src/domain/`, `backend/src/rooms.rs`, `backend/src/lib.rs` et `backend/src/main.rs` ne
changent pas (plan.md : aucune dépendance Rust, aucune règle métier, `./check.sh` inchangé).

## Regroupement des tests de 003

Pour ne pas confondre les nouveaux tests avec ceux de 001 et 002 :

- **Back-end** : le nouveau test est placé dans un sous-module `mod f003` (avec `use super::*;`)
  à la fin de `backend/tests/api.rs`, comme le sous-module `f002` existant ; il est listé sous
  `f003::get_rooms_liste_ordonnee`.
- **Front-end** : plan.md (« Structure Decision ») place les tests **à côté du code** qu'ils
  vérifient (`frontend/src/*.test.ts(x)`). Pour respecter à la fois ce choix et le regroupement
  par fonctionnalité, **chaque fichier de test du front-end enveloppe tous ses tests dans un bloc
  de premier niveau `describe("f003 — <fichier>", …)`** ; les tests d'une fonctionnalité future
  iront dans leur propre bloc `describe("f00N — …")`. `npx vitest run -t f003` sélectionne ainsi
  exactement les tests de 003. Le nom de chaque test commence par sa référence (par exemple
  `"US1-3 : trois réservations dans l'ordre fourni"`).

## Main reste livrable à chaque point de contrôle

Chaque phase est fusionnée dans `main` à son point de contrôle. À ce moment :

- `./check.sh` est vert (formatage, lint, typage et tests des deux parties) ;
- aucun `todo!()`, `unimplemented!()`, `panic!` de remplacement, ni `throw` « pas implémenté »
  n'existe dans `backend/src/` ou `frontend/src/` ;
- l'application démarre et répond (essai réel de la phase).

Règles pour les comportements pas encore livrés :

- **API** : aucun squelette n'est nécessaire, car `GET /rooms` est livré en entier dans la phase 2
  (son étape Rouge, non fusionnée, constate un `404`). Si un squelette de gestionnaire devenait
  nécessaire, il renverrait `501 Not Implemented` avec un corps `{code, message}` explicite, jamais
  `todo!()`.
- **Interface** : le réducteur de la phase 2 accepte **tous** les événements de
  `data-model.md` §3 sans jamais lever d'exception (test T019). Tant qu'un événement n'est pas
  pris en charge par la story qui le livre, `reduce` **renvoie l'état inchangé** (principe I :
  aucun champ ni message d'échafaudage). Une zone d'écran pas encore livrée est remplacée par un
  court texte « … arrive dans une prochaine version. », que la story qui livre la zone remplace
  par le vrai contrôle ; leur absence finale est vérifiée en phase 7 (T098). Effet assumé, voir
  « Livraison incrémentale » : entre la phase 4 et la phase 6, un refus ou une panne renvoyé par
  le système n'affiche ni motif ni message ; pour une réservation ou une annulation, il lève seulement
  la demande en cours (`pending = null`, contrôles réactivés), sans autre changement d'état.
- `createHttpApi` ne rejette jamais sa promesse : toute erreur (réseau, délai, JSON illisible,
  corps hors contrat) devient `{ kind: "unreachable" }` (research.md W6) ; `App` ne laisse aucune
  promesse rejetée non gérée.

## Convention de l'étape Rouge

Une tâche « Rouge » consiste à **lancer les tests et constater l'échec** des tests listés, pour la
raison attendue :

- back-end : `cargo test --locked` (statut `404` au lieu de `200`, etc.) ;
- front-end : `cd frontend && npx vitest run -t f003` (module ou export absent, élément
  introuvable par `getByRole`/`getByLabelText`, valeur inattendue, état renvoyé inchangé au lieu
  de la transition attendue).

Les tests des phases précédentes restent verts. Les tests signalés « garde-fou » peuvent déjà
passer : ils protègent contre une régression ou une implémentation trop large. Un test qui passe
alors qu'il devait échouer doit être revu avant d'écrire le code. L'étape Rouge n'est jamais
fusionnée : `./check.sh` n'est exigé vert qu'au point de contrôle.

Données de test communes (plan.md, « Stratégie de test ») : salles Atlas (8) et Borée (4), date
du jour simulée `2027-01-15` (`today` injecté), `Api` simulée en mémoire (research.md W5) sauf
pour les tests du client HTTP et le test du délai de 10 s, qui utilisent `createHttpApi` avec un
`fetch` simulé.

---

## Phase 1 : Setup (état de référence)

**Objectif** : constater que la base de 001 et 002 est verte et conserver dans le dépôt la liste
de ses tests, pour prouver en fin de fonctionnalité qu'aucun n'a été supprimé ni ignoré.

- [X] T001 Depuis la racine de `main` à jour, lancer `./check.sh` (seul le back-end est vérifié : `frontend/package.json` n'existe pas encore) et constater qu'il passe ; tout échec est traité avant de commencer (principe II, principe V)
- [X] T002 [P] Enregistrer la liste des tests existants (`cargo test --locked -- --list`) dans `specs/003-booking-web-ui/verification/tests-reference-avant-003.txt` et la committer : c'est l'état durable que lit T102 (principe II, « un test ne DOIT jamais être supprimé »)

**Point de contrôle** : base verte, liste de référence versionnée. Fusion possible (seul un
fichier de `specs/` est ajouté).

---

## Phase 2 : Fondations (prérequis bloquants)

**Objectif** : mettre à jour le contrat, livrer `GET /rooms` (FR-001, indispensable à toutes les
stories), créer le paquet `frontend/` avec son outillage, le client HTTP complet, les types et le
réducteur total, et un écran minimal qui s'affiche sans erreur. Documenter
le démarrage du front-end et son essai réel.

**⚠️ CRITIQUE** : aucune tâche de user story ne commence avant la fin de cette phase.

### Contrat (première tâche de l'implémentation)

- [X] T003 Mettre `contracts/openapi.yaml` en version `1.2.0` selon `specs/003-booking-web-ui/contracts/api-changes.md` : `info.version`, nouvelle entrée d'historique « 1.2.0 : `003-booking-web-ui` (opération `GET /rooms`, schéma `Room`) » dans `info.description`, étiquette `Salles`, opération `GET /rooms` (`operationId: listRooms`) et schéma `Room` du fragment ; rien d'autre ne change ; valider à la main avec `openapi-spec-validator contracts/openapi.yaml` (hors `./check.sh`) ; ne pas modifier les contrats historiques de `specs/001-*/contracts/` et `specs/002-*/contracts/` (FR-001, plan.md D1, CLAUDE.md « Contrat d'API »)

### Outillage du front-end (prérequis pour écrire des tests qui s'exécutent)

- [X] T004 Créer `frontend/package.json` (`"private": true`, `"type": "module"`, `engines.node` `>=22`) avec exactement les dépendances de research.md W3 — exécution : `react`, `react-dom` ; développement : `typescript`, `vite`, `vitest`, `jsdom`, `@testing-library/react`, `@testing-library/dom`, `@types/react`, `@types/react-dom`, `@biomejs/biome` — en versions exactes, et les scripts `dev` (`vite`) et `check` (`biome ci . && tsc --noEmit && vitest run`, research.md W10) ; générer `frontend/package-lock.json` par `npm install` puis vérifier que `npm ci` fonctionne. `@vitejs/plugin-react` n'est **pas** ajouté ; s'il s'avérait indispensable, l'ajouter seulement après avoir complété la justification dans research.md W3 (principe I) — fichiers : `frontend/package.json`, `frontend/package-lock.json`
- [X] T005 [P] Créer `frontend/tsconfig.json` : `strict: true`, `jsx: "react-jsx"`, `noEmit: true`, `module`/`moduleResolution` adaptés à Vite (`ESNext`/`Bundler`), `lib` incluant `DOM`, inclusion de `src` et de `vite.config.ts` (plan.md « Project Structure », research.md W3)
- [X] T006 [P] Créer `frontend/vite.config.ts` : serveur sur `127.0.0.1`, port `5173` (`strictPort: true`) ; proxy `/api` → `http://127.0.0.1:3000` qui retire le préfixe `/api` ; section `test` de Vitest : `environment: "jsdom"`, `include: ["src/**/*.test.{ts,tsx}"]`, sans `passWithNoTests` (une suite sans test doit échouer) (research.md W2, W3, W5)
- [X] T007 [P] Créer `frontend/biome.json` : formateur et linter activés (règles recommandées), fichiers `dist/` et `node_modules/` ignorés, de sorte que `biome ci .` vérifie formatage et lint de `src/` et des fichiers de configuration (research.md W3, W10)
- [X] T008 [P] Créer `frontend/index.html` : `<html lang="fr">`, `<title>Réservation de salles</title>`, `<div id="root"></div>`, script module `/src/main.tsx` (FR-014, contracts/ui.md §1)
- [X] T009 [P] Ajouter `frontend/node_modules/` et `frontend/dist/` à `.gitignore` (plan.md « Effet sur la documentation existante »)
- [X] T010 [P] Dans `.github/workflows/ci.yml`, ajouter **avant** l'étape `./check.sh` une étape `actions/setup-node` (Node 22, cache `npm`, `cache-dependency-path: frontend/package-lock.json`) et mentionner le front-end dans le nom du job ; `./check.sh` reste l'unique étape de vérification (principe V, research.md W10, plan.md D10)

### Tests des fondations (écrits AVANT l'implémentation) ⚠️

- [X] T011 Dans `backend/tests/api.rs`, ajouter à la fin le sous-module `mod f003 { use super::*; … }` contenant `get_rooms_liste_ordonnee` : `GET /rooms` → `200` et corps JSON exactement `[{"name":"Atlas","capacity":8},{"name":"Borée","capacity":4}]` (FR-001, US1-1, `data-model.md` `RoomDto.name`, `RoomDto.capacity`, contracts/api-changes.md « Vérification »)
- [X] T012 [P] Créer `frontend/src/slots.test.ts` avec le bloc `describe("f003 — slots")` et le test `localDate` : `localDate(new Date(2027, 0, 15, 0, 30))` → `"2027-01-15"` (composantes locales, jamais `toISOString`) (FR-003, research.md W5, data-model.md §4)
- [X] T013 [P] Créer `frontend/src/api.test.ts` avec le bloc `describe("f003 — api")` et le test « URL et corps » (`fetch` simulé) : `listRooms()` → `GET /api/rooms` ; `listDay("Borée", "2027-01-15")` → `GET /api/rooms/Bor%C3%A9e/reservations?date=2027-01-15` ; `book("Atlas", {date, start, end, participants})` → `POST /api/rooms/Atlas/reservations` avec corps JSON `{date,start,end,participants}` ; `cancel(7)` → `DELETE /api/reservations/7` (research.md W2, W7, `data-model.md` `BookingPayload`, interface `Api` de data-model.md §2)
- [X] T014 Dans `frontend/src/api.test.ts`, test « 2xx conforme → ok » : pour chaque opération, un statut 2xx avec un corps du contrat (tableau de `Room` ; objet `{reservations: [...]}` pour la journée, dont seul le champ `reservations` est rendu ; `Reservation` pour `book`/`cancel`) → `{kind:"ok", value}` (research.md W6, `data-model.md` `Room`, `Reservation`, `ApiResult`)
- [X] T015 Dans `frontend/src/api.test.ts`, test « 4xx `{code,message}` → refused » : `409` avec `{"code":"SLOT_ALREADY_BOOKED","message":"…"}` → `{kind:"refused", code:"SLOT_ALREADY_BOOKED", message}` avec le message **intact** (FR-009, research.md W6, `data-model.md` `ApiResult`)
- [X] T016 Dans `frontend/src/api.test.ts`, test « erreur réseau → unreachable » : `fetch` rejeté → `{kind:"unreachable"}`, sans promesse rejetée (FR-011, research.md W6)
- [X] T017 Dans `frontend/src/api.test.ts`, test « 5xx ou corps non conforme → unreachable » : `502` avec un corps texte HTML ; `200` avec `{}` pour `listRooms` ; `200` avec une réservation à laquelle il manque `number` ; `400` dont le corps n'a pas `message` → tous `{kind:"unreachable"}` (plan.md P2, SC-005, research.md W6)
- [X] T018 Dans `frontend/src/api.test.ts`, test « délai de 10 s » (`vi.useFakeTimers()`) : `fetch` qui ne répond jamais ; après `vi.advanceTimersByTime(9_999)` la promesse est toujours en attente ; après 1 ms de plus → `{kind:"unreachable"}` et le signal transmis à `fetch` est annulé (`aborted`) ; constante `REQUEST_TIMEOUT_MS = 10_000` (FR-011, CL9, research.md W5, W6)
- [X] T019 [P] Créer `frontend/src/state.test.ts` avec le bloc `describe("f003 — state")` et deux tests (complément) : (1) « état initial » : `initial("2027-01-15")` a `rooms` en chargement, `room = null`, `date = "2027-01-15"`, `day` en chargement, `form` à `""` pour les trois champs, `pending`, `confirmCancel` et `message` à `null` (FR-003, FR-015 « non choisi », `data-model.md` `ScreenState.rooms`, `ScreenState.room`, `ScreenState.date`, `ScreenState.day`, `ScreenState.form`, `ScreenState.pending`, `ScreenState.confirmCancel`, `ScreenState.message`) ; (2) « reduce est total » : pour un exemple de **chaque** événement de data-model.md §3, `reduce` ne lève aucune exception et renvoie un état (garantit que main reste livrable ; ce test reste valable à toutes les phases)
- [X] T020 [P] Créer `frontend/src/App.test.tsx` avec le bloc `describe("f003 — App")` et le test « titre et rendu sans erreur » : rendu de `<App api={apiSimulée} today={() => "2027-01-15"} />` → un titre de niveau 1 « Réservation de salles » (`getByRole("heading", {level: 1})`), aucune exception (FR-014, contracts/ui.md §1, research.md W5)
- [X] T021 Rouge : lancer `cargo test --locked` et constater l'échec de `f003::get_rooms_liste_ordonnee` (statut `404` : route absente) ; lancer `cd frontend && npm ci && npx vitest run -t f003` et constater l'échec de T012 à T020 (modules `slots`, `api`, `state`, `App` absents) ; la suite de 001 et 002 reste verte — fichiers : `backend/tests/api.rs`, `frontend/src/*.test.ts(x)`

### Implémentation des fondations

- [X] T022 Dans `backend/src/api.rs`, ajouter le DTO `RoomDto { name, capacity }` (`data-model.md` `RoomDto.name`, `RoomDto.capacity`), le gestionnaire `list_rooms` qui convertit `state.rooms` en `Vec<RoomDto>` dans l'ordre de `AppState.rooms` (aucun verrou sur le `Store`, aucune lecture d'horloge) et la route `GET /rooms` ; aucune fonction de domaine ajoutée ; commentaires de documentation citant FR-001 et research.md W1 (FR-001, FR-002, plan.md D1)
- [X] T023 [P] Créer `frontend/src/slots.ts` avec `localDate(d: Date): string` (`YYYY-MM-DD` à partir de `getFullYear`, `getMonth`, `getDate`) ; commentaire citant FR-003 (data-model.md §4, research.md W5)
- [X] T024 [P] Créer `frontend/src/api.ts` : types `Room`, `Reservation`, `BookingPayload`, `ApiResult<T>` et interface `Api` (`data-model.md` `Room`, `Reservation`, `BookingPayload`, `ApiResult`), constante `REQUEST_TIMEOUT_MS = 10_000` et `createHttpApi(fetch)` : URL relatives préfixées par `/api`, nom de salle encodé par `encodeURIComponent`, corps JSON pour `book` ; délai par `AbortController` ; classement 2xx conforme → `ok`, 4xx `{code: string, message: string}` → `refused`, tout le reste (rejet, délai, 5xx, JSON illisible, corps non conforme) → `unreachable`, sans jamais rejeter la promesse ; validation des corps `ok` limitée à la présence et au type JSON des champs requis (aucun contrôle de tri, d'alignement ni de capacité) ; le `code` n'est jamais utilisé pour choisir un texte (FR-009, FR-011, SC-005, plan.md P2, research.md W2, W5, W6, W7)
- [X] T025 [P] Créer `frontend/src/state.ts` : types `ScreenState`, `DayView`, `ActionMessage`, `ScreenEvent` (tous les événements de data-model.md §3), `initial(today: string)` et `reduce(state, event)` pur (ni horloge, ni réseau, ni DOM) ; à ce stade, `reduce` renvoie l'état inchangé pour **chaque** événement (« Main reste livrable ») ; types tirés de `data-model.md` `ScreenState.rooms`, `ScreenState.room`, `ScreenState.date`, `ScreenState.day`, `ScreenState.daySeq`, `ScreenState.form`, `ScreenState.pending`, `ScreenState.confirmCancel`, `ScreenState.message`, `DayView`, `ActionMessage` ; `DayView` en chargement porte l'indicateur `afterAction` (précision : data-model.md §3 note « `day = loading (afterAction)` » dans les transitions) (research.md W4, plan.md D4)
- [X] T026 Créer `frontend/src/App.tsx`, `frontend/src/main.tsx` et `frontend/src/styles.css` : `App({ api, today })` utilise `useReducer(reduce, today(), initial)`, affiche le titre « Réservation de salles », et un texte « La consultation des salles arrive dans une prochaine version. » ; `main.tsx` monte `App` dans `#root` avec `api = createHttpApi(fetch)` (fonction `fetch` du navigateur liée à `window`) et `today = () => localDate(new Date())` ; `styles.css` : mise en page minimale (contracts/ui.md §1, research.md W5, plan.md « Architecture »)
- [X] T027 Vert : relancer `cargo test --locked` et `cd frontend && npx vitest run` : T011 à T020 passent, ainsi que toute la suite de 001 et 002 — fichiers : `backend/`, `frontend/src/`

### Documentation des fondations

- [X] T028 [P] Mettre à jour `CLAUDE.md` : section Structure (`frontend/` : application React + TypeScript, servie par Vite en développement, au lieu de « à venir ») ; section Vérifications, ligne Front-end : commandes ciblées `cd frontend && npm ci && npm run check` et `npx vitest run -t f003` ; section Essai réel, ligne Front-end : démarrage `cd frontend && npm ci && npm run dev` (interface sur `127.0.0.1:5173`), API jointe par le proxy `/api` → `127.0.0.1:3000` (l'API doit être lancée), et répartition en deux rôles de quickstart.md §2 bis (agent : vérification par `curl` à travers le proxy à chaque phase qui touche le front-end, puis arrêt des processus lancés ; relecteur humain : parcours navigateur des 17 scénarios de quickstart.md §4 sur la PR finale `sdd:done`) (plan.md « Effet sur la documentation existante », principe V)
- [X] T029 [P] Mettre à jour `README.md` (racine) : `frontend/` n'est plus « à venir », prérequis Node.js 22 LTS ou plus récent avec npm, `./check.sh` vérifie désormais les deux parties, lien vers `specs/003-booking-web-ui/quickstart.md` (principe V, plan.md « Effet sur la documentation existante »)
- [X] T030 [P] Mettre à jour `backend/README.md` : opération `GET /rooms` (réponse `200`, tableau `[{name, capacity}]` dans l'ordre du système), contrat de référence en `1.2.0` (FR-001, plan.md « Effet sur la documentation existante »)
- [X] T031 [P] Créer `frontend/README.md` : démarrage (`npm ci && npm run dev`, API à lancer depuis la racine par `TZ=Europe/Paris cargo run`), proxy `/api`, vérifications (`npm run check`), regroupement des tests dans `describe("f003 — …")` (plan.md « Project Structure »)

### Point de contrôle de la phase 2

- [X] T032 Lancer `./check.sh` depuis la racine (vert, y compris `npm ci && npm run check`) ; vérifier par `grep -rnE "todo!|unimplemented!" backend/src frontend/src` qu'aucune occurrence n'existe ; essai réel (CLAUDE.md) : lancer `TZ=Europe/Paris cargo run` en arrière-plan, `curl -s http://127.0.0.1:3000/rooms` (quickstart.md §3), une requête invalide (par exemple `POST /rooms/Atlas/reservations` avec un corps illisible → `400`) puis de nouveau `GET /rooms` → `200` (l'API répond toujours) ; lancer `cd frontend && npm run dev` en arrière-plan, constater `200` sur `http://127.0.0.1:5173/` (corps contenant `<div id="root">`) et la liste des salles sur `http://127.0.0.1:5173/api/rooms` (quickstart.md §2 bis) ; arrêter les deux processus par leur identifiant

**Point de contrôle** : `GET /rooms` livré et documenté (contrat `1.2.0`), paquet `frontend/`
vérifié par `./check.sh` et la CI, écran minimal affiché sans erreur. Fusion dans `main`.

---

## Phase 3 : User Story 1 — Consulter la journée d'une salle (Priorité : P1) 🎯 MVP

**Objectif** : l'utilisateur choisit une salle (nom et capacité) et une date (par défaut le jour
même) et voit les réservations de la journée, triées, ou un message explicite si la journée est
vide (FR-002 à FR-005).

**Test indépendant** : avec trois réservations d'Atlas le 2027-01-15 fournies par l'`Api`
simulée et une le 2027-01-16, l'écran présélectionne Atlas et le 2027-01-15 et affiche les trois
réservations dans l'ordre ; le 2027-01-20 affiche « Aucune réservation pour cette salle ce
jour-là. ».

### Tests du réducteur de la User Story 1 (écrits AVANT l'implémentation) ⚠️

- [X] T033 [US1] Dans `frontend/src/state.test.ts`, test « première salle sélectionnée » : `roomsLoaded([Atlas, Borée])` → `rooms` prêt, `room = "Atlas"`, `day` en chargement, `daySeq` incrémenté ; puis `dayLoaded(daySeq, liste)` → `day` chargé avec la liste **dans l'ordre fourni** (pas de retri) ; `roomsLoaded([])` → `room = null` (FR-001, FR-002, US1-2, SC-006, `data-model.md` `ScreenState.room`, `ScreenState.daySeq`, `DayView`)
- [X] T034 [US1] Dans `frontend/src/state.test.ts`, test « réponse périmée ignorée » : après `roomsLoaded`, `roomSelected("Borée")` puis `dayLoaded(seq d'Atlas, …)` → `day` toujours en chargement ; `dayLoaded(seq courant, …)` → chargé (CL2, FR-004, SC-006, `data-model.md` `ScreenState.daySeq`)
- [X] T035 [US1] Dans `frontend/src/state.test.ts`, test « changement de choix efface le message, garde la saisie » : depuis un état avec un `message`, une `confirmCancel` et un `form` renseignés, `dateSelected("2027-01-16")` puis `roomSelected("Borée")` → `message = null`, `confirmCancel = null`, `form` inchangé, `day` en chargement (FR-004, FR-012, US1-5, `data-model.md` `ScreenState.message`, `ScreenState.form`, `ScreenState.confirmCancel`)

### Tests de composants de la User Story 1 (écrits AVANT l'implémentation) ⚠️

- [X] T036 [US1] Dans `frontend/src/App.test.tsx`, test « US1-1, US1-2 » : l'`Api` simulée fournit Atlas puis Borée ; la liste « Salle » (`getByLabelText("Salle")`) contient exactement les options « Atlas (8 places) » et « Borée (4 places) » dans cet ordre, « Atlas (8 places) » sélectionnée ; le champ « Date » vaut `2027-01-15` ; `api.listDay` a été appelé avec `("Atlas", "2027-01-15")` et le titre « Réservations du 2027-01-15 — Atlas » est affiché, sans aucune action (US1-1, US1-2, FR-002, FR-003, contracts/ui.md §1)
- [X] T037 [US1] Dans `frontend/src/App.test.tsx`, test « US1-3 » : l'`Api` simulée renvoie pour Atlas le 2027-01-15 les réservations n° 2 (09:00–10:00), n° 3 (11:00–12:30), n° 1 (14:00–15:00) ; le tableau a exactement trois lignes, dans cet ordre, avec les colonnes « N° », « Début », « Fin », « Participants » renseignées (US1-3, FR-004, SC-006, contracts/ui.md §1)
- [X] T038 [US1] Dans `frontend/src/App.test.tsx`, test « US1-4 » : pendant le chargement, « Chargement… » est affiché ; une fois la liste vide reçue, « Aucune réservation pour cette salle ce jour-là. » est affiché et « Chargement… » ne l'est plus ; aucun tableau de réservations (US1-4, FR-005, CL1, contracts/ui.md §2)
- [X] T039 [US1] Dans `frontend/src/App.test.tsx`, test « US1-5 » : la journée d'Atlas affichée, choisir « Borée (4 places) » (`fireEvent.change`) → `api.listDay("Borée", "2027-01-15")` appelé, seules les réservations de Borée affichées, plus aucune d'Atlas ; une réponse d'Atlas arrivant après coup n'est pas affichée (US1-5, CL2, FR-004, SC-006)
- [X] T040 [US1] Dans `frontend/src/App.test.tsx`, test « US1-6 » : choisir la date `2027-01-14` → la réservation terminée d'Atlas fournie pour ce jour est affichée (US1-6, FR-003, CL11)
- [X] T041 [US1] Rouge : lancer `cd frontend && npx vitest run -t f003` et constater l'échec de T033 à T035 (état renvoyé inchangé au lieu de la transition attendue) et de T036 à T040 (liste « Salle » et tableau introuvables) ; les tests de la phase 2 restent verts — fichiers : `frontend/src/state.test.ts`, `frontend/src/App.test.tsx`

### Implémentation de la User Story 1

- [X] T042 [US1] Dans `frontend/src/state.ts`, implémenter les transitions `roomsLoaded`, `roomSelected`, `dateSelected` et `dayLoaded` exactement comme dans data-model.md §3 (`room = rooms[0]?.name ?? null`, `daySeq += 1` à chaque demande de journée, réponse d'un autre numéro ignorée, `message` et `confirmCancel` effacés et `form` conservé au changement de choix) ; les autres événements renvoient toujours l'état inchangé (FR-002, FR-004, CL2, `data-model.md` `ScreenState.rooms`, `ScreenState.room`, `ScreenState.date`, `ScreenState.day`, `ScreenState.daySeq`)
- [X] T043 [US1] Créer `frontend/src/components.tsx` avec `RoomDayPicker` (`<select>` « Salle », options « {nom} ({capacité} places) » dans l'ordre fourni ; `<input type="date">` « Date » ; libellés visibles par `<label>`) et `DayView` (`<h2>` « Réservations du {date} — {salle} », `<table>` « N° », « Début », « Fin », « Participants », `<p role="status">` « Chargement… » ou « Aucune réservation pour cette salle ce jour-là. ») ; les variantes de `DayView` livrées par US4 (`refused`, `unreachable`), que le réducteur ne produit pas encore, ne rendent rien (`null`) jusqu'à US4 (FR-002 à FR-005, FR-014, contracts/ui.md §1–§2, `data-model.md` `Room`, `Reservation`, `DayView`)
- [X] T044 [US1] Dans `frontend/src/App.tsx`, au montage, appeler `api.listRooms()` et traduire le résultat en `roomsLoaded` (ou `roomsUnreachable` pour `refused`/`unreachable`, sans effet sur l'état jusqu'à US4) ; à chaque nouvelle valeur de `daySeq` avec `day` en chargement et `room` non nul, appeler `api.listDay(room, date)` et traduire le résultat en `dayLoaded` / `dayRefused` / `dayUnreachable` avec le `seq` de la demande ; brancher `roomSelected` et `dateSelected` sur `RoomDayPicker` ; afficher « Chargement des salles… » tant que la liste n'est pas prête ; remplacer le texte d'attente de la phase 2 par la vue, et afficher à la place du formulaire « La réservation depuis l'interface arrive dans une prochaine version. » (FR-002 à FR-005, research.md W4, W5, contracts/ui.md §2)
- [X] T045 [US1] Point de contrôle : relancer `cd frontend && npx vitest run -t f003` (T033 à T040 verts), puis `./check.sh` (vert) ; `grep -rnE "todo!|unimplemented!" backend/src frontend/src` vide ; essai réel comme T032 (API et Vite en arrière-plan ; page servie ; `/api/rooms` et une journée `GET /api/rooms/Atlas/reservations?date=…` à travers le proxy ; une requête invalide `GET /api/rooms/Atlas/reservations` sans date → `400`, puis l'API répond toujours) ; arrêter les processus lancés — fichiers : `frontend/`

**Point de contrôle** : US1 fonctionne seule (MVP de consultation). Fusion dans `main`.

---

## Phase 4 : User Story 2 — Réserver un créneau depuis la vue de la journée (Priorité : P1)

**Objectif** : réserver la salle et la date affichées, en choisissant les heures dans une liste par
30 minutes ; après acceptation, confirmation avec le numéro, vue relue, formulaire remis à vide
(FR-006, FR-008, FR-013, FR-015).

**Test indépendant** : Atlas libre le 2027-01-15 ; réserver 10:00–11:00 pour 5 participants →
message « Réservation n° … confirmée … », la réservation apparaît dans la vue avec ce numéro, les
champs sont remis à « non choisi » / vide.

### Tests des fonctions pures de la User Story 2 (écrits AVANT l'implémentation) ⚠️

- [X] T046 [P] [US2] Dans `frontend/src/slots.test.ts`, test `halfHourSlots` : longueur 48, premier `00:00`, dernier `23:30`, pas constant de 30 minutes, `14:20` absent (FR-015, US4-3, data-model.md §4)
- [X] T047 [US2] Dans `frontend/src/slots.test.ts`, test `toParticipants` : `"5"`→`5`, `" 9 "`→`9`, `"0"`→`0`, `"-3"`→`-3`, `"2.5"`→`2.5`, `""`→`""`, `"abc"`→`"abc"` (FR-010, CL4, research.md W7, `data-model.md` `BookingPayload.participants`)
- [X] T048 [P] [US2] Créer `frontend/src/messages.test.ts` avec le bloc `describe("f003 — messages")` et le test `formatBooked` : pour la réservation n° 12, Atlas, 2027-01-15, 10:00–11:00, 5 participants → exactement le texte de contracts/ui.md §3 « Réservation n° 12 confirmée : salle Atlas, le 2027-01-15, de 10:00 à 11:00, pour 5 participant(s). » (FR-008, `data-model.md` `Reservation`)

### Tests du réducteur de la User Story 2 (écrits AVANT l'implémentation) ⚠️

- [X] T049 [P] [US2] Dans `frontend/src/state.test.ts`, test « demande unique » : `bookSubmitted` deux fois de suite → un seul passage à `pending = {action: "book"}`, le second événement laisse l'état inchangé ; `message` effacé par le premier (FR-013, CL3, `data-model.md` `ScreenState.pending`). *Séquentiel avec T033–T035 (même fichier) ; [P] seulement vis-à-vis de T046–T048.*
- [X] T050 [US2] Dans `frontend/src/state.test.ts`, test « réservation acceptée » : après `fieldChanged` des trois champs et `bookSubmitted`, `bookAccepted(r)` → `pending = null`, `message = {kind: "booked", reservation: r}`, `form` remis à `""` pour les trois champs, `room` et `date` conservés, `day` en chargement avec `afterAction`, `daySeq` incrémenté (FR-008, clarification « remis à vide », research.md W9, `data-model.md` `ScreenState.form`, `ActionMessage`, `DayView`)

### Tests de composants de la User Story 2 (écrits AVANT l'implémentation) ⚠️

- [X] T051 [US2] Dans `frontend/src/App.test.tsx`, test « US2-1, US2-2 » : journée d'Atlas le 2027-01-15 avec une réservation 14:00–15:00 ; choisir « Heure de début » 09:00, « Heure de fin » 10:00, « Nombre de participants » 5, cliquer « Réserver » ; l'`Api` simulée accepte (n° 2) puis renvoie la journée relue → message `role="status"` égal à `formatBooked` de la réservation renvoyée, tableau dans l'ordre 09:00, 14:00, `api.listDay` rappelé sans action, les deux listes d'heures sur « non choisi » et le champ participants vide, « Atlas (8 places) » et `2027-01-15` toujours sélectionnés (US2-1, US2-2, FR-008, SC-003)
- [X] T052 [US2] Dans `frontend/src/App.test.tsx`, test « US2-3 » : choisir Borée et `2027-01-16`, réserver → `api.book` appelé avec `("Borée", {date: "2027-01-16", start, end, participants})`, `participants` converti par `toParticipants` (FR-006, US2-3, research.md W7, `data-model.md` `BookingPayload`)
- [X] T053 [US2] Dans `frontend/src/App.test.tsx`, test « listes d'heures » : « Heure de début » et « Heure de fin » sont des `<select>` (pas de champ texte) de 49 options identiques — « non choisi » (valeur `""`) puis `00:00` … `23:30` — et choisir début 14:00 ne retire aucune option de la fin (US4-3, FR-015, FR-010, CL5, contracts/ui.md §1)
- [X] T054 [US2] Dans `frontend/src/App.test.tsx`, test « demande en cours » : `api.book` simulé en attente (promesse non résolue) ; deux clics sur « Réserver » → `api.book` appelé une seule fois ; le bouton s'intitule « Réservation en cours… » et est désactivé ; la liste « Salle », le champ « Date » et les champs du formulaire sont désactivés ; après résolution, les contrôles sont réactivés (FR-013, CL3, plan.md P3, contracts/ui.md §1)
- [X] T055 [US2] Rouge : lancer `cd frontend && npx vitest run -t f003` et constater l'échec de T046 et T047 (`halfHourSlots`, `toParticipants` absents), T048 (`messages` absent), T049 et T050 (état renvoyé inchangé), T051 à T054 (formulaire introuvable) ; les phases précédentes restent vertes — fichiers : `frontend/src/slots.test.ts`, `frontend/src/messages.test.ts`, `frontend/src/state.test.ts`, `frontend/src/App.test.tsx`

### Implémentation de la User Story 2

- [X] T056 [P] [US2] Dans `frontend/src/slots.ts`, ajouter `halfHourSlots()` et `toParticipants(text)` selon data-model.md §4 (aucune autre règle) ; commentaires citant FR-015 et FR-010 (research.md W7, `data-model.md` `BookingPayload.participants`)
- [X] T057 [P] [US2] Créer `frontend/src/messages.ts` avec `formatBooked(r)` produisant le texte de contracts/ui.md §3 à partir des valeurs **renvoyées par le système** (FR-008, `data-model.md` `Reservation`)
- [X] T058 [US2] Dans `frontend/src/state.ts`, implémenter `fieldChanged`, `bookSubmitted` (ignoré si `pending != null`) et `bookAccepted` selon data-model.md §3 ; `dayLoaded` d'une relecture après action se comporte comme toute autre réponse de journée ; `bookRefused` et `bookUnreachable` renvoient l'état inchangé jusqu'à US4 — *révisé en revue de la PR #29 : ils remettent seulement `pending` à `null` (test « refus ou panne de réservation : contrôles réactivés »), motif et message restant à US4* (FR-006, FR-008, FR-013, `data-model.md` `ScreenState.form`, `ScreenState.pending`, `ScreenState.message`)
- [X] T059 [US2] Dans `frontend/src/components.tsx`, ajouter `BookingForm` (`<form>` « Nouvelle réservation », `<select>` « Heure de début » et « Heure de fin » alimentés par une option « non choisi » puis `halfHourSlots()`, `<input type="text" inputmode="numeric">` « Nombre de participants », bouton `submit` « Réserver » / « Réservation en cours… » désactivé pendant la demande, aucune validation côté client) et `ActionMessage` (variante `booked` en `role="status"` via `formatBooked` ; variantes `refused`/`unreachable`, livrées par US4 et non encore produites par le réducteur, rendues `null`) (FR-006, FR-010, FR-013, FR-014, FR-015, contracts/ui.md §1, §3, `data-model.md` `ActionMessage`)
- [X] T060 [US2] Dans `frontend/src/App.tsx`, remplacer le texte d'attente du formulaire par `BookingForm` ; sur passage à `pending = book`, appeler `api.book(room, {date, start, end, participants: toParticipants(form.participants)})` et traduire le résultat en `bookAccepted` / `bookRefused` / `bookUnreachable` ; la relecture de la journée part de la transition `bookAccepted` (effet existant de T044) ; désactiver **tous** les contrôles tant que `pending != null` (FR-006, FR-008, FR-013, plan.md P3, research.md W7, W9)
- [X] T061 [US2] Point de contrôle : `cd frontend && npx vitest run -t f003` (T046 à T054 verts), `./check.sh` vert, `grep -rnE "todo!|unimplemented!" backend/src frontend/src` vide ; essai réel comme T045, avec en plus une réservation acceptée et un refus `409` via `http://127.0.0.1:5173/api/…` puis une consultation qui répond toujours (quickstart.md §2 bis) ; arrêter les processus lancés — fichiers : `frontend/`

**Point de contrôle** : US1 et US2 fonctionnent (consulter et réserver). Un refus ou une panne
lors d'une réservation n'affiche pas encore de motif ni de message : la demande est levée et
les contrôles réactivés, saisie et journée inchangées (voir « Livraison incrémentale »), sans
plantage ni perte de saisie. Fusion dans `main`.

---

## Phase 5 : User Story 3 — Annuler une réservation affichée, après confirmation (Priorité : P2)

**Objectif** : chaque ligne propose « Annuler » ; un panneau de confirmation rappelle le numéro et
les horaires ; « Renoncer » n'envoie rien ; une annulation acceptée affiche la confirmation et la
ligne disparaît après relecture (FR-007, FR-008).

**Test indépendant** : réservation n° 7 d'Atlas le 2027-01-15 de 10:00 à 11:00 ; « Annuler »,
« Renoncer » → aucun appel, la ligne reste ; « Annuler », « Confirmer l'annulation » → message
« Réservation n° 7 annulée … », la ligne disparaît.

### Tests de la User Story 3 (écrits AVANT l'implémentation) ⚠️

- [X] T062 [P] [US3] Dans `frontend/src/messages.test.ts`, test `formatCancelled` : réservation n° 7, Atlas, 2027-01-15, 10:00–11:00, 3 participants → exactement « Réservation n° 7 annulée : salle Atlas, le 2027-01-15, de 10:00 à 11:00, pour 3 participant(s). » (FR-008, US3-3, contracts/ui.md §3)
- [X] T063 [P] [US3] Dans `frontend/src/state.test.ts`, test « renoncer à annuler » : `cancelRequested(r)` → `confirmCancel = r`, `message = null` ; `cancelAbandoned` → `confirmCancel = null`, `pending = null` ; `cancelRequested` ignoré si `pending != null` (US3-1, US3-2, FR-007, `data-model.md` `ScreenState.confirmCancel`, `ScreenState.pending`)
- [X] T064 [US3] Dans `frontend/src/state.test.ts`, test « annulation acceptée » : `cancelRequested(r)`, `cancelConfirmed` → `pending = {action: "cancel", number: r.number}`, `confirmCancel = null` ; `cancelAccepted(r)` → `pending = null`, `message = {kind: "cancelled", reservation: r}`, `day` en chargement avec `afterAction`, `daySeq` incrémenté (US3-3, FR-008, research.md W9, `data-model.md` `ActionMessage`, `ScreenState.daySeq`)
- [X] T064b [US3] Dans `frontend/src/state.test.ts`, test « refus ou panne d'annulation : contrôles réactivés » (provisoire jusqu'à US4, même principe que le test de la réservation ajouté en revue de la PR #29) : `cancelRequested(r)`, `cancelConfirmed`, puis `cancelRefused("motif")` → exactement l'état d'avant l'événement avec `pending = null` (`confirmCancel` reste `null` : panneau fermé ; `day` inchangé : ligne conservée ; `form` inchangé ; `message` reste `null` : ni motif ni message) ; idem en repartant de `cancelConfirmed` avec `cancelUnreachable` (FR-013, plan.md P3, tasks.md « Livraison incrémentale », `data-model.md` `ScreenState.pending`)
- [X] T065 [US3] Dans `frontend/src/App.test.tsx`, test « US3-1, US3-2 » : journée d'Atlas avec la réservation n° 7 (10:00–11:00) ; bouton « Annuler la réservation n° 7 » (`getByRole("button", {name})`, texte visible « Annuler ») → panneau `role="group"` « Annuler la réservation n° 7 (10:00–11:00) ? » avec « Confirmer l'annulation » et « Renoncer », focus sur « Renoncer » ; « Renoncer » → panneau fermé, `api.cancel` jamais appelé, ligne n° 7 toujours affichée ; rouvrir puis `Échap` → même effet (US3-1, US3-2, FR-007, FR-014, research.md W8, contracts/ui.md §1)
- [X] T066 [US3] Dans `frontend/src/App.test.tsx`, test « US3-3, US3-4 » : réservations 09:00–10:00 et n° 7 10:00–11:00 ; annuler la n° 7 et confirmer ; l'`Api` simulée accepte puis renvoie la journée relue sans elle → message `role="status"` égal à `formatCancelled` de la réservation renvoyée, `api.cancel(7)` appelé une fois, seule la ligne 09:00–10:00 reste, sans action de l'utilisateur (US3-3, US3-4, FR-008, SC-003)
- [X] T067 [US3] Rouge : lancer `cd frontend && npx vitest run -t f003` et constater l'échec de T062 (`formatCancelled` absent), T063, T064 et T064b (état renvoyé inchangé ; pour T064b, `pending` resté `{action: "cancel", …}`), T065 et T066 (bouton « Annuler la réservation n° 7 » introuvable) ; les phases précédentes restent vertes — fichiers : `frontend/src/messages.test.ts`, `frontend/src/state.test.ts`, `frontend/src/App.test.tsx`

### Implémentation de la User Story 3

- [X] T068 [P] [US3] Dans `frontend/src/messages.ts`, ajouter `formatCancelled(r)` (texte de contracts/ui.md §3) (FR-008)
- [X] T069 [US3] Dans `frontend/src/state.ts`, implémenter `cancelRequested`, `cancelAbandoned`, `cancelConfirmed` et `cancelAccepted` selon data-model.md §3 ; `cancelRefused` et `cancelUnreachable` remettent seulement `pending` à `null` si la demande en cours est une annulation (contrôles réactivés, ligne conservée, panneau de confirmation déjà fermé par `cancelConfirmed`), sans motif ni message jusqu'à US4 (T064b ; révisé en revue de la PR #29) (FR-007, FR-008, FR-013, `data-model.md` `ScreenState.confirmCancel`, `ScreenState.pending`, `ScreenState.message`)
- [X] T070 [US3] Dans `frontend/src/components.tsx`, ajouter à `DayView` la colonne « Action » et, par ligne, un bouton de texte visible « Annuler » et de nom accessible « Annuler la réservation n° {n} », proposé pour **toute** réservation affichée (CL8) ; ajouter `CancelConfirmation` (`<div role="group">`, texte « Annuler la réservation n° {n} ({début}–{fin}) ? », boutons « Confirmer l'annulation » et « Renoncer », focus initial sur « Renoncer », `Échap` = « Renoncer ») ; ajouter la variante `cancelled` d'`ActionMessage` (`role="status"`, `formatCancelled`) (FR-007, FR-014, CL8, research.md W8, contracts/ui.md §1, §3)
- [X] T071 [US3] Dans `frontend/src/App.tsx`, brancher `cancelRequested` / `cancelAbandoned` / `cancelConfirmed` ; sur passage à `pending = cancel`, appeler `api.cancel(number)` et traduire le résultat en `cancelAccepted` / `cancelRefused` / `cancelUnreachable` ; boutons d'annulation et panneau désactivés tant que `pending != null` (FR-007, FR-008, FR-013, plan.md P3)
- [X] T072 [US3] Point de contrôle : `cd frontend && npx vitest run -t f003` (T062 à T066 et T064b verts), `./check.sh` vert, `grep -rnE "todo!|unimplemented!" backend/src frontend/src` vide ; essai réel comme T061, avec en plus une annulation acceptée `DELETE http://127.0.0.1:5173/api/reservations/{n}` et une annulation refusée (numéro inconnu → `404`), puis une consultation qui répond toujours ; si un navigateur est disponible (complément), constater qu'après une annulation refusée les contrôles sont réactivés, la ligne conservée et le panneau fermé ; arrêter les processus lancés — fichiers : `frontend/`

**Point de contrôle** : consulter, réserver et annuler fonctionnent. Un refus ou une panne
d'une réservation ou d'une annulation n'affiche pas encore de motif ni de message : la demande
est levée et les contrôles réactivés, le reste inchangé (voir « Livraison incrémentale »). Fusion dans `main`.

---

## Phase 6 : User Story 4 — Comprendre un refus ou une panne sans perdre sa saisie (Priorité : P1)

**Objectif** : afficher le motif de tout refus tel que fourni par le système, sans toucher à la
saisie ni à la vue ; signaler clairement toute indisponibilité (réseau, 5xx, réponse hors contrat,
délai de 10 s) pour l'ouverture, la journée, la réservation et l'annulation, avec « Réessayer »
(FR-009 à FR-012, SC-004, SC-005).

**Test indépendant** : réservation d'Atlas 10:00–11:00 le 2027-01-15 ; demander 10:30–11:30
pour 3 → motif « créneau déjà réservé » du système affiché, champs 10:30 / 11:30 / 3 conservés ;
`Api` injoignable puis nouvelle demande → message d'indisponibilité, saisie toujours là.

### Tests du réducteur de la User Story 4 (écrits AVANT l'implémentation) ⚠️

- [X] T073 [US4] Dans `frontend/src/state.test.ts`, test « refus » : `bookSubmitted`, `bookRefused("motif")` → `pending = null`, `message = {kind: "refused", message: "motif"}`, `form` et `day` strictement inchangés (FR-009, US4-1 à US4-5, `data-model.md` `ActionMessage`, `ScreenState.form`)
- [X] T074 [US4] Dans `frontend/src/state.test.ts`, test « injoignable » : `bookSubmitted`, `bookUnreachable` → `pending = null`, `message = {kind: "unreachable", action: "book"}`, `form` et `day` inchangés (FR-011, US4-8, `data-model.md` `ActionMessage`)
- [X] T075 [US4] Dans `frontend/src/state.test.ts`, test « refus puis succès » : `bookRefused` puis `bookSubmitted` → `message = null` ; puis `bookAccepted(r)` → `message = booked(r)`, jamais refus et succès à la fois (US4-10, FR-012, `data-model.md` `ScreenState.message`)
- [X] T076 [US4] Dans `frontend/src/state.test.ts`, test « vue non mise à jour » : `bookAccepted(r)` puis `dayUnreachable(daySeq)` → `message = booked(r)` conservé, `day = {status: "unreachable", afterAction: true}` ; `dayRetry` → `day` en chargement, `daySeq` incrémenté (CL7, FR-011, research.md W9, `data-model.md` `DayView`)
- [X] T077 [US4] Dans `frontend/src/state.test.ts`, test (complément) « refus et panne de l'annulation » : `cancelConfirmed` puis `cancelRefused("motif")` → `message = refused("motif")`, `day` inchangé ; idem `cancelUnreachable` → `message = unreachable("cancel")` (US4-6, US4-7, SC-005, `data-model.md` `ActionMessage`)
- [X] T078 [US4] Dans `frontend/src/state.test.ts`, test (complément) « consultations refusées ou injoignables » : `roomsUnreachable` → `rooms = {status: "unreachable"}` ; `roomsRetry` → `rooms` en chargement ; `dayRefused(daySeq, "motif")` → `day = {status: "refused", message: "motif"}` ; `dayUnreachable(daySeq)` hors action → `afterAction: false` ; réponses d'un autre `seq` ignorées (US4-9, plan.md P1, P4, SC-005, `data-model.md` `ScreenState.rooms`, `DayView`)

### Tests de composants de la User Story 4 (écrits AVANT l'implémentation) ⚠️

- [X] T079 [US4] Dans `frontend/src/App.test.tsx`, test « US4-1 » : journée d'Atlas avec 10:00–11:00 ; demander 10:30–11:30 pour 3 ; l'`Api` simulée renvoie `refused` (`SLOT_ALREADY_BOOKED`, message de 001) → le message est affiché **tel quel** dans un `role="alert"`, les champs valent toujours 10:30, 11:30 et `3`, le tableau est inchangé et `api.listDay` n'est pas rappelé (US4-1, FR-009, SC-004)
- [X] T080 [US4] Dans `frontend/src/App.test.tsx`, test « US4-2, US4-4, US4-5 » : pour chacun des refus « capacité dépassée » (9 participants dans Atlas, message indiquant la capacité), « créneau dans le passé », « créneau invalide » (début 14:00, fin 13:00), « nombre de participants invalide » (`0`) et « horaires non alignés » (CL6, renvoyé par l'`Api` simulée), le message fourni est affiché tel quel et la saisie est conservée ; `api.book` a bien été appelé à chaque fois (l'interface ne bloque rien) (US4-2, US4-4, US4-5, CL5, CL6, CL11, FR-009, FR-010, SC-004)
- [X] T081 [US4] Dans `frontend/src/App.test.tsx`, test « US4-6, US4-7 » : la ligne d'une réservation terminée propose bien « Annuler » (CL8) ; annulation confirmée refusée `RESERVATION_ENDED` → motif tel quel, ligne conservée ; annulation confirmée refusée `RESERVATION_NOT_FOUND` → motif tel quel (US4-6, US4-7, CL8, FR-009, SC-004)
- [X] T082 [US4] Dans `frontend/src/App.test.tsx`, test « US4-8 » : `api.book` renvoie `unreachable` → `role="alert"` avec le texte « Le système de réservation est injoignable : la réservation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer. », sans le mot « refus » ni aucun message de succès, saisie conservée ; l'`Api` revient, nouveau clic sur « Réserver » sans ressaisie → réservation acceptée (US4-8, CL10, FR-011, SC-005, contracts/ui.md §3)
- [X] T083 [US4] Dans `frontend/src/App.test.tsx`, test « US4-9 » : `api.listRooms` renvoie `unreachable` → texte d'indisponibilité de la liste des salles (contracts/ui.md §2) et bouton « Réessayer », ni liste « Salle » vide ni journée ; « Réessayer » avec l'`Api` revenue → liste et journée affichées ; puis `api.listDay` `unreachable` au changement de date → texte d'indisponibilité de la journée et « Réessayer », jamais « Aucune réservation pour cette salle ce jour-là. » ; « Réessayer » relance `api.listDay` (US4-9, CL10, plan.md P4, FR-011, SC-005)
- [X] T084 [US4] Dans `frontend/src/App.test.tsx`, test (complément) « annulation injoignable » : `api.cancel` renvoie `unreachable` → texte « … l'annulation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer. » en `role="alert"`, ligne conservée, aucun message de succès (FR-011, SC-005, contracts/ui.md §3)
- [X] T085 [US4] Dans `frontend/src/App.test.tsx`, test (complément) « journée refusée » : champ « Date » vidé → `api.listDay` appelé avec une date vide (rien n'est bloqué) ; l'`Api` simulée renvoie `refused` (`INVALID_REQUEST`) → le motif est affiché dans la zone de la journée, sans tableau ni « Aucune réservation » (plan.md P1, clarification « refus d'une consultation », FR-010)
- [X] T086 [US4] Dans `frontend/src/App.test.tsx`, test « US4-10 » : un refus affiché ; corriger la saisie et réserver avec succès → le refus n'est plus affiché, la confirmation le remplace, un seul message d'action visible (US4-10, FR-012)
- [X] T087 [US4] Dans `frontend/src/App.test.tsx`, test « délai de 10 s dépassé » : `App` avec `createHttpApi(fetchSimulé)` et `vi.useFakeTimers()` ; `fetch` de `POST` qui ne répond pas ; après 10 000 ms → message d'indisponibilité « … n'a pas pu être confirmée … », contrôles réactivés, saisie conservée ; une réponse `201` tardive (après l'abandon) ne change rien à l'écran (FR-011, CL9, research.md W6)
- [X] T088 [US4] Dans `frontend/src/App.test.tsx`, test « vue non mise à jour » : réservation acceptée puis relecture de la journée `unreachable` → la confirmation avec le numéro reste affichée et la zone de la journée affiche « La vue de la journée n'a pas pu être mise à jour : le système de réservation est injoignable. » avec « Réessayer » (CL7, FR-011, contracts/ui.md §2)
- [X] T089 [US4] Dans `frontend/src/App.test.tsx`, test « champ vide transmis » : « Heure de début » sur « non choisi » et participants vide, « Réserver » → `api.book` appelé avec `start: ""` et `participants: ""` ; le refus `INVALID_REQUEST` de l'`Api` simulée est affiché tel quel, saisie conservée (CL4, FR-010, research.md W7)
- [X] T090 [US4] Dans `frontend/src/App.test.tsx`, test « libellés visibles » : chaque contrôle est trouvé par son libellé ou son nom accessible — `getByLabelText` pour « Salle », « Date », « Heure de début », « Heure de fin », « Nombre de participants » ; `getByRole("button", {name})` pour « Réserver », « Annuler la réservation n° {n} », « Confirmer l'annulation », « Renoncer », « Réessayer » ; tous sont des éléments natifs utilisables au clavier (FR-014, contracts/ui.md §1)
- [X] T091 [US4] Rouge : lancer `cd frontend && npx vitest run -t f003` et constater l'échec de T073 à T078 (état renvoyé inchangé ou, pour `bookRefused`/`bookUnreachable` et `cancelRefused`/`cancelUnreachable`, `message` resté `null` : motif non affiché ; événement `roomsRetry` absent) et de T079 à T090 (aucun motif ni message affiché, bouton « Réessayer » introuvable) ; les phases précédentes restent vertes — fichiers : `frontend/src/state.test.ts`, `frontend/src/App.test.tsx`

### Implémentation de la User Story 4

- [X] T092 [US4] Compléter `specs/003-booking-web-ui/data-model.md` §3 : ajouter au tableau des transitions l'événement `roomsRetry` (`rooms` en chargement → effet : recharger les salles ; US4-9, P4), qu'exige la ligne `roomsUnreachable` (« bouton Réessayer → recharger les salles ») mais qui n'y figure pas ; aucun autre changement (principe III : le document de conception précède le code)
- [X] T093 [US4] Dans `frontend/src/state.ts`, implémenter `roomsUnreachable`, `roomsRetry`, `dayRefused`, `dayUnreachable` (avec `afterAction` hérité de la demande en cours), `dayRetry`, `bookRefused`, `bookUnreachable`, `cancelRefused` et `cancelUnreachable` selon data-model.md §3 ; vérifier que le `switch` sur les événements est exhaustif pour `tsc` (FR-009, FR-011, FR-012, `data-model.md` `ScreenState.rooms`, `ScreenState.day`, `ScreenState.message`, `DayView`, `ActionMessage`)
- [X] T094 [US4] Dans `frontend/src/components.tsx`, afficher les variantes `refused` (motif du système) et `unreachable` (texte avec ou sans `afterAction` + bouton « Réessayer ») de `DayView`, l'état indisponible de la liste des salles (texte + « Réessayer », ni liste ni journée), et les variantes `refused` (message tel quel) et `unreachable` (texte selon `action`) d'`ActionMessage` en `role="alert"` (FR-009, FR-011, FR-012, contracts/ui.md §2, §3, `data-model.md` `DayView`, `ActionMessage`)
- [X] T095 [US4] Dans `frontend/src/App.tsx`, brancher « Réessayer » sur `roomsRetry` (effet : `api.listRooms()`) et sur `dayRetry` (FR-011, plan.md P4)
- [X] T096 [US4] Point de contrôle : `cd frontend && npx vitest run -t f003` (T073 à T090 verts, ainsi que toutes les phases précédentes), `./check.sh` vert, `grep -rnE "todo!|unimplemented!" backend/src frontend/src` vide ; essai réel comme T072, puis arrêter l'API seule et constater que `http://127.0.0.1:5173/api/rooms` renvoie un statut 5xx du proxy (cas classé « injoignable », plan.md P2), relancer l'API et constater qu'elle répond de nouveau ; arrêter les processus lancés — fichiers : `frontend/`

**Point de contrôle** : les quatre user stories fonctionnent ; aucun texte « prochaine version »
ne subsiste. Fusion dans `main`.

---

## Phase 7 : Finition et vérification finale

**Objectif** : documentation à jour, suite verte, code propre, couverture de la spec prouvée,
essai réel et guide rapide déroulés, rapport de vérification versionné pour le relecteur.

- [X] T097 [P] Relire et compléter `frontend/README.md`, `CLAUDE.md` et `README.md` : commandes exactes, prérequis Node.js, répartition de l'essai réel (agent / relecteur humain), liens vers `specs/003-booking-web-ui/quickstart.md` et `contracts/openapi.yaml` `1.2.0` (principe V, plan.md « Effet sur la documentation existante »)
- [X] T098 [P] Relire `backend/src/api.rs` et `frontend/src/*.ts(x)` : chaque élément ajouté porte un commentaire citant son exigence (FR-xxx, Wx) ; aucune abstraction hors plan (pas de routeur client, pas de contexte React, pas de bibliothèque d'état ou de requêtes, pas de CORS) ; aucune dépendance hors research.md W3 dans `frontend/package.json` ; `grep -rnE "todo!|unimplemented!|prochaine version" backend/src frontend/src` vide (principes I et IV)
- [X] T099 Comparer l'implémentation à `contracts/openapi.yaml` (`1.2.0`) : `GET /rooms` (statut, forme `[{name, capacity}]`), et `frontend/src/api.ts` n'appelle que des opérations du contrat (chemins, méthodes, corps, `encodeURIComponent`) ; le préfixe `/api` n'apparaît pas dans le contrat ; tout écart est corrigé dans le code, ou signalé si le contrat semble faux (principe III) — fichiers : `backend/src/api.rs`, `frontend/src/api.ts`
- [X] T100 Lancer `./check.sh` depuis la racine : vert ; vérifier par `cargo test --locked -- --list` la présence de `f003::get_rooms_liste_ordonnee`, et par `cd frontend && npx vitest run -t f003 --reporter=verbose` la présence de tous les tests nommés dans les tâches T012 à T090, tous sous un bloc `describe("f003 — …")` ; vérifier l'absence de `#[ignore]`, `.skip`, `.only`, `.todo` et `xit` dans `backend/tests/`, `backend/src/` et `frontend/src/` (principe II)
- [X] T101 Vérifier la couverture à l'aide de l'[annexe](#annexe--matrice-de-couverture) : chacun des 23 scénarios d'acceptation (US1-1 à US4-10), chacun des 11 cas limites (CL1 à CL11) et chacun des points P1 à P4 a au moins un test présent et vert ; SC-002 à SC-006 sont couverts par les tests listés dans plan.md, « Correspondance avec les critères de succès » — fichiers : `frontend/src/*.test.ts(x)`, `backend/tests/api.rs`
- [X] T102 Vérifier les invariants de livraison : chaque test de `specs/003-booking-web-ui/verification/tests-reference-avant-003.txt` (T002) existe toujours dans `cargo test --locked -- --list` ; `git diff origin/main -- check.sh Cargo.toml Cargo.lock backend/Cargo.toml backend/src/domain.rs backend/src/domain backend/src/rooms.rs backend/src/lib.rs backend/src/main.rs` est vide (aucune dépendance Rust, aucune règle métier, `./check.sh` inchangé) (principe II, principe I, plan.md)
- [X] T103 Essai réel du back-end (CLAUDE.md) : `TZ=Europe/Paris cargo run` en arrière-plan ; `curl` de `GET /rooms`, d'une réservation acceptée, d'une consultation, d'une annulation, et d'au moins trois requêtes invalides (corps illisible → `400`, chevauchement → `409`, numéro inconnu à l'annulation → `404`), en vérifiant après **chaque** refus que l'API répond toujours ; arrêter le serveur — fichiers : `backend/`
- [X] T104 Essai réel du front-end, rôle de l'agent (CLAUDE.md, quickstart.md §2 bis) : API et `npm run dev` en arrière-plan ; dérouler exactement les commandes `curl` de quickstart.md §2 bis (page servie avec `<div id="root">`, `/api/rooms`, réservation acceptée, refus `409`, consultation qui répond toujours) ; arrêter Vite et l'API par leur identifiant de processus — fichiers : `frontend/`
- [X] T105 Dérouler `specs/003-booking-web-ui/quickstart.md` §1 (`./check.sh`), §2 (démarrage), §2 bis (T104) et §3 (`curl http://127.0.0.1:3000/rooms`) et constater chaque résultat attendu ; les 17 scénarios du §4 sont réservés au relecteur humain sur la PR finale `sdd:done` (navigateur) ; tout écart est corrigé ou signalé
- [X] T106 Rédiger et committer `specs/003-booking-web-ui/verification/rapport.md` (état durable lu par les postes suivants) : résultat de `./check.sh` (date, commit), nombre de tests `f003` back-end et front-end, matrice de couverture cochée (T101), invariants (T102), compte rendu des essais réels (T103, T104) et du quickstart (T105), écarts constatés et leur traitement, et la liste des 17 scénarios de quickstart.md §4 laissés au relecteur humain, dont le chronométrage de SC-001

**Point de contrôle** : fonctionnalité 003 prête pour la revue finale (principes II, III, IV, V
vérifiés ; parcours navigateur à faire par le relecteur humain).


### Correction post-revue (parcours du relecteur, clarification du 2026-12-28)

- [X] T107 Corriger les motifs `INVALID_REQUEST` (scénario 7 de quickstart.md §4 en échec : participants vide affichait « Requête invalide : le corps doit être un objet JSON… », motif technique ; spec 003, clarification du 2026-12-28 ; plan.md P5) en TDD : tests `f003::post_invalid_request_message_du_champ`, `f003::get_invalid_request_message_date`, `f003::delete_invalid_request_message_numero` dans `backend/tests/api.rs` (messages exacts par champ, message générique réservé au corps illisible), Rouge constaté, puis `backend/src/api.rs` (analyse du corps champ par champ : absent, vide ou du mauvais type → message du champ) ; `contracts/openapi.yaml` `1.2.1` avec entrée d'historique, `contracts/api-changes.md`, `quickstart.md` §4 scénario 7, textes simulés de `frontend/src/App.test.tsx` ; les tests de 001 et 002 ne vérifient que statut et code (inchangés) ; essai réel via le proxy et compte rendu dans `verification/rapport.md` §9 (FR-009, FR-012 de 001, FR-009 de 002)
---

## Dépendances et ordre d'exécution

### Dépendances entre phases

- **Phase 1 (Setup)** : aucune dépendance.
- **Phase 2 (Fondations)** : dépend de la phase 1 ; **bloque** toutes les user stories (contrat,
  `GET /rooms`, outillage, client HTTP, réducteur et écran minimal).
- **Phase 3 (US1)** : dépend de la phase 2. MVP.
- **Phase 4 (US2)** : dépend de US1 (le formulaire s'insère dans la vue de la journée, la
  confirmation déclenche la relecture de la journée).
- **Phase 5 (US3)** : dépend de US1 (bouton d'annulation par ligne de la vue) ; ne dépend pas de
  US2 sur le plan fonctionnel, mais partage `state.ts`, `components.tsx`, `App.tsx` et leurs
  tests : elle est faite après US2 pour éviter les conflits.
- **Phase 6 (US4)** : dépend de US2 (refus et pannes de la réservation) **et** de US3 (refus et
  pannes de l'annulation, US4-6, US4-7, T084). C'est pourquoi US4 (P1) vient après US3 (P2).
- **Phase 7 (Finition)** : dépend de toutes les phases.

### Ordre au sein d'une phase

1. Tests (fonctions pures, réducteur, composants), dans l'ordre des tâches.
2. Rouge : lancer les tests et constater l'échec attendu.
3. Implémentation : fonctions pures → réducteur (`state.ts`) → composants
   (`components.tsx`) → assemblage (`App.tsx`).
4. Point de contrôle : tests verts, `./check.sh` vert, essai réel, fusion dans `main`.

### Opportunités de parallélisme

- Phase 1 : T002 en parallèle de T001 une fois la base constatée verte.
- Phase 2 : T005 à T010 (fichiers de configuration distincts) en parallèle après T004 ; T012,
  T013, T019, T020 (fichiers de test distincts) en parallèle avec T011 ; T023, T024, T025 en
  parallèle après T021 (T022 côté back-end aussi) ; T028 à T031 en parallèle.
- Phase 4 : T046, T048 et T049 (trois fichiers distincts) ; T056 et T057.
- Phase 5 : T062 et T063 ; T068 en parallèle de T069.
- Phase 7 : T097 et T098.
- Les tests de `App.test.tsx` et de `state.test.ts` d'une même phase sont séquentiels (même
  fichier).

---

## Exemples d'exécution parallèle

### Phase 2 (Fondations)

```text
Après T004 : T005 tsconfig.json | T006 vite.config.ts | T007 biome.json | T008 index.html | T009 .gitignore | T010 ci.yml
Tests      : T011 backend/tests/api.rs | T012 slots.test.ts | T013→T018 api.test.ts | T019 state.test.ts | T020 App.test.tsx
Après T021 : T022 backend/src/api.rs | T023 slots.ts | T024 api.ts | T025 state.ts
```

### User Story 1

```text
Tests séquentiels : T033→T035 (state.test.ts) puis T036→T040 (App.test.tsx), ou les deux fichiers en parallèle
Implémentation    : T042 state.ts → T043 components.tsx → T044 App.tsx
```

### User Story 2

```text
Tests : T046→T047 slots.test.ts | T048 messages.test.ts | T049→T050 state.test.ts | T051→T054 App.test.tsx
Impl. : T056 slots.ts | T057 messages.ts, puis T058 → T059 → T060
```

### User Story 3

```text
Tests : T062 messages.test.ts | T063→T064 state.test.ts | T065→T066 App.test.tsx
Impl. : T068 messages.ts | T069 state.ts, puis T070 → T071
```

### User Story 4

```text
Tests : T073→T078 state.test.ts | T079→T090 App.test.tsx
Impl. : T092 data-model.md → T093 state.ts → T094 components.tsx → T095 App.tsx
```

---

## Stratégie d'implémentation

### MVP d'abord (US1)

1. Phases 1 et 2 : base constatée verte, `GET /rooms` livré, front-end outillé et vérifié par
   `./check.sh`.
2. Phase 3 (US1) : l'interface permet de consulter n'importe quelle journée de n'importe quelle
   salle. **S'arrêter et valider** : c'est déjà utile (savoir quand une salle est libre).

### Livraison incrémentale

Chaque phase est fusionnée dans `main` à son point de contrôle, `main` restant livrable :

| Après la phase | Ce que fait l'interface | Pas encore livré (événement sans effet sur l'état, ou zone « prochaine version ») |
|----------------|-------------------------|-------------------------------------------------------------------------------------|
| 2 | Titre ; `GET /rooms` disponible dans l'API | consultation annoncée « prochaine version » |
| 3 (US1) | Consulter | formulaire annoncé « prochaine version » ; panne de la liste des salles → « Chargement des salles… » reste affiché ; refus/panne de la journée → « Chargement… » reste affiché |
| 4 (US2) | Consulter, réserver | idem pour les consultations ; refus/panne d'une réservation → provisoirement, la demande est levée (`pending = null`) et les contrôles réactivés, saisie et journée inchangées, mais ni motif ni message d'indisponibilité affiché (livrés par US4) : l'utilisateur constate seulement que la journée n'a pas changé |
| 5 (US3) | Consulter, réserver, annuler | idem ; refus/panne d'une annulation → provisoirement, la demande est levée (`pending = null`) et les contrôles réactivés, la ligne conservée et le panneau de confirmation fermé, mais ni motif ni message d'indisponibilité affiché (livrés par US4 ; T064b, T069) |
| 6 (US4) | Tout, y compris refus et pannes | rien |

Aucun état ne fait planter l'application : le réducteur est total (T019), le client HTTP ne
rejette jamais (T016 à T018), et l'API n'a aucun squelette `todo!()`.

---

## Annexe : matrice de couverture

### Scénarios d'acceptation

| Scénario | Tests (tâches) |
|----------|----------------|
| US1-1 | T011 (`f003::get_rooms_liste_ordonnee`), T036 |
| US1-2 | T033, T036 |
| US1-3 | T037 |
| US1-4 | T038 |
| US1-5 | T035, T039 |
| US1-6 | T040 |
| US2-1 | T050, T051 |
| US2-2 | T051 |
| US2-3 | T052 |
| US3-1 | T063, T065 |
| US3-2 | T063, T065 |
| US3-3 | T062, T064, T066 |
| US3-4 | T066 |
| US4-1 | T073, T079 |
| US4-2 | T073, T080 |
| US4-3 | T046, T053 |
| US4-4 | T073, T080 |
| US4-5 | T073, T080 |
| US4-6 | T077, T081 |
| US4-7 | T077, T081 |
| US4-8 | T074, T082 |
| US4-9 | T078, T083 |
| US4-10 | T075, T086 |

### Cas limites (spec, « Edge Cases », dans l'ordre)

| # | Cas limite | Tests (tâches) |
|---|------------|----------------|
| CL1 | Journée sans réservation, distincte du chargement et de la panne | T038, T083 |
| CL2 | Changement de salle ou de date, réponse périmée ignorée | T034, T039, T078 |
| CL3 | Demande en cours, pas de double soumission | T049, T054 |
| CL4 | Champ vide ou illisible transmis, refus affiché | T047, T089 |
| CL5 | Fin ≤ début : listes non filtrées, refus « créneau invalide » | T053, T080 |
| CL6 | « Horaires non alignés » renvoyé malgré tout : affiché | T080 |
| CL7 | Réservation acceptée mais vue non mise à jour | T076, T088 |
| CL8 | Annulation proposée pour toute réservation affichée | T081 |
| CL9 | Délai de 10 s dépassé, réponse tardive ignorée | T018, T087 |
| CL10 | Le système revient : réessayer sans recharger ni ressaisir | T082, T083 |
| CL11 | Date passée : consultable, réservation refusée par le système | T040, T080 |

### Points P1 à P4 (plan.md, clarifications de la spec)

| Point | Tests (tâches) |
|-------|----------------|
| P1 — refus d'une consultation | T078, T085 |
| P2 — 5xx ou réponse hors contrat = injoignable | T017, T096 (essai réel) |
| P3 — contrôles désactivés pendant une action | T054 |
| P4 — bouton « Réessayer » | T076, T078, T083, T088 |

### Critères de succès

| Critère | Vérification |
|---------|--------------|
| SC-001 | Essai réel du relecteur humain (quickstart.md §4, scénarios 1, 3, 11), consigné comme à faire dans T106 |
| SC-002 | T036, T051, T066 (consulter, réserver, annuler sans saisir d'adresse ni de nom de salle) |
| SC-003 | T051, T066 (vue relue et confirmation sans action) ; délai observé à l'essai réel |
| SC-004 | T079, T080, T081, T089 (motif tel quel, saisie intacte, pour chaque refus provoquable) |
| SC-005 | T016, T017, T018, T082, T083, T084, T087 |
| SC-006 | T033, T034, T037, T039 |

### Exigences fonctionnelles

| Exigence | Tests (tâches) |
|----------|----------------|
| FR-001 | T011 |
| FR-002 | T033, T036 |
| FR-003 | T012, T019, T036, T040 |
| FR-004 | T034, T035, T037, T039 |
| FR-005 | T038 |
| FR-006 | T052 |
| FR-007 | T063, T065 |
| FR-008 | T048, T050, T051, T062, T064, T066 |
| FR-009 | T015, T073, T079, T080, T081 |
| FR-010 | T047, T053, T080, T085, T089 |
| FR-011 | T016, T018, T074, T076, T082, T083, T084, T087, T088 |
| FR-012 | T035, T075, T086 |
| FR-013 | T049, T054 |
| FR-014 | T020, T065, T090 |
| FR-015 | T019, T046, T053 |
