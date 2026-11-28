use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anyhow::{Context, Result};
use reqwest::{Client as HttpClient, ClientBuilder as HttpClientBuilder};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const APP_NAME: &str = "gdeal";
const API_BASE_URL: &str = "https://www.cheapshark.com/api/1.0";
const USER_AGENT: &str = "gdeal/1.0 (gdeal81@hotmail.com)";
const CACHE_TTL: u64 = 30;
const MAX_RESULTS: usize = 5;

#[derive(Default, Debug, Serialize, Deserialize)]
struct Store {
    #[serde(rename = "storeID")]
    store_id: String,
    #[serde(rename = "storeName")]
    store_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Deal {
    title: String,
    #[serde(rename = "storeID")]
    store_id: String,
    #[serde(rename = "salePrice")]
    sale_price: String,
    #[serde(rename = "normalPrice")]
    normal_price: String,
}

struct Cache {
    path: PathBuf,
}

impl Cache {
    fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    fn read<P, T>(&self, key: P) -> Result<T>
    where
        P: AsRef<Path>,
        T: DeserializeOwned,
    {
        let path = self.path.join(key);

        if path.try_exists()? {
            let file = std::fs::File::open(&path)?;
            let metadata = file.metadata()?;
            let modified = metadata.modified()?;
            let now = SystemTime::now();
            let delta = now.duration_since(modified)?;

            if delta < Duration::from_mins(CACHE_TTL) {
                let data = std::fs::read_to_string(path)?;
                let value: T = serde_json::from_str(&data)?;

                Ok(value)
            } else {
                anyhow::bail!("Cache timeout")
            }
        } else {
            anyhow::bail!("Cache miss")
        }
    }

    fn write<P, T>(&self, key: P, data: &T) -> Result<()>
    where
        P: AsRef<Path>,
        T: DeserializeOwned + Serialize,
    {
        let path = self.path.join(key);

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let file = std::fs::File::create(path)?;

        serde_json::to_writer_pretty(file, data)?;

        Ok(())
    }
}

struct ApiClient {
    http_client: HttpClient,
    base_url: &'static str,
}

impl ApiClient {
    fn new(base_url: Option<&'static str>) -> Result<Self> {
        let http_client = HttpClientBuilder::new().user_agent(USER_AGENT).build()?;

        Ok(Self {
            http_client,
            base_url: base_url.unwrap_or(API_BASE_URL),
        })
    }

    async fn fetch<T>(&self, endpoint: &str, params: &[(&str, &str)]) -> Result<T>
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

async fn fetch_stores(cache: &Cache, api_client: &ApiClient) -> Result<Vec<Store>> {
    match cache.read::<_, Vec<Store>>("stores") {
        Ok(stores) => Ok(stores),
        Err(_) => {
            let stores: Vec<Store> = api_client.fetch("stores", &[]).await?;

            cache.write("stores", &stores)?;

            Ok(stores)
        }
    }
}

async fn fetch_deals(title: &str, cache: &Cache, api_client: &ApiClient) -> Result<Vec<Deal>> {
    match cache.read::<_, Vec<Deal>>(&format!("deals/{title}")) {
        Ok(deals) => {
            println!(
                "Showing cached results... This query was performed less than {} minute(s) ago.",
                CACHE_TTL
            );

            Ok(deals)
        }
        Err(_) => {
            let deals: Vec<Deal> = api_client
                .fetch(
                    "deals",
                    &[
                        ("title", title),
                        ("sortBy", "Price"),
                        ("pageSize", "10"),
                        ("exact", "1"),
                    ],
                )
                .await?;

            cache.write(format!("deals/{title}"), &deals)?;

            Ok(deals)
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let home_dir = std::env::home_dir().ok_or(anyhow::anyhow!("Could not find home dir"))?;
    let cache = Cache::new(home_dir.join(".cache").join(APP_NAME));
    let api_client = ApiClient::new(None)?;
    let query: String = std::env::args().skip(1).collect();

    if !query.is_empty() {
        let stores = fetch_stores(&cache, &api_client).await?;
        let deals = fetch_deals(&query, &cache, &api_client).await?;

        if !deals.is_empty() {
            for deal in deals.iter().take(MAX_RESULTS) {
                let store_name =
                    if let Some(store) = stores.iter().find(|s| s.store_id == deal.store_id) {
                        store.store_name.clone()
                    } else {
                        "N/A".to_string()
                    };

                println!(
                    "Game: {} | Current Price: ${} (Regular Price: ${}) | Store: {}",
                    deal.title, deal.sale_price, deal.normal_price, store_name
                )
            }
        } else {
            println!("Game not found.");
        }
    } else {
        println!("Please provide the name of a game.")
    }

    Ok(())
}
