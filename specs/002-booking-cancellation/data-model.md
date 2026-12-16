# Modèle de données (Phase 1) : Annulation d'une réservation

**Fonctionnalité** : `specs/002-booking-cancellation` | **Date** : 2026-12-16 | **Plan** : [plan.md](./plan.md)

Ce document décrit **les évolutions** du modèle de la fonctionnalité 001
([data-model.md de 001](../001-room-booking/data-model.md)) ; tout ce qui n'est pas mentionné ici
est inchangé (salles, demande de réservation, motifs de refus FR-007 de 001, analyse des formats).
Les noms de types sont indicatifs (identifiants en anglais). Le format JSON est défini dans
[contracts/openapi.yaml](./contracts/openapi.yaml).

Les valeurs temporelles restent « murales », dans le fuseau unique du lieu des salles.

---

## 1. Entités

### Numéro de réservation — FR-001

| Propriété | Valeur |
|-----------|--------|
| Type | entier non signé `u64` (pas de type dédié : YAGNI) |
| Domaine | `≥ 1` |
| Attribution | à l'acceptation d'une réservation, valeur `last_number + 1` (research.md N1, N2) |
| Unicité | toutes salles confondues, y compris réservations annulées depuis : le compteur ne décroît jamais |
| Réattribution | jamais |
| Écriture | JSON : nombre entier ; URL : écriture décimale canonique (sans zéro initial ni signe) |
| Durée de validité | celle du stockage en mémoire de 001 : le compteur repart de `1` au redémarrage du serveur, en même temps que les réservations disparaissent (hypothèse de la spec) |

### Réservation (`Reservation`) — enrichie (FR-001 à FR-003)

| Champ | Type | Invariant |
|-------|------|-----------|
| `number` | `u64` | **Nouveau.** Unique ; fixé à la création, jamais modifié. |
| `room`, `date`, `start`, `end`, `participants` | inchangés | Invariants de 001 inchangés. |

Invariants inter-réservations : ceux de 001 (pas de chevauchement dans une salle à une date), plus
**deux réservations du stockage n'ont jamais le même numéro**, et tout numéro présent est
`≤ last_number`.

L'invariant de 001 « aucune identité technique » est levé : le numéro est désormais l'identité
d'une réservation.

### Motif de refus d'annulation (`CancellationRefusal`) — FR-008

Énumération fermée, distincte de `Refusal` (research.md N3), dans l'ordre de priorité de FR-008 :

| Priorité | Variante | Données portées | Code API |
|---------:|----------|-----------------|----------|
| 1 | `UnknownReservation` | — | `RESERVATION_NOT_FOUND` |
| 2 | `ReservationEnded` | — | `RESERVATION_ENDED` |

`UnknownReservation` ne porte pas le numéro et son message est identique quelle que soit la cause
(jamais attribué, mal recopié, déjà annulé) : le système ne révèle pas si le numéro a existé.

La demande sans numéro (FR-009) n'est pas une variante : elle est rejetée par la couche API
(`INVALID_REQUEST`) avant tout appel au domaine.

### Stockage (`Store`, couche API) — research.md N2

| Champ | Type | Rôle |
|-------|------|------|
| `reservations` | `Vec<Reservation>` | Réservations existantes (non annulées). |
| `last_number` | `u64` | Dernier numéro attribué ; `0` au démarrage. |

Porté par `AppState.store: Mutex<Store>` (remplace `AppState.reservations` de 001). Toute
opération (réserver, consulter, annuler) est faite sous ce verrou unique.

---

## 2. Fonctions du domaine (pures, sans effet de bord)

### `validate_booking(request, rooms, existing, now, number) -> Result<Reservation, Refusal>` — modifiée

- Nouveau paramètre `number: u64` : le numéro à attribuer si la demande est acceptée.
- Les sept règles de 001 et leur ordre (FR-007 de 001) sont **inchangés**.
- En cas d'acceptation : `Ok(Reservation { number, … })`. En cas de refus : `Err(Refusal)`, qui ne
  porte aucun numéro (FR-002 : aucun numéro sur un refus).
- Les réservations annulées ayant été retirées de `existing`, elles ne comptent plus dans la règle
  7 (chevauchement) : FR-007 de 002 est satisfait sans règle supplémentaire.

### `reservations_for_day(rooms, existing, room, date)` — inchangée

Sa sortie inclut désormais le numéro de chaque réservation, puisque celui-ci fait partie de
`Reservation` (FR-003). Filtrage, tri et motif `RoomNotFound` inchangés.

### `validate_cancellation(number, existing, now) -> Result<usize, CancellationRefusal>` — nouvelle

Entrées : le numéro demandé, la tranche des réservations existantes et le moment de la demande.
Sortie : la position dans `existing` de la réservation à supprimer, **ou** un seul motif. Ne
modifie rien.

Règles évaluées dans cet ordre (FR-005, FR-008) :

1. **Réservation existante** : il existe une réservation `r` de `existing` avec
   `r.number == number`, sinon `UnknownReservation`.
2. **Non terminée** : `datetime(r.date, r.end) > now`, sinon `ReservationEnded`. Une fin égale au
   moment de la demande est considérée comme passée (US3-4) ; une réservation en cours
   (`début ≤ now < fin`) est annulable (US2-4).

Si les deux règles passent : `Ok(position)`.

---

## 3. Analyse à la frontière (couche API) — FR-009

| Requête | Résultat |
|---------|----------|
| `DELETE /reservations` ou `DELETE /reservations/` (numéro absent ou vide) | `400 INVALID_REQUEST`, avant le domaine ; rien n'est modifié |
| `DELETE /reservations/{segment}`, `segment` = écriture décimale canonique d'un `u64` (`1`, `42`) | numéro transmis à `validate_cancellation` |
| `segment` non canonique ou hors `u64` (`abc`, `0`, `007`, `+7`, `-1`, `1.5`, `%207`, `99999999999999999999`) | `404 RESERVATION_NOT_FOUND` directement : aucun numéro attribué n'a cette écriture (cas limite « mal recopié ») |

Note : `0` est une écriture canonique mais aucun numéro `0` n'est jamais attribué ; il aboutit au
même résultat qu'il soit traité par l'API ou par le domaine.

---

## 4. Cycle de vie d'une réservation

```text
              POST accepté                     DELETE accepté
(inexistante) ───────────────► Enregistrée ───────────────────► (supprimée)
              numéro = last+1                  retirée du stockage ;
              last_number ← numéro             son numéro n'est plus
                                               jamais attribué
```

- **Enregistrée** : visible dans la consultation, prise en compte dans les chevauchements.
- **Supprimée** : n'existe plus nulle part (pas d'historique, hypothèse de la spec) ; son numéro
  donne `RESERVATION_NOT_FOUND`. Le créneau est immédiatement réservable (FR-007), y compris
  partiellement et y compris s'il est en cours (cas limite à 10:12).
- Une réservation **terminée** reste enregistrée et visible ; elle ne peut plus être supprimée
  (`RESERVATION_ENDED`).
- Une demande refusée (réservation ou annulation) ne modifie ni les réservations ni
  `last_number`.
