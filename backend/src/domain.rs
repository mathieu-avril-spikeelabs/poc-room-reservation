//! Domaine pur de la réservation de salles (specs/001-room-booking, data-model.md), de
//! l'annulation par numéro de réservation (specs/002-booking-cancellation, data-model.md), de la
//! modification par numéro (specs/004-modifier-reservation, data-model.md) et de la recherche
//! d'une salle libre (specs/005-trouver-salle-libre, data-model.md).
//!
//! Aucune dépendance HTTP ni lecture d'horloge : le moment de la demande est fourni en
//! paramètre (research.md R9, R13).

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};

/// Salle de réunion prédéfinie (FR-001, data-model.md §1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// Nom unique ; comparaison exacte, sensible à la casse.
    pub name: String,
    /// Capacité strictement positive.
    pub capacity: u32,
}

/// Demande de réservation analysée mais pas encore validée (FR-002, data-model.md §1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookingRequest {
    /// Nom de salle demandé, pas forcément existant.
    pub room: String,
    pub date: NaiveDate,
    /// Pas forcément alignée.
    pub start: NaiveTime,
    /// Pas forcément postérieure à `start`.
    pub end: NaiveTime,
    /// Peut être nul ou négatif.
    pub participants: i64,
}

/// Réservation enregistrée (FR-008, FR-010, FR-011, data-model.md §1).
///
/// Seule [`validate_booking`] la construit : ses invariants (salle existante, horaires
/// alignés sur 00 ou 30, `end > start`, `1 ≤ participants ≤ capacité`, aucun chevauchement
/// dans une même salle à une même date) sont donc garantis par la fonction de décision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reservation {
    /// Numéro de réservation (specs/002-booking-cancellation, FR-001, data-model.md
    /// `Reservation.number`) : unique toutes salles confondues, fixé à l'acceptation et jamais
    /// modifié ni réattribué.
    pub number: u64,
    pub room: String,
    pub date: NaiveDate,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub participants: u32,
}

/// Motif de refus d'une demande lisible (FR-007, SC-003).
///
/// Les variantes sont déclarées dans l'ordre de priorité de FR-007 ; seule la première règle
/// enfreinte est signalée :
///
/// 1. `RoomNotFound` — salle inconnue ;
/// 2. `InvalidSlot` — fin non postérieure au début ;
/// 3. `MisalignedTimes` — début ou fin hors des minutes 00 et 30 ;
/// 4. `InvalidParticipants` — nombre de participants non strictement positif ;
/// 5. `SlotInPast` — créneau terminé au moment de la demande ;
/// 6. `CapacityExceeded` — capacité de la salle dépassée ;
/// 7. `SlotAlreadyBooked` — chevauchement avec une réservation existante.
///
/// La demande illisible (FR-012) n'est **pas** une variante : elle est rejetée par la couche
/// API avant tout appel au domaine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    RoomNotFound(String),
    InvalidSlot,
    MisalignedTimes,
    InvalidParticipants,
    SlotInPast,
    CapacityExceeded { capacity: u32 },
    SlotAlreadyBooked,
}

/// Décide d'une demande de réservation (FR-007, data-model.md §2).
///
/// Fonction pure : renvoie la réservation acceptée ou un seul motif, sans rien modifier ;
/// l'appelant enregistre la réservation uniquement en cas de `Ok`. Règles évaluées dans
/// l'ordre, la première qui échoue détermine le motif :
///
/// 1. salle connue ;
/// 2. créneau valide (`end > start`) ;
/// 3. horaires alignés (minutes 0 ou 30) ;
/// 4. participants ≥ 1 ;
/// 5. fin du créneau postérieure à `now` ;
/// 6. participants ≤ capacité ;
/// 7. aucun chevauchement dans la même salle à la même date.
///
/// `number` est le numéro à attribuer si la demande est acceptée ; il est recopié tel quel dans
/// la réservation renvoyée. Un refus ne porte aucun numéro (specs/002-booking-cancellation,
/// FR-001, FR-002, data-model.md §2).
pub fn validate_booking(
    request: &BookingRequest,
    rooms: &[Room],
    existing: &[Reservation],
    now: NaiveDateTime,
    number: u64,
) -> Result<Reservation, Refusal> {
    // 1. Salle connue (comparaison exacte, sensible à la casse).
    let Some(room) = rooms.iter().find(|r| r.name == request.room) else {
        return Err(Refusal::RoomNotFound(request.room.clone()));
    };

    // 2. Créneau valide : fin strictement postérieure au début, le même jour (FR-010).
    if request.end <= request.start {
        return Err(Refusal::InvalidSlot);
    }

    // 3. Horaires alignés sur une tranche de 30 minutes (FR-011).
    let aligned = |t: NaiveTime| t.second() == 0 && matches!(t.minute(), 0 | 30);
    if !aligned(request.start) || !aligned(request.end) {
        return Err(Refusal::MisalignedTimes);
    }

    // 4. Participants strictement positifs (FR-005).
    if request.participants < 1 {
        return Err(Refusal::InvalidParticipants);
    }

    // 5. Créneau non terminé au moment de la demande ; un créneau en cours est accepté (FR-006).
    if request.date.and_time(request.end) <= now {
        return Err(Refusal::SlotInPast);
    }

    // 6. Capacité de la salle, limite inclusive (FR-004). Après la règle 4, `participants` est
    // positif : un échec de conversion en `u32` signifie qu'il dépasse toute capacité.
    let participants = match u32::try_from(request.participants) {
        Ok(n) if n <= room.capacity => n,
        _ => {
            return Err(Refusal::CapacityExceeded {
                capacity: room.capacity,
            });
        }
    };

    // 7. Aucun chevauchement dans la même salle à la même date (FR-003) ; inégalités strictes,
    // des créneaux adjacents ne se chevauchent donc pas.
    let overlaps = existing.iter().any(|r| {
        r.room == request.room
            && r.date == request.date
            && request.start < r.end
            && r.start < request.end
    });
    if overlaps {
        return Err(Refusal::SlotAlreadyBooked);
    }

    Ok(Reservation {
        number,
        room: request.room.clone(),
        date: request.date,
        start: request.start,
        end: request.end,
        participants,
    })
}

/// Critères d'une recherche de salle libre, lisibles mais pas encore validés
/// (specs/005-trouver-salle-libre, FR-001, data-model.md `RoomSearch`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSearch {
    pub date: NaiveDate,
    /// Pas forcément alignée.
    pub start: NaiveTime,
    /// Pas forcément postérieure à `start`.
    pub end: NaiveTime,
    /// Peut être nul ou négatif.
    pub participants: i64,
}

/// Résultat d'une recherche recevable (specs/005-trouver-salle-libre, FR-002, FR-003, FR-005,
/// data-model.md `RoomSearchOutcome`). L'absence de salle n'est pas un refus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoomSearchOutcome {
    /// Au moins une salle, par capacité croissante.
    Available(Vec<Room>),
    /// Aucune capacité suffisante ; l'emporte sur `AllLargeEnoughBooked`.
    NoRoomLargeEnough { largest_capacity: u32 },
    /// Des salles suffisent, toutes prises sur tout ou partie du créneau.
    AllLargeEnoughBooked,
}

/// Cherche les salles libres et assez grandes (specs/005-trouver-salle-libre, FR-002 à FR-005,
/// data-model.md §1, research.md S2).
///
/// Fonction pure. Une salle est proposée si et seulement si [`validate_booking`] accepterait la
/// même demande : la règle de réservation est appelée salle par salle, jamais recopiée. Les
/// refus possibles sont, dans l'ordre de FR-004, `InvalidSlot`, `MisalignedTimes`,
/// `InvalidParticipants` et `SlotInPast` ; ils ne dépendent pas de la salle, la première suffit
/// donc à les produire.
pub fn find_available_rooms(
    search: &RoomSearch,
    rooms: &[Room],
    existing: &[Reservation],
    now: NaiveDateTime,
) -> Result<RoomSearchOutcome, Refusal> {
    let mut available = Vec::new();
    let mut any_booked = false;
    for room in rooms {
        let request = BookingRequest {
            room: room.name.clone(),
            date: search.date,
            start: search.start,
            end: search.end,
            participants: search.participants,
        };
        // Le numéro est sans effet : la réservation renvoyée n'est pas enregistrée (FR-001).
        match validate_booking(&request, rooms, existing, now, 0) {
            Ok(_) => available.push(room.clone()),
            Err(Refusal::CapacityExceeded { .. }) => {}
            Err(Refusal::SlotAlreadyBooked) => any_booked = true,
            Err(refusal) => return Err(refusal),
        }
    }

    if !available.is_empty() {
        // Tri stable : à capacité égale, l'ordre de la liste des salles est conservé (FR-003).
        available.sort_by_key(|r| r.capacity);
        return Ok(RoomSearchOutcome::Available(available));
    }
    // La capacité est évaluée avant le chevauchement : une salle comptée comme prise est donc
    // assez grande (FR-005).
    if any_booked {
        return Ok(RoomSearchOutcome::AllLargeEnoughBooked);
    }
    Ok(RoomSearchOutcome::NoRoomLargeEnough {
        largest_capacity: rooms.iter().map(|r| r.capacity).max().unwrap_or(0),
    })
}

/// Réservations d'une salle à une date, triées par heure de début (FR-009, data-model.md §2).
///
/// Salle inconnue : `Err(RoomNotFound)`.
pub fn reservations_for_day(
    rooms: &[Room],
    existing: &[Reservation],
    room: &str,
    date: NaiveDate,
) -> Result<Vec<Reservation>, Refusal> {
    if !rooms.iter().any(|r| r.name == room) {
        return Err(Refusal::RoomNotFound(room.to_string()));
    }
    let mut day: Vec<Reservation> = existing
        .iter()
        .filter(|r| r.room == room && r.date == date)
        .cloned()
        .collect();
    day.sort_by_key(|r| r.start);
    Ok(day)
}

/// Motif de refus d'une demande d'annulation (specs/002-booking-cancellation, FR-008,
/// data-model.md `CancellationRefusal`, research.md N3).
///
/// Énumération distincte de [`Refusal`] ; les variantes sont déclarées dans l'ordre de priorité
/// de FR-008 et seule la première règle enfreinte est signalée :
///
/// 1. `UnknownReservation` — aucune réservation de ce numéro (jamais attribué, mal recopié ou
///    déjà annulé) ; ne porte pas le numéro, pour ne pas révéler s'il a existé ;
/// 2. `ReservationEnded` — réservation terminée au moment de la demande.
///
/// La demande sans numéro (FR-009) n'est **pas** une variante : elle est rejetée par la couche
/// API avant tout appel au domaine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancellationRefusal {
    UnknownReservation,
    ReservationEnded,
}

/// Décide d'une demande d'annulation (specs/002-booking-cancellation, FR-005, FR-008,
/// data-model.md §2).
///
/// Fonction pure : renvoie la position dans `existing` de la réservation à supprimer, ou un
/// seul motif, sans rien modifier. Règles évaluées dans l'ordre :
///
/// 1. une réservation de `existing` porte le numéro `number` ;
/// 2. sa fin est postérieure à `now` (une réservation en cours est annulable).
pub fn validate_cancellation(
    number: u64,
    existing: &[Reservation],
    now: NaiveDateTime,
) -> Result<usize, CancellationRefusal> {
    // 1. Réservation désignée par son numéro, unique toutes salles confondues (FR-004,
    // data-model.md `Reservation.number`).
    let Some(position) = existing.iter().position(|r| r.number == number) else {
        return Err(CancellationRefusal::UnknownReservation);
    };

    // 2. Réservation non terminée, évaluée seulement après la règle 1 ; une fin égale au moment
    // de la demande vaut réservation terminée (FR-005, FR-008).
    let reservation = &existing[position];
    if reservation.date.and_time(reservation.end) <= now {
        return Err(CancellationRefusal::ReservationEnded);
    }
    Ok(position)
}

/// Demande de modification analysée (specs/004-modifier-reservation, FR-001, data-model.md
/// `ReservationChanges`) : `None` signifie que la valeur actuelle est conservée.
///
/// La salle n'y figure pas : elle n'est pas modifiable (FR-002 de 004). Au moins un champ est
/// renseigné ; la couche API le garantit (FR-008 de 004), le domaine n'en dépend pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationChanges {
    pub date: Option<NaiveDate>,
    /// Pas forcément alignée.
    pub start: Option<NaiveTime>,
    /// Pas forcément postérieure au début résultant.
    pub end: Option<NaiveTime>,
    /// Peut être nul ou négatif.
    pub participants: Option<i64>,
}

/// Motif de refus d'une demande de modification lisible (specs/004-modifier-reservation,
/// FR-007, data-model.md `ModificationRefusal`, research.md M3).
///
/// Les variantes sont déclarées dans l'ordre de priorité de FR-007 de 004 ; seule la première
/// règle enfreinte est signalée :
///
/// 1. `UnknownReservation` — aucune réservation existante ne porte ce numéro ;
/// 2. `ReservationEnded` — fin actuelle égale ou antérieure au moment de la demande ;
/// 3. `Rule` — motifs 3 à 8 : la réservation résultante enfreint une règle de 001, dans
///    l'ordre de [`validate_booking`].
///
/// La demande illisible (FR-008 de 004) n'est **pas** une variante : elle est rejetée par la
/// couche API avant tout appel au domaine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModificationRefusal {
    UnknownReservation,
    ReservationEnded,
    Rule(Refusal),
}

/// Décide d'une demande de modification (specs/004-modifier-reservation, FR-001 à FR-004, FR-007,
/// SC-002, data-model.md §2, research.md M2).
///
/// Fonction pure : renvoie la position dans `existing` de la réservation à remplacer et la
/// réservation résultante, ou un seul motif, sans rien modifier. Étapes, la première qui échoue
/// détermine le motif :
///
/// 1. une réservation de `existing` porte le numéro `number` ;
/// 2. sa fin **actuelle** est postérieure à `now` (une réservation en cours est modifiable) ;
/// 3. la demande résultante est composée : salle actuelle, éléments indiqués, sinon conservés ;
/// 4. [`validate_booking`] l'accepte face aux **autres** réservations.
pub fn validate_modification(
    number: u64,
    changes: &ReservationChanges,
    rooms: &[Room],
    existing: &[Reservation],
    now: NaiveDateTime,
) -> Result<(usize, Reservation), ModificationRefusal> {
    // 1. Réservation désignée par son numéro (FR-007 de 004, motif 1).
    let Some(position) = existing.iter().position(|r| r.number == number) else {
        return Err(ModificationRefusal::UnknownReservation);
    };

    // 2. Réservation non terminée ; une fin égale au moment de la demande vaut réservation
    // terminée (FR-003 de 004, FR-007 de 004, motif 2).
    let current = &existing[position];
    if current.date.and_time(current.end) <= now {
        return Err(ModificationRefusal::ReservationEnded);
    }

    // 3. Réservation résultante : la salle n'est jamais modifiée (FR-001 et FR-002 de 004).
    let request = BookingRequest {
        room: current.room.clone(),
        date: changes.date.unwrap_or(current.date),
        start: changes.start.unwrap_or(current.start),
        end: changes.end.unwrap_or(current.end),
        participants: changes
            .participants
            .unwrap_or(i64::from(current.participants)),
    };

    // 4. Règles d'une nouvelle réservation, sans tenir compte de la réservation modifiée
    // (FR-003 et FR-004 de 004, SC-002) ; le numéro actuel est conservé (FR-002 de 004).
    let others: Vec<Reservation> = existing
        .iter()
        .filter(|r| r.number != number)
        .cloned()
        .collect();
    validate_booking(&request, rooms, &others, now, number)
        .map(|reservation| (position, reservation))
        .map_err(ModificationRefusal::Rule)
}

#[cfg(test)]
mod tests;
