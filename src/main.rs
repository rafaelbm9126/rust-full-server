pub mod event;
pub mod server;

use std::sync::Arc;

use crate::{
    event::EventBus,
    server::{server::server, types::ServerState},
};

#[tokio::main]
async fn main() -> Result<(), ()> {
    println!("Hello, world!");

    let event = Arc::new(EventBus::new());
    let state = ServerState::new(event);

    server(state, 8080).await;

    Ok(())
}
