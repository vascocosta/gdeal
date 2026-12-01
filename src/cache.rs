use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};

pub const CACHE_TTL: u64 = 30;

pub struct Cache {
    path: PathBuf,
}

impl Cache {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub async fn read<P, T>(&self, key: P) -> Result<T>
    where
        P: AsRef<Path>,
        T: DeserializeOwned,
    {
        let path = self.path.join(key);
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

    pub async fn write<P, T>(&self, key: P, data: &T) -> Result<()>
    where
        P: AsRef<Path>,
        T: Serialize,
    {
        let path = self.path.join(key);

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let text = serde_json::to_string_pretty(data)?;

        tokio::fs::write(&path, text).await?;

        Ok(())
    }
}
