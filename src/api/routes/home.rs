use tracing::info;

pub async fn index() -> &'static str {
    info!(endpoint = "/", method = "GET", "Request received");
    "Home"
}

pub async fn about() -> &'static str {
    info!(endpoint = "/about", method = "GET", "Request received");
    "About"
}
