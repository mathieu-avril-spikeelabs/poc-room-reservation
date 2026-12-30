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
//!
//! L'annulation `DELETE /reservations/{number}` (specs/002-booking-cancellation) suit le même
//! schéma : demande sans numéro rejetée en `400` (FR-009), puis décision confiée à
//! [`validate_cancellation`] (FR-008).
//!
//! La modification `PATCH /reservations/{number}` (specs/004-modifier-reservation) suit le même
//! schéma : demande illisible, sans élément à modifier ou sans numéro rejetée en `400` (FR-008),
//! puis décision confiée à [`validate_modification`] (FR-007).
//!
//! La recherche `GET /available-rooms` (specs/005-trouver-salle-libre) aussi : paramètre illisible
//! rejeté en `400`, puis décision confiée à [`find_available_rooms`] (FR-004).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{
    BookingRequest, CancellationRefusal, ModificationRefusal, Refusal, Reservation,
    ReservationChanges, Room, RoomSearch, RoomSearchOutcome, find_available_rooms,
    reservations_for_day, validate_booking, validate_cancellation, validate_modification,
};

/// État partagé de l'application (research.md R7, R9).
pub struct AppState {
    /// Salles fournies au démarrage (FR-001).
    pub rooms: Vec<Room>,
    /// Stockage en mémoire, perdu à l'arrêt (research.md R7), protégé par un verrou unique
    /// sous lequel se font toutes les opérations (specs/002-booking-cancellation, research.md N2).
    pub store: Mutex<Store>,
    /// Horloge injectée : lue une fois par requête de réservation (research.md R9).
    pub now: fn() -> NaiveDateTime,
}

/// Prend le verrou du stockage, même s'il a été empoisonné par une panique antérieure.
///
/// Chaque opération modifie le stockage en une seule étape non interruptible (ajout ou
/// retrait d'une réservation, puis mise à jour du compteur ; ou remplacement d'une réservation
/// par une seule affectation, specs/004-modifier-reservation, research.md M5), donc son contenu
/// reste cohérent après une panique : récupérer le verrou évite qu'un seul bug rende toute
/// l'API inutilisable (bilan de la fonctionnalité 002, phase 4).
fn lock_store(state: &AppState) -> MutexGuard<'_, Store> {
    state.store.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Stockage en mémoire des réservations et du compteur de numéros
/// (specs/002-booking-cancellation, research.md N2, data-model.md `Store`).
#[derive(Default)]
pub struct Store {
    /// Réservations existantes (non annulées) (data-model.md `Store.reservations`).
    pub reservations: Vec<Reservation>,
    /// Dernier numéro attribué, `0` au démarrage ; ne décroît jamais
    /// (FR-001, data-model.md `Store.last_number`).
    pub last_number: u64,
}

/// Construit le routeur ; l'état est placé dans un `Arc`, les clones du routeur partagent
/// donc les mêmes réservations.
pub fn router(state: AppState) -> Router {
    Router::new()
        // Liste des salles (specs/003-booking-web-ui, FR-001, research.md W1).
        .route("/rooms", get(list_rooms))
        // Recherche d'une salle libre (specs/005-trouver-salle-libre, FR-001, research.md S1).
        .route("/available-rooms", get(search_available_rooms))
        .route(
            "/rooms/{room_name}/reservations",
            post(create_reservation).get(list_reservations),
        )
        // Annulation par le seul numéro (specs/002-booking-cancellation, FR-004, plan.md D4).
        // Modification sur le même chemin (specs/004-modifier-reservation, FR-001, research.md M1).
        .route(
            "/reservations/{number}",
            delete(cancel_reservation).patch(modify_reservation),
        )
        // Demande sans numéro, déclarée explicitement pour renvoyer l'erreur du contrat plutôt
        // que le 404 générique d'axum (FR-009 de 002, research.md N6 ; FR-008 de 004).
        .route(
            "/reservations",
            delete(cancel_without_number).patch(modify_without_number),
        )
        .route(
            "/reservations/",
            delete(cancel_without_number).patch(modify_without_number),
        )
        .with_state(Arc::new(state))
}

/// `GET /rooms` (specs/003-booking-web-ui, FR-001, FR-002, research.md W1) : toutes les salles
/// avec leur capacité, dans l'ordre de `AppState.rooms`.
///
/// Simple lecture des données de configuration : aucune fonction de domaine, aucun verrou sur
/// le `Store` (les salles n'y sont pas), aucune lecture d'horloge.
async fn list_rooms(State(state): State<Arc<AppState>>) -> Json<Vec<RoomDto>> {
    Json(state.rooms.iter().map(RoomDto::from).collect())
}

/// `GET /available-rooms?date=…&start=…&end=…&participants=…` (specs/005-trouver-salle-libre,
/// FR-001 à FR-005, research.md S1, S3, S4).
///
/// Le stockage est seulement lu : rien n'est enregistré ni bloqué et aucun numéro n'est
/// consommé (FR-001). L'absence de salle n'est pas une erreur : `200`, liste vide et message
/// (FR-005).
async fn search_available_rooms(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let search = match parse_search(&params) {
        Ok(search) => search,
        Err(error) => return error.into_response(),
    };
    let now = (state.now)();
    let store = lock_store(&state);
    let (rooms, message) =
        match find_available_rooms(&search, &state.rooms, &store.reservations, now) {
            Ok(RoomSearchOutcome::Available(rooms)) => (rooms, None),
            Ok(RoomSearchOutcome::NoRoomLargeEnough { largest_capacity }) => {
                let message = format!(
                    "Aucune salle ne peut accueillir {} personnes : la plus grande en accueille \
                     {largest_capacity}.",
                    search.participants
                );
                (vec![], Some(message))
            }
            Ok(RoomSearchOutcome::AllLargeEnoughBooked) => {
                (vec![], Some(MSG_ALL_BOOKED.to_string()))
            }
            Err(refusal) => return ApiError::from(refusal).into_response(),
        };
    let dto = AvailableRoomsDto {
        rooms: rooms.iter().map(RoomDto::from).collect(),
        message,
    };
    (StatusCode::OK, Json(dto)).into_response()
}

/// `POST /rooms/{roomName}/reservations` (FR-002, FR-008, data-model.md §4).
async fn create_reservation(
    State(state): State<Arc<AppState>>,
    Path(room): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    // Corps illisible (pas du JSON, ou JSON qui n'est pas un objet) : seul cas du message
    // générique (FR-012, spec 003, clarification du 2026-12-28).
    let Ok(Json(Value::Object(fields))) = body else {
        return ApiError::invalid_request(MSG_UNREADABLE).into_response();
    };
    // Formats analysés avant tout appel au domaine : une salle inconnue avec une date
    // illisible donne donc 400 et non 404 (FR-012 avant FR-007). Un champ absent, vide ou du
    // mauvais type reçoit le message de ce champ.
    let request = match parse_booking(&fields, room) {
        Ok(request) => request,
        Err(error) => return error.into_response(),
    };
    let now = (state.now)();
    let mut store = lock_store(&state);
    // Numéro proposé au domaine : le suivant du dernier attribué (FR-001, research.md N2).
    let number = store.last_number + 1;
    match validate_booking(&request, &state.rooms, &store.reservations, now, number) {
        Ok(reservation) => {
            // Enregistrement sous le même verrou que la lecture des réservations existantes ;
            // le numéro n'est consommé qu'à l'acceptation (FR-002, data-model.md
            // `Store.last_number`) : un refus ne modifie pas le compteur.
            let dto = ReservationDto::from(&reservation);
            store.reservations.push(reservation);
            store.last_number = number;
            (StatusCode::CREATED, Json(dto)).into_response()
        }
        // Refus : rien n'est enregistré ni consommé, le motif prioritaire est renvoyé
        // (FR-007 de 001, FR-002 de 002).
        Err(refusal) => ApiError::from(refusal).into_response(),
    }
}

/// `GET /rooms/{roomName}/reservations?date=YYYY-MM-DD` (FR-009, FR-012).
async fn list_reservations(
    State(state): State<Arc<AppState>>,
    Path(room): Path<String>,
    query: Result<Query<DayQuery>, QueryRejection>,
) -> Response {
    // Date absente ou illisible : 400 avant la recherche de la salle (FR-012 avant FR-007).
    let Some(date) = query
        .ok()
        .and_then(|Query(q)| q.date)
        .and_then(|d| parse_date(&d))
    else {
        return ApiError::invalid_request(MSG_DATE).into_response();
    };
    let store = lock_store(&state);
    match reservations_for_day(&state.rooms, &store.reservations, &room, date) {
        Ok(day) => {
            let date = date.format("%Y-%m-%d").to_string();
            let message = day
                .is_empty()
                .then(|| format!("Aucune réservation pour la salle {room} le {date}."));
            let dto = DayReservationsDto {
                room,
                date,
                reservations: day.iter().map(ReservationDto::from).collect(),
                message,
            };
            (StatusCode::OK, Json(dto)).into_response()
        }
        Err(refusal) => ApiError::from(refusal).into_response(),
    }
}

/// `DELETE /reservations/{number}` (specs/002-booking-cancellation, FR-004 à FR-007, FR-010,
/// plan.md D4, research.md N4).
///
/// Aucune authentification (FR-010) : le numéro seul désigne la réservation. En cas
/// d'acceptation, la réservation est retirée du stockage sous le même verrou que la décision,
/// ce qui libère immédiatement son créneau (FR-007), et elle est renvoyée en confirmation
/// (FR-006). `store.last_number` n'est jamais décrémenté : un numéro n'est pas réattribué
/// (FR-001, `data-model.md` `Store.last_number`).
async fn cancel_reservation(
    State(state): State<Arc<AppState>>,
    Path(segment): Path<String>,
) -> Response {
    // Seule l'écriture décimale canonique désigne un numéro (data-model.md §3, research.md N6).
    // À défaut, le segment ne désigne aucune réservation : motif « réservation inconnue »,
    // premier dans l'ordre de FR-008, sans appel au domaine.
    let Some(number) = parse_number(&segment) else {
        return ApiError::from(CancellationRefusal::UnknownReservation).into_response();
    };
    let now = (state.now)();
    let mut store = lock_store(&state);
    match validate_cancellation(number, &store.reservations, now) {
        Ok(position) => {
            let reservation = store.reservations.remove(position);
            (StatusCode::OK, Json(ReservationDto::from(&reservation))).into_response()
        }
        // Refus : rien n'est modifié, le motif prioritaire est renvoyé (FR-008).
        Err(refusal) => ApiError::from(refusal).into_response(),
    }
}

/// `DELETE /reservations` et `DELETE /reservations/` : demande sans numéro, rejetée en
/// `400 INVALID_REQUEST` avant tout motif de FR-008, sans toucher au stockage
/// (specs/002-booking-cancellation, FR-009, research.md N6).
async fn cancel_without_number() -> Response {
    ApiError::invalid_request(MSG_NUMBER).into_response()
}

/// `PATCH /reservations/{number}` (specs/004-modifier-reservation, FR-001, FR-002, FR-005 à
/// FR-009, research.md M1, M3 à M5).
///
/// Aucune authentification (FR-009) : le numéro seul désigne la réservation. En cas
/// d'acceptation, la réservation résultante remplace l'ancienne sous le même verrou que la
/// décision, ce qui libère l'ancien créneau (FR-006), et elle est renvoyée en confirmation
/// (FR-005). `store.last_number` n'est jamais modifié (FR-002). Une demande illisible (FR-008) ou
/// refusée (FR-007) ne modifie rien.
async fn modify_reservation(
    State(state): State<Arc<AppState>>,
    Path(segment): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    // Le corps est analysé avant le numéro : une demande illisible est rejetée comme telle, même
    // pour un numéro inconnu (FR-008, research.md M4).
    let Ok(Json(Value::Object(fields))) = body else {
        return ApiError::invalid_request(MSG_UNREADABLE).into_response();
    };
    let changes = match parse_changes(&fields) {
        Ok(changes) => changes,
        Err(error) => return error.into_response(),
    };
    // Numéro mal écrit : il ne désigne aucune réservation, comme pour l'annulation (FR-007).
    let Some(number) = parse_number(&segment) else {
        return ApiError::from(ModificationRefusal::UnknownReservation).into_response();
    };
    let now = (state.now)();
    let mut store = lock_store(&state);
    match validate_modification(number, &changes, &state.rooms, &store.reservations, now) {
        Ok((position, reservation)) => {
            let dto = ReservationDto::from(&reservation);
            // Une seule affectation : jamais d'application partielle (FR-007, research.md M5).
            store.reservations[position] = reservation;
            (StatusCode::OK, Json(dto)).into_response()
        }
        // Refus : rien n'est modifié, le motif prioritaire est renvoyé (FR-007).
        Err(refusal) => ApiError::from(refusal).into_response(),
    }
}

/// `PATCH /reservations` et `PATCH /reservations/` : demande sans numéro, rejetée en
/// `400 INVALID_REQUEST` quel que soit son corps, sans toucher au stockage
/// (specs/004-modifier-reservation, FR-008, research.md M4).
async fn modify_without_number() -> Response {
    ApiError::invalid_request(MSG_NUMBER_TO_MODIFY).into_response()
}

/// Numéro de réservation écrit en décimal canonique (data-model.md §3, research.md N6) :
/// `u64::from_str` puis comparaison de la valeur réécrite avec le segment, ce qui écarte
/// `007`, `+7` et tout segment hors `u64` ; `None` sinon.
fn parse_number(segment: &str) -> Option<u64> {
    segment
        .parse::<u64>()
        .ok()
        .filter(|n| n.to_string() == segment)
}

// Messages des refus `INVALID_REQUEST` (FR-012 de 001, FR-009 de 002 ; spec 003, clarification
// du 2026-12-28) : langage courant, champ à corriger désigné, sans mention de JSON, de corps,
// de paramètre ni de format informatique.
const MSG_UNREADABLE: &str = "La demande n'a pas pu être lue. Vérifiez votre saisie et réessayez.";
const MSG_DATE: &str = "Indiquez une date valide.";
const MSG_START: &str = "Choisissez une heure de début.";
const MSG_END: &str = "Choisissez une heure de fin.";
const MSG_PARTICIPANTS: &str = "Indiquez le nombre de participants (un nombre entier).";
const MSG_NUMBER: &str = "Indiquez le numéro de la réservation à annuler.";
// Messages propres à la modification (FR-008 de 004, research.md M4).
const MSG_NUMBER_TO_MODIFY: &str = "Indiquez le numéro de la réservation à modifier.";
const MSG_NOTHING_TO_MODIFY: &str = "Indiquez au moins un élément à modifier : la date, l'heure \
                                     de début, l'heure de fin ou le nombre de participants.";

/// Raison d'un résultat de recherche vide quand toutes les salles assez grandes sont prises
/// (specs/005-trouver-salle-libre, FR-005, data-model.md §2).
const MSG_ALL_BOOKED: &str =
    "Toutes les salles assez grandes sont déjà réservées sur tout ou partie de ce créneau.";

/// Analyse le corps d'une demande de réservation (schéma `BookingRequest` du contrat,
/// data-model.md §3) : `INVALID_REQUEST` avec le message du premier champ absent, vide, du
/// mauvais type ou mal formé, dans l'ordre date, début, fin, participants (FR-012).
fn parse_booking(fields: &Map<String, Value>, room: String) -> Result<BookingRequest, ApiError> {
    let (date, start, end) = parse_slot(|name| fields.get(name).and_then(Value::as_str))?;
    let participants = match fields.get("participants") {
        Some(Value::Number(n)) => participants_to_i64(n),
        _ => return Err(ApiError::invalid_request(MSG_PARTICIPANTS)),
    };
    Ok(BookingRequest {
        room,
        date,
        start,
        end,
        participants,
    })
}

/// Lecture de la date et des deux heures, commune à la réservation et à la recherche
/// (specs/005-trouver-salle-libre, FR-004) : `text` donne le texte d'un champ, `None` s'il est
/// absent ou n'est pas du texte ; le premier champ en défaut donne le message.
fn parse_slot<'a>(
    text: impl Fn(&str) -> Option<&'a str>,
) -> Result<(NaiveDate, NaiveTime, NaiveTime), ApiError> {
    let date = text("date")
        .and_then(parse_date)
        .ok_or_else(|| ApiError::invalid_request(MSG_DATE))?;
    let start = text("start")
        .and_then(parse_time)
        .ok_or_else(|| ApiError::invalid_request(MSG_START))?;
    let end = text("end")
        .and_then(parse_time)
        .ok_or_else(|| ApiError::invalid_request(MSG_END))?;
    Ok((date, start, end))
}

/// Analyse les paramètres d'une recherche (specs/005-trouver-salle-libre, FR-004, research.md
/// S3) : mêmes messages et même ordre que [`parse_booking`]. Le nombre de participants est lu
/// comme un nombre JSON, ce qui garde la frontière de la réservation entre illisible (`abc`,
/// vide) et invalide (`0`, `-3`, `2.5`).
fn parse_search(params: &HashMap<String, String>) -> Result<RoomSearch, ApiError> {
    let text = |name: &str| params.get(name).map(String::as_str);
    let (date, start, end) = parse_slot(text)?;
    let participants = text("participants")
        .and_then(|p| p.parse::<serde_json::Number>().ok())
        .map(|n| participants_to_i64(&n))
        .ok_or_else(|| ApiError::invalid_request(MSG_PARTICIPANTS))?;
    Ok(RoomSearch {
        date,
        start,
        end,
        participants,
    })
}

/// Analyse les éléments à modifier (schéma `ReservationChanges` du contrat,
/// specs/004-modifier-reservation, FR-001, FR-008, data-model.md §3, research.md M4).
///
/// Clé absente → `None`, valeur conservée. Clé présente mais vide ou illisible, `null` compris →
/// `INVALID_REQUEST` avec le message du premier élément en cause, dans l'ordre date, début, fin,
/// participants : elle n'est jamais traitée comme absente. Les clés inconnues, dont `room`, sont
/// ignorées ; une demande sans aucun des quatre éléments est aussi rejetée.
fn parse_changes(fields: &Map<String, Value>) -> Result<ReservationChanges, ApiError> {
    let date = parse_present(fields, "date", MSG_DATE, |v| {
        v.as_str().and_then(parse_date)
    })?;
    let start = parse_present(fields, "start", MSG_START, |v| {
        v.as_str().and_then(parse_time)
    })?;
    let end = parse_present(fields, "end", MSG_END, |v| v.as_str().and_then(parse_time))?;
    let participants = parse_present(fields, "participants", MSG_PARTICIPANTS, |v| match v {
        Value::Number(n) => Some(participants_to_i64(n)),
        _ => None,
    })?;
    if date.is_none() && start.is_none() && end.is_none() && participants.is_none() {
        return Err(ApiError::invalid_request(MSG_NOTHING_TO_MODIFY));
    }
    Ok(ReservationChanges {
        date,
        start,
        end,
        participants,
    })
}

/// Lit l'élément `name` d'une demande de modification : `None` si la clé est absente,
/// `INVALID_REQUEST` avec `message` si elle est présente et que `parse` ne la lit pas
/// (specs/004-modifier-reservation, FR-008).
fn parse_present<T>(
    fields: &Map<String, Value>,
    name: &str,
    message: &str,
    parse: impl Fn(&Value) -> Option<T>,
) -> Result<Option<T>, ApiError> {
    fields
        .get(name)
        .map(|value| parse(value).ok_or_else(|| ApiError::invalid_request(message)))
        .transpose()
}

/// Convertit le nombre JSON de participants (data-model.md §3, research.md R8) : tout nombre
/// est lisible, la validité est décidée par le domaine.
///
/// - entier représentable → `i64` ;
/// - entier au-delà de `i64::MAX` → `i64::MAX` (capacité dépassée) ;
/// - nombre à valeur entière hors bornes (`1e30`, `-1e30`) → saturé à `i64::MAX` / `i64::MIN` ;
/// - nombre non entier (`2.5`) → `0`, que le domaine refuse en `InvalidParticipants` à la
///   priorité 4, après les règles 1 à 3 (FR-007).
fn participants_to_i64(n: &serde_json::Number) -> i64 {
    if let Some(i) = n.as_i64() {
        return i;
    }
    if n.as_u64().is_some() {
        return i64::MAX;
    }
    match n.as_f64() {
        // Conversion `as` saturante : hors bornes, la valeur est ramenée à `i64::MIN..=i64::MAX`.
        Some(f) if f.fract() == 0.0 => f as i64,
        _ => 0,
    }
}

/// Salle renvoyée au client (schéma `Room` du contrat, specs/003-booking-web-ui,
/// data-model.md `RoomDto`).
#[derive(Debug, Serialize)]
pub struct RoomDto {
    /// Nom exact de la salle (`RoomDto.name`).
    pub name: String,
    /// Nombre maximal de participants (`RoomDto.capacity`).
    pub capacity: u32,
}

impl From<&Room> for RoomDto {
    fn from(room: &Room) -> Self {
        Self {
            name: room.name.clone(),
            capacity: room.capacity,
        }
    }
}

/// Résultat d'une recherche de salle libre (schéma `AvailableRooms` du contrat,
/// specs/005-trouver-salle-libre, FR-003, FR-005, data-model.md `AvailableRoomsDto`).
#[derive(Debug, Serialize)]
pub struct AvailableRoomsDto {
    /// Salles libres et assez grandes, par capacité croissante (`AvailableRoomsDto.rooms`).
    pub rooms: Vec<RoomDto>,
    /// Présent si et seulement si `rooms` est vide (`AvailableRoomsDto.message`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Réservation renvoyée au client (schéma `Reservation` du contrat).
#[derive(Debug, Serialize)]
pub struct ReservationDto {
    pub room: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `HH:MM`.
    pub start: String,
    /// `HH:MM`.
    pub end: String,
    pub participants: u32,
    /// Numéro de réservation, unique toutes salles confondues (specs/002-booking-cancellation,
    /// FR-002, FR-003, data-model.md `Reservation.number`, research.md N7) : présent dans la
    /// confirmation et dans chaque élément de la consultation.
    pub number: u64,
}

impl From<&Reservation> for ReservationDto {
    fn from(r: &Reservation) -> Self {
        Self {
            room: r.room.clone(),
            date: r.date.format("%Y-%m-%d").to_string(),
            start: r.start.format("%H:%M").to_string(),
            end: r.end.format("%H:%M").to_string(),
            participants: r.participants,
            number: r.number,
        }
    }
}

/// Réservations d'une salle pour une journée (schéma `DayReservations` du contrat).
#[derive(Debug, Serialize)]
pub struct DayReservationsDto {
    pub room: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Triées par heure de début croissante (FR-009, SC-004).
    pub reservations: Vec<ReservationDto>,
    /// Présent uniquement si `reservations` est vide (US3-2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Paramètres de requête de la consultation ; `date` est facultative ici pour que son absence
/// soit traitée comme une demande illisible (FR-012) et non par le rejet générique d'axum.
#[derive(Debug, Deserialize)]
pub struct DayQuery {
    pub date: Option<String>,
}

/// Vrai si `s` a exactement la forme `pattern`, où `9` désigne un chiffre ASCII et tout autre
/// caractère doit apparaître tel quel.
fn has_shape(s: &str, pattern: &str) -> bool {
    s.len() == pattern.len()
        && s.bytes().zip(pattern.bytes()).all(|(c, p)| match p {
            b'9' => c.is_ascii_digit(),
            _ => c == p,
        })
}

/// Date `YYYY-MM-DD` d'un jour réel (research.md R8) ; `None` sinon (`2027-02-30`, `15/01/2027`).
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    if !has_shape(s, "9999-99-99") {
        return None;
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

/// Heure `HH:MM` de `00:00` à `23:59` (research.md R8) ; `None` sinon (`25:00`, `24:00`,
/// `9:00`, `10:00:00`). Une heure non alignée comme `10:45` reste lisible.
pub fn parse_time(s: &str) -> Option<NaiveTime> {
    if !has_shape(s, "99:99") {
        return None;
    }
    NaiveTime::parse_from_str(s, "%H:%M").ok()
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

impl ApiError {
    /// Demande illisible (FR-012) : `400 INVALID_REQUEST`, le message désigne le champ en cause.
    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "INVALID_REQUEST",
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = serde_json::json!({ "code": self.code, "message": self.message });
        (self.status, Json(body)).into_response()
    }
}

impl From<Refusal> for ApiError {
    /// Correspondance motif de refus → statut, code stable et message français
    /// (research.md R11, exemples de `contracts/openapi.yaml`).
    fn from(refusal: Refusal) -> Self {
        let unprocessable = |code, message: &str| ApiError {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code,
            message: message.to_string(),
        };
        match refusal {
            Refusal::RoomNotFound(name) => ApiError {
                status: StatusCode::NOT_FOUND,
                code: "ROOM_NOT_FOUND",
                message: format!("Salle inconnue : « {name} »."),
            },
            Refusal::InvalidSlot => unprocessable(
                "INVALID_SLOT",
                "Créneau invalide : l'heure de fin doit être strictement postérieure à l'heure \
                 de début, le même jour.",
            ),
            Refusal::MisalignedTimes => unprocessable(
                "MISALIGNED_TIMES",
                "Horaires non alignés : le début et la fin doivent tomber sur une tranche de \
                 30 minutes (minutes à 00 ou 30).",
            ),
            Refusal::InvalidParticipants => unprocessable(
                "INVALID_PARTICIPANTS",
                "Nombre de participants invalide : il doit être un entier strictement positif.",
            ),
            Refusal::SlotInPast => unprocessable(
                "SLOT_IN_PAST",
                "Créneau dans le passé : le créneau demandé est déjà terminé.",
            ),
            Refusal::CapacityExceeded { capacity } => ApiError {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "CAPACITY_EXCEEDED",
                message: format!(
                    "Capacité dépassée : la salle accueille au maximum {capacity} participants."
                ),
            },
            Refusal::SlotAlreadyBooked => ApiError {
                status: StatusCode::CONFLICT,
                code: "SLOT_ALREADY_BOOKED",
                message: "Créneau déjà réservé : la salle est déjà réservée sur une partie du \
                          créneau demandé."
                    .to_string(),
            },
        }
    }
}

impl From<CancellationRefusal> for ApiError {
    /// Correspondance motif de refus d'annulation → statut, code stable et message français
    /// (specs/002-booking-cancellation, FR-008, research.md N5, exemples de
    /// `contracts/openapi.yaml`). Le message de `RESERVATION_NOT_FOUND` est unique : il ne
    /// révèle pas si le numéro a existé.
    fn from(refusal: CancellationRefusal) -> Self {
        match refusal {
            CancellationRefusal::UnknownReservation => ApiError {
                status: StatusCode::NOT_FOUND,
                code: "RESERVATION_NOT_FOUND",
                message: "Réservation inconnue : aucune réservation ne porte ce numéro."
                    .to_string(),
            },
            CancellationRefusal::ReservationEnded => ApiError {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "RESERVATION_ENDED",
                message: "Réservation terminée : une réservation déjà terminée ne peut plus \
                          être annulée."
                    .to_string(),
            },
        }
    }
}

impl From<ModificationRefusal> for ApiError {
    /// Correspondance motif de refus de modification → statut, code stable et message français
    /// (specs/004-modifier-reservation, FR-007, research.md M3, exemples de
    /// `contracts/openapi.yaml`). « Réservation inconnue » a la même réponse que pour
    /// l'annulation ; les motifs 3 à 8 ont celle d'une nouvelle réservation.
    fn from(refusal: ModificationRefusal) -> Self {
        match refusal {
            ModificationRefusal::UnknownReservation => {
                CancellationRefusal::UnknownReservation.into()
            }
            ModificationRefusal::ReservationEnded => ApiError {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "RESERVATION_ENDED",
                message: "Réservation terminée : une réservation déjà terminée ne peut plus \
                          être modifiée."
                    .to_string(),
            },
            ModificationRefusal::Rule(refusal) => refusal.into(),
        }
    }
}
