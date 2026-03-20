# enrich

Enrich article URLs with GKG metadata and optionally fetch full text.

## Synopsis

```
gdelt enrich [URLS]... [OPTIONS]
gdelt enrich --stdin [OPTIONS]
```

## Description

The enrich command looks up GKG (Global Knowledge Graph) metadata for article URLs and optionally fetches full article text. GKG data includes themes, persons, organizations, locations, and tone scores extracted by GDELT's processing.

This is useful for:

- Enriching URLs from external sources
- Batch processing article lists
- Deep analysis requiring full text

## Arguments

| Argument | Description |
|----------|-------------|
| `URLS` | Article URL(s) to enrich |

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `--stdin` | Read URLs from stdin (one per line) | - |
| `--fetch-text` | Fetch full article text (slow) | `false` |
| `--concurrency <N>` | Concurrent fetch limit | `5` |

## Output Format

```json
{
  "articles": [
    {
      "url": "https://example.com/article",
      "title": "Article Title",
      "source": "example.com",
      "date": "2026-03-19",
      "language": "English",
      "gkg": {
        "themes": ["TRADE", "ECON_TRADE"],
        "persons": ["John Smith"],
        "organizations": ["Trade Ministry"],
        "locations": ["Malaysia"],
        "tone": {
          "average": 2.1,
          "positive": 3.5,
          "negative": 1.4
        }
      },
      "full_text": null
    }
  ],
  "stats": {
    "total": 1,
    "gkg_found": 1,
    "gkg_local": 1,
    "gkg_api": 0,
    "text_fetched": 0,
    "text_cached": 0,
    "errors": 0
  }
}
```

## Examples

```bash
# Single URL
gdelt enrich "https://example.com/article"

# Multiple URLs
gdelt enrich "https://url1.com/article" "https://url2.com/article"

# From stdin (one URL per line)
cat urls.txt | gdelt enrich --stdin

# With full text fetching
gdelt enrich "https://example.com/article" --fetch-text

# Batch with controlled concurrency
cat urls.txt | gdelt enrich --stdin --fetch-text --concurrency 3
```

## Workflow Examples

### Intelligence Analysis Workflow

```bash
# 1. Search for articles
gdelt doc search "Malaysia economy" --max-records 50 --json > articles.json

# 2. Extract URLs and enrich with full text
jq -r '.articles[].url' articles.json | gdelt enrich --stdin --fetch-text > enriched.json

# 3. Analyze the enriched data
jq '.articles[] | select(.gkg.themes | contains(["TRADE"]))' enriched.json
```

### Monitoring Pipeline

```bash
# Enrich articles from a monitoring feed
cat daily_urls.txt | gdelt enrich --stdin --json >> enriched_archive.jsonl
```

## Notes

!!! note "Local Data Required"
    GKG enrichment requires local data. Run `gdelt data sync` first to populate the local database with GKG records.

!!! warning "Full Text is Slow"
    Full text fetching makes HTTP requests to each article URL. Use `--concurrency` to control parallel requests. Results are cached automatically to speed up subsequent lookups.

!!! tip "Caching"
    Enrichment results are cached. Repeated lookups for the same URLs will be faster.

---

## See Also

- [doc search](doc.md) - Search with `--enrich` flag
- [Searching News Guide](../../guides/searching-news.md)
- [Local Database Guide](../../guides/local-database.md)
