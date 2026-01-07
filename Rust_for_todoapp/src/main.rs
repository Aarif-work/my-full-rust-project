mod models;
mod handlers;
mod routes;

use sqlx::MySqlPool;
use routes::routes;

#[tokio::main]
async fn main() {
    let pool = MySqlPool::connect("mysql://root:2024@localhost:3306/todoapp")
        .await
        .expect("Failed to connect to database");

    println!("Server running at http://127.0.0.1:8080");
    
    warp::serve(routes(pool))
        .run(([127, 0, 0, 1], 8080))
        .await;
}

