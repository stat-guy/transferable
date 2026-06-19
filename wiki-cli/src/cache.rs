use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use sha2::{Digest, Sha256};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::models::WikiError;

#[derive(Debug, Clone)]
pub struct CacheStore {
    root: PathBuf,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct CacheEntry {
    fetched_at: String,
    body: String,
}

impl CacheStore {
    pub async fn new(root: &Path) -> Result<Self, WikiError> {
        tokio::fs::create_dir_all(root).await?;
        Ok(Self {
            root: root.to_path_buf(),
        })
    }

    pub async fn get(
        &self,
        namespace: &str,
        key: &str,
        ttl: Duration,
    ) -> Result<Option<String>, WikiError> {
        let path = self.entry_path(namespace, key);
        let Ok(raw) = tokio::fs::read_to_string(&path).await else {
            return Ok(None);
        };

        let entry: CacheEntry = serde_json::from_str(&raw)?;
        let fetched_at = OffsetDateTime::parse(&entry.fetched_at, &Rfc3339)
            .map_err(|error| WikiError::Cache(error.to_string()))?;
        let age = (OffsetDateTime::now_utc() - fetched_at)
            .try_into()
            .unwrap_or(Duration::MAX);

        if age > ttl {
            let _ = tokio::fs::remove_file(&path).await;
            return Ok(None);
        }

        Ok(Some(entry.body))
    }

    pub async fn put(&self, namespace: &str, key: &str, body: &str) -> Result<(), WikiError> {
        let path = self.entry_path(namespace, key);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let entry = CacheEntry {
            fetched_at: OffsetDateTime::now_utc()
                .format(&Rfc3339)
                .map_err(|error| WikiError::Cache(error.to_string()))?,
            body: body.to_string(),
        };
        tokio::fs::write(path, serde_json::to_vec(&entry)?).await?;
        Ok(())
    }

    fn entry_path(&self, namespace: &str, key: &str) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        let digest = hasher.finalize();
        let digest = digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();

        self.root.join(namespace).join(format!("{digest}.json"))
    }
}
