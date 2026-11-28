use anyhow::{Context, Result};
use reqwest::{Client as HttpClient, ClientBuilder as HttpClientBuilder};
use serde::de::DeserializeOwned;

const API_BASE_URL: &str = "https://www.cheapshark.com/api/1.0";
const USER_AGENT: &str = "gdeal/1.0 (gdeal81@hotmail.com)";

pub struct ApiClient {
    http_client: HttpClient,
    base_url: &'static str,
}

impl ApiClient {
    pub fn new(base_url: Option<&'static str>) -> Result<Self> {
        let user_agent = std::env::var("USER_AGENT").unwrap_or(USER_AGENT.to_string());
        let http_client = HttpClientBuilder::new().user_agent(user_agent).build()?;

        Ok(Self {
            http_client,
            base_url: base_url.unwrap_or(API_BASE_URL),
        })
    }

    pub async fn fetch<T>(&self, endpoint: &str, params: &[(&str, &str)]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.http_client
            .get(format!("{}/{}", self.base_url, endpoint))
            .query(params)
            .send()
            .await
            .context("HTTP request failed")?
            .error_for_status()
            .context("HTTP response returned an error")?
            .json()
            .await
            .context("Could not deserialize data")
    }
}
