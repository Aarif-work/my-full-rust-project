use warp::{self, Reply};
use sqlx::{MySqlPool, Row};
use serde::{Deserialize, Serialize};
use crate::models::{User, TodoList, Todo};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub user_id: i32,
    pub username: String,
    pub message: String,
}

// Auth handlers
pub async fn login_handler(login: LoginRequest, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    let row = sqlx::query("SELECT id, username FROM users WHERE username = ? AND password = ?")
        .bind(&login.username)
        .bind(&login.password)
        .fetch_optional(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;

    match row {
        Some(user) => {
            let response = LoginResponse {
                user_id: user.get("id"),
                username: user.get("username"),
                message: "Login successful".to_string(),
            };
            Ok(warp::reply::with_status(warp::reply::json(&response), warp::http::StatusCode::OK))
        }
        None => {
            let error = serde_json::json!({"error": "Invalid credentials"});
            Ok(warp::reply::with_status(warp::reply::json(&error), warp::http::StatusCode::UNAUTHORIZED))
        }
    }
}

pub async fn register_handler(user: User, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    sqlx::query("INSERT INTO users (username, email, password) VALUES (?, ?, ?)")
        .bind(&user.username)
        .bind(&user.email)
        .bind(&user.password)
        .execute(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    Ok(warp::reply::with_status("User registered", warp::http::StatusCode::CREATED))
}

// TodoList handlers
pub async fn get_user_lists_handler(user_id: i32, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    let rows = sqlx::query("SELECT * FROM todo_lists WHERE user_id = ?")
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    let lists: Vec<TodoList> = rows.iter().map(|row| TodoList {
        id: Some(row.get("id")),
        user_id: row.get("user_id"),
        name: row.get("name"),
    }).collect();
    Ok(warp::reply::json(&lists))
}

pub async fn create_list_handler(user_id: i32, list: TodoList, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    sqlx::query("INSERT INTO todo_lists (user_id, name) VALUES (?, ?)")
        .bind(user_id)
        .bind(&list.name)
        .execute(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    Ok(warp::reply::with_status("List created", warp::http::StatusCode::CREATED))
}

pub async fn delete_list_handler(list_id: i32, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    sqlx::query("DELETE FROM todo_lists WHERE id = ?")
        .bind(list_id)
        .execute(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    Ok(warp::reply::with_status("List deleted", warp::http::StatusCode::OK))
}

// Todo handlers
pub async fn get_list_todos_handler(list_id: i32, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    let rows = sqlx::query("SELECT * FROM todos WHERE list_id = ?")
        .bind(list_id)
        .fetch_all(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    let todos: Vec<Todo> = rows.iter().map(|row| Todo {
        id: Some(row.get("id")),
        list_id: row.get("list_id"),
        title: row.get("title"),
        description: row.get("description"),
        status: row.get("status"),
    }).collect();
    Ok(warp::reply::json(&todos))
}

pub async fn create_todo_handler(list_id: i32, todo: Todo, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    sqlx::query("INSERT INTO todos (list_id, title, description, status) VALUES (?, ?, ?, ?)")
        .bind(list_id)
        .bind(&todo.title)
        .bind(&todo.description)
        .bind(&todo.status)
        .execute(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    Ok(warp::reply::with_status("Todo created", warp::http::StatusCode::CREATED))
}

pub async fn update_todo_handler(todo_id: i32, todo: Todo, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    sqlx::query("UPDATE todos SET title = ?, description = ?, status = ? WHERE id = ?")
        .bind(&todo.title)
        .bind(&todo.description)
        .bind(&todo.status)
        .bind(todo_id)
        .execute(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    Ok(warp::reply::with_status("Todo updated", warp::http::StatusCode::OK))
}

pub async fn delete_todo_handler(todo_id: i32, pool: MySqlPool) -> Result<impl warp::Reply, warp::Rejection> {
    sqlx::query("DELETE FROM todos WHERE id = ?")
        .bind(todo_id)
        .execute(&pool)
        .await
        .map_err(|_| warp::reject::reject())?;
    Ok(warp::reply::with_status("Todo deleted", warp::http::StatusCode::OK))
}