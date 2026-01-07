use warp::Filter;
use sqlx::MySqlPool;
use crate::handlers::*;

pub fn routes(pool: MySqlPool) -> impl Filter<Extract = impl warp::Reply> + Clone {
    let db = warp::any().map(move || pool.clone());

    let cors = warp::cors()
        .allow_any_origin()
        .allow_headers(vec!["content-type"])
        .allow_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"]);

    let root = warp::path::end()
        .map(|| "Todo API - Auth: POST /login, /register | Lists: GET/POST /users/{id}/lists | Todos: GET/POST /lists/{id}/todos");

    // Auth routes
    let login = warp::path!("login")
        .and(warp::post())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(login_handler);

    let register = warp::path!("register")
        .and(warp::post())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(register_handler);

    // TodoList routes
    let get_user_lists = warp::path!("users" / i32 / "lists")
        .and(warp::get())
        .and(db.clone())
        .and_then(get_user_lists_handler);

    let create_list = warp::path!("users" / i32 / "lists")
        .and(warp::post())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(create_list_handler);

    let delete_list = warp::path!("lists" / i32)
        .and(warp::delete())
        .and(db.clone())
        .and_then(delete_list_handler);

    // Todo routes
    let get_list_todos = warp::path!("lists" / i32 / "todos")
        .and(warp::get())
        .and(db.clone())
        .and_then(get_list_todos_handler);

    let create_todo = warp::path!("lists" / i32 / "todos")
        .and(warp::post())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(create_todo_handler);

    let update_todo = warp::path!("todos" / i32)
        .and(warp::put())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(update_todo_handler);

    let delete_todo = warp::path!("todos" / i32)
        .and(warp::delete())
        .and(db.clone())
        .and_then(delete_todo_handler);

    root.or(login).or(register)
        .or(get_user_lists).or(create_list).or(delete_list)
        .or(get_list_todos).or(create_todo).or(update_todo).or(delete_todo)
        .with(cors)
}