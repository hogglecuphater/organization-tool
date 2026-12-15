use std::{collections::HashMap, time::{self, Duration}};

use axum::{Router, extract::{Path, State}, http::StatusCode, response::IntoResponse, routing::post};
use serde::{Deserialize, Serialize};

use crate::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UserID(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserData {
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserSession {
    time_of_last_heartbeat: std::time::Instant,
    current_code: String,
}

#[derive(Debug, Clone)]
pub struct UserAuth {
    user_data: HashMap<UserID, UserData>,
    user_session_info: HashMap<UserID, UserSession>,
}

impl UserAuth {
    pub fn new() -> Self {
        Self { user_data: HashMap::new(), user_session_info: HashMap::new() }
    }

    pub fn get_router() -> Router<AppState> {
        Router::new()
            .route("/heartbeat/{user_id}", post(Self::heartbeat_handler))
    }

    pub fn reaper(state: AppState) {
        let mut mut_state = match state.get_mut_state() {
            Some(v) => v,
            None => return,
        };

        let mut users_to_remove = Vec::new();
        for (userid, session_info) in &mut mut_state.user_auth.user_session_info {
            if time::Instant::now() - session_info.time_of_last_heartbeat > Duration::from_secs(30) {
                
            }
            users_to_remove.push(*userid);
        }

        for id in users_to_remove {
            println!("Removed {id:?}");

            mut_state.user_auth.user_session_info.remove(&id);
        }
    }

    async fn heartbeat_handler(State(state): 
        State<AppState>, Path((user_id, code)): Path<(UserID, String)>) -> impl IntoResponse
    {
        let mut mut_state = match state.get_mut_state() {
            Some(gaurd) => gaurd,
            None => return StatusCode::INTERNAL_SERVER_ERROR,
        };

        if let Some(user) = mut_state.user_auth.user_session_info.get_mut(&user_id) {
            if user.current_code == code {
                user.time_of_last_heartbeat = std::time::Instant::now();
                StatusCode::OK
            } else {
                StatusCode::UNAUTHORIZED
            }
        } else {
            StatusCode::UNAUTHORIZED
        }
    }
}