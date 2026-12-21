pub struct NextcloudClient {
    clinet: reqwest::Client,
    base_url: String,
    username: String,
    password: String,
}

impl NextcloudClient {
    pub fn new(base_url: String, username: String, password: String) -> Self {
        Self {
            clinet: reqwest::Client::new(),
            base_url,
            username,
            password,
        }
    }

    pub async fn get_file(&self, image: &str) -> Result<bytes::Bytes, reqwest::Error> {
        let url = format!(
            "{}/remote.php/dav/files/{}/Photos/{}.jpg",
            self.base_url, self.username, image
        );

        let respones = self
            .clinet
            .get(url)
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await?
            .error_for_status()?;

        respones.bytes().await
    }
}
