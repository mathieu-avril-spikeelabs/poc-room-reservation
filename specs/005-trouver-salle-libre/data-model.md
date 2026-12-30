# Modèle de données (Phase 1) : Trouver une salle libre

**Fonctionnalité** : `specs/005-trouver-salle-libre` | **Date** : 2026-12-29 | **Plan** : [plan.md](./plan.md)

Ce document décrit les **ajouts** aux modèles de [001](../001-room-booking/data-model.md),
[002](../002-booking-cancellation/data-model.md) et [003](../003-booking-web-ui/data-model.md).
`Room`, `BookingRequest`, `Reservation`, `Store`, `Refusal` et `validate_booking` sont inchangés.
Rien n'est stocké. Les noms de types sont indicatifs.

---

## 1. Back-end : domaine (`backend/src/domain.rs`)

### `RoomSearch` — critères lisibles, pas encore validés (FR-001)

| Champ | Type | Remarque |
|-------|------|----------|
| `date` | `NaiveDate` | |
| `start`, `end` | `NaiveTime` | pas forcément alignées ni ordonnées |
| `participants` | `i64` | peut être nul ou négatif |

### `RoomSearchOutcome` — résultat d'une recherche recevable (FR-002, FR-003, FR-005)

| Variante | Sens |
|----------|------|
| `Available(Vec<Room>)` | au moins une salle, par capacité croissante |
| `NoRoomLargeEnough { largest_capacity: u32 }` | aucune capacité suffisante |
| `AllLargeEnoughBooked` | des salles suffisent, toutes prises sur tout ou partie du créneau |

### `find_available_rooms`

```text
find_available_rooms(&RoomSearch, rooms: &[Room], existing: &[Reservation], now: NaiveDateTime)
    -> Result<RoomSearchOutcome, Refusal>
```

Fonction pure, sans lecture d'horloge ni modification (research.md S2) :

1. pour chaque salle, dans l'ordre de `rooms`, évaluer `validate_booking` avec les critères ;
2. refus autre que `CapacityExceeded` et `SlotAlreadyBooked` → `Err` immédiat. Seuls sont
   possibles, dans cet ordre : `InvalidSlot`, `MisalignedTimes`, `InvalidParticipants`,
   `SlotInPast` (FR-004) ;
3. salles acceptées → tri **stable** par capacité croissante ; à égalité, l'ordre de `rooms` est
   conservé (FR-003) ;
4. aucune salle acceptée : au moins une salle prise → `AllLargeEnoughBooked`, sinon
   `NoRoomLargeEnough` avec la plus grande capacité de `rooms`. Une salle trop petite est classée
   ainsi même si elle est prise, car la capacité est évaluée avant le chevauchement : « aucune
   salle assez grande » l'emporte donc toujours (FR-005).

## 2. Back-end : couche API (`backend/src/api.rs`)

### Lecture des paramètres (FR-004, research.md S3)

Le premier champ en défaut donne le message, dans cet ordre. Les messages existent déjà.

| Paramètre | Lisible si | Sinon, `400 INVALID_REQUEST` |
|-----------|-----------|------------------------------|
| `date` | `parse_date` réussit | « Indiquez une date valide. » |
| `start` | `parse_time` réussit | « Choisissez une heure de début. » |
| `end` | `parse_time` réussit | « Choisissez une heure de fin. » |
| `participants` | nombre JSON, converti par `participants_to_i64` | « Indiquez le nombre de participants (un nombre entier). » |

### `AvailableRoomsDto`

| Champ JSON | Type | Présence |
|------------|------|----------|
| `rooms` | tableau de `RoomDto` (003) | toujours |
| `message` | chaîne | si et seulement si `rooms` est vide |

| Résultat du domaine | `message` |
|---------------------|-----------|
| `NoRoomLargeEnough` | « Aucune salle ne peut accueillir {n} personnes : la plus grande en accueille {max}. » |
| `AllLargeEnoughBooked` | « Toutes les salles assez grandes sont déjà réservées sur tout ou partie de ce créneau. » |

`{n}` est le nombre analysé : au-delà de `i64::MAX`, il est affiché saturé, comme il est déjà traité
par la réservation.

L'horloge est lue une fois par requête. Le verrou du `Store` est pris en lecture de fait : ni
`reservations` ni `last_number` ne changent (FR-001).

---

## 3. Front-end

### Client (`frontend/src/api.ts`)

| Élément | Définition |
|---------|------------|
| `AvailableRooms` | `{ rooms: Room[]; message?: string }` |
| `Api.searchRooms(criteria: BookingPayload)` | `ApiResult<AvailableRooms>` ; `GET /api/available-rooms?…`, valeurs encodées par `URLSearchParams`, `participants` converti en texte |

Une réponse avec `rooms` vide et sans `message` est hors contrat, donc « injoignable »
(P2 de 003) : l'utilisateur ne voit jamais une absence de salle sans raison (SC-005).

### État (`frontend/src/search.ts`, research.md S5)

`AppState = { screen: ScreenState; search: SearchState }`

| Champ de `SearchState` | Type | Rôle |
|------------------------|------|------|
| `form` | `{ date, start, end, participants }` (chaînes) | critères ; date du jour puis `""` à l'ouverture (FR-006) |
| `result` | `AvailableRooms \| null` | résultat affiché ; `null` = aucun (US1-7) |
| `pending` | `null \| { action: "search" } \| { action: "book"; room: string }` | demande en cours issue de la recherche |
| `message` | `SearchMessage \| null` | refus ou panne de la zone de recherche |
| `bookedNumber` | `number \| null` | numéro de la dernière réservation acceptée depuis la recherche ; sert à retirer sa confirmation |

`SearchMessage` : `{ kind: "refused"; message }` \| `{ kind: "unreachable"; action: "search" }` \|
`{ kind: "unreachable"; action: "book"; room: string }`.

**Occupé** (`busy`) = `screen.pending !== null || search.pending !== null`. Une seule demande à la
fois, toutes origines confondues ; tous les contrôles sont alors désactivés.

### Transitions de `reduceApp`

« Retirer la confirmation » = mettre `screen.message` à `null` s'il est de type `booked` et porte le
numéro `bookedNumber`.

| Événement | Effet | Exigences |
|-----------|-------|-----------|
| `searchFieldChanged(champ, valeur)` | ignoré si occupé ; `form[champ]` changé, `result = null`, `message = null`, retirer la confirmation | FR-010, FR-012, US2-4 |
| `searchSubmitted` | ignoré si occupé ; `pending = search`, `result = null`, `message = null`, `screen.message = null` → `api.searchRooms` | FR-010, FR-012 |
| `searchSucceeded(result)` | `pending = null`, `result` affiché tel quel | FR-007 |
| `searchRefused(message)` / `searchUnreachable` | `pending = null`, `message` renseigné, `form` conservé, `result` reste `null` | FR-011, US3-3 à US3-8 |
| `foundRoomSubmitted(room)` | ignoré si occupé ou si `room` n'est pas dans `result.rooms` ; `pending = book(room)`, `message = null`, `screen.message = null` → `api.book(room, critères)` | FR-008, SC-003 |
| `foundRoomAccepted(r)` | voir ci-dessous | FR-009, US2-2, US2-3 |
| `foundRoomRefused(message)` / `foundRoomUnreachable` | `pending = null`, `message` renseigné ; `form`, `result` et journée inchangés | FR-011, US3-7 |
| `bookSubmitted`, `cancelRequested`, `cancelConfirmed` (003), `modifyRequested`, `modifyAbandoned`, `modifySubmitted` (004) | ignorés si `search.pending !== null` ; sinon `reduce`. Si une demande part (`screen.pending` passe de `null` à une valeur), `search.message = null` | FR-012 de 003, FR-013 de 003 |
| `bookAccepted`, `cancelAccepted` (003) | `reduce`, puis `search.result = null` ; `form` de recherche conservé | FR-010 |
| `modifyAccepted` (004) | ignoré si aucune modification n'est en cours ; sinon `reduce`, puis `search.result = null` ; `form` de recherche conservé | FR-010 |
| tout autre événement de 003 ou de 004, dont `modifyRefused`, `modifyUnreachable`, `roomSelected` et `dateSelected` | `reduce` seul ; `search` inchangé | FR-006, FR-010 |

`foundRoomAccepted(r)`, en une seule transition :

- `search` : `pending = null`, `result = null`, `message = null`, `bookedNumber = r.number` ;
  heures et participants à `""`, date conservée ;
- `screen` : `room = r.room`, `date = r.date`, `message = { kind: "booked", reservation: r }`,
  `confirmCancel = null` (la ligne visée peut ne plus être affichée), `edit = null` si la salle ou la
  date change (FR-011 de 004), journée redemandée par
  `requestDay(…, true)`, y compris si salle et date sont déjà les bonnes ; **`form` de la journée
  conservé**.

Si la relecture échoue, le comportement de 003 s'applique : la confirmation reste et la zone de la
journée indique que la vue n'a pas pu être mise à jour.

### Invariants

- `result !== null` implique que `form` contient exactement les critères de la recherche affichée :
  toute modification retire le résultat, et rien n'est modifiable pendant une demande. Le rappel des
  critères et la demande de réservation lisent donc `form`.
- `screen.pending` et `search.pending` ne sont jamais non nuls en même temps.
- Le résultat n'est ni filtré, ni trié, ni complété par l'interface (FR-007).
