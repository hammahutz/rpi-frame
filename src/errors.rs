use core::fmt;
use std::error::Error;
use std::net::{AddrParseError, Ipv4Addr, SocketAddrV4};
use std::num::ParseIntError;

use axum::body::{self, Body, HttpBody};
use axum::response::{IntoResponse, Response};
use reqwest::StatusCode;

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

#[derive(Debug)]
pub enum AppError {
    ImageNotFound(String),
}

impl From<reqwest::Error> for AppError {
    fn from(value: reqwest::Error) -> Self {
        AppError::ImageNotFound(value.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::ImageNotFound(image) => (
                StatusCode::NOT_FOUND,
                format!("Image {image} not found"),
            )
                .into_response(),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::ImageNotFound(image) => write!(f, "Image {image} not found"),
        }
    }
}
