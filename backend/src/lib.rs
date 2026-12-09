//! Kosta: layanan API pengelolaan kos dan sewa.

use axum::{Json, Router, routing::get};
use serde_json::json;

/// Membuat router dengan endpoint pemeriksaan kesehatan.
pub fn app() -> Router {
    Router::new().route("/healthz", get(health))
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

/// Alamat dengar dari variabel lingkungan `HTTP_ADDR`, bawaan `0.0.0.0:8080`.
pub fn listen_addr(env: Option<&str>) -> String {
    match env {
        Some(v) if !v.is_empty() => v.to_string(),
        _ => "0.0.0.0:8080".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_returns_ok() {
        let res = app()
            .oneshot(Request::get("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(String::from_utf8_lossy(&body).contains("ok"));
    }

    #[tokio::test]
    async fn unknown_route_is_404() {
        let res = app()
            .oneshot(Request::get("/nope").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn listen_addr_defaults() {
        assert_eq!(listen_addr(None), "0.0.0.0:8080");
        assert_eq!(listen_addr(Some("")), "0.0.0.0:8080");
        assert_eq!(listen_addr(Some("127.0.0.1:9000")), "127.0.0.1:9000");
    }
}
