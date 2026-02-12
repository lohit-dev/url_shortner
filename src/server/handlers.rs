use std::{collections::HashMap, sync::Arc};

use axum::{
    Json,
    extract::{Path, State},
    response::{IntoResponse, Redirect},
};
use tokio::sync::RwLock;

use crate::error::AppError;
use crate::server::primitives::{self, ShortenRequest, ShortenResponse};

type Store = Arc<RwLock<HashMap<String, String>>>;

#[derive(Clone)]
pub struct HandlerState {
    pub store: Store,
    pub base_url: String,
}

impl Default for HandlerState {
    fn default() -> Self {
        Self {
            store: Arc::new(RwLock::new(std::collections::HashMap::new())),
            base_url: "http://localhost:8080".to_string(),
        }
    }
}

pub async fn health() -> impl IntoResponse {
    "OK"
}

pub async fn shorten(
    State(state): State<HandlerState>,
    Json(body): Json<ShortenRequest>,
) -> Result<impl IntoResponse, AppError> {
    let url = body.url.trim();
    if url.is_empty() || !primitives::is_valid_url(url) {
        return Err(AppError::InvalidUrl(
            "invalid url: must start with http:// or https://",
        ));
    }

    let code = primitives::short_code();
    let short_url = format!("{}/{}", state.base_url.trim_end_matches('/'), code);

    state.store.write().await.insert(code, url.to_string());

    Ok(Json(ShortenResponse { short_url }))
}

pub async fn redirect(
    State(state): State<HandlerState>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let guard = state.store.read().await;
    match guard.get(&code) {
        Some(long_url) => Ok(Redirect::temporary(long_url)),
        None => Err(AppError::NotFound("short link not found")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::to_bytes, response::IntoResponse};

    fn into_response(result: Result<impl IntoResponse, AppError>) -> axum::response::Response {
        match result {
            Ok(r) => r.into_response(),
            Err(e) => e.into_response(),
        }
    }

    #[tokio::test]
    async fn test_health() {
        let response = health().await;
        let res = response.into_response();
        assert_eq!(res.status(), 200);

        let body = res.into_body();
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        assert_eq!(bytes, "OK".as_bytes());
    }

    #[tokio::test]
    async fn test_shorten_returns_200_and_json_with_short_url() {
        let state = HandlerState::default();
        let req = ShortenRequest {
            url: "https://example.com".to_string(),
        };

        let response = shorten(State(state), Json(req)).await;
        let res = into_response(response);
        assert_eq!(res.status(), 200);

        let body = res.into_body();
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        let parsed: ShortenResponse = serde_json::from_slice(&bytes).unwrap();
        assert!(parsed.short_url.starts_with("http://localhost:8080/"));
        assert!(parsed.short_url.len() > "http://localhost:8080/".len());
    }

    #[tokio::test]
    async fn test_shorten_invalid_url_returns_400() {
        let state = HandlerState::default();
        let req = ShortenRequest {
            url: "not-a-url".to_string(),
        };

        let response = shorten(State(state), Json(req)).await;
        let res = into_response(response);
        assert_eq!(res.status(), 400);

        let body = res.into_body();
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(parsed["error"].as_str().unwrap(), "Invalid request");
    }

    #[tokio::test]
    async fn test_redirect_found_returns_307_and_location_header() {
        let state = HandlerState::default();
        let long_url = "http://example.com";
        let req = ShortenRequest {
            url: long_url.to_string(),
        };

        let shorten_res = shorten(State(state.clone()), Json(req)).await;
        let shorten_res = into_response(shorten_res);
        assert_eq!(shorten_res.status(), 200);

        let body = shorten_res.into_body();
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        let parsed: ShortenResponse = serde_json::from_slice(&bytes).unwrap();
        let code = parsed.short_url.rsplit('/').next().unwrap().to_string();

        let response = redirect(State(state), Path(code)).await;
        let res = into_response(response);
        assert_eq!(res.status(), 307);

        let location = res.headers().get(axum::http::header::LOCATION).unwrap();
        assert_eq!(location.to_str().unwrap(), long_url);
    }

    #[tokio::test]
    async fn test_redirect_not_found_returns_404() {
        let state = HandlerState::default();

        let response = redirect(State(state), Path("nonexistent".to_string())).await;
        let res = into_response(response);
        assert_eq!(res.status(), 404);

        let body = res.into_body();
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(parsed["error"].as_str().unwrap(), "Not found");
    }
}
