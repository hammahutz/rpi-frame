use crate::clients::NextcloudClient;

pub async fn get_image(
    client: &NextcloudClient,
    image: &str,
) -> Result<bytes::Bytes, reqwest::Error> {
    client.get_file(image).await
}

pub async fn list_image(client: &NextcloudClient) -> Result<String, reqwest::Error> {
    client.get_list().await
}
