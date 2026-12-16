use std::{collections::HashMap, time::{self, Duration, Instant}};

use axum::{Json, Router, extract::{Path, State}, http::StatusCode, response::IntoResponse, routing::post};
use serde::{Deserialize, Serialize};
use serde_json::json;
use rand::distr::{Alphanumeric, SampleString};

use crate::{AppState, mutable::MutData};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UserID(pub u64);

#[derive(Debug, Clone, Deserialize, Serialize)]
struct UserSaveData {
    pub id: UserID,
    pub name: String,
    pub password: String, // i know this is bad but like its not like a bank account is being stored behind this password
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserData {
    pub name: String,
    pub password: String,
    pub time_of_last_heartbeat: std::time::Instant,
    pub current_code: String,
    pub logged_in: bool,
}

#[derive(Debug, Clone)]
pub struct UserAuth {
    user_data: MutData<HashMap<UserID, UserData>>,
}

impl UserAuth {
    pub fn new() -> Self {
        let users = Self::load_user_data();

        println!("{users:?}");

        Self { user_data: MutData::new(users) }
    }

    pub fn get_router() -> Router<AppState> {
        Router::new()
            .route("/login/{user_id}/{password}", post(Self::login_handler))
            .route("/heartbeat/{user_id}/{code}", post(Self::heartbeat_handler))
    }

    fn load_user_data() -> HashMap<UserID, UserData> {
        let users_raw = std::fs::read("users.json").unwrap();

        let users_json = str::from_utf8(&users_raw).unwrap();

        let loaded_save_date = serde_json::from_str::<Vec<UserSaveData>>(users_json).unwrap();

        let mut users = HashMap::new();

        for entry in loaded_save_date {
            let user_data = UserData {
                name: entry.name,
                password: entry.password,
                time_of_last_heartbeat: Instant::now(),
                current_code: String::new(),
                logged_in: false,
            };

            users.insert(entry.id, user_data);
        }

        users
    }

    pub fn reaper(state: AppState) {
        let mut user_data = state.user_auth.user_data.get_mut();

        let mut users_to_remove = Vec::new();
        for (userid, data) in &*user_data {
            if data.time_of_last_heartbeat.elapsed() > Duration::from_secs(30) && data.logged_in {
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

    async fn login_handler(State(state): 
        State<AppState>, Path((user_id, password)): Path<(UserID, String)>) -> impl IntoResponse
    {
        let mut user_data = state.user_auth.user_data.get_mut();

        if let Some(user) = user_data.get_mut(&user_id) {
            if user.password == password {
                user.time_of_last_heartbeat = std::time::Instant::now();

                let code = Alphanumeric.sample_string(&mut rand::rng(), 96);

                println!("Logged in {}({user_id:?}) with code {code}", user.name);

                (StatusCode::OK, Json(json!({"status":"ok","code":code})))
            } else {
                println!("User attempted to use invalid code");
                (StatusCode::UNAUTHORIZED, Json(json!({"status":"invalid_password"})))
            }
        } else {
            println!("Nonexistant user attempted to login");
            (StatusCode::UNAUTHORIZED, Json(json!({"status":"invalid_user"})))
        }
    }
}