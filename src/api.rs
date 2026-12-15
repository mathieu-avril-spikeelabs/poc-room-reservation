//! Couche HTTP mince (axum) au-dessus du domaine pur (plan.md « Architecture »).
//!
//! Ordre de traitement d'une requête :
//!
//! 1. **analyse** des formats (FR-012) : toute demande illisible (JSON invalide, champ
//!    manquant ou de mauvais type, date ou heure mal formée) est rejetée en
//!    `400 INVALID_REQUEST`, avant tout appel au domaine ;
//! 2. **domaine** (FR-007) : la demande lisible est confiée à la fonction de décision, dont le
//!    motif de refus éventuel est traduit en statut, code stable et message français
//!    (research.md R11).

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::NaiveDateTime;

use crate::domain::{Reservation, Room};

/// État partagé de l'application (research.md R7, R9).
pub struct AppState {
    /// Salles fournies au démarrage (FR-001).
    pub rooms: Vec<Room>,
    /// Stockage en mémoire, perdu à l'arrêt (research.md R7).
    pub reservations: Mutex<Vec<Reservation>>,
    /// Horloge injectée : lue une fois par requête de réservation (research.md R9).
    pub now: fn() -> NaiveDateTime,
}

/// Construit le routeur ; l'état est placé dans un `Arc`, les clones du routeur partagent
/// donc les mêmes réservations.
pub fn router(state: AppState) -> Router {
    Router::<Arc<AppState>>::new().with_state(Arc::new(state))
}

/// Erreur renvoyée au client : corps JSON `{"code", "message"}` (schéma `Error` du contrat).
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    /// Code stable destiné aux machines (research.md R11).
    pub code: &'static str,
    /// Explication en français destinée à l'humain.
    pub message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = serde_json::json!({ "code": self.code, "message": self.message });
        (self.status, Json(body)).into_response()
    }
}
