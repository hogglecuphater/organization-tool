use std::{collections::HashMap, fs, time::{self, Duration, Instant}};

use argon2::{Argon2, PasswordHasher, password_hash::phc::SaltString};
use axum::{Json, Router, extract::{Path, State}, http::StatusCode, response::IntoResponse, routing::post};
use serde::{Deserialize, Serialize};
use serde_json::json;
use rand::distr::{Alphanumeric, SampleString};

use crate::{AppState, mutable::MutData};

const USER_DATA_FILE_PATH: &str = "users.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UserID(pub u64);

#[derive(Debug, Clone, Deserialize, Serialize)]
struct UserSaveData {
    pub id: UserID,
    pub name: String,
    pub hashed_password: String,
}

impl UserSaveData {
    pub fn from_user_data(id: UserID, data: UserData) -> Self {
        Self { id, name: data.name, hashed_password: data.hashed_password }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserData {
    pub name: String,
    pub hashed_password: String,
    pub time_of_last_heartbeat: std::time::Instant,
    pub current_code: String,
    pub logged_in: bool,
}

impl UserData {
    pub fn from_save_data(save_data: UserSaveData) -> Self {
        Self {
            name: save_data.name,
            hashed_password: save_data.hashed_password,
            time_of_last_heartbeat: Instant::now(),
            current_code: String::new(),
            logged_in: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UserAuth {
    user_data: MutData<HashMap<UserID, UserData>>,
}

impl UserAuth {
    pub fn new() -> Self {
        let mut users = Self::load_user_data();

        // Self::add_user(&mut users, UserID(2), "Logan", b"");

        println!("{users:?}");

        Self { user_data: MutData::new(users) }
    }

    pub fn get_router() -> Router<AppState> {
        Router::new()
            .route("/login/{user_id}/{password}", post(Self::login_handler))
            .route("/heartbeat/{user_id}/{code}", post(Self::heartbeat_handler))
    }

    fn add_user(users: &mut HashMap<UserID, UserData>, id: UserID, name: &str, password: &[u8]) {
        let argon2 = Argon2::default();
        let hashed_password = argon2.hash_password(password).unwrap().to_string(); 

        let user_save = UserSaveData { id, name: name.to_owned(), hashed_password };

        users.insert(user_save.id, UserData::from_save_data(user_save));

        Self::save_user_data(users);
    }

    fn save_user_data(data: &HashMap<UserID, UserData>) {
        let mut save_data = Vec::new();

        for (id, user) in data {
            save_data.push(UserSaveData {
                id: *id,
                name: user.name.clone(),
                hashed_password: user.hashed_password.clone(),
            });
        }

        let json_save_data = serde_json::to_string(&save_data).unwrap();

        std::fs::write(USER_DATA_FILE_PATH, json_save_data).unwrap();
    }

    fn load_user_data() -> HashMap<UserID, UserData> {
        let users_raw = std::fs::read(USER_DATA_FILE_PATH).unwrap();

        let users_json = str::from_utf8(&users_raw).unwrap();

        let loaded_save_date = serde_json::from_str::<Vec<UserSaveData>>(users_json).unwrap();

        let mut users = HashMap::new();

        for entry in loaded_save_date {
            let user_data = UserData {
                name: entry.name,
                hashed_password: entry.hashed_password,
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
            if user.hashed_password == password {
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