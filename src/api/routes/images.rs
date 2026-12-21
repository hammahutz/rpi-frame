use axum::{
    extract::{Path, State},
    http::header,
    response::Response,
};

use crate::{api::AppState, errors::AppError, service};

#[axum::debug_handler]
pub async fn get_image(
    State(state): State<AppState>,
    Path(image): Path<String>,
) -> Result<Response, AppError> {
    let image = service::get_image(&state.nextcloud, &image).await?;

    Ok(Response::builder()
        .header(header::CONTENT_TYPE, "image/jpeg")
        .body(image.into())
        .unwrap())
}

#[axum::debug_handler]
pub async fn get_image_list(State(state): State<AppState>) -> Result<Response, AppError> {
    let response = service::list_image(&state.nextcloud).await?;

    Ok(Response::builder()
        .header(header::CONTENT_TYPE, "application/xml; charset=utf-8")
        .body(response.into())
        .unwrap())
}
