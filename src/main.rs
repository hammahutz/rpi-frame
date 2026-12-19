mod config;
mod nextcloud;

use axum::{Router, routing::get};
use reqwest::Client;
use tracing::{error, info};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_env_filter("debug").init();

    let app_config = match config::load() {
        Ok(result) => {
            info!("Loaded env {}", result.app_env);
            result
        }
        Err(err) => {
            error!("Error loadning environment: {err}");
            panic!("Error: {}", err)
        }
    };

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

    let app = Router::new()
        .route("/", get(index))
        .route("/users", get(list_users).post(create_users))
        .route("/about", get(about));

    let listener = tokio::net::TcpListener::bind(app_config.server)
        .await
        .unwrap();
    info!("Server address: {}", app_config.server.to_string());
    info!("Listening to requests...");
    axum::serve(listener, app).await.unwrap();
}

async fn fetch_image() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    todo!();
}
