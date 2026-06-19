use std::collections::BTreeMap;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use reqwest::Client;
use serde::Deserialize;

use crate::{
    cache::CacheStore,
    config::Config,
    extract::{extract_series_games, extract_tables},
    models::{
        ExtractSeriesOutput, ExtractTablesOutput, PageOutput, RedirectRecord, ResolveOutput,
        SearchOutput, SearchResultRecord, WikiError,
    },
};

#[derive(Debug, Clone)]
pub struct WikiClient {
    config: Config,
    cache: CacheStore,
    http: Client,
}

impl WikiClient {
    pub async fn new(config: Config) -> Result<Self, WikiError> {
        let cache = CacheStore::new(&config.cache_dir).await?;
        let http = Client::builder()
            .user_agent(config.user_agent.clone())
            .build()?;
        Ok(Self {
            config,
            cache,
            http,
        })
    }

    pub async fn search(&self, query: &str, limit: u32) -> Result<SearchOutput, WikiError> {
        let mut params = BTreeMap::new();
        params.insert("action".to_string(), "query".to_string());
        params.insert("format".to_string(), "json".to_string());
        params.insert("formatversion".to_string(), "2".to_string());
        params.insert("list".to_string(), "search".to_string());
        params.insert("srsearch".to_string(), query.to_string());
        params.insert("srlimit".to_string(), limit.to_string());
        params.insert(
            "srprop".to_string(),
            "snippet|timestamp|wordcount".to_string(),
        );

        let response: ActionSearchResponse = self
            .get_json_cached("search", &self.config.action_api_base, &params)
            .await?;

        let results = response
            .query
            .search
            .into_iter()
            .map(|record| SearchResultRecord {
                title: record.title,
                page_id: record.pageid,
                snippet: record.snippet,
                timestamp: record.timestamp,
                wordcount: record.wordcount,
            })
            .collect();

        Ok(SearchOutput {
            schema_version: 1,
            command: "search".to_string(),
            query: query.to_string(),
            total_hits: response.query.searchinfo.and_then(|value| value.totalhits),
            continue_offset: response.r#continue.and_then(|value| value.sroffset),
            results,
        })
    }

    pub async fn resolve(&self, title: &str) -> Result<ResolveOutput, WikiError> {
        let mut params = BTreeMap::new();
        params.insert("action".to_string(), "query".to_string());
        params.insert("format".to_string(), "json".to_string());
        params.insert("formatversion".to_string(), "2".to_string());
        params.insert("titles".to_string(), title.to_string());
        params.insert("redirects".to_string(), "1".to_string());

        let response: ResolveResponse = self
            .get_json_cached("resolve", &self.config.action_api_base, &params)
            .await?;

        let page =
            response.query.pages.into_iter().next().ok_or_else(|| {
                WikiError::Upstream("missing page in resolve response".to_string())
            })?;

        Ok(ResolveOutput {
            schema_version: 1,
            command: "resolve".to_string(),
            requested_title: title.to_string(),
            normalized_title: response
                .query
                .normalized
                .and_then(|entries| entries.into_iter().next().map(|entry| entry.to)),
            resolved_title: page.title,
            page_id: page.pageid,
            redirects: response
                .query
                .redirects
                .unwrap_or_default()
                .into_iter()
                .map(|entry| RedirectRecord {
                    from: entry.from,
                    to: entry.to,
                })
                .collect(),
        })
    }

    pub async fn page(&self, title: &str) -> Result<PageOutput, WikiError> {
        let encoded_title = encode_title(title);
        let url = format!("{}/page/{}", self.config.rest_api_base, encoded_title);

        let response: RestPageResponse =
            self.get_json_cached("page", &url, &BTreeMap::new()).await?;
        Ok(PageOutput {
            schema_version: 1,
            command: "page".to_string(),
            title: response.title,
            key: response.key,
            revision_id: response.latest.id,
            content_model: response.content_model,
            source: response.source,
        })
    }

    pub async fn extract_tables(&self, title: &str) -> Result<ExtractTablesOutput, WikiError> {
        let encoded_title = encode_title(title);
        let url = format!(
            "{}/page/{}/with_html",
            self.config.rest_api_base, encoded_title
        );
        let response: RestPageWithHtmlResponse = self
            .get_json_cached("extract_tables", &url, &BTreeMap::new())
            .await?;

        let tables = extract_tables(&response.html)?;
        Ok(ExtractTablesOutput {
            schema_version: 1,
            command: "extract_tables".to_string(),
            title: response.title,
            key: response.key,
            revision_id: response.latest.id,
            tables,
        })
    }

    pub async fn extract_series(&self, title: &str) -> Result<ExtractSeriesOutput, WikiError> {
        let encoded_title = encode_title(title);
        let url = format!(
            "{}/page/{}/with_html",
            self.config.rest_api_base, encoded_title
        );
        let response: RestPageWithHtmlResponse = self
            .get_json_cached("extract_series", &url, &BTreeMap::new())
            .await?;

        let tables = extract_tables(&response.html)?;
        let games = extract_series_games(&tables);
        Ok(ExtractSeriesOutput {
            schema_version: 1,
            command: "extract_series".to_string(),
            title: response.title,
            key: response.key,
            revision_id: response.latest.id,
            games,
        })
    }

    async fn get_json_cached<T: for<'de> Deserialize<'de>>(
        &self,
        namespace: &str,
        url: &str,
        params: &BTreeMap<String, String>,
    ) -> Result<T, WikiError> {
        let cache_key = format!("{url}?{}", params_cache_key(params));
        if let Some(body) = self
            .cache
            .get(namespace, &cache_key, self.config.cache_ttl)
            .await?
        {
            return Ok(serde_json::from_str(&body)?);
        }

        let body = self
            .http
            .get(url)
            .query(params)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        self.cache.put(namespace, &cache_key, &body).await?;
        Ok(serde_json::from_str(&body)?)
    }
}

fn encode_title(title: &str) -> String {
    let title = title.replace(' ', "_");
    const TITLE_PATH: &AsciiSet = &CONTROLS
        .add(b' ')
        .add(b'\'')
        .add(b'"')
        .add(b'#')
        .add(b'%')
        .add(b'?')
        .add(b'[')
        .add(b']')
        .add(b'{')
        .add(b'}')
        .add(b'|')
        .add(b'\\')
        .add(b'<')
        .add(b'>');
    utf8_percent_encode(&title, TITLE_PATH).to_string()
}

fn params_cache_key(params: &BTreeMap<String, String>) -> String {
    serde_json::to_string(params).unwrap_or_else(|_| "invalid-params".to_string())
}

#[derive(Debug, Deserialize)]
struct ActionSearchResponse {
    #[serde(default)]
    r#continue: Option<SearchContinue>,
    query: SearchQuery,
}

#[derive(Debug, Deserialize)]
struct SearchContinue {
    #[serde(default)]
    sroffset: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    #[serde(default)]
    searchinfo: Option<SearchInfo>,
    #[serde(default)]
    search: Vec<ActionSearchRecord>,
}

#[derive(Debug, Deserialize)]
struct SearchInfo {
    #[serde(default)]
    totalhits: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ActionSearchRecord {
    title: String,
    pageid: i64,
    #[serde(default)]
    snippet: Option<String>,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(default)]
    wordcount: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ResolveResponse {
    query: ResolveQuery,
}

#[derive(Debug, Deserialize)]
struct ResolveQuery {
    #[serde(default)]
    normalized: Option<Vec<NormalizedRecord>>,
    #[serde(default)]
    redirects: Option<Vec<ActionRedirectRecord>>,
    pages: Vec<ResolvedPageRecord>,
}

#[derive(Debug, Deserialize)]
struct NormalizedRecord {
    to: String,
}

#[derive(Debug, Deserialize)]
struct ActionRedirectRecord {
    from: String,
    to: String,
}

#[derive(Debug, Deserialize)]
struct ResolvedPageRecord {
    pageid: i64,
    title: String,
}

#[derive(Debug, Deserialize)]
struct RestPageResponse {
    key: String,
    title: String,
    latest: RestLatest,
    content_model: String,
    source: String,
}

#[derive(Debug, Deserialize)]
struct RestLatest {
    id: i64,
}

#[derive(Debug, Deserialize)]
struct RestPageWithHtmlResponse {
    key: String,
    title: String,
    latest: RestLatest,
    html: String,
}
