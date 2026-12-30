# Modèle de données (Phase 1) : Modification d'une réservation

**Fonctionnalité** : `specs/004-modifier-reservation` | **Date** : 2026-12-29 | **Plan** : [plan.md](./plan.md)

Ce document décrit **les évolutions** des modèles de [001](../001-room-booking/data-model.md),
[002](../002-booking-cancellation/data-model.md) et [003](../003-booking-web-ui/data-model.md). Les
noms de types sont indicatifs. Format JSON : [contracts/api-changes.md](./contracts/api-changes.md).

## 1. Domaine (`backend/src/domain.rs`)

### `Reservation` — structure inchangée

| Champ | Après acceptation d'une modification |
|-------|--------------------------------------|
| `number`, `room` | conservés (FR-002) |
| `date`, `start`, `end`, `participants` | valeur indiquée, sinon valeur actuelle (FR-001) |

Les invariants de 001 restent vrais : seule `validate_booking` construit une `Reservation`.

### `ReservationChanges` — nouveau (demande de modification analysée)

| Champ | Type | `None` signifie |
|-------|------|-----------------|
| `date` | `Option<NaiveDate>` | date conservée |
| `start` | `Option<NaiveTime>` | heure de début conservée |
| `end` | `Option<NaiveTime>` | heure de fin conservée |
| `participants` | `Option<i64>` | nombre conservé |

Au moins un champ est renseigné : la couche API le garantit (FR-008). Le domaine n'en dépend pas.

### `ModificationRefusal` — nouveau (FR-007)

| Variante | Motif | HTTP et code |
|----------|-------|--------------|
| `UnknownReservation` | 1. réservation inconnue | `404 RESERVATION_NOT_FOUND` |
| `ReservationEnded` | 2. réservation terminée | `422 RESERVATION_ENDED` |
| `Rule(Refusal)` | 3 à 8, dans l'ordre de `validate_booking` | correspondance existante de `Refusal` |

## 2. Fonction de décision

```text
validate_modification(number, changes, rooms, existing, now)
    -> Ok((position, réservation résultante)) | Err(ModificationRefusal)
```

Fonction pure : rien n'est modifié, l'horloge est un paramètre. Étapes, la première qui échoue
détermine le motif :

1. trouver dans `existing` la réservation de ce numéro, sinon `UnknownReservation` ;
2. sa fin **actuelle** est strictement postérieure à `now`, sinon `ReservationEnded` ;
3. composer la demande résultante : salle actuelle, éléments indiqués, éléments conservés ;
4. appeler `validate_booking` avec cette demande, les réservations de `existing` **sauf** celle de
   ce numéro (FR-004) et le numéro actuel ; un refus devient `Rule(refus)`.

## 3. Couche API (`backend/src/api.rs`)

| Ordre | Contrôle | Échec |
|-------|----------|-------|
| 1 | le corps est un objet JSON | `400`, message générique existant |
| 2 | chaque élément **présent** est lisible (date, début, fin, participants) | `400`, message existant du champ |
| 3 | au moins un des quatre éléments est présent | `400`, « Indiquez au moins un élément à modifier… » |
| 4 | le numéro est en écriture décimale canonique (`parse_number`) | `404 RESERVATION_NOT_FOUND` |
| 5 | `validate_modification`, sous le verrou, `now` lu une fois | statut et code du motif |

Lecture d'un élément : clé absente → `None` ; clé présente → analyse de 001 (`parse_date`,
`parse_time`, `participants_to_i64`) ou erreur. `null` et `""` sont des éléments présents et
illisibles. Les autres clés (dont `room`) sont ignorées, comme à la réservation (plan.md, P4).

En cas d'acceptation : `store.reservations[position] = résultat`, puis `200` avec `ReservationDto`.
`Store` et `last_number` sont inchangés dans tous les autres cas ; `last_number` l'est toujours.

## 4. Front-end : client (`frontend/src/api.ts`)

| Élément | Définition |
|---------|------------|
| `modify(number, payload: BookingPayload)` | `PATCH /api/reservations/{number}`, corps `{date, start, end, participants}` → `ApiResult<Reservation>` |

`BookingPayload`, le classement `ok` / `refused` / `unreachable` et le délai de 10 s sont réutilisés.

## 5. Front-end : état de l'écran (`frontend/src/state.ts`)

### Évolutions de `ScreenState`

| Champ | Évolution |
|-------|-----------|
| `edit` | **nouveau** : `null` \| `{ reservation: Reservation, form: { date, start, end, participants } }` (chaînes) ; `null` à l'ouverture de l'écran |
| `pending` | variante ajoutée `{ action: "modify", number }` |
| `message` | variante ajoutée `{ kind: "modified", reservation }` ; `unreachable` accepte `action: "modify"` ; `refused` reçoit un champ **facultatif** `action?: "modify"`, posé uniquement par un refus de modification |
| `form`, `room`, `date`, `day`, `daySeq`, `confirmCancel` | inchangés |

### Événements ajoutés

| Événement | Condition | Effet sur l'état | → effet | Exigences |
|-----------|-----------|------------------|---------|-----------|
| `modifyRequested(r)` | `pending == null` et `edit == null` | `edit` prérempli avec `r` (participants en texte) ; `message = null` | aucun appel | FR-010, US3-1 |
| `modifyFieldChanged(champ, valeur)` | `edit != null` | met à jour `edit.form[champ]` | — | FR-010 |
| `modifyAbandoned` | `pending == null` | `edit = null` ; `message = null` seulement si le message porte `action: "modify"` | **aucun** appel | FR-011, US3-3 |
| `modifySubmitted` | `pending == null` et `edit != null` | `pending = modify(numéro)` ; `message = null` | `api.modify` | FR-011, FR-014 |
| `modifyAccepted(r)` | `pending.action == "modify"` | `pending = null` ; `edit = null` ; `message = modified(r)` ; journée relue (`afterAction`) ; `room`, `date`, `form` conservés | `listDay` | FR-012, US3-2, US3-5 |
| `modifyRefused(message)` | idem | `pending = null` ; `message = refused(message, action: "modify")` ; `edit` et `day` inchangés | — | FR-013, US3-4 |
| `modifyUnreachable` | idem | `pending = null` ; `message = unreachable(modify)` ; `edit` et `day` inchangés | — | FR-013, US3-6 |

Si la condition n'est pas remplie, l'état est renvoyé inchangé.

### Événements existants modifiés

- `roomSelected`, `dateSelected` : ajoutent `edit = null` (FR-011).
- Tous les autres, y compris `bookAccepted` et `cancelAccepted`, laissent `edit` intact.

### Invariants

- Au plus une modification ouverte ; elle ne se ferme que par `modifyAccepted`, `modifyAbandoned`,
  `roomSelected` ou `dateSelected`.
- Aucun événement de modification ne change `form` (FR-014).
- Tant que `pending != null`, tous les contrôles sont désactivés, ceux de la modification compris.
