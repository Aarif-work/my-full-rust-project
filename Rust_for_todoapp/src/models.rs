use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: Option<i32>,
    pub username: String,
    pub email: String,
    pub password: String,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Serialize, Deserialize)]
pub struct TodoList {
    pub id: Option<i32>,
    pub user_id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct Todo {
    pub id: Option<i32>,
    pub list_id: i32,
    pub title: String,
    pub description: String,
    pub status: String,
}