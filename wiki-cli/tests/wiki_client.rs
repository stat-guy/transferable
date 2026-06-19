use std::{path::PathBuf, time::Duration};

use tempfile::TempDir;
use wiki::{Config, WikiClient, extract_series_games, extract_tables};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

fn test_config(server: &MockServer, cache_dir: PathBuf) -> Config {
    Config {
        action_api_base: format!("{}/w/api.php", server.uri()),
        rest_api_base: format!("{}/w/rest.php/v1", server.uri()),
        user_agent: "wiki-test/0.1 (test@example.invalid)".to_string(),
        cache_dir,
        cache_ttl: Duration::from_secs(60 * 60),
    }
}

#[tokio::test]
async fn search_returns_expected_machine_output() {
    let server = MockServer::start().await;
    let cache_dir = TempDir::new().unwrap();

    Mock::given(method("GET"))
        .and(path("/w/api.php"))
        .and(query_param("action", "query"))
        .and(query_param("list", "search"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            r#"{
              "batchcomplete": true,
              "continue": { "sroffset": 2, "continue": "-||" },
              "query": {
                "searchinfo": { "totalhits": 25 },
                "search": [
                  {
                    "title": "2023 NBA playoffs",
                    "pageid": 70868858,
                    "snippet": "Professional basketball postseason",
                    "timestamp": "2026-04-04T03:53:53Z",
                    "wordcount": 16589
                  },
                  {
                    "title": "2024 NBA playoffs",
                    "pageid": 73498912,
                    "snippet": "Professional basketball postseason",
                    "timestamp": "2026-04-12T03:53:53Z",
                    "wordcount": 17000
                  }
                ]
              }
            }"#,
            "application/json",
        ))
        .mount(&server)
        .await;

    let client = WikiClient::new(test_config(&server, cache_dir.path().to_path_buf()))
        .await
        .unwrap();
    let output = client.search("NBA playoffs", 2).await.unwrap();

    assert_eq!(output.command, "search");
    assert_eq!(output.query, "NBA playoffs");
    assert_eq!(output.total_hits, Some(25));
    assert_eq!(output.continue_offset, Some(2));
    assert_eq!(output.results.len(), 2);
    assert_eq!(output.results[0].title, "2023 NBA playoffs");
    assert_eq!(output.results[0].page_id, 70868858);
}

#[tokio::test]
async fn resolve_tracks_normalization_and_redirects() {
    let server = MockServer::start().await;
    let cache_dir = TempDir::new().unwrap();

    Mock::given(method("GET"))
        .and(path("/w/api.php"))
        .and(query_param("action", "query"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            r#"{
              "batchcomplete": true,
              "query": {
                "normalized": [
                  { "from": "golden state warriors", "to": "Golden State Warriors" }
                ],
                "redirects": [
                  { "from": "Warriors", "to": "Golden State Warriors" }
                ],
                "pages": [
                  {
                    "pageid": 1234,
                    "title": "Golden State Warriors"
                  }
                ]
              }
            }"#,
            "application/json",
        ))
        .mount(&server)
        .await;

    let client = WikiClient::new(test_config(&server, cache_dir.path().to_path_buf()))
        .await
        .unwrap();
    let output = client.resolve("golden state warriors").await.unwrap();

    assert_eq!(output.command, "resolve");
    assert_eq!(output.requested_title, "golden state warriors");
    assert_eq!(
        output.normalized_title.as_deref(),
        Some("Golden State Warriors")
    );
    assert_eq!(output.resolved_title, "Golden State Warriors");
    assert_eq!(output.page_id, 1234);
    assert_eq!(output.redirects.len(), 1);
    assert_eq!(output.redirects[0].from, "Warriors");
}

#[tokio::test]
async fn page_uses_cache_after_first_fetch() {
    let server = MockServer::start().await;
    let cache_dir = TempDir::new().unwrap();

    Mock::given(method("GET"))
        .and(path(
            "/w/rest.php/v1/page/2008_French_Open_%E2%80%93_Men%27s_singles",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            r#"{
              "key": "2008_French_Open_%E2%80%93_Men's_singles",
              "title": "2008 French Open – Men's singles",
              "latest": { "id": 1325870420, "timestamp": "2025-12-05T17:57:50Z" },
              "content_model": "wikitext",
              "source": "== Draw ==\n{{16TeamBracket-Compact-Tennis5|...}}"
            }"#,
            "application/json",
        ))
        .expect(1)
        .mount(&server)
        .await;

    let client = WikiClient::new(test_config(&server, cache_dir.path().to_path_buf()))
        .await
        .unwrap();

    let first = client
        .page("2008 French Open – Men's singles")
        .await
        .unwrap();
    let second = client
        .page("2008 French Open – Men's singles")
        .await
        .unwrap();

    assert_eq!(first.revision_id, 1325870420);
    assert_eq!(first, second);
}

#[test]
fn extract_tables_normalizes_sports_table_html() {
    let html = r#"
        <html><body>
          <table class="wikitable">
            <caption>Eastern Conference first round</caption>
            <tr><th>Seed</th><th>Team</th><th>Wins</th></tr>
            <tr><td>1</td><td>Milwaukee Bucks</td><td>58</td></tr>
            <tr><td>8</td><td>Miami Heat</td><td>44</td></tr>
          </table>
        </body></html>
    "#;

    let tables = extract_tables(html).unwrap();
    assert_eq!(tables.len(), 1);
    assert_eq!(
        tables[0].caption.as_deref(),
        Some("Eastern Conference first round")
    );
    assert_eq!(tables[0].headers, vec!["Seed", "Team", "Wins"]);
    assert_eq!(tables[0].rows[1], vec!["8", "Miami Heat", "44"]);
}

#[test]
fn extract_tables_ignores_navbox_like_tables() {
    let html = r#"
        <html><body>
          <table class="navbox">
            <tr><th>v t e NBA playoffs</th></tr>
            <tr><td>2020 2021 2022 2023</td></tr>
          </table>
          <table class="wikitable">
            <caption>Standings</caption>
            <tr><th>Team</th><th>Wins</th></tr>
            <tr><td>Denver Nuggets</td><td>53</td></tr>
          </table>
        </body></html>
    "#;

    let tables = extract_tables(html).unwrap();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].caption.as_deref(), Some("Standings"));
}

#[test]
fn extract_series_games_parses_game_by_game_status() {
    let html = r#"
        <html><body>
          <table class="wikitable">
            <tr><th>Game</th><th>Date</th><th>Away</th><th>Score</th><th>Home</th></tr>
            <tr><td>Game 1</td><td>June 6</td><td>Dallas Mavericks</td><td>89–107 (0–1)</td><td>Boston Celtics</td></tr>
            <tr><td>Game 2</td><td>June 9</td><td>Dallas Mavericks</td><td>98–105 (0–2)</td><td>Boston Celtics</td></tr>
            <tr><td>Game 3</td><td>June 12</td><td>Boston Celtics</td><td>106–99 (3–0)</td><td>Dallas Mavericks</td></tr>
          </table>
        </body></html>
    "#;

    let tables = extract_tables(html).unwrap();
    let games = extract_series_games(&tables);

    assert_eq!(games.len(), 3);
    assert_eq!(games[0].game, "Game 1");
    assert_eq!(games[0].winner, "Boston Celtics");
    assert_eq!(games[0].series_status.as_deref(), Some("0–1"));
    assert_eq!(games[0].series_wins.get("Boston Celtics"), Some(&1));
    assert_eq!(games[0].series_wins.get("Dallas Mavericks"), Some(&0));
    assert_eq!(games[2].away_score, 106);
    assert_eq!(games[2].home_score, 99);
    assert_eq!(games[2].winner, "Boston Celtics");
    assert_eq!(games[2].series_wins.get("Boston Celtics"), Some(&3));
    assert_eq!(games[2].series_wins.get("Dallas Mavericks"), Some(&0));
}

#[tokio::test]
async fn extract_series_returns_structured_games() {
    let server = MockServer::start().await;
    let cache_dir = TempDir::new().unwrap();

    Mock::given(method("GET"))
        .and(path("/w/rest.php/v1/page/2024_NBA_Finals/with_html"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            r#"{
              "key": "2024_NBA_Finals",
              "title": "2024 NBA Finals",
              "latest": { "id": 1348501238, "timestamp": "2026-04-14T00:00:00Z" },
              "html": "<html><body><table class=\"wikitable\"><tr><th>Game</th><th>Date</th><th>Away</th><th>Score</th><th>Home</th></tr><tr><td>Game 1</td><td>June 6</td><td>Dallas Mavericks</td><td>89–107 (0–1)</td><td>Boston Celtics</td></tr><tr><td>Game 2</td><td>June 9</td><td>Dallas Mavericks</td><td>98–105 (0–2)</td><td>Boston Celtics</td></tr></table></body></html>"
            }"#,
            "application/json",
        ))
        .mount(&server)
        .await;

    let client = WikiClient::new(test_config(&server, cache_dir.path().to_path_buf()))
        .await
        .unwrap();
    let output = client.extract_series("2024 NBA Finals").await.unwrap();

    assert_eq!(output.command, "extract_series");
    assert_eq!(output.games.len(), 2);
    assert_eq!(output.games[0].series_status.as_deref(), Some("0–1"));
    assert_eq!(output.games[1].winner, "Boston Celtics");
    assert_eq!(output.games[1].series_wins.get("Boston Celtics"), Some(&2));
    assert_eq!(
        output.games[1].series_wins.get("Dallas Mavericks"),
        Some(&0)
    );
}
