use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
#[allow(dead_code)]
enum ApiError {
    InternalError,
    NotFound,
    InvalidInput(String),
}
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, pool};

use models::{Book, NewBook};

mod models;
async fn root() -> &'static str {
    "hey, the server works"
}

async fn hello(Path(name): Path<String>) -> String {
    format!("hello, {name}!")
}

async fn list_books(State(pool): State<SqlitePool>) -> Result<Json<Vec<Book>>, StatusCode> {
    let result = sqlx::query_as::<_, Book>("SELECT id, title, author FROM books")
        .fetch_all(&pool)
        .await;
    match result {
        Ok(books) => Ok(Json(books)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn create_books(
    State(pool): State<SqlitePool>,
    Json(input): Json<NewBook>,
) -> Result<(StatusCode, Json<Book>), StatusCode> {
    let result = sqlx::query_as::<_, Book>(
        "INSERT INTO books (title, author) VALUES (?, ?) RETURNING id, title, author",
    )
    .bind(input.title)
    .bind(input.author)
    .fetch_one(&pool)
    .await;

    match result {
        Ok(book) => Ok((StatusCode::CREATED, Json(book))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn add(Path((a, b)): Path<(i64, i64)>) -> String {
    format!("{a} + {b} = {}", a + b)
}

async fn divide(Path((a, b)): Path<(i64, i64)>) -> Result<String, (StatusCode, &'static str)> {
    if b == 0 {
        return Err((StatusCode::BAD_REQUEST, "can't divide by zero"));
    }
    Ok(format!("{a} / {b} = {}", a / b))
}

async fn shout(body: String) -> String {
    if body.is_empty() {
        return "you didn't say anything".to_string();
    }
    format!("{}!!!", body.to_uppercase())
}

#[tokio::main]
async fn main() {
    let db_url = "sqlite://books.db";

    let pool = SqlitePool::connect(db_url)
        .await
        .expect("failed to open books db");

    let app = Router::new()
        .route("/", get(root))
        .route("/hello/{name}", get(hello))
        .route("/add/{a}/{b}", get(add))
        .route("/divide/{a}/{b}", get(divide))
        .route("/shout", post(shout))
        .route("/books", get(list_books).post(create_books))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
