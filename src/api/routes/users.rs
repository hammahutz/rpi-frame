use tracing::info;

pub async fn list_users() -> &'static str {
    info!(endpoint = "/users", method = "GET", "Request received");
    "List users"
}

pub async fn create_users() -> &'static str {
    info!(endpoint = "/users", method = "POST", "Request received");
    "Create users"
}
