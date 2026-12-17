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
