mod api;
mod cache;
mod model;

use anyhow::Result;

use crate::{
    api::ApiClient,
    cache::{CACHE_TTL, Cache, file::FileCache, none::NoCache},
    model::{Deal, Store},
};

const APP_NAME: &str = "gdeal";
const MAX_RESULTS: usize = 5;

async fn fetch_stores<C>(cache: &C, api_client: &ApiClient) -> Result<Vec<Store>>
where
    C: Cache,
{
    match cache.read::<Vec<Store>>("general", "stores").await {
        Ok(stores) => Ok(stores),
        Err(_) => {
            let stores: Vec<Store> = api_client.fetch("stores", &[]).await?;

            cache.write("general", "stores", &stores).await?;

            Ok(stores)
        }
    }
}

async fn fetch_deals<C>(title: &str, cache: &C, api_client: &ApiClient) -> Result<Vec<Deal>>
where
    C: Cache,
{
    match cache.read::<Vec<Deal>>("deals", title).await {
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

            cache.write("deals", title, &deals).await?;

            Ok(deals)
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let home_dir = std::env::home_dir().ok_or(anyhow::anyhow!("Could not find home dir"))?;
    let api_client = ApiClient::new(None)?;
    let query: String = std::env::args().skip(1).collect();
    let cache_type =
        std::env::var(format!("{}_CACHE", APP_NAME.to_uppercase())).unwrap_or("NONE".to_string());

    if !query.is_empty() {
        let (stores, deals) = match cache_type.to_lowercase().as_str() {
            "file" => {
                let cache = FileCache::new(home_dir.join(".cache").join(APP_NAME));

                tokio::try_join!(
                    fetch_stores(&cache, &api_client),
                    fetch_deals(&query, &cache, &api_client)
                )?
            }
            _ => {
                let cache = NoCache;

                tokio::try_join!(
                    fetch_stores(&cache, &api_client),
                    fetch_deals(&query, &cache, &api_client)
                )?
            }
        };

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
