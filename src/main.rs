mod api;
mod clients;
mod config;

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

    let app = Router::new().merge(api::router());

    let listener = tokio::net::TcpListener::bind(app_config.server)
        .await
        .unwrap();

    info!("Server address: {}", app_config.server.to_string());
    info!("Listening to requests...");
    axum::serve(listener, app).await.unwrap();
}
