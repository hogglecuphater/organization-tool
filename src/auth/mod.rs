use std::collections::HashMap;

use axum::{Router, extract::State, http::StatusCode, response::IntoResponse, routing::post};

use crate::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserID(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserData {
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserSession {
    time_of_last_heartbeat: std::time::Instant,
}

#[derive(Debug, Clone)]
pub struct Auth {
    user_data: HashMap<UserID, UserData>,
    user_session_info: HashMap<UserID, UserSession>,
}

impl Auth {
    pub fn new() -> Self {
        Self { user_data: HashMap::new(), user_session_info: HashMap::new() }
    }

    pub fn get_router() -> Router<AppState> {
        Router::new()
            .route("/heartbeat", post(Self::heartbeat_handler))
    }

    async fn heartbeat_handler(State(state): State<AppState>) -> impl IntoResponse {
        StatusCode::OK
    }
}