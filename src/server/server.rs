use crate::server::{router::router, types::ServerState};

pub async fn server(state: ServerState, port: u16) {
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("no se pudo bindear el puerto");

    axum::serve(listener, router(state))
        .await
        .expect("server error");
}
