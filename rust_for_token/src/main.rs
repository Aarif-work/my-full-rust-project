mod models;
mod state;
mod auth;
mod handlers;

use axum::{Router, routing::{get, post}};
use state::AppState;
use handlers::{signup, signin, get_users};
use std::sync::Arc;
use tokio::net::TcpListener;
use sqlx::MySqlPool;

#[tokio::main]
async fn main() {
    let database_url = "mysql://root:2024@127.0.0.1:3306/tokens";
    let pool = MySqlPool::connect(database_url)
        .await
        .expect("Failed to connect to database");
    
    let state = AppState {
        db: pool,
        jwt_secret: Arc::new("change_this_secret".to_string()),
    };

    let app = Router::new()
        .route("/signup", post(signup))
        .route("/signin", post(signin))
        .route("/users", get(get_users))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:8080").await.expect("Failed to bind to port 8080");
    println!("Server running at http://127.0.0.1:8080");
    axum::serve(listener, app).await.unwrap();
}
