use std::{collections::HashMap, time::{self, Duration}};

use axum::{Router, extract::{Path, State}, http::StatusCode, response::IntoResponse, routing::post};
use serde::{Deserialize, Serialize};

use crate::{AppState, mutable::MutData};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UserID(pub u64);

#[derive(Debug, Clone, Deserialize, Serialize)]
struct UserSaveData {
    pub id: UserID,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserData {
    name: String,
    time_of_last_heartbeat: std::time::Instant,
    current_code: String,
    logged_in: bool,
}

#[derive(Debug, Clone)]
pub struct UserAuth {
    user_data: MutData<HashMap<UserID, UserData>>,
}

impl UserAuth {
    pub fn new() -> Self {
        let mut users = HashMap::new();

        let user_save_data = vec![
            UserSaveData {
                id: UserID(0),
                name: "Admin".to_owned(),
            },
            UserSaveData {
                id: UserID(1),
                name: "Hoggle".to_owned(),
            },
            UserSaveData {
                id: UserID(2),
                name: "Other".to_owned(),
            }
        ];

        let json_save_data = serde_json::to_string(&user_save_data).unwrap();

        std::fs::write("users.json", json_save_data).unwrap();

        Self { user_data: MutData::new(users) }
    }

    pub fn get_router() -> Router<AppState> {
        Router::new()
            .route("/heartbeat/{user_id}/{code}", post(Self::heartbeat_handler))
    }

    pub fn reaper(state: AppState) {
        let mut user_data = state.user_auth.user_data.get_mut();

        let mut users_to_remove = Vec::new();
        for (userid, data) in &*user_data {
            if data.time_of_last_heartbeat.elapsed() > Duration::from_secs(30) {
                users_to_remove.push(*userid);
            }
        }

        for id in users_to_remove {
            println!("Logged out {}({id:?})", user_data.get(&id).unwrap().name);

            user_data.get_mut(&id).unwrap().logged_in = false;
        }
    }

    async fn heartbeat_handler(State(state): 
        State<AppState>, Path((user_id, code)): Path<(UserID, String)>) -> impl IntoResponse
    {
        let mut user_data = state.user_auth.user_data.get_mut();

        if let Some(user) = user_data.get_mut(&user_id) {
            if user.current_code == code {
                user.time_of_last_heartbeat = std::time::Instant::now();
                StatusCode::OK
            } else {
                println!("User attempted to use invalid code");
                StatusCode::UNAUTHORIZED
            }
        } else {
            println!("Nonexistant user attempted to trigger heartbeat");
            StatusCode::UNAUTHORIZED
        }
    }
}