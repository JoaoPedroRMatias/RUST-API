use axum::{routing::get, Router};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use crate::app::controllers::index::index_controller;
use crate::app::errors::AppError;
use crate::app::state::AppState;

pub fn public(state: AppState) -> Router {
    Router::new()
        .route("/", get(index_controller::home))
        .fallback(|| async { AppError::NotFound("Route not found".to_string()) })
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
