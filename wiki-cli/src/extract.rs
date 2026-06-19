use std::collections::BTreeMap;

use scraper::{Html, Selector};

use crate::models::{SeriesGameExtract, TableExtract, WikiError};

pub fn extract_tables(html: &str) -> Result<Vec<TableExtract>, WikiError> {
    let document = Html::parse_document(html);
    let table_selector =
        Selector::parse("table").map_err(|error| WikiError::Upstream(error.to_string()))?;
    let caption_selector =
        Selector::parse("caption").map_err(|error| WikiError::Upstream(error.to_string()))?;
    let row_selector =
        Selector::parse("tr").map_err(|error| WikiError::Upstream(error.to_string()))?;
    let header_cell_selector =
        Selector::parse("th").map_err(|error| WikiError::Upstream(error.to_string()))?;
    let any_cell_selector =
        Selector::parse("th, td").map_err(|error| WikiError::Upstream(error.to_string()))?;

    let mut tables = Vec::new();
    for (index, table) in document.select(&table_selector).enumerate() {
        let class_attr = table.value().attr("class").unwrap_or_default();
        if should_skip_table(class_attr) {
            continue;
        }

        let caption = table
            .select(&caption_selector)
            .next()
            .map(|node| normalize_text(&node.text().collect::<Vec<_>>().join(" ")))
            .filter(|value| !value.is_empty());

        let mut headers = Vec::new();
        let mut rows = Vec::new();

        for row in table.select(&row_selector) {
            let th_count = row.select(&header_cell_selector).count();
            let cells = row
                .select(&any_cell_selector)
                .map(|cell| normalize_text(&cell.text().collect::<Vec<_>>().join(" ")))
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>();

            if cells.is_empty() {
                continue;
            }

            if headers.is_empty() && th_count > 0 && th_count == cells.len() {
                headers = cells;
            } else {
                rows.push(cells);
            }
        }

        if !headers.is_empty() || !rows.is_empty() || caption.is_some() {
            tables.push(TableExtract {
                index,
                caption,
                headers,
                rows,
            });
        }
    }

    Ok(tables)
}

pub fn extract_series_games(tables: &[TableExtract]) -> Vec<SeriesGameExtract> {
    tables
        .iter()
        .find_map(extract_series_games_from_table)
        .unwrap_or_default()
}

fn should_skip_table(class_attr: &str) -> bool {
    let lowered = class_attr.to_ascii_lowercase();
    [
        "navbox",
        "metadata",
        "vertical-navbox",
        "sidebar",
        "nowraplinks",
        "plainlinks",
    ]
    .iter()
    .any(|needle| lowered.contains(needle))
}

fn normalize_text(input: &str) -> String {
    input
        .replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_series_games_from_table(table: &TableExtract) -> Option<Vec<SeriesGameExtract>> {
    let mut games = table
        .rows
        .iter()
        .filter_map(|row| parse_series_game_row(row))
        .collect::<Vec<_>>();

    if games.is_empty() {
        return None;
    }

    let mut teams = Vec::new();
    for game in &games {
        push_team(&mut teams, &game.away_team);
        push_team(&mut teams, &game.home_team);
    }

    let mut wins = teams
        .iter()
        .map(|team| (team.clone(), 0_u32))
        .collect::<BTreeMap<_, _>>();
    for game in &mut games {
        if let Some(value) = wins.get_mut(&game.winner) {
            *value += 1;
        }
        game.series_wins = wins.clone();
    }

    Some(games)
}

fn parse_series_game_row(row: &[String]) -> Option<SeriesGameExtract> {
    if row.len() < 4 {
        return None;
    }

    let game = row.first()?.trim().to_string();
    if !game.starts_with("Game ") {
        return None;
    }

    let (date, away_team, score_cell, home_team) = match row.len() {
        5.. => (
            Some(row[1].trim().to_string()),
            row[2].trim().to_string(),
            row[3].trim().to_string(),
            row[4].trim().to_string(),
        ),
        4 => (
            None,
            row[1].trim().to_string(),
            row[2].trim().to_string(),
            row[3].trim().to_string(),
        ),
        _ => return None,
    };

    let (away_score, home_score, series_status) = parse_score_cell(&score_cell)?;
    let winner = if away_score > home_score {
        away_team.clone()
    } else {
        home_team.clone()
    };

    Some(SeriesGameExtract {
        game,
        date,
        away_team,
        home_team,
        away_score,
        home_score,
        winner,
        series_status,
        series_wins: BTreeMap::new(),
    })
}

fn parse_score_cell(score_cell: &str) -> Option<(u32, u32, Option<String>)> {
    let trimmed = score_cell.trim();
    let (score_part, series_status) = match trimmed.split_once('(') {
        Some((score, rest)) => (
            score.trim(),
            Some(rest.trim().trim_end_matches(')').trim().to_string()),
        ),
        None => (trimmed, None),
    };

    let normalized = score_part
        .replace('–', "-")
        .replace('—', "-")
        .replace('−', "-");
    let (away, home) = normalized.split_once('-')?;
    let away_score = away.trim().parse().ok()?;
    let home_score = home.trim().parse().ok()?;

    Some((
        away_score,
        home_score,
        series_status.filter(|value| !value.is_empty()),
    ))
}

fn push_team(teams: &mut Vec<String>, team: &str) {
    if !teams.iter().any(|value| value == team) {
        teams.push(team.to_string());
    }
}
