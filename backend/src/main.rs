//! Serveur de réservation de salles : écoute sur 127.0.0.1:3000 (research.md R13).

use std::sync::Mutex;

use chrono::NaiveDateTime;
use poc_room_reservation::{
    api::{AppState, Store, router},
    rooms::default_rooms,
};

/// Horloge système dans le fuseau local du serveur, celui du lieu des salles (research.md R5, R9).
fn system_now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

#[tokio::main]
async fn main() {
    let state = AppState {
        rooms: default_rooms(),
        store: Mutex::new(Store::default()),
        now: system_now,
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("écoute sur 127.0.0.1:3000");
    println!("Serveur de réservation à l'écoute sur http://127.0.0.1:3000");
    axum::serve(listener, router(state))
        .await
        .expect("serveur HTTP");
}
