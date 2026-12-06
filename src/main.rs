use axum::{
    Router,
    extract::Path,
    http::StatusCode,
    routing::{get, post},
};
#[allow(dead_code)]
enum ApiError {
    InternalError,
    NotFound,
    InvalidInput(String),
}
async fn root() -> &'static str {
    "hey, the server works"
}

async fn hello(Path(name): Path<String>) -> String {
    format!("hello, {name}!")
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
    let app = Router::new()
        .route("/", get(root))
        .route("/hello/{name}", get(hello))
        .route("/add/{a}/{b}", get(add))
        .route("/divide/{a}/{b}", get(divide))
        .route("/shout", post(shout));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
