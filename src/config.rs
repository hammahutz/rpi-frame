use core::fmt;
use std::error::Error;
use std::net::{AddrParseError, Ipv4Addr, SocketAddrV4};
use std::num::ParseIntError;

use console::style;
use tracing::info;

pub struct Config {
    pub app_env: String,
    pub server: SocketAddrV4,
}

#[derive(Debug)]
pub enum ConfigError {
    InvalidFile(String),
    MissingVariable(String),
    Ipv4AddrError(String),
    PortError(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::InvalidFile(msg) => write!(f, "Invalid env file: {msg}"),
            ConfigError::MissingVariable(msg) => write!(f, "Missing variable: {msg}"),
            ConfigError::Ipv4AddrError(msg) => write!(f, "Invaild Ipv4Addr parse: {msg}"),
            ConfigError::PortError(msg) => write!(f, "Invaild port parse: {msg}"),
        }
    }
}
impl Error for ConfigError {}

impl From<dotenvy::Error> for ConfigError {
    fn from(err: dotenvy::Error) -> Self {
        ConfigError::InvalidFile(err.to_string())
    }
}

impl From<std::env::VarError> for ConfigError {
    fn from(err: std::env::VarError) -> Self {
        ConfigError::MissingVariable(err.to_string())
    }
}

impl From<AddrParseError> for ConfigError {
    fn from(value: AddrParseError) -> Self {
        ConfigError::Ipv4AddrError(value.to_string())
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(value: ParseIntError) -> Self {
        ConfigError::PortError(value.to_string())
    }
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
    info!("{} env file loaded", style("OK").green().bold());
    println!("{} env file loaded", style("OK").green().bold());

    Ok(Config {
        app_env,
        server: SocketAddrV4::new(host, port),
    })
}
