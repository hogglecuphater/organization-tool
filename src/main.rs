use std::{clone, fs, sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard}, time::Duration};

use axum::{
    Json, Router, extract::State, http::{HeaderValue, StatusCode, header}, response::IntoResponse, routing::get,
};
use serde::{Deserialize};
use serde_json::json;
use tower_http::{services::{ServeDir, ServeFile}, set_header::SetResponseHeaderLayer};

use crate::auth::UserAuth;

mod auth;

#[derive(Deserialize, Clone, Debug)]
struct Config {
    port: u16,
    api_path: String,
}

#[derive(Clone, Debug)]
pub struct MutableState {
    user_auth: UserAuth,
}

#[derive(Clone, Debug)]
pub struct AppState {
    config: Config,
    mutable_state: Arc<RwLock<MutableState>>,
}

impl AppState {
    pub fn get_state(&self) -> Option<RwLockReadGuard<'_, MutableState>> {
        self.mutable_state.read().ok()
    }

    pub fn get_mut_state(&self) -> Option<RwLockWriteGuard<'_, MutableState>> {
        self.mutable_state.write().ok()
    }
}

fn backround_work(state: AppState) {
    loop {
        UserAuth::reaper(state.clone());

        std::thread::sleep(Duration::from_secs(1));
    }
}

#[tokio::main]
async fn main() {
    let content = fs::read_to_string("secrets.toml").expect("Failed to read config file");
    let config: Config = toml::from_str(&content).expect("Invalid config");
    let port = config.port;

    let initial_mutable_state = MutableState {
        user_auth: UserAuth::new(),
    };

    let state = AppState {
        config,
        mutable_state: Arc::new(RwLock::new(initial_mutable_state)),
    };

    let state_clone = state.clone();

    std::thread::spawn(move || {
        backround_work(state_clone);
    });

    let api_routes = Router::new()
        .route("/test", get(api_test_handler))
        .nest("/user_auth", UserAuth::get_router())
        .fallback(|| async { (StatusCode::NOT_FOUND, "API route not found") });

    // build the router and attach route handlers
    let app = Router::new()
        .nest("/api", api_routes)
        .route("/config.js", get(config_path_handler))
        .with_state(state)
        .fallback_service(
            ServeDir::new("website").not_found_service(ServeFile::new("website/error/index.html"))
        )
        // for debugging
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store, no-cache, must-revalidate, max-age=0"),
        ));


    // bind to a local port and start the server
    let path = format!("127.0.0.1:{}", port);

    let listener = tokio::net::TcpListener::bind(path.as_str())
        .await
        .unwrap();
    println!("Listening on http://{}", path.as_str());

    axum::serve(listener, app).await.unwrap();
}

async fn config_path_handler(State(state): State<AppState>) -> impl IntoResponse {
    let script = format!(
        "window.APP_CONFIG = {{ apiPath: {:?} }};",
        state.config.api_path
    );

    ([(header::CONTENT_TYPE, "application/javascript")], script)
}

async fn api_test_handler() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"result":"ok"})))
}