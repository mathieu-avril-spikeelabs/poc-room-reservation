# Modèle de données (Phase 1) : Réservation de salles de réunion

**Fonctionnalité** : `specs/001-room-booking` | **Date** : 2026-12-15 | **Plan** : [plan.md](./plan.md)

Ce document décrit les entités du domaine, leurs règles de validation et la fonction de
décision. Les noms de types sont indicatifs (identifiants en anglais, autorisés par la
constitution). Le format d'échange JSON est défini dans [contracts/openapi.yaml](./contracts/openapi.yaml).

Toutes les valeurs temporelles sont « murales » (sans fuseau) : elles s'interprètent dans le
fuseau unique du lieu des salles (voir [research.md](./research.md), R5 et R8).

---

## 1. Entités

### Salle (`Room`) — FR-001

| Champ | Type | Règles |
|-------|------|--------|
| `name` | texte | Unique parmi les salles ; comparaison exacte, sensible à la casse. |
| `capacity` | entier non signé | Strictement positif. |

- Ensemble fixé au démarrage (`rooms::default_rooms()` : Atlas 8, Borée 4) ; jamais modifié
  à l'exécution (création, modification et suppression hors périmètre).
- L'unicité des noms et la positivité des capacités sont vérifiées par un test unitaire sur la
  liste prédéfinie. Aucune vérification à l'exécution : la liste est une constante du code.

### Demande de réservation (`BookingRequest`) — FR-002

Représente ce que l'utilisateur soumet, **avant** validation. Les champs sont déjà analysés
(date et heures bien formées) mais pas encore validés métier.

| Champ | Type | Remarque |
|-------|------|----------|
| `room` | texte | Nom de salle demandé, pas forcément existant. |
| `date` | date calendaire | Toujours une date réelle (garantie par l'analyse). |
| `start` | heure (HH:MM) | Pas forcément alignée. |
| `end` | heure (HH:MM) | Pas forcément postérieure à `start`. |
| `participants` | entier signé (`i64`) | Peut être nul ou négatif. Un nombre JSON non entier est signalé par la couche API (voir §3). |

### Réservation (`Reservation`) — FR-008, FR-010, FR-011

Créée uniquement par la fonction de décision ; tous ses invariants sont donc garantis.

| Champ | Type | Invariant |
|-------|------|-----------|
| `room` | texte | Nom d'une salle existante. |
| `date` | date calendaire | — |
| `start` | heure | Minutes ∈ {00, 30}. |
| `end` | heure | Minutes ∈ {00, 30} ; `end > start` (même jour : FR-010 vrai par construction). |
| `participants` | entier non signé (`u32`) | `1 ≤ participants ≤ capacité de la salle`. |

Invariants inter-réservations :

- deux réservations d'une même salle à une même date ne se chevauchent jamais (FR-003) ;
- aucune identité technique (pas d'identifiant) : aucune exigence ne permet de désigner une
  réservation existante (annulation et modification hors périmètre).

Relations : une salle possède zéro ou plusieurs réservations ; une réservation concerne
exactement une salle (référence par nom).

### Motif de refus (`Refusal`) — FR-007

Énumération fermée, dans l'ordre de priorité de FR-007 :

| Priorité | Variante | Données portées | Code API |
|---------:|----------|-----------------|----------|
| 1 | `RoomNotFound` | nom demandé | `ROOM_NOT_FOUND` |
| 2 | `InvalidSlot` | — | `INVALID_SLOT` |
| 3 | `MisalignedTimes` | — | `MISALIGNED_TIMES` |
| 4 | `InvalidParticipants` | — | `INVALID_PARTICIPANTS` |
| 5 | `SlotInPast` | — | `SLOT_IN_PAST` |
| 6 | `CapacityExceeded` | capacité de la salle | `CAPACITY_EXCEEDED` |
| 7 | `SlotAlreadyBooked` | — | `SLOT_ALREADY_BOOKED` |

`CapacityExceeded` porte la capacité pour que le message puisse l'indiquer (US2-4).
`RoomNotFound` porte le nom pour que le message désigne l'élément à corriger (SC-003).
La correspondance variante → code, statut HTTP et message français est faite dans la couche API,
pas dans le domaine.

### Moment de la demande (`now`) — FR-006

Date et heure murales (`NaiveDateTime`), fournies **en paramètre** à la fonction de décision.
Le domaine ne lit jamais l'horloge (exigence de conception n° 2, research.md R9).

---

## 2. Fonctions du domaine (pures, sans effet de bord)

### `validate_booking(request, rooms, existing, now) -> Result<Reservation, Refusal>`

Entrées : la demande, la liste des salles, la tranche des réservations existantes et le moment
de la demande. Sortie : la réservation acceptée **ou** un seul motif. La fonction ne modifie
rien ; l'enregistrement est fait par l'appelant uniquement en cas de `Ok`.

Les règles sont évaluées dans cet ordre ; la première qui échoue détermine le motif :

1. **Salle connue** (FR-005) : il existe une salle dont `name == request.room`, sinon
   `RoomNotFound`.
2. **Créneau valide** (FR-005, FR-010) : `request.end > request.start`, sinon `InvalidSlot`.
   Une fin à `00:00` est donc toujours refusée par cette règle.
3. **Horaires alignés** (FR-011) : les minutes de `start` et de `end` valent 0 ou 30, sinon
   `MisalignedTimes`. Les secondes sont toujours nulles (format `HH:MM`).
4. **Participants valides** (FR-005) : `request.participants ≥ 1`, sinon `InvalidParticipants`.
5. **Pas dans le passé** (FR-006) : `datetime(date, end) > now`, sinon `SlotInPast`.
   Un créneau en cours (début ≤ now < fin) est accepté.
6. **Capacité** (FR-004) : `participants ≤ room.capacity` (limite inclusive), sinon
   `CapacityExceeded { capacity }`.
7. **Disponibilité** (FR-003) : aucune réservation `r` de `existing` telle que
   `r.room == request.room`, `r.date == request.date`, `request.start < r.end` et
   `r.start < request.end`. Sinon `SlotAlreadyBooked`. Des créneaux adjacents ne se
   chevauchent pas.

Si toutes les règles passent : `Ok(Reservation { … })`, avec `participants` converti en `u32`
(la conversion ne peut pas échouer après les règles 4 et 6, la capacité étant un `u32`).

### `reservations_for_day(rooms, existing, room, date) -> Result<Vec<Reservation>, Refusal>`

- Salle inconnue : `Err(RoomNotFound)` (US3-4).
- Sinon : les réservations de `existing` dont `room` et `date` correspondent, triées par `start`
  croissant (FR-009, SC-004). Liste éventuellement vide (US3-2). Le tri est total, car deux
  réservations d'une même salle et d'une même date ne peuvent pas commencer à la même heure
  (invariant de non-chevauchement).

---

## 3. Analyse à la frontière (couche API, avant le domaine) — FR-012

Une demande illisible est rejetée ici, avant le domaine et donc avant tout motif de FR-007
(salle inconnue comprise) ; rien n'est enregistré. Il en va de même du paramètre `date` de la
consultation.

| Entrée JSON | Résultat de l'analyse |
|-------------|-----------------------|
| `date` = chaîne `YYYY-MM-DD` d'une date réelle | `NaiveDate` |
| `date` absente, d'un autre type, mal formée ou inexistante (`2027-02-30`) | `INVALID_REQUEST` (400) |
| `start`/`end` = chaîne `HH:MM` (00–23 : 00–59) | `NaiveTime`, alignée ou non |
| `start`/`end` mal formées (`25:00`, `24:00`, `9:00`, `10:00:00`) | `INVALID_REQUEST` (400) |
| `participants` = nombre entier | `i64` (borné à `i64::MIN..=i64::MAX`) transmis au domaine |
| `participants` = nombre non entier (`2.5`) | `INVALID_PARTICIPANTS` (422), **après** les règles 1 à 3 du domaine pour respecter FR-007 |
| `participants` d'un autre type ou absent | `INVALID_REQUEST` (400) |
| corps non JSON | `INVALID_REQUEST` (400) |

Pour le cas `2.5`, la couche API transmet au domaine une valeur non positive (`0`) : le domaine
renvoie alors `InvalidParticipants` à la bonne priorité, sans que la règle soit dupliquée.
L'ordre de FR-007 est ainsi respecté (une salle inconnue l'emporte toujours).

---

## 4. Cycle de vie

Une réservation n'a qu'un état : **enregistrée**. Elle naît lorsque `validate_booking` renvoie
`Ok` et que la couche API l'ajoute au stockage, sous le même verrou que la lecture des
réservations existantes. Aucune transition ultérieure (annulation et modification hors
périmètre). Une demande refusée ne laisse aucune trace (FR-007).
