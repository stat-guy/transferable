---
name: wiki-search
description: Search Wikipedia topics with the local `wiki` CLI when the task is to find candidate pages, enumerate likely matches, or discover page titles before extraction. Use when the user asks to search Wikipedia, find pages by topic, list possible matches, or start an agent workflow with search-first disambiguation.
---

# Wiki Search

Use this skill for search-only work.

Default assumptions:
- Prefer `wiki search`.
- Prefer machine-readable output.
- Keep results broad enough for later resolution.

Workflow:
1. Confirm the `wiki` binary exists before relying on it.
2. Search with `wiki search`.
3. Return titles plus stable identifiers such as `page_id` if available.
4. Do not treat the top hit as canonical unless the query is unambiguous.

Preferred command shape:

```bash
wiki search "QUERY" --limit 10
```

Good uses:
- Topic discovery
- Candidate page lists
- Search-before-resolve workflows

Avoid:
- Pulling article text here
- Guessing the canonical page from search ranking alone
