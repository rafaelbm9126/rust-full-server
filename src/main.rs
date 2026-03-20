pub mod database;
pub mod event;
pub mod server;

use std::{path::Path, sync::Arc};

use crate::{
    database::Database,
    event::EventBus,
    server::{server::server, types::ServerState},
};

#[tokio::main]
async fn main() -> Result<(), ()> {
    let database = Database::init(Path::new("tmp/data.sqlite3"))?;
    let event = Arc::new(EventBus::new());
    database.send_from_event(event.clone());
    let state = ServerState::new(event);

    server(state, 8080).await;

    Ok(())
}
