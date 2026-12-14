use std::{fs, sync::{Arc, RwLock}};

use axum::{
    Json, Router, extract::{Path, State}, http::{StatusCode, header}, response::IntoResponse, routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tower_http::services::ServeDir;

#[derive(Deserialize, Clone, Debug)]
struct Config {
    port: u16,
    api_path: String,
}

#[derive(Clone, Debug)]
pub struct MutableState {

}

#[derive(Clone, Debug)]
pub struct AppState {
    config: Config,
    mutable_state: Arc<RwLock<MutableState>>,
}

#[tokio::main]
async fn main() {
    let content = fs::read_to_string("secrets.toml").expect("Failed to read config file");
    let config: Config = toml::from_str(&content).expect("Invalid config");
    let port = config.port;

    let initial_mutable_state = MutableState {};

    let state = AppState {
        config,
        mutable_state: Arc::new(RwLock::new(initial_mutable_state)),
    };

    let api_routes = Router::new()
        .fallback(|| async { (StatusCode::NOT_FOUND, "API route not found") });

    // 1. Build the router and attach route handlers
    let app = Router::new()
        .nest("/api", api_routes)
        .route("/config.js", get(frontend_config))
        .with_state(state)
        .fallback_service(ServeDir::new("website"));

    // 2. Bind to a local port and start the server
    let path = format!("127.0.0.1:{}", port);

    let listener = tokio::net::TcpListener::bind(path.as_str())
        .await
        .unwrap();
    println!("Listening on http://{}", path.as_str());

    axum::serve(listener, app).await.unwrap();
}

async fn frontend_config(State(state): State<AppState>) -> impl IntoResponse {
    let script = format!(
        "window.APP_CONFIG = {{ apiPath: {:?} }};",
        state.config.api_path
    );

    ([(header::CONTENT_TYPE, "application/javascript")], script)
}