use std::sync::Arc;

use axum::{
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use tokio::sync::Mutex;

use crate::server::types::{ClientEvent, ServerEvent, ServerState};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<ServerState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, _state: ServerState) {
    let (sink, mut stream) = socket.split();
    let sink = Arc::new(Mutex::new(sink));

    while let Some(Ok(raw)) = stream.next().await {
        let text = match raw {
            Message::Text(t) => t.to_string(),
            Message::Close(_) => break,
            _ => continue,
        };

        let event: ClientEvent = match serde_json::from_str(&text) {
            Ok(e) => e,
            Err(e) => {
                let err = ServerEvent::Error {
                    content: format!("parse error: {e}"),
                }
                .to_string();
                {
                    let mut sink_cp = sink.lock().await;
                    let _ = sink_cp.send(Message::Text(err.into())).await;
                };
                continue;
            }
        };

        match event {
            ClientEvent::Message { content } => {
                let msg = ServerEvent::Text {
                    content: format!("response: {content}"),
                }
                .to_string();
                {
                    let mut sink_cp = sink.lock().await;
                    let _ = sink_cp.send(Message::Text(msg.into())).await;
                };
            }
        }
    }
}
