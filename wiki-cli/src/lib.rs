pub mod cache;
pub mod client;
pub mod config;
pub mod extract;
pub mod models;

pub use client::WikiClient;
pub use config::Config;
pub use extract::{extract_series_games, extract_tables};
pub use models::{
    ExtractSeriesOutput, ExtractTablesOutput, PageOutput, ResolveOutput, SearchOutput,
    SeriesGameExtract, TableExtract, WikiError,
};
