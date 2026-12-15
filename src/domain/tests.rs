//! Tests unitaires du domaine (plan.md, « Tests unitaires du domaine »).
//!
//! Jeu de données de base : Atlas (8) et Borée (4) ; moment de la demande par défaut
//! 2027-01-01 08:00, avant tous les créneaux testés.

use super::*;

fn rooms() -> Vec<Room> {
    vec![
        Room {
            name: "Atlas".to_string(),
            capacity: 8,
        },
        Room {
            name: "Borée".to_string(),
            capacity: 4,
        },
    ]
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).expect("date de test valide")
}

fn h(hh: u32, mm: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hh, mm, 0).expect("heure de test valide")
}

fn req(
    salle: &str,
    date: NaiveDate,
    debut: NaiveTime,
    fin: NaiveTime,
    participants: i64,
) -> BookingRequest {
    BookingRequest {
        room: salle.to_string(),
        date,
        start: debut,
        end: fin,
        participants,
    }
}

fn resa(
    salle: &str,
    date: NaiveDate,
    debut: NaiveTime,
    fin: NaiveTime,
    participants: u32,
) -> Reservation {
    Reservation {
        room: salle.to_string(),
        date,
        start: debut,
        end: fin,
        participants,
    }
}

fn now_default() -> NaiveDateTime {
    at(d(2027, 1, 1), 8, 0)
}

fn at(date: NaiveDate, hh: u32, mm: u32) -> NaiveDateTime {
    date.and_time(h(hh, mm))
}
