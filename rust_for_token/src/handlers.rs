use crate::{state::AppState, models::AuthRequest, auth::generate_jwt};
use axum::{extract::{State, Json}, http::StatusCode, response::IntoResponse};
use serde_json::json;
use sqlx::Row;

// POST /signup
pub async fn signup(State(state): State<AppState>, Json(payload): Json<AuthRequest>) -> impl IntoResponse {
    let existing = sqlx::query("SELECT id FROM users WHERE username = ?")
        .bind(&payload.username)
        .fetch_optional(&state.db)
        .await;
    
    if existing.unwrap_or(None).is_some() {
        return (StatusCode::CONFLICT, Json(json!({"error":"user already exists"})));
    }
    
    let result = sqlx::query("INSERT INTO users (username, password) VALUES (?, ?)")
        .bind(&payload.username)
        .bind(&payload.password)
        .execute(&state.db)
        .await;
    
    match result {
        Ok(_) => (StatusCode::CREATED, Json(json!({"message": "User created successfully"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Failed to create user"}))),
    }
}

// POST /signin
pub async fn signin(State(state): State<AppState>, Json(payload): Json<AuthRequest>) -> impl IntoResponse {
    let user = sqlx::query("SELECT username, password FROM users WHERE username = ?")
        .bind(&payload.username)
        .fetch_optional(&state.db)
        .await;
    
    match user {
        Ok(Some(row)) => {
            let stored_password: String = row.get("password");
            if stored_password == payload.password {
                let token = generate_jwt(&payload.username, "user", state.jwt_secret.as_ref())
                    .expect("failed to create token");
                (StatusCode::OK, Json(json!({ "token": token, "user": payload.username })))
            } else {
                (StatusCode::UNAUTHORIZED, Json(json!({"error":"invalid credentials"})))
            }
        }
        _ => (StatusCode::UNAUTHORIZED, Json(json!({"error":"invalid credentials"}))),
    }
}

// GET /users
pub async fn get_users(State(state): State<AppState>) -> impl IntoResponse {
    let users = sqlx::query("SELECT username FROM users")
        .fetch_all(&state.db)
        .await;
    
    match users {
        Ok(rows) => {
            let usernames: Vec<String> = rows.iter().map(|row| row.get("username")).collect();
            Json(json!({"users": usernames}))
        }
        Err(_) => Json(json!({"error": "Failed to fetch users"})),
    }
}
