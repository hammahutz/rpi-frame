use std::net::{Ipv4Addr, SocketAddrV4};

use tracing::info;

use crate::errors::ConfigError;

pub struct Config {
    pub app_env: String,
    pub server: SocketAddrV4,
    pub nextcloud_url: String,
    pub nextcloud_user: String,
    pub nextcloud_password: String,
}

pub fn load() -> Result<Config, ConfigError> {
    let env_file = if cfg!(debug_assertions) {
        ".env.dev"
    } else {
        ".env.prod"
    };

    info!("Load env file{}", env_file);
    dotenvy::from_filename(env_file)?;

    let app_env = std::env::var("APP_ENV")?;
    let host = std::env::var("HOST")?.parse::<Ipv4Addr>()?;
    let port: u16 = std::env::var("PORT")?.parse()?;
    let nextcloud_url = std::env::var("NEXTCLOUD_URL")?;
    let nextcloud_user = std::env::var("NEXTCLOUD_USER")?;
    let nextcloud_password = std::env::var("NEXTCLOUD_PASSWORD")?;

    info!("Env file loaded");

    Ok(Config {
        app_env,
        server: SocketAddrV4::new(host, port),
        nextcloud_url,
        nextcloud_user,
        nextcloud_password,
    })
}
