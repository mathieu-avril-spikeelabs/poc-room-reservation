# Modèle de données (Phase 1) : Interface web de réservation de salles

**Fonctionnalité** : `specs/003-booking-web-ui` | **Date** : 2026-12-17 | **Plan** : [plan.md](./plan.md)

Ce document décrit **les évolutions** du modèle de 001 et 002
([data-model.md de 001](../001-room-booking/data-model.md),
[data-model.md de 002](../002-booking-cancellation/data-model.md)) côté back-end, puis le modèle
**nouveau** du front-end. Aucune règle métier n'est ajoutée ni modifiée : salles, réservations,
numéros, motifs de refus et leurs ordres de priorité sont inchangés. Les noms de types sont
indicatifs (identifiants en anglais). Le format JSON est défini dans `contracts/openapi.yaml`
(changements décrits dans [contracts/api-changes.md](./contracts/api-changes.md)).

---

## 1. Back-end

### Salle (`Room`, domaine) — inchangée

`{ name: String, capacity: u32 }` (001). Les salles restent fournies au démarrage par
`default_rooms()` dans l'ordre Atlas (8), Borée (4) ; cet ordre devient **observable** : c'est
l'ordre de la liste renvoyée par `GET /rooms` (FR-001, FR-002).

### Salle exposée (`RoomDto`, couche API) — nouveau (FR-001)

| Champ JSON | Type | Source |
|------------|------|--------|
| `name` | chaîne | `Room.name` |
| `capacity` | entier ≥ 1 | `Room.capacity` |

`GET /rooms` renvoie `Vec<RoomDto>` dans l'ordre de `AppState.rooms`. Aucun état modifié, aucun
verrou pris (les salles ne sont pas dans le `Store`), aucune lecture d'horloge.

Le reste du back-end (`Reservation`, `Store`, `Refusal`, `CancellationRefusal`, analyse des
formats) est **inchangé**.

---

## 2. Front-end : données échangées avec l'API

Types TypeScript reflétant le contrat (aucune donnée n'est stockée côté client au-delà de l'écran
courant ; rien n'est persisté dans le navigateur).

| Type | Champs | Remarque |
|------|--------|----------|
| `Room` | `name: string`, `capacity: number` | Schéma `Room` du contrat. |
| `Reservation` | `number: number`, `room: string`, `date: string` (`YYYY-MM-DD`), `start: string`, `end: string` (`HH:MM`), `participants: number` | Schéma `Reservation` ; affiché tel que fourni. |
| `BookingPayload` | `date: string`, `start: string`, `end: string`, `participants: number \| string` | Corps envoyé ; voir §4 pour la conversion de `participants`. |
| `ApiResult<T>` | `{ kind: "ok", value: T }` \| `{ kind: "refused", code: string, message: string }` \| `{ kind: "unreachable" }` | Décision du système, ou son absence (research.md W6). |

Interface `Api` (injectée, research.md W5) :

| Opération | Requête | Résultat |
|-----------|---------|----------|
| `listRooms()` | `GET /api/rooms` | `ApiResult<Room[]>` |
| `listDay(room, date)` | `GET /api/rooms/{room encodé}/reservations?date={date}` | `ApiResult<Reservation[]>` (champ `reservations` ; le `message` du serveur n'est pas utilisé, l'état vide est rendu par l'interface, FR-005) |
| `book(room, payload)` | `POST /api/rooms/{room encodé}/reservations` | `ApiResult<Reservation>` |
| `cancel(number)` | `DELETE /api/reservations/{number}` | `ApiResult<Reservation>` |

Validation des réponses (W6) : un corps `ok` doit avoir tous les champs requis avec le bon type
JSON, sinon le résultat est `unreachable`. Aucune autre vérification (pas de contrôle de
l'alignement, du tri ou de la capacité : le système fait foi).

---

## 3. Front-end : état de l'écran (réducteur pur)

`reduce(state: ScreenState, event: ScreenEvent): ScreenState` — sans horloge, réseau ni DOM
(research.md W4). Le composant `App` déclenche les effets (appels `Api`) en réaction aux
transitions marquées « → effet ».

### `ScreenState`

| Champ | Type | Rôle / exigence |
|-------|------|-----------------|
| `rooms` | `{ status: "loading" }` \| `{ status: "ready", rooms: Room[] }` \| `{ status: "unreachable" }` | Liste des salles (FR-001, FR-002) ; jamais « vide trompeuse » en cas de panne (US4-9). |
| `room` | `string \| null` | Salle choisie ; première de la liste au chargement (FR-002, clarification). |
| `date` | `string` | Date choisie ; `today()` à l'ouverture (FR-003). |
| `day` | `DayView` (ci-dessous) | Journée affichée (FR-004, FR-005). |
| `daySeq` | `number` | Numéro de la dernière demande de journée ; toute réponse d'un autre numéro est ignorée (cas limite « réponse pour un choix précédent »). |
| `form` | `{ start: string, end: string, participants: string }` | Saisie en cours ; `""` = « non choisi » / vide (FR-015). Survit à tout refus et à toute panne (FR-009, FR-011). |
| `pending` | `null` \| `{ action: "book" }` \| `{ action: "cancel", number: number }` | Demande en cours (FR-013). |
| `confirmCancel` | `Reservation \| null` | Réservation dont l'annulation attend confirmation (FR-007). |
| `message` | `ActionMessage \| null` | Résultat de la dernière action (FR-008, FR-009, FR-011, FR-012). |

`DayView` :

| Variante | Affichage |
|----------|-----------|
| `{ status: "loading" }` | « Chargement… » (distinct de l'état vide, FR-005). |
| `{ status: "loaded", reservations: Reservation[] }` | Tableau dans l'ordre fourni par le système, déjà trié par `start` croissant selon le contrat (le front-end ne retrie pas), ou message « aucune réservation » si vide (FR-004, FR-005, SC-006). |
| `{ status: "refused", message: string }` | Motif fourni par le système (ex. date vidée → `INVALID_REQUEST`). |
| `{ status: "unreachable", afterAction: boolean }` | Message d'indisponibilité, ou « la vue n'a pas pu être mise à jour » si `afterAction` ; bouton « Réessayer » (FR-011, cas limite). Aucune liste affichée. |

`ActionMessage` (un seul à la fois, FR-012) :

| Variante | Contenu |
|----------|---------|
| `{ kind: "booked", reservation }` | Confirmation : numéro, salle, date, horaires, participants **tels que renvoyés** (FR-008). |
| `{ kind: "cancelled", reservation }` | Idem pour l'annulation (FR-008, US3-3). |
| `{ kind: "refused", message }` | Motif du système, tel quel (FR-009). |
| `{ kind: "unreachable", action: "book" \| "cancel" }` | Indisponibilité ; résultat non confirmé, inviter à vérifier la vue (FR-011, cas limite des 10 s). |

### `ScreenEvent` et transitions

| Événement | Effet sur l'état | → effet | Exigences |
|-----------|------------------|---------|-----------|
| `roomsLoaded(rooms)` | `rooms = ready` ; `room = rooms[0]?.name ?? null` ; `day = loading`, `daySeq += 1` | charger la journée | FR-001, FR-002 |
| `roomsUnreachable` | `rooms = unreachable` ; `day` non affichée | — (bouton « Réessayer » → recharger les salles) | US4-9, FR-011 |
| `roomsRetry` | `rooms = loading` | recharger les salles | US4-9, FR-011, plan.md P4 |
| `roomSelected(name)` / `dateSelected(date)` | met à jour `room`/`date` ; `message = null` ; `confirmCancel = null` ; `day = loading`, `daySeq += 1` ; `form` **conservé** | charger la journée | FR-004, FR-012, US1-5 |
| `dayLoaded(seq, list)` | si `seq == daySeq` : `day = loaded` ; sinon ignoré | — | FR-004, cas limite |
| `dayRefused(seq, message)` / `dayUnreachable(seq)` | si `seq == daySeq` : `day = refused` / `unreachable` (avec `afterAction` hérité de la demande) | — | FR-011, SC-005 |
| `dayRetry` | `day = loading`, `daySeq += 1` | charger la journée | FR-011 |
| `fieldChanged(champ, valeur)` | met à jour `form[champ]` | — | FR-006 |
| `bookSubmitted` | si `pending == null` : `pending = book`, `message = null` ; sinon ignoré | `api.book(room, date, form)` | FR-006, FR-013 |
| `bookAccepted(r)` | `pending = null` ; `message = booked(r)` ; `form` remis à `""` ; `room`, `date` conservés ; `day = loading (afterAction)`, `daySeq += 1` | recharger la journée | FR-008, clarification |
| `bookRefused(message)` | `pending = null` ; `message = refused` ; `form` et `day` inchangés | — | FR-009, US4-1 à US4-5 |
| `bookUnreachable` | `pending = null` ; `message = unreachable(book)` ; `form` inchangé | — | FR-011, US4-8 |
| `cancelRequested(r)` | si `pending == null` : `confirmCancel = r` ; `message = null` | — | FR-007, US3-1 |
| `cancelAbandoned` | `confirmCancel = null` | **aucun** appel | US3-2 |
| `cancelConfirmed` | `pending = cancel(r.number)` ; `confirmCancel = null` | `api.cancel(r.number)` | FR-007, FR-013 |
| `cancelAccepted(r)` | `pending = null` ; `message = cancelled(r)` ; `day = loading (afterAction)`, `daySeq += 1` | recharger la journée | FR-008, US3-3 |
| `cancelRefused(message)` / `cancelUnreachable` | `pending = null` ; `message = refused` / `unreachable(cancel)` ; `day` inchangé | — | FR-009, US4-6, US4-7 |

Invariants :

- `message` ne contient jamais à la fois un succès et un refus pour la même action (FR-012) :
  c'est un champ unique, remplacé à chaque nouvelle demande et effacé au changement de salle ou de
  date.
- Tant que `pending != null`, les contrôles de saisie, de sélection et d'action sont désactivés
  (FR-013 ; voir plan.md, point P3) ; la durée est bornée par le délai de 10 s.
- `form` n'est remis à vide **que** par `bookAccepted`.
- La vue n'affiche jamais une liste issue d'une autre salle ou d'une autre date que `room`/`date`
  (garanti par `daySeq`).

---

## 4. Front-end : fonctions pures utilitaires

| Fonction | Contrat | Exigences |
|----------|---------|-----------|
| `halfHourSlots(): string[]` | Les 48 heures `00:00`, `00:30`, …, `23:30`, dans l'ordre. | FR-015, US4-3 |
| `toParticipants(text: string): number \| string` | Texte sans espaces autour ; s'il est non vide et que `Number(texte)` est fini → ce nombre ; sinon le texte (chaîne). Aucune autre règle. | FR-010, cas limite « champ vide » |
| `localDate(d: Date): string` | `YYYY-MM-DD` à partir des composantes locales de `d`. Utilisée par `today()` en production. | FR-003 |
| `formatBooked(r)`, `formatCancelled(r)` | Texte de confirmation (voir [contracts/ui.md](./contracts/ui.md)). | FR-008 |
