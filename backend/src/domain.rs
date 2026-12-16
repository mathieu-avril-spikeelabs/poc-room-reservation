//! Domaine pur de la réservation de salles (specs/001-room-booking, data-model.md).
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
pub fn validate_booking(
    request: &BookingRequest,
    rooms: &[Room],
    existing: &[Reservation],
    now: NaiveDateTime,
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
        room: request.room.clone(),
        date: request.date,
        start: request.start,
        end: request.end,
        participants,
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

#[cfg(test)]
mod tests;
