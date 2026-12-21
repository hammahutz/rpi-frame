use axum::{Router, routing::get};

use super::AppState;

pub mod home;
pub mod images;
pub mod users;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(home::index))
        .route("/users", get(users::list_users).post(users::create_users))
        .route("/about", get(home::about))
        .route("/images/{path}", get(images::get_image))
        .route("/images/list", get(images::get_image_list))
}
