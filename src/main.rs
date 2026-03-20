pub mod server;

use crate::server::{server::server, types::ServerState};

#[tokio::main]
async fn main() -> Result<(), ()> {
    println!("Hello, world!");

    let state = ServerState {};

    server(state, 8080).await;

    Ok(())
}
