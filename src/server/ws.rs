use std::sync::Arc;

use axum::{
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt, stream::SplitSink};
use tokio::sync::{Mutex, broadcast::Sender};

use crate::{
    event::{EventBody, EventData},
    server::types::{ClientEvent, ServerEvent, ServerState},
};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<ServerState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: ServerState) {
    let (sink, mut stream) = socket.split();
    let sink = Arc::new(Mutex::new(sink));
    let tx = state.event().tx.clone();

    send_from_event(tx.clone(), sink.clone());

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
                    _ = sink_cp.send(Message::Text(err.into())).await;
                };
                continue;
            }
        };

        match event {
            ClientEvent::Message { content } => {
                _ = tx.send(EventBody::new(EventData::SaveMessage(content)));
            }
        }
    }
}

fn send_from_event(tx: Sender<EventBody>, sink: Arc<Mutex<SplitSink<WebSocket, Message>>>) {
    let mut rx = tx.subscribe();
    tokio::spawn(async move {
        while let Ok(body) = rx.recv().await {
            let mut sink_cp = sink.lock().await;
            match body.data {
                EventData::SendMessage(content) => {
                    let msg = ServerEvent::Text { content }.to_string();
                    _ = sink_cp.send(Message::Text(msg.into())).await;
                }
                _ => {}
            }
        }
    });
}
