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

// ---------------------------------------------------------------------------
// User Story 1 : réserver une salle sur un créneau libre
// ---------------------------------------------------------------------------

/// US1-1, FR-002, FR-008 : créneau libre accepté, champs repris à l'identique.
#[test]
fn us1_1_creneau_libre_accepte() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default()),
        Ok(resa("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5))
    );
}

/// US1-2, FR-004 : participants = capacité (limite inclusive) accepté.
#[test]
fn us1_2_capacite_inclusive() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 8);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default()),
        Ok(resa("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 8))
    );
}

/// US1-3, FR-003, cas limite : des créneaux adjacents ne se chevauchent pas.
#[test]
fn us1_3_creneaux_adjacents() {
    let existantes = [resa("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 15), h(11, 0), h(12, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default()),
        Ok(resa("Atlas", d(2027, 1, 15), h(11, 0), h(12, 0), 5))
    );
}

/// US1-4, FR-003 : même créneau dans une autre salle accepté.
#[test]
fn us1_4_autre_salle_meme_creneau() {
    let existantes = [resa("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Borée", d(2027, 1, 15), h(10, 0), h(11, 0), 3);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default()),
        Ok(resa("Borée", d(2027, 1, 15), h(10, 0), h(11, 0), 3))
    );
}

/// US1-5, FR-011 : horaires alignés 14:30–16:00 acceptés.
#[test]
fn us1_5_horaires_alignes_14h30_16h00() {
    let demande = req("Atlas", d(2027, 1, 15), h(14, 30), h(16, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default()),
        Ok(resa("Atlas", d(2027, 1, 15), h(14, 30), h(16, 0), 5))
    );
}

/// US1-6, FR-011, cas limite : durée de 30 minutes exactement acceptée.
#[test]
fn us1_6_duree_minimale_30_min() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default()),
        Ok(resa("Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5))
    );
}

/// US1-7, FR-006, cas limite : un créneau en cours (début passé, fin à venir) est accepté.
#[test]
fn us1_7_creneau_en_cours_accepte() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5);
    let now = at(d(2027, 1, 15), 10, 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now),
        Ok(resa("Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5))
    );
}

/// FR-010, cas limite : le dernier créneau de la journée (23:00–23:30) est accepté.
#[test]
fn cl_dernier_creneau_23h30() {
    let demande = req("Atlas", d(2027, 1, 15), h(23, 0), h(23, 30), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default()),
        Ok(resa("Atlas", d(2027, 1, 15), h(23, 0), h(23, 30), 5))
    );
}
