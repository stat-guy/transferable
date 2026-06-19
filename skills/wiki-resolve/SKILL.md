---
name: wiki-resolve
description: Resolve Wikipedia pages to canonical identities with the local `wiki` CLI when accuracy matters more than recall. Use when the task needs exact page selection, redirect handling, canonical titles, or page IDs before extraction.
---

# Wiki Resolve

Use this skill after search and before extraction.

Default assumptions:
- Prefer `wiki resolve`.
- Resolve to canonical title and `page_id`.
- Record redirects explicitly.

Workflow:
1. Start from an exact title, page URL, or search result.
2. Resolve the page and capture canonical identity fields.
3. If extraction follows, fetch page metadata or content from the resolved title rather than the raw query.

Preferred command shapes:

```bash
wiki resolve "TITLE"
```

Expected fields:
- `resolved_title`
- `page_id`
- `normalized_title`
- `redirects`

Avoid:
- Extracting from unresolved search results
- Ignoring redirects
