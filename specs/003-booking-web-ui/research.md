# Recherche (Phase 0) : Interface web de réservation de salles

**Fonctionnalité** : `specs/003-booking-web-ui` | **Date** : 2026-12-17 | **Plan** : [plan.md](./plan.md)

Ce qui est déjà acquis n'est **pas** rediscuté ici :

- **Back-end** : stack de 001 et 002 (Rust 2024, axum 0.8, tokio, serde/serde_json, chrono, tower
  en test ; stockage en mémoire ; horloge injectée ; domaine pur ; erreurs `{code, message}` avec
  code stable et message français). Voir [research.md de 001](../001-room-booking/research.md)
  (R1 à R13) et [research.md de 002](../002-booking-cancellation/research.md) (N1 à N8).
  **Aucune dépendance Rust n'est ajoutée.**
- **Front-end** : TypeScript + React, dans `frontend/` (choix arrêté le 2026-12-17, section
  Structure de `CLAUDE.md`) ; `frontend/package.json` fournit un script `check` (formatage, lint,
  typage, tests sans réseau) appelé par `./check.sh` via `npm ci && npm run check`.
- **Contrat** : `contracts/openapi.yaml` est la source unique de vérité ; il est mis à jour en
  version mineure, le dossier `contracts/` de la fonctionnalité ne décrit que les changements.
- **Décisions de la spec** (section Clarifications) : heures choisies dans une liste par 30 minutes,
  délai d'indisponibilité de 10 s, première salle sélectionnée à l'ouverture, formulaire remis à
  vide après une réservation acceptée.

Chaque section suit le format **Décision / Justification / Alternatives envisagées**.

---

## W1. Consultation de la liste des salles : `GET /rooms`

- **Décision** : nouvelle opération `GET /rooms` → `200` avec un tableau JSON
  `[{ "name": "Atlas", "capacity": 8 }, { "name": "Borée", "capacity": 4 }]`, dans l'ordre de
  `default_rooms()` (ordre « fourni par le système », FR-002). Aucun paramètre, aucune erreur
  métier. Le gestionnaire lit `state.rooms` et le convertit en DTO ; **aucune fonction de domaine
  n'est ajoutée** (il n'y a ni règle ni décision : c'est une lecture de données de configuration).
  Contrat : version `1.2.0` (ajout compatible), nouveau schéma `Room`, nouvelle étiquette
  `Salles`.
- **Justification** : FR-001 est la seule capacité ajoutée au système. Un tableau nu est la forme
  la plus simple ; l'ordre stable est garanti par le `Vec` de 001 (R10). `GET /rooms` prolonge la
  forme des chemins existants (`/rooms/{roomName}/reservations`, R12 de 001).
- **Alternatives envisagées** :
  - Objet enveloppe `{ "rooms": [...] }` : aucune métadonnée à porter. Rejeté (YAGNI).
  - `GET /rooms/{roomName}` (détail d'une salle) : aucune exigence. Exclu.
  - Liste des salles en dur dans le front-end : dupliquerait `default_rooms()` et contredirait FR-001
    (« le système DOIT permettre de consulter »). Rejeté.
  - Fonction de domaine `list_rooms(&rooms)` : fonction identité sans règle. Rejeté (principe I).

## W2. Joindre l'API depuis le navigateur : proxy du serveur de développement, pas de CORS

- **Décision** : le front-end appelle l'API par des URL **relatives préfixées par `/api`**
  (`/api/rooms`, `/api/rooms/Atlas/reservations?date=…`, `/api/reservations/7`). Le serveur de
  développement Vite relaie `/api/*` vers `http://127.0.0.1:3000/*` en retirant le préfixe. Le
  back-end n'est **pas** modifié pour CORS et ne sert pas de fichiers statiques.
- **Justification** :
  - Navigateur et API voient la même origine : aucune requête « preflight », aucun en-tête CORS,
    aucune dépendance `tower-http` côté Rust (principe I).
  - Le préfixe `/api` sépare sans ambiguïté les routes de l'API des fichiers du front-end.
  - L'adresse de l'API n'existe qu'à un seul endroit (`vite.config.ts`), conformément à « joindre
    l'API » que `CLAUDE.md` demande de documenter.
- **Alternatives envisagées** :
  - CORS dans axum (`tower-http` `CorsLayer`) : dépendance ajoutée et règles d'origine à maintenir,
    pour un POC lancé en local. Rejeté.
  - Le back-end sert le build du front-end (`ServeDir`) : dépendance `tower-http`, couplage des
    deux parties et build obligatoire avant tout essai. Rejeté.
  - Appels directs vers `http://127.0.0.1:3000` : bloqués par le navigateur sans CORS. Rejeté.
- **Conséquence à traiter (voir W6)** : si l'API est arrêtée, ce n'est pas `fetch` qui échoue mais
  le proxy qui répond lui-même (statut 5xx, corps non conforme au contrat). Le client doit donc
  classer comme « injoignable » toute réponse qui n'est pas une réponse du contrat.
- **Hors périmètre** : mise en production du front-end (build servi par un serveur web). Le POC se
  lance avec le serveur de développement (`npm run dev`), cf. [quickstart.md](./quickstart.md).

## W3. Outillage du front-end (dépendances justifiées, principe I)

- **Décision** : dépendances strictement nécessaires, versions exactes figées par
  `frontend/package-lock.json` (installation par `npm ci`) ; Node.js 22 LTS ou plus récent
  (champ `engines`). Versions majeures indicatives au 2026-12-17, à confirmer à l'implémentation.

  | Paquet | Type | Besoin couvert, que la plateforme ne couvre pas raisonnablement |
  |--------|------|------------------------------------------------------------------|
  | `react`, `react-dom` (19) | exécution | Choix technique arrêté (TypeScript + React). |
  | `typescript` | dév. | Typage (`tsc --noEmit`), exigé par le script `check`. |
  | `vite` (8) | dév. | Serveur de développement avec proxy (W2), transformation TSX/JSX. |
  | `vitest` (5) | dév. | Lanceur de tests intégré à Vite (même transformation, horloge simulée `vi.useFakeTimers`). |
  | `jsdom` | dév. | DOM en mémoire pour tester les composants sans navigateur ni réseau. |
  | `@testing-library/react`, `@testing-library/dom` | dév. | Rendu des composants et requêtes par libellé visible (`getByLabelText`, `getByRole`), qui vérifient au passage FR-014. |
  | `@types/react`, `@types/react-dom` | dév. | Types de React pour `tsc`. |
  | `@biomejs/biome` (2) | dév. | Formatage **et** lint en un seul outil (`biome ci`), règles React incluses. |

- **Justification** : chaque étape du script `check` (formatage, lint, typage, tests) a un seul
  outil ; aucun outil n'est ajouté pour le confort.
- **Alternatives envisagées** :
  - ESLint + Prettier + `typescript-eslint` + `eslint-plugin-react-hooks` : 4 à 6 paquets et deux
    configurations pour ce que Biome fait seul. Rejeté.
  - `@vitejs/plugin-react` : la transformation JSX native de Vite suffit (`"jsx": "react-jsx"` dans
    `tsconfig.json`) ; le rechargement à chaud de l'état React n'est pas une exigence. Non retenu —
    à ajouter et justifier dans `tasks.md` seulement si la transformation native ne suffit pas.
  - `@testing-library/user-event` : `fireEvent` de Testing Library suffit pour des `<select>`, des
    champs et des boutons natifs. Rejeté.
  - `@testing-library/jest-dom` : assertions de confort. Rejeté.
  - Bibliothèque de requêtes (`axios`, TanStack Query) ou de gestion d'état (Redux…) : `fetch`,
    `AbortController` et `useReducer` suffisent. Rejeté.
  - Bibliothèque de composants ou CSS (Tailwind, MUI…) : aucune exigence visuelle. Rejeté ; une
    feuille CSS minimale suffit.
  - Playwright pour les tests de bout en bout : demande un navigateur et deux serveurs ; les
    scénarios sont couverts par des tests de composants avec API simulée, et l'essai réel de
    `CLAUDE.md` vérifie l'intégration. Rejeté.

## W4. Logique du front-end pure et testable sans DOM

- **Décision** : l'état de l'écran est géré par **un réducteur pur**
  (`reduce(state, event) -> state`, `useReducer`) qui ne lit ni horloge, ni réseau, ni DOM. Les
  effets (appels à l'API, minuteries) sont déclenchés par le composant `App` à partir de l'état.
  Le réducteur porte toutes les règles d'affichage de la spec : vue de la journée, messages
  exclusifs (FR-012), demande en cours (FR-013), saisie conservée (FR-009, FR-011), remise à vide
  après réservation acceptée (FR-008), réponses périmées ignorées (cas limite). Détail :
  [data-model.md](./data-model.md) §3.
- **Justification** : transpose au front-end l'exigence établie en 001 « logique = fonctions
  pures, effets à la périphérie ». Les cas délicats (réponse tardive, refus puis succès,
  indisponibilité pendant le rafraîchissement) se testent en enchaînant des événements, sans rendu
  ni minuterie.
- **Alternatives envisagées** :
  - Plusieurs `useState` dans les composants : règles d'exclusivité des messages dispersées et
    testables seulement par rendu. Rejeté.
  - Machine à états dédiée (XState) : dépendance sans besoin. Rejeté.

## W5. Dépendances injectées : horloge et API

- **Décision** : `App` reçoit en propriétés
  - `api` : objet aux 4 opérations (`listRooms`, `listDay`, `book`, `cancel`) renvoyant chacune un
    `ApiResult` (W6) ; en production, `createHttpApi(fetch)` ; en test, un faux en mémoire ;
  - `today: () => string` : date du jour `YYYY-MM-DD` ; en production, calculée à partir des
    composantes **locales** de `new Date()` (`getFullYear`, `getMonth`, `getDate`), jamais par
    `toISOString()` qui donnerait la date UTC.
  Le délai de 10 s est une constante (`REQUEST_TIMEOUT_MS = 10_000`) appliquée dans
  `createHttpApi` ; les tests le pilotent avec `vi.useFakeTimers()`.
- **Justification** : même principe que l'horloge injectée du back-end (R9 de 001) : aucun test ne
  dépend de la date réelle ni du réseau. La date « du jour » est celle du fuseau de l'utilisateur,
  supposé être celui des salles (hypothèse de la spec).
- **Alternatives envisagées** : simuler `globalThis.fetch` dans chaque test de composant : couple
  les tests au format HTTP ; réservé aux seuls tests de `createHttpApi`. Contexte React pour les
  dépendances : inutile avec un seul composant racine. Rejeté.

## W6. Classement des réponses : accepté, refusé, injoignable

- **Décision** : `createHttpApi` transforme chaque appel en un résultat unique :

  | Situation | Résultat |
  |-----------|----------|
  | Statut 2xx et corps conforme au schéma attendu | `{ kind: "ok", value }` |
  | Statut 4xx et corps `{ code: string, message: string }` | `{ kind: "refused", code, message }` |
  | `fetch` rejeté (réseau), délai de 10 s dépassé (`AbortController`), statut 5xx, ou corps non conforme (HTML du proxy, JSON inattendu) | `{ kind: "unreachable" }` |

  Le `message` d'un refus est affiché **tel quel** (FR-009, hypothèse « ne traduit ni ne
  reformule ») ; le `code` n'est utilisé que par les tests, jamais pour choisir un texte. Après
  abandon par délai, la requête est annulée (`abort`), donc une réponse tardive ne peut plus être
  traitée (cas limite « réponse arrivée après ce délai est ignorée »).
- **Justification** : W2 implique que l'arrêt de l'API se manifeste par une réponse 5xx du proxy,
  pas par une erreur réseau ; le contrat ne définit aucune réponse 5xx. Classer « injoignable »
  tout ce qui sort du contrat garantit SC-005 (jamais de vue vide trompeuse ni de faux succès).
- **Alternatives envisagées** : afficher le statut HTTP brut ou le texte du proxy : message
  technique, contraire à FR-011 (« message clair »). Rejeté. Traduire les codes en textes propres au
  front-end : contraire à FR-009. Rejeté.

## W7. Transmission des saisies sans règle métier côté client (FR-010)

- **Décision** :
  - Heures : `<select>` avec une option « non choisi » (valeur `""`) puis les 48 heures
    `00:00`…`23:30` (fonction pure `halfHourSlots()`), identiques pour début et fin (FR-015). Une
    heure « non choisi » est transmise telle quelle (`"start": ""`) : le système répond
    `INVALID_REQUEST`, affiché comme tout refus.
  - Participants : champ texte (`<input type="text" inputmode="numeric">`) dont le texte saisi est
    conservé à l'identique. À l'envoi : si le texte, sans espaces autour, est non vide et que
    `Number(texte)` est fini, on envoie ce nombre (y compris `0`, `-3`, `2.5`, `99`) ; sinon on
    envoie le texte comme chaîne JSON (vide compris), que le système refuse en `INVALID_REQUEST`.
  - Date : `<input type="date">` ; valeur `YYYY-MM-DD` transmise telle quelle. Un champ date vidé
    est transmis vide et le refus du système est affiché.
  - Nom de salle : encodé avec `encodeURIComponent` (`Bor%C3%A9e`, R12 de 001).
  - Annulation : `DELETE /api/reservations/{number}` avec le numéro affiché.
- **Justification** : l'interface ne bloque aucune demande (FR-010) ; seules les heures sont
  contraintes par la liste (FR-015). Un `<input type="number">` effacerait silencieusement un texte
  non numérique dans certains navigateurs : la saisie ne serait plus « conservée intégralement »
  (FR-009) et la demande ne serait plus fidèle à ce que l'utilisateur voit.
- **Alternatives envisagées** : désactiver le bouton « Réserver » tant qu'un champ est vide :
  règle côté client, contraire à FR-010 et au cas limite « champ vide → demande transmise ».
  Rejeté.

## W8. Confirmation d'annulation : panneau en ligne, pas `window.confirm`

- **Décision** : le bouton « Annuler » d'une ligne affiche, dans la page, un panneau de
  confirmation qui rappelle le numéro et les horaires (« Annuler la réservation n° 7
  (10:00–11:00) ? ») avec deux boutons, « Confirmer l'annulation » et « Renoncer ». Le focus est
  placé sur « Renoncer » à l'ouverture ; `Échap` équivaut à « Renoncer ». Un seul panneau ouvert à
  la fois.
- **Justification** : FR-007 et FR-014 (libellés visibles, clavier) ; testable dans jsdom ;
  « Renoncer » par défaut évite une annulation involontaire par `Entrée`.
- **Alternatives envisagées** : `window.confirm` : bloquant, non stylable, à simuler globalement
  dans les tests. Rejeté. `<dialog>` modal : `showModal` n'est pas implémenté par jsdom. Rejeté.

## W9. Rafraîchissement de la vue après une action acceptée

- **Décision** : après une réservation ou une annulation acceptée, l'interface **relit** la
  journée (`GET`) plutôt que de modifier la liste localement. Si cette relecture échoue
  (injoignable), le message de confirmation reste affiché et un second message indique que la vue
  n'a pas pu être mise à jour, avec un bouton « Réessayer ».
- **Justification** : SC-006 (« exactement les réservations fournies par le système ») et cas
  limite « réservation acceptée mais vue impossible à mettre à jour ». Un seul chemin d'affichage
  de la journée.
- **Alternatives envisagées** : insérer/retirer localement la réservation renvoyée : deux sources
  de vérité pour la vue. Rejeté.

## W10. Vérifications et CI

- **Décision** :
  - `frontend/package.json`, script `check` :
    `biome ci . && tsc --noEmit && vitest run` (formatage + lint, typage, tests ; aucun accès réseau
    pendant `check`, l'installation par `npm ci` étant faite avant par `./check.sh`).
  - `./check.sh` est **inchangé** : il appelle déjà `npm ci && npm run check` dès que
    `frontend/package.json` existe.
  - CI : ajout d'une étape `actions/setup-node` (Node 22, cache npm sur
    `frontend/package-lock.json`) **avant** l'étape `./check.sh`, qui reste l'unique étape de
    vérification (principe V). Le nom du job mentionne le front-end.
- **Justification** : principe V (une commande, la même en CI) ; une version de Node explicite
  évite de dépendre de celle préinstallée sur l'image du runner.
- **Alternatives envisagées** : job CI séparé pour le front-end : liste de vérifications dupliquée,
  contraire au principe V. Rejeté.
