pub mod routes;

use std::sync::Arc;

use crate::clients::NextcloudClient;

#[derive(Clone)]
pub struct AppState {
    pub nextcloud: Arc<NextcloudClient>,
}

impl AppState {
    pub fn new(nextcloud: NextcloudClient) -> Self {
        Self {
            nextcloud: Arc::new(nextcloud),
        }
    }
}

pub fn routes() -> axum::Router<AppState> {
    routes::router()
}
