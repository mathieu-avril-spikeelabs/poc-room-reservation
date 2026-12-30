//! Tests d'intégration de l'API (plan.md « Tests d'intégration de l'API »).
//!
//! Le routeur est appelé en mémoire via `tower::ServiceExt::oneshot` : aucun port n'est
//! ouvert (research.md R6). Chaque test construit un état neuf avec une horloge fixe.

use std::sync::Mutex;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use chrono::{NaiveDate, NaiveDateTime};
use poc_room_reservation::{
    api::{AppState, Store, router},
    domain::Room,
};
use serde_json::Value;
use tower::ServiceExt;

/// Routeur neuf : salles Atlas (8) et Borée (4), aucune réservation, horloge `now`.
fn app(now: fn() -> NaiveDateTime) -> Router {
    router(AppState {
        rooms: vec![
            Room {
                name: "Atlas".to_string(),
                capacity: 8,
            },
            Room {
                name: "Borée".to_string(),
                capacity: 4,
            },
        ],
        store: Mutex::new(Store::default()),
        now,
    })
}

fn moment(y: i32, m: u32, j: u32, hh: u32, mm: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, j)
        .and_then(|date| date.and_hms_opt(hh, mm, 0))
        .expect("moment de test valide")
}

/// Horloge par défaut : 2027-01-01 08:00, avant tous les créneaux testés.
fn horloge_defaut() -> NaiveDateTime {
    moment(2027, 1, 1, 8, 0)
}

/// Horloge fixée au 2027-01-15 10:12 (scénarios US1-7, US2-10).
fn horloge_10h12() -> NaiveDateTime {
    moment(2027, 1, 15, 10, 12)
}

/// Lit la réponse : statut et corps JSON (corps vide → `Value::Null`).
async fn lire(app: &Router, requete: Request<Body>) -> (StatusCode, Value) {
    let reponse = app
        .clone()
        .oneshot(requete)
        .await
        .expect("appel du routeur");
    let statut = reponse.status();
    let octets = to_bytes(reponse.into_body(), usize::MAX)
        .await
        .expect("lecture du corps");
    let corps = if octets.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&octets).expect("corps JSON")
    };
    (statut, corps)
}

async fn post_json(app: &Router, chemin: &str, corps: &str) -> (StatusCode, Value) {
    let requete = Request::post(chemin)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corps.to_string()))
        .expect("requête POST");
    lire(app, requete).await
}

async fn get(app: &Router, uri: &str) -> (StatusCode, Value) {
    let requete = Request::get(uri).body(Body::empty()).expect("requête GET");
    lire(app, requete).await
}

// ---------------------------------------------------------------------------
// User Story 1 : réserver une salle sur un créneau libre
// ---------------------------------------------------------------------------

/// US1-1, FR-008 : 201 et corps reprenant les cinq champs aux formats du contrat, plus le
/// numéro de réservation, `1` sur un serveur neuf (specs/002-booking-cancellation, FR-002).
#[tokio::test]
async fn post_reservation_acceptee_201() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":5}"#,
    )
    .await;
    assert_eq!(statut, StatusCode::CREATED);
    assert_eq!(
        corps,
        serde_json::json!({
            "room": "Atlas",
            "date": "2027-01-15",
            "start": "10:00",
            "end": "11:00",
            "participants": 5,
            "number": 1
        })
    );
}

/// US1-7, FR-006, exigence de conception n° 2 : horloge injectée, créneau en cours accepté.
#[tokio::test]
async fn post_creneau_en_cours_horloge_injectee() {
    let app = app(horloge_10h12);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"10:00","end":"10:30","participants":5}"#,
    )
    .await;
    assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
}

/// FR-001, US1-4 : nom de salle accentué encodé dans le chemin, puis décodé.
#[tokio::test]
async fn post_salle_accentuee_encodee() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Bor%C3%A9e/reservations",
        r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":3}"#,
    )
    .await;
    assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
    assert_eq!(corps["room"], "Borée");
}

// ---------------------------------------------------------------------------
// User Story 2 : refus des réservations invalides
// ---------------------------------------------------------------------------

/// Vérifie une réponse d'erreur : statut, `code` exact et `message` non vide.
fn assert_erreur(statut: StatusCode, corps: &Value, statut_attendu: StatusCode, code: &str) {
    assert_eq!(statut, statut_attendu, "corps : {corps}");
    assert_eq!(corps["code"], code, "corps : {corps}");
    let message = corps["message"].as_str().unwrap_or_default();
    assert!(!message.trim().is_empty(), "message vide : {corps}");
}

/// US2-6, FR-005, research.md R11 : salle inconnue → 404 ROOM_NOT_FOUND.
#[tokio::test]
async fn post_salle_inconnue_404() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Z%C3%A9phyr/reservations",
        r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":5}"#,
    )
    .await;
    assert_erreur(statut, &corps, StatusCode::NOT_FOUND, "ROOM_NOT_FOUND");
}

/// US2-5, FR-005, research.md R11 : fin avant début → 422 INVALID_SLOT.
#[tokio::test]
async fn post_creneau_invalide_422() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"11:00","end":"10:00","participants":5}"#,
    )
    .await;
    assert_erreur(
        statut,
        &corps,
        StatusCode::UNPROCESSABLE_ENTITY,
        "INVALID_SLOT",
    );
}

/// US2-7, FR-011, FR-012 : heure lisible mais non alignée → 422 MISALIGNED_TIMES.
#[tokio::test]
async fn post_horaires_non_alignes_422() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"14:20","end":"16:00","participants":5}"#,
    )
    .await;
    assert_erreur(
        statut,
        &corps,
        StatusCode::UNPROCESSABLE_ENTITY,
        "MISALIGNED_TIMES",
    );
}

/// FR-005, FR-012, cas limite : `0` et `2.5` restent lisibles → 422 INVALID_PARTICIPANTS.
#[tokio::test]
async fn post_participants_invalides_422() {
    for participants in ["0", "2.5"] {
        let app = app(horloge_defaut);
        let corps_requete = format!(
            r#"{{"date":"2027-01-15","start":"10:00","end":"11:00","participants":{participants}}}"#
        );
        let (statut, corps) = post_json(&app, "/rooms/Atlas/reservations", &corps_requete).await;
        assert_erreur(
            statut,
            &corps,
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_PARTICIPANTS",
        );
    }
}

/// US2-10, FR-006 : horloge injectée à 10:12, créneau 09:00–10:00 → 422 SLOT_IN_PAST.
#[tokio::test]
async fn post_creneau_passe_horloge_injectee() {
    let app = app(horloge_10h12);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"09:00","end":"10:00","participants":5}"#,
    )
    .await;
    assert_erreur(
        statut,
        &corps,
        StatusCode::UNPROCESSABLE_ENTITY,
        "SLOT_IN_PAST",
    );
}

/// US2-4, FR-004 : 9 participants pour Atlas → 422 CAPACITY_EXCEEDED, message citant « 8 ».
#[tokio::test]
async fn post_capacite_depassee_422() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":9}"#,
    )
    .await;
    assert_erreur(
        statut,
        &corps,
        StatusCode::UNPROCESSABLE_ENTITY,
        "CAPACITY_EXCEEDED",
    );
    let message = corps["message"].as_str().unwrap_or_default();
    assert!(
        message.contains('8'),
        "message sans la capacité : {message}"
    );
}

/// US2-1, FR-003 : chevauchement avec une réservation créée sur le même routeur → 409.
#[tokio::test]
async fn post_chevauchement_409() {
    let app = app(horloge_defaut);
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":4}"#,
    )
    .await;
    assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");

    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"10:30","end":"11:30","participants":5}"#,
    )
    .await;
    assert_erreur(statut, &corps, StatusCode::CONFLICT, "SLOT_ALREADY_BOOKED");
}

/// US2-12, FR-012, SC-003, cas limite : toute demande illisible → 400 INVALID_REQUEST, y
/// compris avec une salle inconnue (FR-012 avant FR-007).
#[tokio::test]
async fn post_requete_illisible_400() {
    let cas = [
        ("/rooms/Atlas/reservations", "ceci n'est pas du JSON"),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-02-30","start":"10:00","end":"11:00","participants":5}"#,
        ),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"15/01/2027","start":"10:00","end":"11:00","participants":5}"#,
        ),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-01-15","start":"25:00","end":"11:00","participants":5}"#,
        ),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-01-15","start":"24:00","end":"11:00","participants":5}"#,
        ),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-01-15","start":"9:00","end":"11:00","participants":5}"#,
        ),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":"abc"}"#,
        ),
        (
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-01-15","start":"10:00","participants":5}"#,
        ),
        (
            "/rooms/Z%C3%A9phyr/reservations",
            r#"{"date":"2027-02-30","start":"10:00","end":"11:00","participants":5}"#,
        ),
    ];
    // Un seul routeur pour tous les cas : le GET final constate qu'aucun n'a rien enregistré.
    let app = app(horloge_defaut);
    for (chemin, corps_requete) in cas {
        let (statut, corps) = post_json(&app, chemin, corps_requete).await;
        assert_eq!(
            statut,
            StatusCode::BAD_REQUEST,
            "demande : {chemin} {corps_requete}"
        );
        assert_eq!(
            corps["code"], "INVALID_REQUEST",
            "demande : {chemin} {corps_requete}, corps : {corps}"
        );
        let message = corps["message"].as_str().unwrap_or_default();
        assert!(
            !message.trim().is_empty(),
            "message vide pour : {corps_requete}"
        );
    }

    let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
    assert_eq!(statut, StatusCode::OK, "corps : {corps}");
    assert_eq!(
        corps["reservations"],
        serde_json::json!([]),
        "une demande illisible a été enregistrée : {corps}"
    );
}

// ---------------------------------------------------------------------------
// User Story 3 : consulter les réservations d'une salle pour une journée
// ---------------------------------------------------------------------------

/// Crée une réservation d'Atlas et vérifie qu'elle est acceptée.
async fn reserver_atlas(app: &Router, date: &str, debut: &str, fin: &str, participants: u32) {
    let corps_requete = format!(
        r#"{{"date":"{date}","start":"{debut}","end":"{fin}","participants":{participants}}}"#
    );
    let (statut, corps) = post_json(app, "/rooms/Atlas/reservations", &corps_requete).await;
    assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
}

/// US3-1, FR-009, SC-004 : réservations du jour seulement, triées par heure de début, sans
/// `message` (schéma `DayReservations`).
#[tokio::test]
async fn get_journee_triee_200() {
    let app = app(horloge_defaut);
    reserver_atlas(&app, "2027-01-15", "14:00", "15:00", 3).await;
    reserver_atlas(&app, "2027-01-15", "09:00", "10:00", 4).await;
    reserver_atlas(&app, "2027-01-15", "11:00", "12:30", 5).await;
    reserver_atlas(&app, "2027-01-16", "09:00", "10:00", 2).await;

    let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
    assert_eq!(statut, StatusCode::OK, "corps : {corps}");
    assert_eq!(corps["room"], "Atlas");
    assert_eq!(corps["date"], "2027-01-15");
    let liste = corps["reservations"]
        .as_array()
        .expect("tableau de réservations");
    let resume: Vec<(&str, &str, u64)> = liste
        .iter()
        .map(|r| {
            (
                r["start"].as_str().unwrap_or_default(),
                r["end"].as_str().unwrap_or_default(),
                r["participants"].as_u64().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        resume,
        vec![
            ("09:00", "10:00", 4),
            ("11:00", "12:30", 5),
            ("14:00", "15:00", 3)
        ]
    );
    assert!(
        corps.get("message").is_none(),
        "message inattendu : {corps}"
    );
}

/// US3-2, FR-009 : journée vide → liste vide et `message` non vide.
#[tokio::test]
async fn get_journee_vide_avec_message() {
    let app = app(horloge_defaut);
    let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-20").await;
    assert_eq!(statut, StatusCode::OK, "corps : {corps}");
    assert_eq!(corps["reservations"], serde_json::json!([]));
    let message = corps["message"].as_str().unwrap_or_default();
    assert!(!message.trim().is_empty(), "message absent : {corps}");
}

/// US3-4, FR-009 : consultation d'une salle inconnue → 404 ROOM_NOT_FOUND.
#[tokio::test]
async fn get_salle_inconnue_404() {
    let app = app(horloge_defaut);
    let (statut, corps) = get(&app, "/rooms/Zephyr/reservations?date=2027-01-15").await;
    assert_erreur(statut, &corps, StatusCode::NOT_FOUND, "ROOM_NOT_FOUND");
}

/// FR-012, cas limite demande illisible (consultation) : `date` absente ou illisible →
/// 400 INVALID_REQUEST.
#[tokio::test]
async fn get_date_absente_ou_invalide_400() {
    let app = app(horloge_defaut);
    for uri in [
        "/rooms/Atlas/reservations",
        "/rooms/Atlas/reservations?date=2027-13-01",
    ] {
        let (statut, corps) = get(&app, uri).await;
        assert_erreur(statut, &corps, StatusCode::BAD_REQUEST, "INVALID_REQUEST");
    }
}

/// FR-007, US2-1, SC-001 : une demande refusée n'enregistre rien.
#[tokio::test]
async fn post_refus_n_enregistre_rien() {
    let app = app(horloge_defaut);
    reserver_atlas(&app, "2027-01-15", "10:00", "11:00", 4).await;
    let (statut, corps) = post_json(
        &app,
        "/rooms/Atlas/reservations",
        r#"{"date":"2027-01-15","start":"10:30","end":"11:30","participants":5}"#,
    )
    .await;
    assert_erreur(statut, &corps, StatusCode::CONFLICT, "SLOT_ALREADY_BOOKED");

    let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
    assert_eq!(statut, StatusCode::OK, "corps : {corps}");
    let liste = corps["reservations"]
        .as_array()
        .expect("tableau de réservations");
    assert_eq!(liste.len(), 1, "corps : {corps}");
    assert_eq!(liste[0]["start"], "10:00");
    assert_eq!(liste[0]["end"], "11:00");
}

// ---------------------------------------------------------------------------
// specs/002-booking-cancellation : numéro et annulation d'une réservation
// ---------------------------------------------------------------------------

/// Tests de la fonctionnalité 002, regroupés pour ne pas être confondus avec ceux de 001
/// (tasks.md, « Regroupement des tests de 002 »).
mod f002 {
    use super::*;
    use chrono::NaiveTime;
    use poc_room_reservation::domain::Reservation;

    /// Corps JSON d'une demande de réservation de 5 participants le 2027-01-15.
    fn demande(debut: &str, fin: &str) -> String {
        demande_pour(debut, fin, 5)
    }

    /// Corps JSON d'une demande de réservation le 2027-01-15 avec `participants` personnes.
    fn demande_pour(debut: &str, fin: &str, participants: u32) -> String {
        format!(
            r#"{{"date":"2027-01-15","start":"{debut}","end":"{fin}","participants":{participants}}}"#
        )
    }

    /// Numéro de réservation d'un corps de confirmation : entier JSON ≥ 1.
    fn numero(corps: &Value) -> u64 {
        let n = corps["number"]
            .as_u64()
            .unwrap_or_else(|| panic!("champ « number » entier absent : {corps}"));
        assert!(n >= 1, "numéro non strictement positif : {corps}");
        n
    }

    // User Story 1 : recevoir et retrouver le numéro de sa réservation

    /// US1-1, FR-002 : la confirmation contient un numéro entier ≥ 1 en plus des champs de 001.
    #[tokio::test]
    async fn post_confirmation_avec_numero_201() {
        let app = app(horloge_defaut);
        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:00", "11:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        numero(&corps);
        assert_eq!(corps["room"], "Atlas");
        assert_eq!(corps["date"], "2027-01-15");
        assert_eq!(corps["start"], "10:00");
        assert_eq!(corps["end"], "11:00");
        assert_eq!(corps["participants"], 5);
    }

    /// US1-2, US1-4, FR-001 : numéros deux à deux distincts, toutes salles confondues.
    #[tokio::test]
    async fn post_numeros_distincts_toutes_salles() {
        let app = app(horloge_defaut);
        let mut numeros = Vec::new();
        // 3 participants : compatible avec la capacité de Borée (4).
        for (chemin, debut, fin) in [
            ("/rooms/Atlas/reservations", "10:00", "11:00"),
            ("/rooms/Atlas/reservations", "14:00", "15:00"),
            ("/rooms/Bor%C3%A9e/reservations", "10:00", "11:00"),
        ] {
            let (statut, corps) = post_json(&app, chemin, &demande_pour(debut, fin, 3)).await;
            assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
            numeros.push(numero(&corps));
        }
        assert_ne!(numeros[0], numeros[1], "numéros : {numeros:?}");
        assert_ne!(numeros[0], numeros[2], "numéros : {numeros:?}");
        assert_ne!(numeros[1], numeros[2], "numéros : {numeros:?}");
    }

    /// US1-5, FR-002, CL9 : un refus n'indique aucun numéro et n'en consomme aucun.
    #[tokio::test]
    async fn post_refus_sans_numero_et_sans_consommation() {
        let app = app(horloge_defaut);
        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:00", "11:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 1, "corps : {corps}");

        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:00", "11:00"),
        )
        .await;
        assert_erreur(statut, &corps, StatusCode::CONFLICT, "SLOT_ALREADY_BOOKED");
        assert!(corps.get("number").is_none(), "corps : {corps}");

        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("14:00", "15:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 2, "corps : {corps}");
    }

    /// US1-3, FR-003 : la consultation affiche chaque réservation avec le numéro de sa
    /// confirmation, triée par heure de début.
    #[tokio::test]
    async fn get_consultation_avec_numeros() {
        let app = app(horloge_defaut);
        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("14:00", "15:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        let n_14h = numero(&corps);
        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("09:00", "10:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        let n_9h = numero(&corps);

        let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let liste = corps["reservations"]
            .as_array()
            .expect("tableau de réservations");
        assert_eq!(liste.len(), 2, "corps : {corps}");
        for (element, debut, fin, n) in [
            (&liste[0], "09:00", "10:00", n_9h),
            (&liste[1], "14:00", "15:00", n_14h),
        ] {
            assert_eq!(element["start"], debut, "corps : {corps}");
            assert_eq!(element["end"], fin, "corps : {corps}");
            assert_eq!(element["participants"], 5, "corps : {corps}");
            assert_eq!(element["number"], n, "corps : {corps}");
        }
    }

    // User Story 2 : annuler une réservation à partir de son numéro

    /// Envoie une requête `DELETE` sans corps.
    async fn delete(app: &Router, uri: &str) -> (StatusCode, Value) {
        let requete = Request::delete(uri)
            .body(Body::empty())
            .expect("requête DELETE");
        lire(app, requete).await
    }

    /// Horloge fixée au 2027-01-14 16:00, veille des créneaux testés (US2-1).
    fn horloge_veille() -> NaiveDateTime {
        moment(2027, 1, 14, 16, 0)
    }

    /// Réserve un créneau du 2027-01-15 et renvoie le numéro de la confirmation.
    async fn reserver(app: &Router, chemin: &str, debut: &str, fin: &str) -> u64 {
        let (statut, corps) = post_json(app, chemin, &demande_pour(debut, fin, 3)).await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        numero(&corps)
    }

    /// US2-1, FR-004, FR-006, FR-010 : annulation par le seul numéro, `200` et corps
    /// reprenant la réservation annulée.
    #[tokio::test]
    async fn delete_annulation_acceptee_200() {
        let app = app(horloge_veille);
        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:00", "11:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        let n = numero(&corps);

        let (statut, corps) = delete(&app, &format!("/reservations/{n}")).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(
            corps,
            serde_json::json!({
                "number": n,
                "room": "Atlas",
                "date": "2027-01-15",
                "start": "10:00",
                "end": "11:00",
                "participants": 5
            })
        );
    }

    /// US2-2, FR-007, CL7 : la réservation annulée disparaît de la consultation, la
    /// réservation adjacente reste.
    #[tokio::test]
    async fn delete_puis_consultation() {
        let app = app(horloge_veille);
        let n_9h = reserver(&app, "/rooms/Atlas/reservations", "09:00", "10:00").await;
        let n_10h = reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;

        let (statut, corps) = delete(&app, &format!("/reservations/{n_10h}")).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let liste = corps["reservations"]
            .as_array()
            .expect("tableau de réservations");
        assert_eq!(liste.len(), 1, "corps : {corps}");
        assert_eq!(liste[0]["number"], n_9h, "corps : {corps}");
        assert_eq!(liste[0]["start"], "09:00", "corps : {corps}");
        assert_eq!(liste[0]["end"], "10:00", "corps : {corps}");
    }

    /// US2-3, FR-001, FR-007, CL6 : le créneau libéré est réservable et reçoit un nouveau
    /// numéro ; l'ancien n'est pas réattribué.
    #[tokio::test]
    async fn delete_puis_rereservation_nouveau_numero() {
        let app = app(horloge_veille);
        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:00", "11:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 1, "corps : {corps}");

        let (statut, corps) = delete(&app, "/reservations/1").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:00", "11:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_ne!(numero(&corps), 1, "corps : {corps}");
    }

    /// US2-4, FR-005, FR-007, CL1 : une réservation en cours est annulée et la partie restante
    /// de son créneau devient réservable.
    #[tokio::test]
    async fn delete_en_cours_creneau_partiel_reservable() {
        let app = app(horloge_10h12);
        let n = reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;

        let (statut, corps) = delete(&app, &format!("/reservations/{n}")).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            &demande("10:30", "11:00"),
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
    }

    /// US2-5 : l'annulation d'une réservation d'Atlas laisse intacte celle de Borée sur le même
    /// créneau.
    #[tokio::test]
    async fn delete_autre_salle_intacte() {
        let app = app(horloge_veille);
        let n_atlas = reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;
        reserver(&app, "/rooms/Bor%C3%A9e/reservations", "10:00", "11:00").await;
        let (statut, avant) = get(&app, "/rooms/Bor%C3%A9e/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {avant}");
        assert_eq!(avant["reservations"].as_array().map(Vec::len), Some(1));

        let (statut, corps) = delete(&app, &format!("/reservations/{n_atlas}")).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, apres) = get(&app, "/rooms/Bor%C3%A9e/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {apres}");
        assert_eq!(apres, avant);
    }

    // User Story 3 : refus des annulations impossibles

    /// Routeur dont le stockage est pré-rempli (research.md N8, plan.md D8) : salles Atlas (8)
    /// et Borée (4), horloge `now`. Le `Store` fourni doit être cohérent : chaque numéro présent
    /// est `≤ last_number` (data-model.md `Store`).
    fn app_avec_store(now: fn() -> NaiveDateTime, store: Store) -> Router {
        router(AppState {
            rooms: vec![
                Room {
                    name: "Atlas".to_string(),
                    capacity: 8,
                },
                Room {
                    name: "Borée".to_string(),
                    capacity: 4,
                },
            ],
            store: Mutex::new(store),
            now,
        })
    }

    /// Stockage contenant la seule réservation n° 1 : Atlas, 2027-01-15 10:00–11:00,
    /// 5 participants.
    fn store_atlas_10h_11h() -> Store {
        let heure = |hh| NaiveTime::from_hms_opt(hh, 0, 0).expect("heure de test valide");
        Store {
            reservations: vec![Reservation {
                number: 1,
                room: "Atlas".to_string(),
                date: NaiveDate::from_ymd_opt(2027, 1, 15).expect("date de test valide"),
                start: heure(10),
                end: heure(11),
                participants: 5,
            }],
            last_number: 1,
        }
    }

    /// Horloge fixée au 2027-01-15 11:20, après la fin du créneau 10:00–11:00 (US3-3).
    fn horloge_11h20() -> NaiveDateTime {
        moment(2027, 1, 15, 11, 20)
    }

    /// Horloge fixée au 2027-01-15 11:00, fin exacte du créneau 10:00–11:00 (US3-4).
    fn horloge_11h00() -> NaiveDateTime {
        moment(2027, 1, 15, 11, 0)
    }

    /// Nombre de réservations d'Atlas le 2027-01-15 dans la consultation.
    async fn nb_reservations_atlas(app: &Router) -> usize {
        let (statut, corps) = get(app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        corps["reservations"]
            .as_array()
            .expect("tableau de réservations")
            .len()
    }

    /// US3-1, FR-008, CL4, data-model.md §3 : numéro jamais attribué ou mal recopié →
    /// `404 RESERVATION_NOT_FOUND`, même message dans tous les cas ; rien n'est modifié.
    #[tokio::test]
    async fn delete_numero_inconnu_404() {
        let app = app(horloge_veille);
        for (i, (debut, fin)) in [
            ("08:00", "09:00"),
            ("09:00", "10:00"),
            ("10:00", "11:00"),
            ("11:00", "12:00"),
            ("12:00", "13:00"),
            ("13:00", "14:00"),
            ("14:00", "15:00"),
        ]
        .into_iter()
        .enumerate()
        {
            let n = reserver(&app, "/rooms/Atlas/reservations", debut, fin).await;
            assert_eq!(n, i as u64 + 1);
        }

        let mut messages = Vec::new();
        for segment in ["999", "abc", "0", "007", "-1"] {
            let (statut, corps) = delete(&app, &format!("/reservations/{segment}")).await;
            assert_erreur(
                statut,
                &corps,
                StatusCode::NOT_FOUND,
                "RESERVATION_NOT_FOUND",
            );
            messages.push(corps["message"].clone());
        }
        assert!(
            messages.iter().all(|m| *m == messages[0]),
            "messages : {messages:?}"
        );

        let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let numeros: Vec<u64> = corps["reservations"]
            .as_array()
            .expect("tableau de réservations")
            .iter()
            .map(numero)
            .collect();
        assert_eq!(numeros, vec![1, 2, 3, 4, 5, 6, 7], "corps : {corps}");
    }

    /// US3-2, CL3, CL4 : une réservation déjà annulée est inconnue, avec le même message qu'un
    /// numéro jamais attribué.
    #[tokio::test]
    async fn delete_double_annulation_404() {
        let app = app(horloge_veille);
        let n = reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;

        let (statut, corps) = delete(&app, &format!("/reservations/{n}")).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, deja_annulee) = delete(&app, &format!("/reservations/{n}")).await;
        assert_erreur(
            statut,
            &deja_annulee,
            StatusCode::NOT_FOUND,
            "RESERVATION_NOT_FOUND",
        );
        let (statut, jamais_attribue) = delete(&app, "/reservations/999").await;
        assert_erreur(
            statut,
            &jamais_attribue,
            StatusCode::NOT_FOUND,
            "RESERVATION_NOT_FOUND",
        );
        assert_eq!(deja_annulee["message"], jamais_attribue["message"]);
    }

    /// CL6, FR-001 : l'ancien numéro d'une réservation annulée ne désigne pas la nouvelle
    /// réservation du même créneau.
    #[tokio::test]
    async fn delete_ancien_numero_ne_cible_pas_la_nouvelle() {
        let app = app(horloge_veille);
        let n1 = reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;
        assert_eq!(n1, 1);
        let (statut, corps) = delete(&app, "/reservations/1").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let n2 = reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;
        assert_eq!(n2, 2);

        let (statut, corps) = delete(&app, "/reservations/1").await;
        assert_erreur(
            statut,
            &corps,
            StatusCode::NOT_FOUND,
            "RESERVATION_NOT_FOUND",
        );

        let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let liste = corps["reservations"]
            .as_array()
            .expect("tableau de réservations");
        assert_eq!(liste.len(), 1, "corps : {corps}");
        assert_eq!(liste[0]["number"], 2, "corps : {corps}");
    }

    /// US3-3, FR-008, CL2 : une réservation terminée est refusée en `422 RESERVATION_ENDED` et
    /// reste visible dans la consultation.
    #[tokio::test]
    async fn delete_reservation_terminee_422() {
        let app = app_avec_store(horloge_11h20, store_atlas_10h_11h());

        let (statut, corps) = delete(&app, "/reservations/1").await;
        assert_erreur(
            statut,
            &corps,
            StatusCode::UNPROCESSABLE_ENTITY,
            "RESERVATION_ENDED",
        );

        let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let liste = corps["reservations"]
            .as_array()
            .expect("tableau de réservations");
        assert_eq!(liste.len(), 1, "corps : {corps}");
        assert_eq!(liste[0]["number"], 1, "corps : {corps}");
    }

    /// US3-4, FR-005, CL2 : une fin égale au moment de la demande vaut réservation terminée.
    #[tokio::test]
    async fn delete_fin_egale_moment_422() {
        let app = app_avec_store(horloge_11h00, store_atlas_10h_11h());

        let (statut, corps) = delete(&app, "/reservations/1").await;
        assert_erreur(
            statut,
            &corps,
            StatusCode::UNPROCESSABLE_ENTITY,
            "RESERVATION_ENDED",
        );
        assert_eq!(nb_reservations_atlas(&app).await, 1);
    }

    /// US3-5, FR-009, CL5 : une demande sans numéro est rejetée en `400 INVALID_REQUEST` et ne
    /// modifie rien.
    #[tokio::test]
    async fn delete_sans_numero_400() {
        let app = app(horloge_veille);
        reserver(&app, "/rooms/Atlas/reservations", "10:00", "11:00").await;
        let (_, avant) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;

        for uri in ["/reservations", "/reservations/"] {
            let (statut, corps) = delete(&app, uri).await;
            assert_erreur(statut, &corps, StatusCode::BAD_REQUEST, "INVALID_REQUEST");
        }

        let (statut, apres) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "corps : {apres}");
        assert_eq!(apres, avant);
    }
}

/// Robustesse : un verrou du stockage empoisonné par une panique antérieure ne doit pas
/// rendre toute l'API inutilisable (bilan de la fonctionnalité 002, phase 4).
mod robustesse {
    use super::*;

    /// Stockage dont le verrou a été empoisonné par une panique survenue pendant qu'il
    /// était tenu, comme lors d'un bug dans un gestionnaire.
    fn store_empoisonne() -> Mutex<Store> {
        let store = Mutex::new(Store::default());
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _garde = store.lock().expect("verrou neuf");
            panic!("panique volontaire pendant que le verrou est tenu");
        }));
        assert!(store.is_poisoned(), "le verrou doit être empoisonné");
        store
    }

    fn app_verrou_empoisonne() -> Router {
        router(AppState {
            rooms: vec![Room {
                name: "Atlas".to_string(),
                capacity: 8,
            }],
            store: store_empoisonne(),
            now: horloge_defaut,
        })
    }

    #[tokio::test]
    async fn verrou_empoisonne_l_api_repond_toujours() {
        let app = app_verrou_empoisonne();

        let (statut, corps) = get(&app, "/rooms/Atlas/reservations?date=2027-01-15").await;
        assert_eq!(statut, StatusCode::OK, "consultation : {corps}");

        let (statut, corps) = post_json(
            &app,
            "/rooms/Atlas/reservations",
            r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":5}"#,
        )
        .await;
        assert_eq!(statut, StatusCode::CREATED, "réservation : {corps}");
        assert_eq!(corps["number"], 1);

        let requete = Request::delete("/reservations/1")
            .body(Body::empty())
            .expect("requête valide");
        let (statut, corps) = lire(&app, requete).await;
        assert_eq!(statut, StatusCode::OK, "annulation : {corps}");
    }
}

// ---------------------------------------------------------------------------
// Fonctionnalité 003 : interface web de réservation (specs/003-booking-web-ui)
// ---------------------------------------------------------------------------

mod f003 {
    use super::*;

    /// FR-001 de 003, US1-1 (T011) : `GET /rooms` renvoie `200` et toutes les salles avec leur
    /// capacité, dans l'ordre fixé par le système (`data-model.md` `RoomDto.name`,
    /// `RoomDto.capacity`, contracts/api-changes.md « Vérification »).
    #[tokio::test]
    async fn get_rooms_liste_ordonnee() {
        let app = app(horloge_defaut);
        let (statut, corps) = get(&app, "/rooms").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(
            corps,
            serde_json::json!([
                { "name": "Atlas", "capacity": 8 },
                { "name": "Borée", "capacity": 4 }
            ])
        );
    }

    /// Messages attendus des refus `INVALID_REQUEST` (spec 003, clarification du 2026-12-28) :
    /// langage courant, champ à corriger désigné, sans mention de JSON, de corps, de paramètre
    /// ni de format informatique.
    const MSG_PARTICIPANTS: &str = "Indiquez le nombre de participants (un nombre entier).";
    const MSG_DATE: &str = "Indiquez une date valide.";
    const MSG_DEBUT: &str = "Choisissez une heure de début.";
    const MSG_FIN: &str = "Choisissez une heure de fin.";
    const MSG_NUMERO: &str = "Indiquez le numéro de la réservation à annuler.";
    const MSG_ILLISIBLE: &str =
        "La demande n'a pas pu être lue. Vérifiez votre saisie et réessayez.";

    /// Vérifie un refus `400 INVALID_REQUEST` et son message exact.
    fn assert_invalide(statut: StatusCode, corps: &Value, message: &str, demande: &str) {
        assert_eq!(statut, StatusCode::BAD_REQUEST, "demande : {demande}");
        assert_eq!(corps["code"], "INVALID_REQUEST", "demande : {demande}");
        assert_eq!(corps["message"], message, "demande : {demande}");
    }

    /// Clarification du 2026-12-28, US4-5, CL4 (T107) : une réservation dont un champ est
    /// absent, vide ou du mauvais type est refusée avec le message de ce champ (premier champ
    /// en cause dans l'ordre date, début, fin, participants) ; seul un corps illisible reçoit le
    /// message générique. Une salle inconnue avec une date illisible donne toujours `400`.
    #[tokio::test]
    async fn post_invalid_request_message_du_champ() {
        let cas = [
            (
                r#"{"date":"2027-01-15","start":"10:00","end":"11:00"}"#,
                MSG_PARTICIPANTS,
            ),
            (
                r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":""}"#,
                MSG_PARTICIPANTS,
            ),
            (
                r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":"abc"}"#,
                MSG_PARTICIPANTS,
            ),
            (
                r#"{"date":"2027-01-15","start":"10:00","end":"11:00","participants":null}"#,
                MSG_PARTICIPANTS,
            ),
            (
                r#"{"start":"10:00","end":"11:00","participants":5}"#,
                MSG_DATE,
            ),
            (
                r#"{"date":"","start":"10:00","end":"11:00","participants":5}"#,
                MSG_DATE,
            ),
            (
                r#"{"date":"2027-02-30","start":"10:00","end":"11:00","participants":5}"#,
                MSG_DATE,
            ),
            (
                r#"{"date":"15/01/2027","start":"10:00","end":"11:00","participants":5}"#,
                MSG_DATE,
            ),
            (
                r#"{"date":"2027-01-15","end":"11:00","participants":5}"#,
                MSG_DEBUT,
            ),
            (
                r#"{"date":"2027-01-15","start":"","end":"11:00","participants":5}"#,
                MSG_DEBUT,
            ),
            (
                r#"{"date":"2027-01-15","start":"25:00","end":"11:00","participants":5}"#,
                MSG_DEBUT,
            ),
            (
                r#"{"date":"2027-01-15","start":"","end":"11:00","participants":""}"#,
                MSG_DEBUT,
            ),
            (
                r#"{"date":"2027-01-15","start":"10:00","participants":5}"#,
                MSG_FIN,
            ),
            (
                r#"{"date":"2027-01-15","start":"10:00","end":"","participants":5}"#,
                MSG_FIN,
            ),
            ("ceci n'est pas du JSON", MSG_ILLISIBLE),
            ("[1, 2]", MSG_ILLISIBLE),
        ];
        let app = app(horloge_defaut);
        for (corps_requete, message) in cas {
            let (statut, corps) = post_json(&app, "/rooms/Atlas/reservations", corps_requete).await;
            assert_invalide(statut, &corps, message, corps_requete);
        }
        let demande = r#"{"date":"2027-02-30","start":"10:00","end":"11:00","participants":5}"#;
        let (statut, corps) = post_json(&app, "/rooms/Z%C3%A9phyr/reservations", demande).await;
        assert_invalide(statut, &corps, MSG_DATE, demande);
    }

    /// Clarification du 2026-12-28, plan.md P1 (T107) : consultation sans date, avec une date
    /// vidée ou invalide → « Indiquez une date valide. ».
    #[tokio::test]
    async fn get_invalid_request_message_date() {
        let app = app(horloge_defaut);
        for uri in [
            "/rooms/Atlas/reservations",
            "/rooms/Atlas/reservations?date=",
            "/rooms/Atlas/reservations?date=2027-13-01",
        ] {
            let (statut, corps) = get(&app, uri).await;
            assert_invalide(statut, &corps, MSG_DATE, uri);
        }
    }

    /// Clarification du 2026-12-28, FR-009 de 002 (T107) : annulation sans numéro →
    /// « Indiquez le numéro de la réservation à annuler. ».
    #[tokio::test]
    async fn delete_invalid_request_message_numero() {
        let app = app(horloge_defaut);
        for uri in ["/reservations", "/reservations/"] {
            let requete = Request::delete(uri)
                .body(Body::empty())
                .expect("requête DELETE");
            let (statut, corps) = lire(&app, requete).await;
            assert_invalide(statut, &corps, MSG_NUMERO, uri);
        }
    }
}

// ---------------------------------------------------------------------------
// specs/004-modifier-reservation : modification d'une réservation
// ---------------------------------------------------------------------------

/// Tests de la fonctionnalité 004 (tasks.md, « Regroupement des tests »). FR, US et SC désignent
/// la spec de 004, CL les cas limites de l'annexe de tasks.md.
mod f004 {
    use super::*;
    use chrono::NaiveTime;
    use poc_room_reservation::domain::Reservation;
    use serde_json::json;

    /// Demande de modification en JSON, sans aucune identification (FR-009).
    async fn patch(app: &Router, uri: &str, corps: &str) -> (StatusCode, Value) {
        let requete = Request::patch(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(corps.to_string()))
            .expect("requête PATCH");
        lire(app, requete).await
    }

    /// Demande une réservation d'Atlas pour 5 participants le 2027-01-15.
    async fn demander(app: &Router, debut: &str, fin: &str) -> (StatusCode, Value) {
        let corps = json!({ "date": "2027-01-15", "start": debut, "end": fin, "participants": 5 });
        post_json(app, "/rooms/Atlas/reservations", &corps.to_string()).await
    }

    /// Routeur neuf où la réservation n° 1 est Atlas, le 2027-01-15, 10:00–11:00, pour 5.
    async fn app_avec_n1(now: fn() -> NaiveDateTime) -> Router {
        let app = app(now);
        let (statut, corps) = demander(&app, "10:00", "11:00").await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 1, "corps : {corps}");
        app
    }

    /// Corps complet attendu pour une réservation n° 1 d'Atlas.
    fn n1(date: &str, debut: &str, fin: &str, participants: u32) -> Value {
        json!({
            "number": 1,
            "room": "Atlas",
            "date": date,
            "start": debut,
            "end": fin,
            "participants": participants
        })
    }

    /// Réservations d'Atlas affichées par la consultation d'une journée.
    async fn journee(app: &Router, date: &str) -> Value {
        let (statut, corps) = get(app, &format!("/rooms/Atlas/reservations?date={date}")).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        corps["reservations"].clone()
    }

    // User Story 1 : modifier une réservation à partir de son numéro

    /// US1-1, FR-002, FR-005, FR-009, SC-001 : `200` et réservation résultante complète ; la
    /// consultation ne montre qu'elle, avec ses nouvelles valeurs.
    #[tokio::test]
    async fn patch_creneau_200() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = patch(
            &app,
            "/reservations/1",
            r#"{"start":"14:00","end":"15:00"}"#,
        )
        .await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let attendue = n1("2027-01-15", "14:00", "15:00", 5);
        assert_eq!(corps, attendue);
        assert_eq!(journee(&app, "2027-01-15").await, json!([attendue]));
    }

    /// US1-2, FR-001 : chacun des quatre éléments peut être indiqué seul, les autres sont
    /// conservés.
    #[tokio::test]
    async fn patch_element_seul_conserve_les_autres() {
        for (demande, attendue) in [
            (
                r#"{"date":"2027-01-16"}"#,
                n1("2027-01-16", "10:00", "11:00", 5),
            ),
            (
                r#"{"start":"09:30"}"#,
                n1("2027-01-15", "09:30", "11:00", 5),
            ),
            (r#"{"end":"11:30"}"#, n1("2027-01-15", "10:00", "11:30", 5)),
            (
                r#"{"participants":8}"#,
                n1("2027-01-15", "10:00", "11:00", 8),
            ),
        ] {
            let app = app_avec_n1(horloge_defaut).await;
            let (statut, corps) = patch(&app, "/reservations/1", demande).await;
            assert_eq!(statut, StatusCode::OK, "{demande} → {corps}");
            assert_eq!(corps, attendue, "{demande}");
        }
    }

    /// US1-4, FR-006, SC-001 : la réservation quitte l'ancienne journée et apparaît dans la
    /// nouvelle, avec le même numéro.
    #[tokio::test]
    async fn patch_change_de_jour() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = patch(&app, "/reservations/1", r#"{"date":"2027-01-16"}"#).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(journee(&app, "2027-01-15").await, json!([]));
        assert_eq!(
            journee(&app, "2027-01-16").await,
            json!([n1("2027-01-16", "10:00", "11:00", 5)])
        );
    }

    /// US1-5, US1-6, FR-002, FR-006, CL12 : le nouveau créneau est occupé, l'ancien est libéré ;
    /// la modification n'a consommé aucun numéro.
    #[tokio::test]
    async fn patch_libere_et_occupe() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = patch(
            &app,
            "/reservations/1",
            r#"{"start":"14:00","end":"15:00"}"#,
        )
        .await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, corps) = demander(&app, "14:30", "15:30").await;
        assert_erreur(statut, &corps, StatusCode::CONFLICT, "SLOT_ALREADY_BOOKED");

        let (statut, corps) = demander(&app, "10:00", "11:00").await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 2, "corps : {corps}");
    }

    /// US1-7, FR-006 : l'annulation par le même numéro confirme les valeurs modifiées.
    #[tokio::test]
    async fn patch_puis_annulation() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = patch(
            &app,
            "/reservations/1",
            r#"{"start":"14:00","end":"15:00","participants":6}"#,
        )
        .await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let requete = Request::delete("/reservations/1")
            .body(Body::empty())
            .expect("requête DELETE");
        let (statut, corps) = lire(&app, requete).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(corps, n1("2027-01-15", "14:00", "15:00", 6));
        assert_eq!(journee(&app, "2027-01-15").await, json!([]));
    }

    /// CL10, FR-003, FR-006 : une réservation en cours (horloge injectée à 10:12) déplacée au
    /// lendemain libère son créneau d'origine en entier.
    #[tokio::test]
    async fn patch_en_cours_libere_le_creneau() {
        let app = app_avec_n1(horloge_10h12).await;
        let (statut, corps) = patch(&app, "/reservations/1", r#"{"date":"2027-01-16"}"#).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        let (statut, corps) = demander(&app, "10:00", "11:00").await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
    }

    /// FR-002, P4 : `room` est ignoré comme tout champ inconnu, seuls les participants changent.
    #[tokio::test]
    async fn patch_salle_ignoree() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = patch(
            &app,
            "/reservations/1",
            r#"{"room":"Borée","participants":6}"#,
        )
        .await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let attendue = n1("2027-01-15", "10:00", "11:00", 6);
        assert_eq!(corps, attendue);
        assert_eq!(journee(&app, "2027-01-15").await, json!([attendue]));
    }
    // User Story 2 : refus des modifications impossibles

    const MSG_ILLISIBLE: &str =
        "La demande n'a pas pu être lue. Vérifiez votre saisie et réessayez.";
    const MSG_DATE: &str = "Indiquez une date valide.";
    const MSG_DEBUT: &str = "Choisissez une heure de début.";
    const MSG_FIN: &str = "Choisissez une heure de fin.";
    const MSG_PARTICIPANTS: &str = "Indiquez le nombre de participants (un nombre entier).";
    const MSG_RIEN: &str = "Indiquez au moins un élément à modifier : la date, l'heure de début, \
                            l'heure de fin ou le nombre de participants.";
    const MSG_SANS_NUMERO: &str = "Indiquez le numéro de la réservation à modifier.";
    const MSG_INCONNUE: &str = "Réservation inconnue : aucune réservation ne porte ce numéro.";

    /// Horloge fixée au 2027-01-15 10:40 (US2-6).
    fn horloge_10h40() -> NaiveDateTime {
        moment(2027, 1, 15, 10, 40)
    }

    /// Horloge fixée au 2027-01-15 11:00, fin exacte de la réservation n° 1 (US2-8).
    fn horloge_11h00() -> NaiveDateTime {
        moment(2027, 1, 15, 11, 0)
    }

    /// Consultation des deux salles, pour chaque journée citée par les tests de refus.
    async fn consultation(app: &Router) -> Vec<Value> {
        let mut journees = Vec::new();
        for salle in ["Atlas", "Bor%C3%A9e"] {
            for date in ["2027-01-15", "2027-01-16"] {
                let uri = format!("/rooms/{salle}/reservations?date={date}");
                let (statut, corps) = get(app, &uri).await;
                assert_eq!(statut, StatusCode::OK, "corps : {corps}");
                journees.push(corps);
            }
        }
        journees
    }

    /// Envoie une modification et vérifie le refus exact (statut, code, message), puis que la
    /// consultation répond toujours et n'a pas changé (SC-003).
    async fn assert_refus(
        app: &Router,
        uri: &str,
        demande: &str,
        (statut_attendu, code, message): (StatusCode, &str, &str),
    ) {
        let avant = consultation(app).await;
        let (statut, corps) = patch(app, uri, demande).await;
        assert_eq!(statut, statut_attendu, "{uri} {demande} → {corps}");
        assert_eq!(
            corps,
            json!({ "code": code, "message": message }),
            "{uri} {demande}"
        );
        assert_eq!(consultation(app).await, avant, "{uri} {demande}");
    }

    /// Demande illisible (FR-008) : `400 INVALID_REQUEST` avec ce message.
    fn illisible(message: &str) -> (StatusCode, &str, &str) {
        (StatusCode::BAD_REQUEST, "INVALID_REQUEST", message)
    }

    /// Réservation inconnue (FR-007, motif 1) : même message quel que soit le numéro.
    const INCONNUE: (StatusCode, &str, &str) =
        (StatusCode::NOT_FOUND, "RESERVATION_NOT_FOUND", MSG_INCONNUE);

    /// US2-1 à US2-6, US2-9, FR-004, FR-007, SC-003, CL5, CL11 : motif unique et prioritaire,
    /// rien n'est appliqué, même en partie.
    #[tokio::test]
    async fn patch_refus_motif_et_etat_inchange() {
        let capacite = (
            StatusCode::UNPROCESSABLE_ENTITY,
            "CAPACITY_EXCEEDED",
            "Capacité dépassée : la salle accueille au maximum 8 participants.",
        );
        type Cas<'a> = (
            &'a str,
            fn() -> NaiveDateTime,
            &'a str,
            (StatusCode, &'a str, &'a str),
        );
        let cas: [Cas; 7] = [
            (
                "US2-1",
                horloge_defaut,
                r#"{"start":"10:30","end":"11:30"}"#,
                (
                    StatusCode::CONFLICT,
                    "SLOT_ALREADY_BOOKED",
                    "Créneau déjà réservé : la salle est déjà réservée sur une partie du créneau \
                     demandé.",
                ),
            ),
            ("US2-2", horloge_defaut, r#"{"participants":9}"#, capacite),
            (
                "US2-3, CL5",
                horloge_defaut,
                r#"{"start":"11:00"}"#,
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "INVALID_SLOT",
                    "Créneau invalide : l'heure de fin doit être strictement postérieure à \
                     l'heure de début, le même jour.",
                ),
            ),
            (
                "US2-4",
                horloge_defaut,
                r#"{"start":"14:20","end":"16:00"}"#,
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "MISALIGNED_TIMES",
                    "Horaires non alignés : le début et la fin doivent tomber sur une tranche de \
                     30 minutes (minutes à 00 ou 30).",
                ),
            ),
            (
                "US2-5",
                horloge_defaut,
                r#"{"participants":0}"#,
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "INVALID_PARTICIPANTS",
                    "Nombre de participants invalide : il doit être un entier strictement positif.",
                ),
            ),
            (
                "US2-6",
                horloge_10h40,
                r#"{"start":"10:00","end":"10:30"}"#,
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "SLOT_IN_PAST",
                    "Créneau dans le passé : le créneau demandé est déjà terminé.",
                ),
            ),
            (
                "US2-9, CL11",
                horloge_defaut,
                r#"{"start":"10:30","end":"11:30","participants":12}"#,
                capacite,
            ),
        ];
        for (scenario, now, demande, refus) in cas {
            println!("{scenario}");
            let app = app_avec_n1(now).await;
            let (statut, corps) = demander(&app, "11:00", "12:00").await;
            assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
            assert_refus(&app, "/reservations/1", demande, refus).await;
        }
    }

    /// US2-7, FR-007, CL7 : numéro jamais attribué, mal écrit ou annulé, même message.
    #[tokio::test]
    async fn patch_numero_inconnu_404() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = demander(&app, "14:00", "15:00").await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 2, "corps : {corps}");
        let requete = Request::delete("/reservations/2")
            .body(Body::empty())
            .expect("requête DELETE");
        let (statut, corps) = lire(&app, requete).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");

        for segment in ["99", "abc", "0", "007", "2"] {
            let uri = format!("/reservations/{segment}");
            assert_refus(&app, &uri, r#"{"participants":3}"#, INCONNUE).await;
        }
    }

    /// US2-8, FR-007, M3 : une fin égale au moment de la demande vaut réservation terminée. Le
    /// message est propre à la modification, celui de l'annulation est inchangé.
    #[tokio::test]
    async fn patch_terminee_422() {
        let heure = |hh| NaiveTime::from_hms_opt(hh, 0, 0).expect("heure de test valide");
        // Stockage pré-rempli : à 11:00, ce créneau ne peut plus être réservé par l'API.
        let app = router(AppState {
            rooms: vec![
                Room {
                    name: "Atlas".to_string(),
                    capacity: 8,
                },
                Room {
                    name: "Borée".to_string(),
                    capacity: 4,
                },
            ],
            store: Mutex::new(Store {
                reservations: vec![Reservation {
                    number: 1,
                    room: "Atlas".to_string(),
                    date: NaiveDate::from_ymd_opt(2027, 1, 15).expect("date de test valide"),
                    start: heure(10),
                    end: heure(11),
                    participants: 5,
                }],
                last_number: 1,
            }),
            now: horloge_11h00,
        });

        let refus = (
            StatusCode::UNPROCESSABLE_ENTITY,
            "RESERVATION_ENDED",
            "Réservation terminée : une réservation déjà terminée ne peut plus être modifiée.",
        );
        assert_refus(&app, "/reservations/1", r#"{"date":"2027-01-16"}"#, refus).await;

        let requete = Request::delete("/reservations/1")
            .body(Body::empty())
            .expect("requête DELETE");
        let (statut, corps) = lire(&app, requete).await;
        assert_eq!(statut, StatusCode::UNPROCESSABLE_ENTITY, "corps : {corps}");
        assert_eq!(
            corps["message"],
            "Réservation terminée : une réservation déjà terminée ne peut plus être annulée."
        );
    }

    /// US2-10, FR-008, SC-003, M4, CL6, CL11 : un élément présent mais vide ou illisible n'est
    /// jamais traité comme absent ; le premier en cause est désigné, rien n'est appliqué.
    #[tokio::test]
    async fn patch_illisible_400() {
        let app = app_avec_n1(horloge_defaut).await;
        for (demande, message) in [
            // Un seul élément, illisible.
            (r#"{"date":null}"#, MSG_DATE),
            (r#"{"date":""}"#, MSG_DATE),
            (r#"{"date":20270116}"#, MSG_DATE),
            (r#"{"date":"2027-02-30"}"#, MSG_DATE),
            (r#"{"start":null}"#, MSG_DEBUT),
            (r#"{"start":""}"#, MSG_DEBUT),
            (r#"{"start":9}"#, MSG_DEBUT),
            (r#"{"start":"25:00"}"#, MSG_DEBUT),
            (r#"{"end":null}"#, MSG_FIN),
            (r#"{"end":""}"#, MSG_FIN),
            (r#"{"end":["12:00"]}"#, MSG_FIN),
            (r#"{"end":"25:00"}"#, MSG_FIN),
            (r#"{"participants":null}"#, MSG_PARTICIPANTS),
            (r#"{"participants":""}"#, MSG_PARTICIPANTS),
            (r#"{"participants":"3"}"#, MSG_PARTICIPANTS),
            (r#"{"participants":"abc"}"#, MSG_PARTICIPANTS),
            // Plusieurs éléments illisibles : le premier, quel que soit l'ordre d'envoi.
            (
                r#"{"participants":null,"end":"","start":"","date":""}"#,
                MSG_DATE,
            ),
            (r#"{"participants":null,"end":"","start":""}"#, MSG_DEBUT),
            (r#"{"participants":null,"end":""}"#, MSG_FIN),
            // Un élément illisible à côté d'un élément valide.
            (
                r#"{"date":"2027-01-16","participants":null}"#,
                MSG_PARTICIPANTS,
            ),
            (r#"{"date":"2027-02-30","participants":3}"#, MSG_DATE),
        ] {
            assert_refus(&app, "/reservations/1", demande, illisible(message)).await;
        }
    }

    /// US2-10, FR-008, P4 : aucun des quatre éléments, `room` seul compris.
    #[tokio::test]
    async fn patch_rien_a_modifier_400() {
        let app = app_avec_n1(horloge_defaut).await;
        for demande in ["{}", r#"{"room":"Borée"}"#] {
            assert_refus(&app, "/reservations/1", demande, illisible(MSG_RIEN)).await;
        }
    }

    /// FR-008, M4 : corps vide, non JSON ou qui n'est pas un objet, message générique.
    #[tokio::test]
    async fn patch_corps_illisible_400() {
        let app = app_avec_n1(horloge_defaut).await;
        for demande in ["", "{pas du json", r#"[{"participants":3}]"#] {
            assert_refus(&app, "/reservations/1", demande, illisible(MSG_ILLISIBLE)).await;
        }
    }

    /// FR-008, M4, CL8 : le rejet d'une demande illisible précède « réservation inconnue ».
    #[tokio::test]
    async fn patch_illisible_avant_inconnue() {
        let app = app_avec_n1(horloge_defaut).await;
        for uri in ["/reservations/99", "/reservations/abc"] {
            for (demande, message) in [
                ("{pas du json", MSG_ILLISIBLE),
                (r#"{"date":"2027-02-30"}"#, MSG_DATE),
                ("{}", MSG_RIEN),
            ] {
                assert_refus(&app, uri, demande, illisible(message)).await;
            }
        }
    }

    /// FR-008, M4, CL7 : demande sans numéro, rejetée quel que soit son corps.
    #[tokio::test]
    async fn patch_sans_numero_400() {
        let app = app_avec_n1(horloge_defaut).await;
        for uri in ["/reservations", "/reservations/"] {
            for demande in [r#"{"participants":3}"#, "{pas du json"] {
                assert_refus(&app, uri, demande, illisible(MSG_SANS_NUMERO)).await;
            }
        }
    }

    /// FR-002, FR-007, CL12 : ni une modification acceptée ni une modification refusée ne
    /// consomme de numéro.
    #[tokio::test]
    async fn patch_ne_consomme_pas_de_numero() {
        let app = app_avec_n1(horloge_defaut).await;
        let (statut, corps) = patch(&app, "/reservations/1", r#"{"participants":6}"#).await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        let (statut, corps) = patch(&app, "/reservations/1", r#"{"participants":9}"#).await;
        assert_eq!(statut, StatusCode::UNPROCESSABLE_ENTITY, "corps : {corps}");

        let (statut, corps) = demander(&app, "14:00", "15:00").await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 2, "corps : {corps}");
    }
}

// ---------------------------------------------------------------------------
// Fonctionnalité 005 : trouver une salle libre (specs/005-trouver-salle-libre)
// ---------------------------------------------------------------------------

/// `GET /available-rooms`. Sans autre précision, les références FR, US, CL et SC désignent la
/// spec 005 ; Q et S désignent son `plan.md` et son `research.md`.
mod f005 {
    use super::*;

    const MSG_DATE: &str = "Indiquez une date valide.";
    const MSG_DEBUT: &str = "Choisissez une heure de début.";
    const MSG_FIN: &str = "Choisissez une heure de fin.";
    const MSG_PARTICIPANTS: &str = "Indiquez le nombre de participants (un nombre entier).";

    /// Recherche le 2027-01-15.
    async fn chercher(
        app: &Router,
        debut: &str,
        fin: &str,
        participants: &str,
    ) -> (StatusCode, Value) {
        let uri = format!(
            "/available-rooms?date=2027-01-15&start={debut}&end={fin}&participants={participants}"
        );
        get(app, &uri).await
    }

    /// Demande la réservation d'une salle (nom encodé) le 2027-01-15.
    async fn reserver(
        app: &Router,
        salle: &str,
        debut: &str,
        fin: &str,
        participants: i64,
    ) -> (StatusCode, Value) {
        let corps = format!(
            r#"{{"date":"2027-01-15","start":"{debut}","end":"{fin}","participants":{participants}}}"#
        );
        post_json(app, &format!("/rooms/{salle}/reservations"), &corps).await
    }

    fn boree_puis_atlas() -> Value {
        serde_json::json!({
            "rooms": [
                { "name": "Borée", "capacity": 4 },
                { "name": "Atlas", "capacity": 8 }
            ]
        })
    }

    fn atlas_seule() -> Value {
        serde_json::json!({ "rooms": [{ "name": "Atlas", "capacity": 8 }] })
    }

    /// US1-1, FR-003 : corps exact, salles par capacité croissante, sans clé `message`.
    #[tokio::test]
    async fn us1_1_salles_proposees_200() {
        let app = app(horloge_defaut);
        let (statut, corps) = chercher(&app, "10:00", "11:00", "3").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(corps, boree_puis_atlas());
    }

    /// US3-1, FR-005 : aucune salle assez grande → liste vide et message exact, pas un refus.
    #[tokio::test]
    async fn us3_1_aucune_salle_assez_grande_200() {
        let app = app(horloge_defaut);
        let (statut, corps) = chercher(&app, "10:00", "11:00", "9").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(
            corps,
            serde_json::json!({
                "rooms": [],
                "message": "Aucune salle ne peut accueillir 9 personnes : la plus grande en \
                            accueille 8."
            })
        );
    }

    /// US3-2, FR-005 : salles assez grandes déjà réservées → liste vide et second message exact.
    #[tokio::test]
    async fn us3_2_salles_deja_reservees_200() {
        let app = app(horloge_defaut);
        reserver_atlas(&app, "2027-01-15", "10:00", "11:00", 5).await;
        let (statut, corps) = chercher(&app, "10:00", "11:00", "5").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(
            corps,
            serde_json::json!({
                "rooms": [],
                "message": "Toutes les salles assez grandes sont déjà réservées sur tout ou \
                            partie de ce créneau."
            })
        );
    }

    /// US3-3 à US3-5, CL4, CL5, FR-004, S3 : chaque refus → `422`, code et message existants ;
    /// un nombre lisible mais non entier, nul ou négatif est un nombre de participants invalide.
    #[tokio::test]
    async fn us3_3_a_us3_5_refus_422() {
        const CRENEAU: &str = "Créneau invalide : l'heure de fin doit être strictement \
                               postérieure à l'heure de début, le même jour.";
        const ALIGNEMENT: &str = "Horaires non alignés : le début et la fin doivent tomber sur \
                                  une tranche de 30 minutes (minutes à 00 ou 30).";
        const PARTICIPANTS: &str =
            "Nombre de participants invalide : il doit être un entier strictement positif.";
        const PASSE: &str = "Créneau dans le passé : le créneau demandé est déjà terminé.";
        let app = app(horloge_10h12);
        for (debut, fin, participants, code, message) in [
            ("14:00", "13:00", "3", "INVALID_SLOT", CRENEAU),
            ("14:15", "15:00", "3", "MISALIGNED_TIMES", ALIGNEMENT),
            ("14:00", "15:00", "0", "INVALID_PARTICIPANTS", PARTICIPANTS),
            ("14:00", "15:00", "-3", "INVALID_PARTICIPANTS", PARTICIPANTS),
            (
                "14:00",
                "15:00",
                "2.5",
                "INVALID_PARTICIPANTS",
                PARTICIPANTS,
            ),
            ("09:00", "10:00", "3", "SLOT_IN_PAST", PASSE),
            // CL4 : un refus l'emporte sur l'absence de salle assez grande.
            ("09:00", "10:00", "9", "SLOT_IN_PAST", PASSE),
        ] {
            let demande = format!("{debut}–{fin}, {participants}");
            let (statut, corps) = chercher(&app, debut, fin, participants).await;
            assert_eq!(statut, StatusCode::UNPROCESSABLE_ENTITY, "{demande}");
            assert_eq!(
                corps,
                serde_json::json!({ "code": code, "message": message }),
                "{demande}"
            );
        }
        // Créneau en cours à 10:12 : recherche recevable, avec la même horloge injectée.
        let (statut, corps) = chercher(&app, "10:00", "10:30", "3").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(corps, boree_puis_atlas());
    }

    /// US3-6, FR-004 : paramètre absent, vide ou mal formé → `400 INVALID_REQUEST` et message
    /// du premier champ en cause, avant tout motif métier.
    #[tokio::test]
    async fn us3_6_demande_illisible_400() {
        let app = app(horloge_defaut);
        for (parametres, message) in [
            // Date absente, vide, mal formée.
            ("?start=10:00&end=11:00&participants=3", MSG_DATE),
            ("?date=&start=10:00&end=11:00&participants=3", MSG_DATE),
            (
                "?date=2027-02-30&start=10:00&end=11:00&participants=3",
                MSG_DATE,
            ),
            // Heure de début.
            ("?date=2027-01-15&end=11:00&participants=3", MSG_DEBUT),
            (
                "?date=2027-01-15&start=&end=11:00&participants=3",
                MSG_DEBUT,
            ),
            (
                "?date=2027-01-15&start=25:00&end=11:00&participants=3",
                MSG_DEBUT,
            ),
            // Heure de fin.
            ("?date=2027-01-15&start=10:00&participants=3", MSG_FIN),
            ("?date=2027-01-15&start=10:00&end=&participants=3", MSG_FIN),
            (
                "?date=2027-01-15&start=10:00&end=11h&participants=3",
                MSG_FIN,
            ),
            // Participants.
            ("?date=2027-01-15&start=10:00&end=11:00", MSG_PARTICIPANTS),
            (
                "?date=2027-01-15&start=10:00&end=11:00&participants=",
                MSG_PARTICIPANTS,
            ),
            (
                "?date=2027-01-15&start=10:00&end=11:00&participants=abc",
                MSG_PARTICIPANTS,
            ),
            // Tous absents, puis plusieurs défauts : le premier dans l'ordre.
            ("", MSG_DATE),
            ("?date=abc&start=&end=&participants=", MSG_DATE),
            ("?date=2027-01-15&start=&end=&participants=", MSG_DEBUT),
            (
                "?date=2027-01-15&start=10:00&end=&participants=abc",
                MSG_FIN,
            ),
            // Illisible et créneau invalide à la fois : illisible l'emporte.
            (
                "?date=2027-01-15&start=14:00&end=13:00&participants=abc",
                MSG_PARTICIPANTS,
            ),
        ] {
            let (statut, corps) = get(&app, &format!("/available-rooms{parametres}")).await;
            assert_eq!(statut, StatusCode::BAD_REQUEST, "« {parametres} »");
            assert_eq!(
                corps,
                serde_json::json!({ "code": "INVALID_REQUEST", "message": message }),
                "« {parametres} »"
            );
        }
    }

    /// Q4, S3 : paramètre répété → la dernière valeur est retenue.
    #[tokio::test]
    async fn q4_parametre_repete_derniere_valeur() {
        let app = app(horloge_defaut);
        let (statut, corps) = chercher(&app, "10:00", "11:00", "1&participants=5").await;
        assert_eq!(statut, StatusCode::OK, "corps : {corps}");
        assert_eq!(corps, atlas_seule());
    }

    /// FR-002, FR-010 : une modification acceptée (004) libère l'ancien créneau et occupe le
    /// nouveau ; une modification refusée ne change pas le résultat.
    #[tokio::test]
    async fn fr002_recherche_apres_modification() {
        let app = app(horloge_defaut);
        let (statut, _) = reserver(&app, "Bor%C3%A9e", "10:00", "11:00", 3).await;
        assert_eq!(statut, StatusCode::CREATED);
        let modifier = |corps: &'static str| {
            let requete = Request::patch("/reservations/1")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(corps))
                .expect("requête PATCH");
            lire(&app, requete)
        };

        let (statut, _) = modifier(r#"{"participants":5}"#).await;
        assert_eq!(statut, StatusCode::UNPROCESSABLE_ENTITY);
        let (_, corps) = chercher(&app, "10:00", "11:00", "3").await;
        assert_eq!(corps, atlas_seule());

        let (statut, _) = modifier(r#"{"start":"14:00","end":"15:00"}"#).await;
        assert_eq!(statut, StatusCode::OK);
        let (_, corps) = chercher(&app, "10:00", "11:00", "3").await;
        assert_eq!(corps, boree_puis_atlas());
        let (_, corps) = chercher(&app, "14:00", "15:00", "3").await;
        assert_eq!(corps, atlas_seule());
    }

    /// US1-6, FR-002 : une salle réservée n'est plus proposée ; elle l'est de nouveau après
    /// l'annulation.
    #[tokio::test]
    async fn us1_6_salle_de_nouveau_proposee_apres_annulation() {
        let app = app(horloge_defaut);
        let (statut, _) = reserver(&app, "Bor%C3%A9e", "10:00", "11:00", 3).await;
        assert_eq!(statut, StatusCode::CREATED);
        let (_, corps) = chercher(&app, "10:00", "11:00", "3").await;
        assert_eq!(corps, atlas_seule());

        let annulation = Request::delete("/reservations/1")
            .body(Body::empty())
            .expect("requête DELETE");
        let (statut, _) = lire(&app, annulation).await;
        assert_eq!(statut, StatusCode::OK);
        let (_, corps) = chercher(&app, "10:00", "11:00", "3").await;
        assert_eq!(corps, boree_puis_atlas());
    }

    /// CL6, FR-001 : rechercher ne réserve rien et ne consomme aucun numéro.
    #[tokio::test]
    async fn cl6_recherche_repetee_sans_effet() {
        let app = app(horloge_defaut);
        for _ in 0..3 {
            let (statut, corps) = chercher(&app, "10:00", "11:00", "3").await;
            assert_eq!(statut, StatusCode::OK, "corps : {corps}");
            assert_eq!(corps, boree_puis_atlas());
        }
        let (statut, corps) = reserver(&app, "Bor%C3%A9e", "10:00", "11:00", 3).await;
        assert_eq!(statut, StatusCode::CREATED, "corps : {corps}");
        assert_eq!(corps["number"], 1, "corps : {corps}");
    }

    /// SC-002, FR-002 : les salles proposées sont exactement celles dont la réservation
    /// identique répond `201` au même moment.
    #[tokio::test]
    async fn sc002_salles_proposees_reservables() {
        for (debut, fin, participants, nombre_attendu) in [
            ("10:00", "11:00", 3, 0),
            ("10:30", "11:30", 3, 1),
            ("11:00", "12:00", 3, 2),
            ("11:00", "12:00", 5, 1),
            ("09:00", "10:00", 4, 2),
            ("11:00", "12:00", 9, 0),
        ] {
            let demande = format!("{debut}–{fin}, {participants}");
            // État neuf à chaque recherche : Atlas prise 10:00–11:00, Borée 10:00–10:30.
            let app = app(horloge_defaut);
            reserver_atlas(&app, "2027-01-15", "10:00", "11:00", 5).await;
            let (statut, _) = reserver(&app, "Bor%C3%A9e", "10:00", "10:30", 3).await;
            assert_eq!(statut, StatusCode::CREATED);

            let (statut, corps) = chercher(&app, debut, fin, &participants.to_string()).await;
            assert_eq!(statut, StatusCode::OK, "{demande} : {corps}");
            let proposees: Vec<&str> = corps["rooms"]
                .as_array()
                .expect("tableau « rooms »")
                .iter()
                .map(|salle| salle["name"].as_str().expect("nom de salle"))
                .collect();
            assert_eq!(proposees.len(), nombre_attendu, "{demande}");
            for (nom, encode) in [("Atlas", "Atlas"), ("Borée", "Bor%C3%A9e")] {
                let (statut, _) = reserver(&app, encode, debut, fin, participants).await;
                assert_eq!(
                    proposees.contains(&nom),
                    statut == StatusCode::CREATED,
                    "{demande}, salle {nom}"
                );
            }
        }
    }
}
