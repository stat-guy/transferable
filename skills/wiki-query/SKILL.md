---
name: wiki-query
description: Orchestrate multi-step Wikipedia research with the local `wiki` CLI when the task needs search, resolve, page fetch, and table extraction combined into an agent-friendly workflow. Use when the user asks comparative, list-building, filtering, or query-oriented questions that require several Wikipedia lookups rather than one page fetch.
---

# Wiki Query

Use this skill for small Wikipedia pipelines.

Default assumptions:
- Chain `search -> resolve -> page` or `search -> resolve -> extract tables`.
- Keep every step non-interactive.
- Prefer the CLI’s default JSON output between steps.

Workflow:
1. Search to get candidate pages.
2. Resolve each kept candidate to canonical identifiers.
3. Fetch source or tables only for the narrowed set.
4. Normalize results into a small final schema.

Preferred command patterns:

```bash
wiki search "QUERY"
wiki resolve "TITLE"
wiki page "TITLE"
wiki extract tables "TITLE"
```

Good uses:
- Compare related pages
- Build candidate sets from a topic
- Pull one field from many pages
- Query sports archetypes such as standings pages, bracket pages, or player stat pages

Avoid:
- Interactive browsing
- Large unfiltered dumps when the task only needs a few fields
- Mixing unresolved titles and extracted facts in the same result set
