use reqwest::Client;

pub async fn nextcloud_fetch_image(
    client: &Client,
    username: &str,
    app_password: &str,
    image_path: &str,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    todo!();
}
