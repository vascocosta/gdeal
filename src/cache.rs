pub mod file;
pub mod none;

use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};

pub const CACHE_TTL: u64 = 30;

pub trait Cache {
    async fn read<T>(&self, namespace: &str, key: &str) -> Result<T>
    where
        T: DeserializeOwned;
    async fn write<T>(&self, namespace: &str, key: &str, data: &T) -> Result<()>
    where
        T: Serialize + Sync;
}
