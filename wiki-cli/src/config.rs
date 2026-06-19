use std::{path::PathBuf, time::Duration};

#[derive(Clone, Debug)]
pub struct Config {
    pub action_api_base: String,
    pub rest_api_base: String,
    pub user_agent: String,
    pub cache_dir: PathBuf,
    pub cache_ttl: Duration,
}

impl Default for Config {
    fn default() -> Self {
        let cache_dir = std::env::var("WIKI_CACHE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                dirs::cache_dir()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("wiki")
            });
        let cache_ttl = std::env::var("WIKI_CACHE_TTL_SECS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(60 * 60 * 24 * 7));

        Self {
            action_api_base: std::env::var("WIKI_ACTION_API_BASE")
                .unwrap_or_else(|_| "https://en.wikipedia.org/w/api.php".to_string()),
            rest_api_base: std::env::var("WIKI_REST_API_BASE")
                .unwrap_or_else(|_| "https://en.wikipedia.org/w/rest.php/v1".to_string()),
            user_agent: std::env::var("WIKI_USER_AGENT").unwrap_or_else(|_| {
                "wiki/0.1 (local-agent-cli; set WIKI_USER_AGENT for production use)".to_string()
            }),
            cache_dir,
            cache_ttl,
        }
    }
}
