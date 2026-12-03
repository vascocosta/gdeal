use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};

use crate::cache::Cache;

pub struct NoCache;

impl Cache for NoCache {
    async fn read<T>(&self, _: &str, _: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        anyhow::bail!("Cache miss")
    }

    async fn write<T>(&self, _: &str, _: &str, _: &T) -> Result<()>
    where
        T: Serialize,
    {
        Ok(())
    }
}
