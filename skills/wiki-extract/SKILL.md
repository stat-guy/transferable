---
name: wiki-extract
description: Extract structured Wikipedia content with the local `wiki` CLI when the task needs article source or HTML table extraction, especially for sports pages. Use when the user wants machine-readable page content or sports-oriented tables from Wikipedia.
---

# Wiki Extract

Use this skill for content retrieval after page resolution.

Default assumptions:
- Prefer `wiki page` for raw source.
- Prefer `wiki extract tables` for standings, schedules, box-score style tables, and other rendered table data.
- The CLI returns machine-readable JSON by default.

Workflow:
1. Resolve the target page first.
2. Use `wiki page` when wikitext source is likely the best extraction substrate.
3. Use `wiki extract tables` when the page’s rendered tables are the data source.
4. Preserve provenance in the output: title, key, revision, and extraction mode.

Preferred command shapes:

```bash
wiki page "TITLE"
wiki extract tables "TITLE"
```

Sports guidance:
- Brackets and draws often need `wiki page` because source templates can be richer than rendered tables.
- Standings, results, and player-stat tables often fit `wiki extract tables` directly.
- Always carry the revision ID forward if downstream reasoning depends on exact values.

Avoid:
- Treating rendered tables as complete truth when the page is bracket-template-heavy
- Pulling full source when a table extraction answers the question
