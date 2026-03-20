use crate::server::{static_file::static_index, types::ServerState, ws::ws_handler};
use axum::{Router, routing::get};

pub fn router(state: ServerState) -> Router {
    Router::new()
        .route("/", get(static_index))
        .route("/ws", get(ws_handler))
        .with_state(state)
}
