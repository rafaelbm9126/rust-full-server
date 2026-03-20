use axum::{
    http::{Response, StatusCode, header},
    response::IntoResponse,
};

pub async fn static_index() -> impl IntoResponse {
    let html = tokio::fs::read_to_string("public/index.html")
        .await
        .unwrap_or_default();
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(html)
        .unwrap()
}
