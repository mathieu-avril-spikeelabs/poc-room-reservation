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
    numero: u64,
    salle: &str,
    date: NaiveDate,
    debut: NaiveTime,
    fin: NaiveTime,
    participants: u32,
) -> Reservation {
    Reservation {
        number: numero,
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
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Ok(resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5))
    );
}

/// US1-2, FR-004 : participants = capacité (limite inclusive) accepté.
#[test]
fn us1_2_capacite_inclusive() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 8);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Ok(resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 8))
    );
}

/// US1-3, FR-003, cas limite : des créneaux adjacents ne se chevauchent pas.
#[test]
fn us1_3_creneaux_adjacents() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 15), h(11, 0), h(12, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Ok(resa(2, "Atlas", d(2027, 1, 15), h(11, 0), h(12, 0), 5))
    );
}

/// US1-4, FR-003 : même créneau dans une autre salle accepté.
#[test]
fn us1_4_autre_salle_meme_creneau() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Borée", d(2027, 1, 15), h(10, 0), h(11, 0), 3);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Ok(resa(2, "Borée", d(2027, 1, 15), h(10, 0), h(11, 0), 3))
    );
}

/// US1-5, FR-011 : horaires alignés 14:30–16:00 acceptés.
#[test]
fn us1_5_horaires_alignes_14h30_16h00() {
    let demande = req("Atlas", d(2027, 1, 15), h(14, 30), h(16, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Ok(resa(1, "Atlas", d(2027, 1, 15), h(14, 30), h(16, 0), 5))
    );
}

/// US1-6, FR-011, cas limite : durée de 30 minutes exactement acceptée.
#[test]
fn us1_6_duree_minimale_30_min() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Ok(resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5))
    );
}

/// US1-7, FR-006, cas limite : un créneau en cours (début passé, fin à venir) est accepté.
#[test]
fn us1_7_creneau_en_cours_accepte() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5);
    let now = at(d(2027, 1, 15), 10, 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now, 1),
        Ok(resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(10, 30), 5))
    );
}

/// FR-010, cas limite : le dernier créneau de la journée (23:00–23:30) est accepté.
#[test]
fn cl_dernier_creneau_23h30() {
    let demande = req("Atlas", d(2027, 1, 15), h(23, 0), h(23, 30), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Ok(resa(1, "Atlas", d(2027, 1, 15), h(23, 0), h(23, 30), 5))
    );
}

// ---------------------------------------------------------------------------
// User Story 2 : refus des réservations invalides (variante exacte, SC-003)
// ---------------------------------------------------------------------------

/// US2-6, FR-005, FR-007 (priorité 1) : salle inconnue, nom demandé repris dans le motif.
#[test]
fn us2_6_salle_inconnue() {
    let demande = req("Zéphyr", d(2027, 1, 15), h(10, 0), h(11, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::RoomNotFound("Zéphyr".to_string()))
    );
}

/// US2-5, FR-005 : fin antérieure au début.
#[test]
fn us2_5_fin_avant_debut() {
    let demande = req("Atlas", d(2027, 1, 15), h(11, 0), h(10, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::InvalidSlot)
    );
}

/// FR-005, cas limite : début égal à la fin (durée nulle).
#[test]
fn cl_debut_egal_fin() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::InvalidSlot)
    );
}

/// FR-010, cas limite : une fin à 00:00 n'est pas postérieure à 23:00 le même jour.
#[test]
fn cl_fin_a_minuit() {
    let demande = req("Atlas", d(2027, 1, 15), h(23, 0), h(0, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::InvalidSlot)
    );
}

/// US2-7, FR-011 : début non aligné (14:20).
#[test]
fn us2_7_debut_non_aligne() {
    let demande = req("Atlas", d(2027, 1, 15), h(14, 20), h(16, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::MisalignedTimes)
    );
}

/// US2-8, FR-011 : fin non alignée (10:45).
#[test]
fn us2_8_fin_non_alignee() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 45), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::MisalignedTimes)
    );
}

/// FR-005, cas limite : zéro participant.
#[test]
fn cl_participants_nuls() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 0);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::InvalidParticipants)
    );
}

/// FR-005, cas limite : nombre de participants négatif.
#[test]
fn cl_participants_negatifs() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), -3);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::InvalidParticipants)
    );
}

/// US2-10, FR-006 : créneau terminé au moment de la demande.
#[test]
fn us2_10_creneau_passe() {
    let demande = req("Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 5);
    let now = at(d(2027, 1, 15), 10, 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now, 1),
        Err(Refusal::SlotInPast)
    );
}

/// US2-11, FR-006 : fin égale au moment de la demande, le créneau est terminé.
#[test]
fn us2_11_fin_egale_au_moment_de_la_demande() {
    let demande = req("Atlas", d(2027, 1, 15), h(9, 30), h(10, 0), 5);
    let now = at(d(2027, 1, 15), 10, 0);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now, 1),
        Err(Refusal::SlotInPast)
    );
}

/// FR-006, cas limite : un créneau de la veille est dans le passé.
#[test]
fn cl_jour_precedent_dans_le_passe() {
    let demande = req("Atlas", d(2027, 1, 14), h(14, 0), h(15, 0), 5);
    let now = at(d(2027, 1, 15), 10, 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now, 1),
        Err(Refusal::SlotInPast)
    );
}

/// US2-4, FR-004 : 9 participants pour Atlas (capacité 8).
#[test]
fn us2_4_capacite_depassee() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 9);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::CapacityExceeded { capacity: 8 })
    );
}

/// US2-1, FR-003 : chevauchement partiel.
#[test]
fn us2_1_chevauchement_partiel() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 15), h(10, 30), h(11, 30), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Err(Refusal::SlotAlreadyBooked)
    );
}

/// US2-2, FR-003, cas limite : créneau demandé englobant l'existant.
#[test]
fn us2_2_creneau_englobant() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 15), h(9, 0), h(12, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Err(Refusal::SlotAlreadyBooked)
    );
}

/// US2-3, FR-003, cas limite : créneau demandé inclus dans l'existant.
#[test]
fn us2_3_creneau_inclus() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(12, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 15), h(10, 30), h(11, 30), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Err(Refusal::SlotAlreadyBooked)
    );
}

/// FR-003 (garde-fou) : même horaire, même salle, autre date accepté.
#[test]
fn cl_meme_horaire_autre_date() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 16), h(10, 0), h(11, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Ok(resa(2, "Atlas", d(2027, 1, 16), h(10, 0), h(11, 0), 5))
    );
}

/// US2-9, FR-007 (6 > 7) : capacité dépassée signalée avant le chevauchement.
#[test]
fn us2_9_capacite_prioritaire_sur_chevauchement() {
    let existantes = [resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
    let demande = req("Atlas", d(2027, 1, 15), h(10, 30), h(11, 30), 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
        Err(Refusal::CapacityExceeded { capacity: 8 })
    );
}

/// FR-007 (1 > 2), cas limite plusieurs motifs : salle inconnue avant créneau invalide.
#[test]
fn cl_priorite_salle_inconnue_avant_creneau_invalide() {
    let demande = req("Zéphyr", d(2027, 1, 15), h(11, 0), h(10, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::RoomNotFound("Zéphyr".to_string()))
    );
}

/// FR-007 (1 > 3), cas limite plusieurs motifs : salle inconnue avant horaires non alignés.
#[test]
fn cl_priorite_salle_inconnue_avant_non_aligne() {
    let demande = req("Zéphyr", d(2027, 1, 15), h(14, 20), h(16, 0), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::RoomNotFound("Zéphyr".to_string()))
    );
}

/// FR-007 (2 > 3), cas limite plusieurs motifs : créneau invalide avant horaires non alignés.
#[test]
fn cl_priorite_invalide_avant_non_aligne() {
    let demande = req("Atlas", d(2027, 1, 15), h(14, 20), h(14, 20), 5);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::InvalidSlot)
    );
}

/// FR-007 (3 > 4), cas limite plusieurs motifs : horaires non alignés avant participants.
#[test]
fn cl_priorite_non_aligne_avant_participants() {
    let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(10, 45), 0);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now_default(), 1),
        Err(Refusal::MisalignedTimes)
    );
}

/// FR-007 (4 > 5), cas limite plusieurs motifs : participants invalides avant créneau passé.
#[test]
fn cl_priorite_participants_avant_passe() {
    let demande = req("Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 0);
    let now = at(d(2027, 1, 15), 10, 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now, 1),
        Err(Refusal::InvalidParticipants)
    );
}

/// FR-007 (5 > 6), cas limite plusieurs motifs : créneau passé avant capacité dépassée.
#[test]
fn cl_priorite_passe_avant_capacite() {
    let demande = req("Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 9);
    let now = at(d(2027, 1, 15), 10, 12);
    assert_eq!(
        validate_booking(&demande, &rooms(), &[], now, 1),
        Err(Refusal::SlotInPast)
    );
}

// ---------------------------------------------------------------------------
// User Story 3 : consulter les réservations d'une salle pour une journée
// ---------------------------------------------------------------------------

/// US3-1, FR-009, SC-004 : seules les réservations de la date, triées par heure de début.
#[test]
fn us3_1_journee_filtree_et_triee() {
    let existantes = vec![
        resa(1, "Atlas", d(2027, 1, 15), h(14, 0), h(15, 0), 3),
        resa(2, "Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 4),
        resa(3, "Atlas", d(2027, 1, 15), h(11, 0), h(12, 30), 5),
        resa(4, "Atlas", d(2027, 1, 16), h(9, 0), h(10, 0), 2),
    ];
    assert_eq!(
        reservations_for_day(&rooms(), &existantes, "Atlas", d(2027, 1, 15)),
        Ok(vec![
            resa(2, "Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 4),
            resa(3, "Atlas", d(2027, 1, 15), h(11, 0), h(12, 30), 5),
            resa(1, "Atlas", d(2027, 1, 15), h(14, 0), h(15, 0), 3),
        ])
    );
}

/// US3-2, FR-009 : aucune réservation à cette date → liste vide.
#[test]
fn us3_2_journee_vide() {
    let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5)];
    assert_eq!(
        reservations_for_day(&rooms(), &existantes, "Atlas", d(2027, 1, 20)),
        Ok(vec![])
    );
}

/// US3-3, FR-009 : les réservations d'une autre salle sont exclues.
#[test]
fn us3_3_autre_salle_exclue() {
    let existantes = vec![
        resa(1, "Borée", d(2027, 1, 15), h(10, 0), h(11, 0), 3),
        resa(2, "Borée", d(2027, 1, 15), h(14, 0), h(15, 0), 2),
    ];
    assert_eq!(
        reservations_for_day(&rooms(), &existantes, "Atlas", d(2027, 1, 15)),
        Ok(vec![])
    );
}

/// US3-4, FR-009 : consultation d'une salle inconnue → `RoomNotFound`.
#[test]
fn us3_4_consultation_salle_inconnue() {
    assert_eq!(
        reservations_for_day(&rooms(), &[], "Zéphyr", d(2027, 1, 15)),
        Err(Refusal::RoomNotFound("Zéphyr".to_string()))
    );
}

// ---------------------------------------------------------------------------
// specs/002-booking-cancellation : numéro et annulation d'une réservation
// ---------------------------------------------------------------------------

/// Tests de la fonctionnalité 002, regroupés pour ne pas être confondus avec ceux de 001
/// (tasks.md, « Regroupement des tests de 002 »).
mod f002 {
    use super::*;

    // User Story 1 : recevoir et retrouver le numéro de sa réservation

    /// US1-1, FR-001, FR-002 : la réservation acceptée porte le numéro fourni, avec la salle,
    /// la date, les horaires et les participants de la demande.
    #[test]
    fn us1_1_confirmation_porte_le_numero() {
        let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5);
        assert_eq!(
            validate_booking(&demande, &rooms(), &[], now_default(), 1),
            Ok(resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5))
        );
    }

    /// US1-5, FR-002, CL9 : un refus n'indique aucun numéro (`Refusal` n'en porte pas).
    #[test]
    fn us1_5_refus_sans_numero() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 4)];
        let demande = req("Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5);
        assert_eq!(
            validate_booking(&demande, &rooms(), &existantes, now_default(), 2),
            Err(Refusal::SlotAlreadyBooked)
        );
    }

    /// US1-3, FR-003 : la consultation restitue chaque réservation avec son numéro, triée par
    /// heure de début.
    #[test]
    fn us1_3_consultation_avec_numeros() {
        let n1 = resa(1, "Atlas", d(2027, 1, 15), h(14, 0), h(15, 0), 3);
        let n2 = resa(2, "Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 4);
        let existantes = vec![n1.clone(), n2.clone()];
        assert_eq!(
            reservations_for_day(&rooms(), &existantes, "Atlas", d(2027, 1, 15)),
            Ok(vec![n2, n1])
        );
    }

    // User Story 2 : annuler une réservation à partir de son numéro

    /// US2-1, FR-005 : une réservation qui n'a pas commencé est annulable ; sa position dans
    /// les réservations existantes est renvoyée.
    #[test]
    fn us2_1_annulation_avant_le_debut() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5)];
        assert_eq!(
            validate_cancellation(1, &existantes, at(d(2027, 1, 14), 16, 0)),
            Ok(0)
        );
    }

    /// US2-2, CL7 : seule la réservation désignée par son numéro est ciblée, même si une
    /// réservation adjacente existe dans la même salle.
    #[test]
    fn us2_2_annulation_cible_la_seule_reservation_designee() {
        let existantes = vec![
            resa(1, "Atlas", d(2027, 1, 15), h(9, 0), h(10, 0), 4),
            resa(2, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5),
        ];
        assert_eq!(
            validate_cancellation(2, &existantes, at(d(2027, 1, 14), 16, 0)),
            Ok(1)
        );
    }

    /// US2-4, FR-005, CL1 : une réservation en cours est annulable.
    #[test]
    fn us2_4_annulation_en_cours() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5)];
        assert_eq!(
            validate_cancellation(1, &existantes, at(d(2027, 1, 15), 10, 12)),
            Ok(0)
        );
    }

    /// US2-5 : l'annulation d'une réservation d'Atlas ne concerne pas celle de Borée sur le
    /// même créneau.
    #[test]
    fn us2_5_autre_salle_non_concernee() {
        let existantes = vec![
            resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5),
            resa(2, "Borée", d(2027, 1, 15), h(10, 0), h(11, 0), 3),
        ];
        assert_eq!(
            validate_cancellation(1, &existantes, at(d(2027, 1, 14), 16, 0)),
            Ok(0)
        );
    }

    /// CL1, FR-007 (garde-fou, règles de 001, FR-006 de 001) : une fois la réservation en
    /// cours retirée, le créneau entier ou une partie restante est de nouveau réservable.
    #[test]
    fn cl_creneau_en_cours_libere_reservable() {
        let now = at(d(2027, 1, 15), 10, 12);
        for (debut, fin) in [
            (h(10, 0), h(11, 0)),
            (h(10, 0), h(10, 30)),
            (h(10, 30), h(11, 0)),
        ] {
            let demande = req("Atlas", d(2027, 1, 15), debut, fin, 5);
            assert_eq!(
                validate_booking(&demande, &rooms(), &[], now, 1),
                Ok(resa(1, "Atlas", d(2027, 1, 15), debut, fin, 5)),
                "créneau {debut}–{fin}"
            );
        }
    }

    // User Story 3 : refus des annulations impossibles

    /// US3-1, FR-008 règle 1, CL4, CL8 : un numéro qu'aucune réservation ne porte est refusé
    /// en réservation inconnue.
    #[test]
    fn us3_1_numero_inconnu() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5)];
        assert_eq!(
            validate_cancellation(999, &existantes, at(d(2027, 1, 14), 16, 0)),
            Err(CancellationRefusal::UnknownReservation)
        );
    }

    /// US3-3, FR-008 règle 2, CL2 : une réservation terminée ne peut plus être annulée.
    #[test]
    fn us3_3_reservation_terminee() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5)];
        assert_eq!(
            validate_cancellation(1, &existantes, at(d(2027, 1, 15), 11, 20)),
            Err(CancellationRefusal::ReservationEnded)
        );
    }

    /// US3-4, FR-005, CL2 : une fin égale au moment de la demande vaut réservation terminée.
    #[test]
    fn us3_4_fin_egale_au_moment_de_la_demande() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 15), h(10, 0), h(11, 0), 5)];
        assert_eq!(
            validate_cancellation(1, &existantes, at(d(2027, 1, 15), 11, 0)),
            Err(CancellationRefusal::ReservationEnded)
        );
    }

    /// CL2, FR-005 : une réservation d'un jour précédent est terminée, même si son heure de fin
    /// est postérieure à l'heure de la demande.
    #[test]
    fn cl_reservation_d_un_jour_precedent_terminee() {
        let existantes = vec![resa(1, "Atlas", d(2027, 1, 14), h(14, 0), h(15, 0), 5)];
        assert_eq!(
            validate_cancellation(1, &existantes, at(d(2027, 1, 15), 9, 0)),
            Err(CancellationRefusal::ReservationEnded)
        );
    }

    /// CL4, CL8 : sans aucune réservation, tout numéro est inconnu ; la règle 1 ne dépend pas
    /// de `now`.
    #[test]
    fn cl_aucune_reservation_numero_inconnu() {
        assert_eq!(
            validate_cancellation(1, &[], now_default()),
            Err(CancellationRefusal::UnknownReservation)
        );
    }
}

// ---------------------------------------------------------------------------
// specs/004-modifier-reservation : modification d'une réservation
// ---------------------------------------------------------------------------

/// Tests de la fonctionnalité 004 (tasks.md, « Regroupement des tests »). FR, US et SC désignent
/// la spec de 004, CL les cas limites de l'annexe de tasks.md.
mod f004 {
    use super::*;

    /// Jour des réservations de test.
    fn j() -> NaiveDate {
        d(2027, 1, 15)
    }

    /// Lendemain de [`j`].
    fn j1() -> NaiveDate {
        d(2027, 1, 16)
    }

    /// Moment de la demande par défaut : 2027-01-14 16:00.
    fn veille() -> NaiveDateTime {
        at(d(2027, 1, 14), 16, 0)
    }

    /// Réservation n° 1 : Atlas, 10:00–11:00, 5 participants.
    fn n1() -> Reservation {
        resa(1, "Atlas", j(), h(10, 0), h(11, 0), 5)
    }

    /// Réservation n° 2, adjacente à la n° 1 : Atlas, 11:00–12:00.
    fn n2() -> Reservation {
        resa(2, "Atlas", j(), h(11, 0), h(12, 0), 4)
    }

    /// Demande qui n'indique rien ; chaque test renseigne les éléments qu'il change.
    fn rien() -> ReservationChanges {
        ReservationChanges {
            date: None,
            start: None,
            end: None,
            participants: None,
        }
    }

    fn creneau(debut: NaiveTime, fin: NaiveTime) -> ReservationChanges {
        ReservationChanges {
            start: Some(debut),
            end: Some(fin),
            ..rien()
        }
    }

    fn participants(nombre: i64) -> ReservationChanges {
        ReservationChanges {
            participants: Some(nombre),
            ..rien()
        }
    }

    fn date(jour: NaiveDate) -> ReservationChanges {
        ReservationChanges {
            date: Some(jour),
            ..rien()
        }
    }

    /// Décision sur la réservation n° 1.
    fn modifier_n1(
        changements: &ReservationChanges,
        existantes: &[Reservation],
        now: NaiveDateTime,
    ) -> Result<(usize, Reservation), ModificationRefusal> {
        validate_modification(1, changements, &rooms(), existantes, now)
    }

    // User Story 1 : modifications acceptées

    /// US1-1, FR-002 : nouveau créneau, même numéro, même salle, participants conservés ; la
    /// position est celle de la réservation désignée, pas celle de la première.
    #[test]
    fn us1_1_changement_de_creneau() {
        assert_eq!(
            modifier_n1(&creneau(h(14, 0), h(15, 0)), &[n2(), n1()], veille()),
            Ok((1, resa(1, "Atlas", j(), h(14, 0), h(15, 0), 5)))
        );
    }

    /// US1-2, FR-001 : participants seuls, capacité inclusive ; le créneau est conservé.
    #[test]
    fn us1_2_changement_de_participants() {
        assert_eq!(
            modifier_n1(&participants(8), &[n1()], veille()),
            Ok((0, resa(1, "Atlas", j(), h(10, 0), h(11, 0), 8)))
        );
    }

    /// US1-3, FR-004, CL1 : le chevauchement avec son propre ancien créneau ne compte pas, que
    /// le nouveau le chevauche en partie, y soit inclus ou l'englobe.
    #[test]
    fn us1_3_chevauche_son_ancien_creneau() {
        for (debut, fin) in [
            (h(10, 30), h(11, 30)),
            (h(10, 0), h(10, 30)),
            (h(9, 30), h(11, 30)),
        ] {
            assert_eq!(
                modifier_n1(&creneau(debut, fin), &[n1()], veille()),
                Ok((0, resa(1, "Atlas", j(), debut, fin, 5))),
                "créneau {debut}–{fin}"
            );
        }
    }

    /// US1-4, FR-001 : date seule ; les horaires sont conservés.
    #[test]
    fn us1_4_changement_de_date() {
        assert_eq!(
            modifier_n1(&date(j1()), &[n1()], veille()),
            Ok((0, resa(1, "Atlas", j1(), h(10, 0), h(11, 0), 5)))
        );
    }

    /// US1-8, FR-003 : une réservation en cours est modifiable.
    #[test]
    fn us1_8_reservation_en_cours() {
        assert_eq!(
            modifier_n1(&creneau(h(10, 0), h(11, 30)), &[n1()], at(j(), 10, 12)),
            Ok((0, resa(1, "Atlas", j(), h(10, 0), h(11, 30), 5)))
        );
    }

    /// CL10, FR-003 : une réservation en cours peut être déplacée vers un créneau futur.
    #[test]
    fn cl_en_cours_vers_le_futur() {
        assert_eq!(
            modifier_n1(&date(j1()), &[n1()], at(j(), 10, 12)),
            Ok((0, resa(1, "Atlas", j1(), h(10, 0), h(11, 0), 5)))
        );
    }

    /// CL4, FR-004 : des valeurs identiques aux valeurs actuelles sont acceptées.
    #[test]
    fn cl_valeurs_identiques() {
        let memes_valeurs = ReservationChanges {
            date: Some(j()),
            start: Some(h(10, 0)),
            end: Some(h(11, 0)),
            participants: Some(5),
        };
        assert_eq!(
            modifier_n1(&memes_valeurs, &[n1()], veille()),
            Ok((0, n1()))
        );
    }

    /// CL2, CL3, FR-003 : un créneau adjacent à une autre réservation, ou identique à celui
    /// d'une autre salle, est accepté.
    #[test]
    fn cl_adjacent_et_autre_salle() {
        let existantes = [n1(), n2(), resa(3, "Borée", j(), h(14, 0), h(15, 0), 3)];
        for (debut, fin) in [(h(10, 30), h(11, 0)), (h(14, 0), h(15, 0))] {
            assert_eq!(
                modifier_n1(&creneau(debut, fin), &existantes, veille()),
                Ok((0, resa(1, "Atlas", j(), debut, fin, 5))),
                "créneau {debut}–{fin}"
            );
        }
    }

    // User Story 2 : refus par une règle de 001

    /// US2-1, FR-004 : le chevauchement avec une autre réservation de la salle est refusé.
    #[test]
    fn us2_1_chevauche_une_autre_reservation() {
        assert_eq!(
            modifier_n1(&creneau(h(10, 30), h(11, 30)), &[n1(), n2()], veille()),
            Err(ModificationRefusal::Rule(Refusal::SlotAlreadyBooked))
        );
    }

    /// US2-2, FR-003 : capacité de la salle conservée dépassée.
    #[test]
    fn us2_2_capacite_depassee() {
        assert_eq!(
            modifier_n1(&participants(9), &[n1()], veille()),
            Err(ModificationRefusal::Rule(Refusal::CapacityExceeded {
                capacity: 8
            }))
        );
    }

    /// US2-3, FR-003, CL5 : les règles portent sur la réservation résultante ; le début indiqué
    /// égale la fin conservée.
    #[test]
    fn us2_3_debut_seul_creneau_invalide() {
        let debut_seul = ReservationChanges {
            start: Some(h(11, 0)),
            ..rien()
        };
        assert_eq!(
            modifier_n1(&debut_seul, &[n1()], veille()),
            Err(ModificationRefusal::Rule(Refusal::InvalidSlot))
        );
    }

    /// US2-4, FR-003 : horaires non alignés.
    #[test]
    fn us2_4_non_aligne() {
        assert_eq!(
            modifier_n1(&creneau(h(14, 20), h(16, 0)), &[n1()], veille()),
            Err(ModificationRefusal::Rule(Refusal::MisalignedTimes))
        );
    }

    /// US2-5, FR-003 : aucun participant.
    #[test]
    fn us2_5_zero_participant() {
        assert_eq!(
            modifier_n1(&participants(0), &[n1()], veille()),
            Err(ModificationRefusal::Rule(Refusal::InvalidParticipants))
        );
    }

    /// US2-6, FR-003 : la réservation est en cours, mais le nouveau créneau est déjà terminé.
    #[test]
    fn us2_6_creneau_dans_le_passe() {
        assert_eq!(
            modifier_n1(&creneau(h(10, 0), h(10, 30)), &[n1()], at(j(), 10, 40)),
            Err(ModificationRefusal::Rule(Refusal::SlotInPast))
        );
    }

    /// US2-9, FR-007 : capacité dépassée et chevauchement, seul le premier motif est indiqué.
    #[test]
    fn us2_9_priorite_capacite() {
        let changements = ReservationChanges {
            participants: Some(12),
            ..creneau(h(10, 30), h(11, 30))
        };
        assert_eq!(
            modifier_n1(&changements, &[n1(), n2()], veille()),
            Err(ModificationRefusal::Rule(Refusal::CapacityExceeded {
                capacity: 8
            }))
        );
    }

    // User Story 2 : refus propres à la modification

    /// US2-7, FR-007 règle 1 : numéro inconnu. Contrôle : la même demande est acceptée pour le
    /// n° 1, le refus vient donc bien du numéro.
    #[test]
    fn us2_7_reservation_inconnue() {
        let changements = creneau(h(14, 0), h(15, 0));
        assert_eq!(
            validate_modification(99, &changements, &rooms(), &[n1()], veille()),
            Err(ModificationRefusal::UnknownReservation)
        );
        assert_eq!(
            modifier_n1(&changements, &[n1()], veille()),
            Ok((0, resa(1, "Atlas", j(), h(14, 0), h(15, 0), 5)))
        );
    }

    /// US2-8, FR-007 règle 2 : une fin actuelle égale au moment de la demande vaut réservation
    /// terminée, même si le nouveau créneau est futur.
    #[test]
    fn us2_8_reservation_terminee() {
        assert_eq!(
            modifier_n1(&date(j1()), &[n1()], at(j(), 11, 0)),
            Err(ModificationRefusal::ReservationEnded)
        );
    }

    /// CL9, FR-007 : terminée et nouveau créneau invalide, « réservation terminée » prime.
    #[test]
    fn cl_priorite_terminee_avant_invalide() {
        assert_eq!(
            modifier_n1(&creneau(h(15, 0), h(14, 0)), &[n1()], at(j(), 11, 20)),
            Err(ModificationRefusal::ReservationEnded)
        );
    }

    // SC-002 : équivalence avec une nouvelle réservation

    /// SC-002, FR-003, FR-004 : pour chaque combinaison d'éléments indiqués ou absents, la
    /// décision est celle de `validate_booking` sur la réservation résultante, composée ici par
    /// le test, en l'absence de la réservation modifiée. La grille atteint l'acceptation et
    /// chacun des motifs 3 à 8 de FR-007.
    #[test]
    fn sc_002_equivalence_nouvelle_reservation() {
        let now = at(j(), 10, 40);
        let actuelle = n1();
        let lendemain = resa(3, "Atlas", j1(), h(9, 0), h(10, 0), 2);
        let boree = resa(4, "Borée", j(), h(14, 0), h(15, 0), 3);
        let autres = [n2(), lendemain.clone(), boree.clone()];
        let existantes = [n2(), actuelle.clone(), lendemain, boree];

        let dates = [None, Some(d(2027, 1, 14)), Some(j()), Some(j1())];
        let debuts = [
            None,
            Some(h(9, 30)),
            Some(h(10, 20)),
            Some(h(10, 30)),
            Some(h(11, 0)),
            Some(h(14, 0)),
        ];
        let fins = [
            None,
            Some(h(10, 30)),
            Some(h(11, 30)),
            Some(h(14, 45)),
            Some(h(15, 0)),
        ];
        let nombres = [None, Some(-1), Some(0), Some(1), Some(8), Some(9)];

        let mut acceptees = 0;
        let mut motifs = [0; 6];
        for date in dates {
            for start in debuts {
                for end in fins {
                    for participants in nombres {
                        let changements = ReservationChanges {
                            date,
                            start,
                            end,
                            participants,
                        };
                        let equivalente = req(
                            "Atlas",
                            date.unwrap_or(actuelle.date),
                            start.unwrap_or(actuelle.start),
                            end.unwrap_or(actuelle.end),
                            participants.unwrap_or(i64::from(actuelle.participants)),
                        );
                        let attendu = validate_booking(&equivalente, &rooms(), &autres, now, 1);
                        match &attendu {
                            Ok(_) => acceptees += 1,
                            Err(Refusal::InvalidSlot) => motifs[0] += 1,
                            Err(Refusal::MisalignedTimes) => motifs[1] += 1,
                            Err(Refusal::InvalidParticipants) => motifs[2] += 1,
                            Err(Refusal::SlotInPast) => motifs[3] += 1,
                            Err(Refusal::CapacityExceeded { .. }) => motifs[4] += 1,
                            Err(Refusal::SlotAlreadyBooked) => motifs[5] += 1,
                            Err(Refusal::RoomNotFound(salle)) => {
                                unreachable!("la salle est conservée : {salle}")
                            }
                        }
                        assert_eq!(
                            modifier_n1(&changements, &existantes, now),
                            attendu
                                .map(|reservation| (1, reservation))
                                .map_err(ModificationRefusal::Rule),
                            "{changements:?}"
                        );
                    }
                }
            }
        }
        assert!(acceptees > 0, "aucune acceptation dans la grille");
        assert!(
            motifs.iter().all(|&n| n > 0),
            "motif 3 à 8 absent de la grille : {motifs:?}"
        );
    }
}
