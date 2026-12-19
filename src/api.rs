use axum::{Router, routing::get};
use tracing::info;

async fn index() -> &'static str {
    info!(endpoint = "/", method = "GET", "Request received");
    "Home"
}
async fn about() -> &'static str {
    info!(endpoint = "/about", method = "GET", "Request received");
    "About"
}

async fn list_users() -> &'static str {
    info!(endpoint = "/users", method = "GET", "Request received");
    "List users"
}

async fn create_users() -> &'static str {
    info!(endpoint = "/users", method = "POST", "Request received");
    "Create users"
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/users", get(list_users).post(create_users))
        .route("/about", get(about))
}
