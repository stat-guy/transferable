use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WikiError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("request error: {0}")]
    Request(#[from] reqwest::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("cache error: {0}")]
    Cache(String),
    #[error("upstream error: {0}")]
    Upstream(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchResultRecord {
    pub title: String,
    pub page_id: i64,
    pub snippet: Option<String>,
    pub timestamp: Option<String>,
    pub wordcount: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchOutput {
    pub schema_version: u32,
    pub command: String,
    pub query: String,
    pub total_hits: Option<u64>,
    pub continue_offset: Option<u64>,
    pub results: Vec<SearchResultRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RedirectRecord {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolveOutput {
    pub schema_version: u32,
    pub command: String,
    pub requested_title: String,
    pub normalized_title: Option<String>,
    pub resolved_title: String,
    pub page_id: i64,
    pub redirects: Vec<RedirectRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PageOutput {
    pub schema_version: u32,
    pub command: String,
    pub title: String,
    pub key: String,
    pub revision_id: i64,
    pub content_model: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TableExtract {
    pub index: usize,
    pub caption: Option<String>,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExtractTablesOutput {
    pub schema_version: u32,
    pub command: String,
    pub title: String,
    pub key: String,
    pub revision_id: i64,
    pub tables: Vec<TableExtract>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeriesGameExtract {
    pub game: String,
    pub date: Option<String>,
    pub away_team: String,
    pub home_team: String,
    pub away_score: u32,
    pub home_score: u32,
    pub winner: String,
    pub series_status: Option<String>,
    pub series_wins: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExtractSeriesOutput {
    pub schema_version: u32,
    pub command: String,
    pub title: String,
    pub key: String,
    pub revision_id: i64,
    pub games: Vec<SeriesGameExtract>,
}
