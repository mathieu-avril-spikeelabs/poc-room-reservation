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
    api::{AppState, router},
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
        reservations: Mutex::new(Vec::new()),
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

#[expect(
    dead_code,
    reason = "utilisé par les tests de consultation de US3 (T064 et suivantes)"
)]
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
