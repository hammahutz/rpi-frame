use reqwest::Method;

pub struct NextcloudClient {
    client: reqwest::Client,
    base_url: String,
    username: String,
    password: String,
}

impl NextcloudClient {
    pub fn new(base_url: String, username: String, password: String) -> Self {
        Self {
            client: reqwest::Client::new(),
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
            .client
            .get(url)
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await?
            .error_for_status()?;

        respones.bytes().await
    }

    pub async fn get_list(&self) -> Result<String, reqwest::Error> {
        let url = format!(
            "{}/remote.php/dav/files/{}/Photos/",
            self.base_url, self.username
        );

        let respones = self
            .client
            .request(Method::from_bytes(b"PROPFIND").unwrap(), url)
            .header("Depth", "1")
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await?
            .error_for_status()?;

        let body = respones.text().await?;

        Ok(body)
    }
}
