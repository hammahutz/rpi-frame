mod api;
mod clients;
mod config;
pub mod errors;
mod service;

use axum::Router;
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

    let nextcloud = clients::NextcloudClient::new(
        app_config.nextcloud_url,
        app_config.nextcloud_user,
        app_config.nextcloud_password,
    );

    let state = api::AppState::new(nextcloud);

    let app = Router::new().merge(api::routes()).with_state(state);

    let listener = tokio::net::TcpListener::bind(app_config.server)
        .await
        .unwrap();

    info!("Server address: {}", app_config.server.to_string());
    info!("Listening to requests...");
    axum::serve(listener, app).await.unwrap();
}
