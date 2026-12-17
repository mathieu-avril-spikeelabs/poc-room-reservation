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

/// US1-1, FR-008 : 201 et corps reprenant les cinq champs aux formats du contrat.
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
            "participants": 5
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
