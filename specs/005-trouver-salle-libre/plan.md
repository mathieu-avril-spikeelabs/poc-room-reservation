# Plan d'implémentation : Trouver une salle libre

**Branch**: `feature/005-trouver-salle-libre` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Input**: Spécification fonctionnelle de `specs/005-trouver-salle-libre/spec.md`

**Note** : ce plan est produit par `/speckit-plan` et s'arrête à la conception. Aucun code n'est
écrit à cette étape. Les chemins sont relatifs à la racine du dépôt.

## Résumé

- **API** : une opération, `GET /available-rooms`, renvoie les salles libres et assez grandes, ou une
  liste vide avec sa raison. La décision est une fonction pure qui applique la règle de réservation
  existante à chaque salle : une salle est proposée si et seulement si la réservation serait
  acceptée (FR-002). Contrat : `1.3.0` → `1.4.0` (après la livraison de 004).
- **Interface** : une zone de recherche à côté de la vue de la journée, avec un bouton « Réserver »
  par salle proposée. Son état vit dans un nouveau module, qui enveloppe le réducteur de 003.
- Aucune dépendance ajoutée, aucune règle de 001, 002 ou 003 modifiée.

## Technical Context

**Language/Version** : inchangé — Rust édition 2024 (`rust-version = "1.85"`), TypeScript strict,
Node.js 22 LTS ou plus récent.

**Primary Dependencies** : inchangées — axum 0.8, tokio, serde, serde_json, chrono ; React, Vite,
Vitest, Testing Library, Biome. **Aucun ajout.**

**Storage** : inchangé (mémoire) ; la recherche ne stocke rien.

**Testing** : `cargo test --locked` (domaine et routeur en mémoire) ; `vitest run` sous jsdom, avec
`Api` ou `fetch` simulés. Aucun test ne joint le réseau.

**Target Platform** : API sous Linux ; navigateur récent sur ordinateur.

**Project Type** : application web (`backend/` + `frontend/`).

**Performance Goals** : SC-004 — résultat en moins de 2 s en local ; atteint sans optimisation
(2 salles, parcours en mémoire).

**Constraints** : logique métier pure, horloge injectée, codes d'erreur stables et messages en
français, tests sans réseau ; tests de 001 à 003 toujours verts, assertions inchangées (SC-006).

**Scale/Scope** : 1 opération, 1 zone d'écran, 2 salles, un utilisateur à la fois.

Aucune inconnue ne subsiste ; les choix nouveaux sont justifiés dans [research.md](./research.md)
(S1 à S7).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principe | Statut | Comment le plan le respecte |
|----------|--------|-----------------------------|
| I. Simplicité | ✅ | Aucune dépendance ; règle de réservation réutilisée et non recopiée (S2) ; pas de champ sans usage dans la réponse (S4). Seul le dossier `specs/005-trouver-salle-libre/` est concerné. |
| II. Tests d'abord | ✅ | Chaque règle et chaque scénario a son test ci-dessous, à écrire et constater en échec avant le code. |
| III. Spec source de vérité | ✅ avec points à confirmer | Aucune règle métier absente de la spec ; quatre précisions d'interface ou de lecture, Q1 à Q4 ci-dessous. |
| IV. Traçabilité | ✅ | Tests, contrats et modèle citent les exigences. |
| V. Exécutable partout | ✅ | `./check.sh` et la CI sont inchangés ; tests sans réseau ni port. |

**Résultat** : porte franchie, aucune violation.

### Points absents de la spec, à confirmer par le relecteur

La spec n'est pas modifiée par ce plan. Chaque point indique le choix retenu à défaut d'avis
contraire.

- **Q1. Durée des messages entre les deux zones.** FR-012 fixe ce qui efface les messages de la
  recherche, pas l'effet d'une action de l'autre zone. Choix : toute demande envoyée, depuis l'une
  ou l'autre zone, efface les messages des deux. Changer la salle ou la date de la vue de la journée
  efface la confirmation d'une réservation issue de la recherche (règle de 003), mais pas un refus
  ou une panne affichés dans la zone de recherche (S6).
- **Q2. Recherche absente tant que les salles ne sont pas chargées.** Si le système est injoignable
  à l'ouverture, 003 n'affiche que le message d'indisponibilité et « Réessayer ». Choix : la zone de
  recherche suit la même règle, puisqu'elle ne pourrait pas aboutir.
- **Q3. Panneau d'annulation ouvert.** La spec ne dit pas ce qu'il devient. Choix : il est désactivé
  pendant toute demande, et fermé quand une réservation issue de la recherche est acceptée, car la
  vue change alors de journée.
- **Q4. Paramètre répété dans l'appel à l'API** (`participants=1&participants=2`). Choix : la
  dernière valeur est retenue (S3). L'interface ne produit jamais ce cas.

### Effet sur la documentation existante

- `contracts/openapi.yaml` : `1.4.0`, selon [contracts/api-changes.md](./contracts/api-changes.md) ;
  **première tâche** de l'implémentation.
- `CLAUDE.md` : version du contrat dans la section Structure.
- `backend/README.md` : mention de `GET /available-rooms`.
- `frontend/README.md` : commande des tests `f005`.

## Conception

```text
search.ts : reduceApp (pur) ── délègue à ──► state.ts : reduce (003)
     ▲
App.tsx ── api.searchRooms ──► GET /api/available-rooms ──proxy──► api.rs : search_available_rooms
     └──── api.book ─────────► POST …/reservations (inchangé)          1. lecture des paramètres → 400
                                                                       2. now(), verrou du Store
                                                                       3. domain.rs : find_available_rooms (pur)
                                                                          └─ validate_booking par salle (inchangée)
                                                                       4. 200 | 422
```

Types, algorithme et transitions : [data-model.md](./data-model.md). Écran et textes :
[contracts/ui.md](./contracts/ui.md).

**Back-end**

- `domain.rs` : `RoomSearch`, `RoomSearchOutcome`, `find_available_rooms`.
- `api.rs` : route, gestionnaire `search_available_rooms`, `AvailableRoomsDto`. La lecture de la date
  et des heures est extraite de `parse_booking` dans une fonction partagée, sans changement de
  comportement ; les refus passent par la conversion `Refusal` → `ApiError` existante.

**Front-end**

- `search.ts` (nouveau) : `SearchState`, `AppState`, `reduceApp`, état initial.
- `state.ts` : `requestDay` exportée ; rien d'autre.
- `api.ts` : `searchRooms`, `AvailableRooms`.
- `components.tsx` : `RoomSearch` (formulaire, résultat, messages) ; propriété `disabled` ajoutée à
  `CancelConfirmation` ; `HOUR_OPTIONS` réutilisée.
- `messages.ts` : textes d'indisponibilité de la recherche.
- `App.tsx` : `reduceApp` à la place de `reduce`, deux effets (recherche, réservation d'une salle
  proposée) sur le modèle de ceux de 003, `busy` commun aux deux zones.
- `styles.css` : deux colonnes sur écran large, une seule sinon.

| Exigence établie | Réponse |
|------------------|---------|
| Logique métier pure | `find_available_rooms` et `reduceApp` sans effet ni horloge |
| Horloge injectée | `AppState.now` lue une fois par recherche ; `today()` pour la date initiale |
| Codes stables, messages en français | aucun code nouveau ; l'absence de salle n'est pas une erreur (S4) |
| Contrat unique | mise à jour de `contracts/openapi.yaml`, version `1.4.0` |
| Tests sans réseau | `oneshot`, `Api` et `fetch` simulés |

### Ordre de réalisation recommandé

La branche doit rester utilisable après chaque fusion (`CLAUDE.md`).

1. **API complète** (contrat, domaine, route), messages d'absence de salle compris : elle est
   utilisable seule et évite un état intermédiaire où une liste vide n'a pas de raison.
2. **US1** : zone de recherche et résultat, **sans** bouton « Réserver ». Le message du système en
   cas de résultat vide, de refus ou de panne est affiché dès cette étape, sinon l'écran resterait
   muet.
3. **US2** : bouton « Réserver » et ses suites, y compris refus et panne de cette réservation.
4. **US3** : tests de bout en bout des explications et cas limites restants.
5. Documentation et essai réel.

## Stratégie de test

Données : Atlas (8), Borée (4) ; horloge du 2027-01-01 08:00 sauf mention contraire. Les tests sont
regroupés sous `mod f005` et `describe("f005 — …")`.

Les tests de 001 à 003 restent inchangés, à une exception : la fausse `Api` de `App.test.tsx`
(`fakeApi`) reçoit la méthode `searchRooms`, sans quoi elle ne satisfait plus le type `Api`. Aucune
assertion existante ne change.

### Domaine (`backend/src/domain/tests.rs`)

| Test | Référence |
|------|-----------|
| 3 participants → Borée, Atlas ; 5 → Atlas ; 4 → les deux ; 8 → Atlas | US1-1 à US1-3, FR-003 |
| Borée prise 10:00–11:00 : 10:30–11:30, 09:30–11:30 et 10:00–10:30 → Atlas seule | US1-4, cas limite |
| créneaux adjacents avant et après → Borée et Atlas | US1-5 |
| réservation à une autre date ou d'une autre salle : sans effet | cas limite |
| capacités égales → ordre de la liste ; liste non triée → capacité croissante | FR-003 |
| 9 participants → `NoRoomLargeEnough(8)`, même si toutes les salles sont prises | US3-1, FR-005 |
| 5 participants, Atlas prise → `AllLargeEnoughBooked` | US3-2 |
| les quatre refus, puis chaque paire voisine dans l'ordre de priorité | FR-004 |
| créneau passé et 9 participants → `SlotInPast` | cas limite |
| 10:12 : 09:00–10:00 refusé, 10:00–10:30 accepté ; fin égale à `now` refusée | US3-5 |
| équivalence : sur une grille de créneaux et de participants, salles proposées = salles pour lesquelles `validate_booking` accepte | FR-002, SC-002 |

### API (`backend/tests/api.rs`)

| Test | Référence |
|------|-----------|
| `200`, corps exact `{"rooms":[Borée, Atlas]}`, sans clé `message` | US1-1, FR-003 |
| `200`, `rooms` vide et message exact, pour chacune des deux causes | US3-1, US3-2, FR-005 |
| chacun des quatre refus → `422` et code | FR-004 |
| chaque paramètre absent, vide ou mal formé → `400` et message du champ ; plusieurs défauts → le premier dans l'ordre | FR-004, US3-6 |
| participants `0`, `-3`, `2.5` → `422` ; `abc` → `400` | FR-004, S3 |
| illisible et créneau invalide → `400` | FR-004 |
| annulation → la salle est de nouveau proposée | US1-6 |
| recherche répétée → même résultat ; la réservation suivante porte le numéro attendu | FR-001 |
| salles proposées = salles dont le `POST` identique répond `201` | SC-002 |

### Front-end

| Fichier | Test | Référence |
|---------|------|-----------|
| `api.test.ts` | URL et encodage des quatre paramètres ; valeurs vides transmises | FR-012 |
| `api.test.ts` | résultat conforme → `ok` ; liste vide sans `message` → `unreachable` ; `422` → `refused` ; délai de 10 s | FR-005, FR-012 |
| `messages.test.ts` | textes d'indisponibilité | FR-012 |
| `search.test.ts` | une transition par ligne de [data-model.md](./data-model.md) §3 | FR-009 à FR-012 |
| `search.test.ts` | demande ignorée si l'autre zone est occupée, dans les deux sens | FR-012 |
| `search.test.ts` | confirmation retirée au changement d'un critère ; message de la vue de la journée conservé | FR-012 |
| `App.test.tsx` | ouverture : date du jour, champs vides, ni résultat ni message | US1-7 |
| `App.test.tsx` | résultat dans l'ordre fourni, même non trié, avec rappel des critères | US1-1, FR-007 |
| `App.test.tsx` | « Réserver » : un seul appel, avec les critères exacts, sans confirmation | US2-1, FR-008 |
| `App.test.tsx` | après acceptation : confirmation, vue sur la salle et la date réservées, recherche vidée sauf la date, saisie de la journée intacte | US2-2, US2-3, FR-009 |
| `App.test.tsx` | critère modifié → salles retirées ; vue changée → salles conservées ; réservation, modification ou annulation dans la vue → salles retirées | US2-4, FR-010 |
| `App.test.tsx` | résultat vide : message du système tel quel | US3-1, US3-2 |
| `App.test.tsx` | refus de recherche : motif tel quel, saisie conservée | US3-3 à US3-6, FR-011 |
| `App.test.tsx` | refus de réservation : liste et saisie en place, autre salle réservable | US3-7 |
| `App.test.tsx` | recherche injoignable, puis relancée avec succès | US3-8 |
| `App.test.tsx` | réservation sans réponse : message « non confirmée » avec la salle et la date | cas limite |
| `App.test.tsx` | réservation acceptée, journée injoignable : les deux messages | cas limite |
| `App.test.tsx` | demande en cours : libellé et contrôles des deux zones désactivés | FR-012 |
| `App.test.tsx` | chaque contrôle est trouvé par son libellé visible ; 49 options par liste d'heures | FR-006, FR-012 |

### Critères de succès

- **SC-002, SC-005, SC-006** : tests ci-dessus et suites existantes.
- **SC-003** : test « Réserver » (une action, un appel).
- **SC-001, SC-004** : parcours du relecteur, [quickstart.md](./quickstart.md) §3.

## Project Structure

### Documentation (this feature)

```text
specs/005-trouver-salle-libre/
├── spec.md
├── plan.md              # ce fichier
├── research.md          # S1 à S7
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── api-changes.md   # 1.3.0 → 1.4.0
│   └── ui.md
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks, non créé ici
```

### Source Code (racine du dépôt)

```text
contracts/openapi.yaml          # 1.4.0
CLAUDE.md                       # version du contrat
backend/
├── README.md
├── src/domain.rs               # + find_available_rooms
├── src/domain/tests.rs         # + mod f005
├── src/api.rs                  # + GET /available-rooms
└── tests/api.rs                # + mod f005
frontend/
├── README.md
└── src/
    ├── search.ts, search.test.ts   # nouveaux
    ├── state.ts                    # requestDay exportée
    ├── api.ts, messages.ts, components.tsx, App.tsx, styles.css
    └── api.test.ts, messages.test.ts, App.test.tsx
```

**Structure Decision** : structure existante conservée ; un seul module nouveau, `search.ts`, pour
séparer l'état de la recherche de celui de la vue de la journée (S5).

## Re-vérification de la Constitution Check (après la phase 1)

| Principe | Statut | Constat |
|----------|--------|---------|
| I. Simplicité | ✅ | Une opération, une fonction de domaine, un module front-end, aucune dépendance. |
| II. Tests d'abord | ✅ | Les 20 scénarios d'acceptation et les cas limites sont couverts ; aucune assertion existante modifiée. |
| III. Spec source de vérité | ✅ avec points à confirmer | Q1 à Q4 restent à confirmer ; aucun ne touche une règle métier. |
| IV. Traçabilité | ✅ | Références présentes dans tous les artefacts. |
| V. Exécutable partout | ✅ | `./check.sh` inchangé. |

**Résultat** : conforme.

## Complexity Tracking

Aucune violation de la constitution : section sans objet.
