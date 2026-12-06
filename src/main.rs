use axum::{Router, routing::get};
enum ApiError {
    InternalError,
    NotFound,
    InvalidInput(String),
}

async fn health_check() {}

fn create_app() -> Router {
    Router::new().route("/health", get(health_check))
}
#[tokio::main]
async fn main() {
    let app = create_app();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:6767")
        .await
        .expect("Failed to listen properly.");
    println!("Server running on http://localhost:6767");
    axum::serve(listener, app)
        .await
        .expect("Failed to start server.")
}
