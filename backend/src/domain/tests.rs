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
// Fonctionnalité 005 : trouver une salle libre (specs/005-trouver-salle-libre)
// ---------------------------------------------------------------------------

/// Tests de `find_available_rooms`. Sans autre précision, les références FR, US, CL et SC
/// désignent la spec 005 et l'annexe de son `tasks.md`.
mod f005 {
    use super::*;

    fn jour() -> NaiveDate {
        d(2027, 1, 15)
    }

    fn recherche(debut: NaiveTime, fin: NaiveTime, participants: i64) -> RoomSearch {
        RoomSearch {
            date: jour(),
            start: debut,
            end: fin,
            participants,
        }
    }

    /// Recherche parmi Atlas (8) puis Borée (4), à l'horloge par défaut.
    fn chercher(
        recherche: &RoomSearch,
        existantes: &[Reservation],
    ) -> Result<RoomSearchOutcome, Refusal> {
        find_available_rooms(recherche, &rooms(), existantes, now_default())
    }

    /// Résultat attendu : les salles prédéfinies de ces noms, dans cet ordre.
    fn proposees(noms: &[&str]) -> Result<RoomSearchOutcome, Refusal> {
        let salles = noms
            .iter()
            .map(|nom| {
                rooms()
                    .into_iter()
                    .find(|r| r.name == *nom)
                    .expect("salle de test connue")
            })
            .collect();
        Ok(RoomSearchOutcome::Available(salles))
    }

    /// Borée prise le 2027-01-15 de 10:00 à 11:00.
    fn boree_prise() -> Vec<Reservation> {
        vec![resa(1, "Borée", jour(), h(10, 0), h(11, 0), 3)]
    }

    /// US1-1, US1-2, US1-3, FR-002, FR-003 : salles assez grandes (limite inclusive), la plus
    /// petite en premier.
    #[test]
    fn us1_1_a_us1_3_salles_assez_grandes() {
        for (participants, noms) in [
            (3, &["Borée", "Atlas"][..]),
            (5, &["Atlas"][..]),
            (4, &["Borée", "Atlas"][..]),
            (8, &["Atlas"][..]),
        ] {
            assert_eq!(
                chercher(&recherche(h(10, 0), h(11, 0), participants), &[]),
                proposees(noms),
                "{participants} participants"
            );
        }
    }

    /// US1-4, CL1, FR-002 : un chevauchement partiel, englobant ou inclus écarte la salle.
    #[test]
    fn us1_4_cl1_salle_prise_sur_une_partie_du_creneau() {
        for (debut, fin) in [
            (h(10, 30), h(11, 30)),
            (h(9, 30), h(11, 30)),
            (h(10, 0), h(10, 30)),
        ] {
            assert_eq!(
                chercher(&recherche(debut, fin, 3), &boree_prise()),
                proposees(&["Atlas"]),
                "{debut}–{fin}"
            );
        }
    }

    /// US1-5, FR-002 : des créneaux adjacents ne se chevauchent pas.
    #[test]
    fn us1_5_creneaux_adjacents() {
        for (debut, fin) in [(h(11, 0), h(12, 0)), (h(9, 0), h(10, 0))] {
            assert_eq!(
                chercher(&recherche(debut, fin, 3), &boree_prise()),
                proposees(&["Borée", "Atlas"]),
                "{debut}–{fin}"
            );
        }
    }

    /// CL2, FR-002 : une réservation à une autre date ne compte pas, et celle d'une salle
    /// n'écarte pas l'autre.
    #[test]
    fn cl2_autre_date_ou_autre_salle_sans_effet() {
        let demande = recherche(h(10, 0), h(11, 0), 3);
        let autre_date = [
            resa(1, "Borée", d(2027, 1, 14), h(10, 0), h(11, 0), 3),
            resa(2, "Atlas", d(2027, 1, 16), h(10, 0), h(11, 0), 3),
        ];
        assert_eq!(
            chercher(&demande, &autre_date),
            proposees(&["Borée", "Atlas"])
        );
        let autre_salle = [resa(1, "Atlas", jour(), h(10, 0), h(11, 0), 3)];
        assert_eq!(chercher(&demande, &autre_salle), proposees(&["Borée"]));
    }

    /// FR-003 : capacité croissante quel que soit l'ordre de la liste ; à capacité égale,
    /// l'ordre de la liste est conservé.
    #[test]
    fn fr003_capacite_croissante_puis_ordre_de_la_liste() {
        let salle = |nom: &str, capacity| Room {
            name: nom.to_string(),
            capacity,
        };
        let liste = [
            salle("Zéphyr", 6),
            salle("Grande", 12),
            salle("Alizé", 6),
            salle("Petite", 4),
            salle("Mistral", 6),
        ];
        assert_eq!(
            find_available_rooms(
                &recherche(h(10, 0), h(11, 0), 3),
                &liste,
                &[],
                now_default()
            ),
            Ok(RoomSearchOutcome::Available(vec![
                salle("Petite", 4),
                salle("Zéphyr", 6),
                salle("Alizé", 6),
                salle("Mistral", 6),
                salle("Grande", 12),
            ]))
        );
    }

    /// US3-1, CL3, FR-005 : aucune salle assez grande, même si toutes sont aussi réservées.
    #[test]
    fn us3_1_cl3_aucune_salle_assez_grande() {
        let toutes_prises = [
            resa(1, "Atlas", jour(), h(10, 0), h(11, 0), 5),
            resa(2, "Borée", jour(), h(10, 0), h(11, 0), 3),
        ];
        for existantes in [&[][..], &toutes_prises[..]] {
            assert_eq!(
                chercher(&recherche(h(10, 0), h(11, 0), 9), existantes),
                Ok(RoomSearchOutcome::NoRoomLargeEnough {
                    largest_capacity: 8
                }),
                "{} réservation(s)",
                existantes.len()
            );
        }
    }

    /// US3-2, FR-005 : la seule salle assez grande est prise.
    #[test]
    fn us3_2_salles_assez_grandes_deja_reservees() {
        let atlas_prise = [resa(1, "Atlas", jour(), h(10, 0), h(11, 0), 5)];
        assert_eq!(
            chercher(&recherche(h(10, 0), h(11, 0), 5), &atlas_prise),
            Ok(RoomSearchOutcome::AllLargeEnoughBooked)
        );
    }

    /// US3-3, US3-4, US3-5, CL5, FR-004 : chacun des quatre motifs, seul.
    #[test]
    fn fr004_chaque_refus_seul() {
        let apres_midi = at(jour(), 12, 0);
        for (debut, fin, participants, motif) in [
            (h(14, 0), h(13, 0), 3, Refusal::InvalidSlot),
            (h(14, 0), h(14, 0), 3, Refusal::InvalidSlot),
            (h(14, 15), h(15, 0), 3, Refusal::MisalignedTimes),
            (h(14, 0), h(14, 45), 3, Refusal::MisalignedTimes),
            (h(14, 0), h(15, 0), 0, Refusal::InvalidParticipants),
            (h(14, 0), h(15, 0), -3, Refusal::InvalidParticipants),
            (h(9, 0), h(10, 0), 3, Refusal::SlotInPast),
        ] {
            let demande = recherche(debut, fin, participants);
            assert_eq!(
                find_available_rooms(&demande, &rooms(), &[], apres_midi),
                Err(motif),
                "{demande:?}"
            );
        }
    }

    /// CL4, FR-004 : quand deux motifs voisins s'appliquent, le premier dans l'ordre est donné ;
    /// un refus l'emporte sur l'absence de salle.
    #[test]
    fn cl4_priorite_des_refus() {
        let apres_midi = at(jour(), 12, 0);
        for (debut, fin, participants, motif) in [
            // Créneau invalide avant horaires non alignés, puis avant participants invalides.
            (h(14, 15), h(13, 0), 3, Refusal::InvalidSlot),
            (h(14, 0), h(13, 0), 0, Refusal::InvalidSlot),
            // Horaires non alignés avant participants invalides.
            (h(14, 15), h(15, 0), 0, Refusal::MisalignedTimes),
            // Participants invalides avant créneau passé.
            (h(9, 0), h(10, 0), 0, Refusal::InvalidParticipants),
            // Créneau passé avant l'absence de salle assez grande.
            (h(9, 0), h(10, 0), 9, Refusal::SlotInPast),
        ] {
            let demande = recherche(debut, fin, participants);
            assert_eq!(
                find_available_rooms(&demande, &rooms(), &[], apres_midi),
                Err(motif),
                "{demande:?}"
            );
        }
    }

    /// US3-5, FR-004 : à 10:12, un créneau terminé est refusé et un créneau en cours accepté ;
    /// une fin égale au moment de la recherche vaut créneau terminé.
    #[test]
    fn us3_5_creneau_passe_ou_en_cours() {
        let a_10h12 = at(jour(), 10, 12);
        assert_eq!(
            find_available_rooms(&recherche(h(9, 0), h(10, 0), 3), &rooms(), &[], a_10h12),
            Err(Refusal::SlotInPast)
        );
        assert_eq!(
            find_available_rooms(&recherche(h(10, 0), h(10, 30), 3), &rooms(), &[], a_10h12),
            proposees(&["Borée", "Atlas"])
        );
        assert_eq!(
            find_available_rooms(
                &recherche(h(9, 0), h(10, 0), 3),
                &rooms(),
                &[],
                at(jour(), 10, 0)
            ),
            Err(Refusal::SlotInPast)
        );
    }

    /// SC-002, FR-002 : sur une grille de créneaux et de participants, les salles proposées sont
    /// exactement celles pour lesquelles la même demande de réservation serait acceptée.
    #[test]
    fn sc002_equivalence_avec_la_reservation() {
        let existantes = [
            resa(1, "Atlas", jour(), h(10, 0), h(11, 0), 5),
            resa(2, "Borée", jour(), h(10, 30), h(12, 0), 3),
        ];
        let now = at(jour(), 9, 10);
        // De 08:00 à 13:00 par quart d'heure : créneaux alignés ou non, inversés, passés.
        let heures: Vec<NaiveTime> = (0..=20).map(|q| h(8 + q / 4, q % 4 * 15)).collect();
        // Nombre de cas rencontrés à 0, 1 et 2 salles proposées.
        let mut cas = [0usize; 3];
        for &debut in &heures {
            for &fin in &heures {
                for participants in -1..=9 {
                    let demande = recherche(debut, fin, participants);
                    let mut trouvees: Vec<String> =
                        match find_available_rooms(&demande, &rooms(), &existantes, now) {
                            Ok(RoomSearchOutcome::Available(salles)) => {
                                assert!(!salles.is_empty(), "liste vide sans raison : {demande:?}");
                                salles.into_iter().map(|r| r.name).collect()
                            }
                            _ => vec![],
                        };
                    trouvees.sort();
                    // `rooms()` est déjà dans l'ordre alphabétique.
                    let reservables: Vec<String> = rooms()
                        .into_iter()
                        .map(|r| r.name)
                        .filter(|nom| {
                            let reservation = req(nom, jour(), debut, fin, participants);
                            validate_booking(&reservation, &rooms(), &existantes, now, 3).is_ok()
                        })
                        .collect();
                    assert_eq!(trouvees, reservables, "{demande:?}");
                    cas[trouvees.len()] += 1;
                }
            }
        }
        assert!(cas.iter().all(|&n| n > 0), "grille trop pauvre : {cas:?}");
    }
}
