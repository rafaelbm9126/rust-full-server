use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ServerState {}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    Text { content: String },
    Error { content: String },
}
impl ServerEvent {
    pub fn to_string(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// { "type": "message", "content": "..." }
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientEvent {
    Message { content: String },
}
