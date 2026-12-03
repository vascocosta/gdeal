use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anyhow::{Context, Result};
use blake3::Hasher;
use serde::{Serialize, de::DeserializeOwned};

use crate::cache::{CACHE_TTL, Cache};

pub struct FileCache {
    path: PathBuf,
}

impl FileCache {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }
}

impl Cache for FileCache {
    async fn read<T>(&self, namespace: &str, key: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut hasher = Hasher::new();
        hasher.update(namespace.as_bytes());
        hasher.update(b"/");
        hasher.update(key.as_bytes());

        let path = self.path.join(hasher.finalize().to_hex().as_str());
        let metadata = tokio::fs::metadata(&path).await.context("Cache miss")?;
        let modified = metadata.modified()?;
        let now = SystemTime::now();
        let delta = now.duration_since(modified)?;

        if delta < Duration::from_mins(CACHE_TTL) {
            let data = tokio::fs::read_to_string(path).await?;
            let value: T = serde_json::from_str(&data)?;

            Ok(value)
        } else {
            anyhow::bail!("Cache timeout")
        }
    }

    async fn write<T>(&self, namespace: &str, key: &str, data: &T) -> Result<()>
    where
        T: Serialize + Sync,
    {
        let mut hasher = Hasher::new();
        hasher.update(namespace.as_bytes());
        hasher.update(b"/");
        hasher.update(key.as_bytes());

        let path = self.path.join(hasher.finalize().to_hex().as_str());

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let text = serde_json::to_string_pretty(data)?;
        tokio::fs::write(&path, text).await?;

        Ok(())
    }
}
