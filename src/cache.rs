use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anyhow::Result;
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

    pub fn read<P, T>(&self, key: P) -> Result<T>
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

    pub fn write<P, T>(&self, key: P, data: &T) -> Result<()>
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
