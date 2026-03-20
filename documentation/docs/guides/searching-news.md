# Searching News Articles

The DOC 2.0 API provides real-time access to news articles from around the world. This guide covers everything you need to know about searching and analyzing news content.

## Basic Search

```bash
gdelt doc search "climate change"
```

This searches for articles mentioning "climate change" in the past 24 hours.

---

## Search Syntax

### Simple Terms

```bash
# Single word
gdelt doc search "elections"

# Multiple words (AND)
gdelt doc search "climate change policy"
```

### Phrases

Use quotes within your query for exact phrases:

```bash
# Note: outer quotes for shell, concept applies to GDELT
gdelt doc search "artificial intelligence"
```

### Boolean Operators

GDELT supports standard boolean operators:

```bash
# OR - either term
gdelt doc search "bitcoin OR ethereum"

# NOT - exclude term
gdelt doc search "technology NOT apple"

# Combining operators
gdelt doc search "(AI OR ML) AND healthcare"
```

---

## Time Filters

### Relative Time (Timespan)

| Format | Meaning |
|--------|---------|
| `24h` | Last 24 hours |
| `7d` | Last 7 days |
| `3m` | Last 3 months |

```bash
gdelt doc search "topic" --timespan 7d
gdelt doc search "topic" --timespan 72h
```

### Absolute Dates

Use `--start` and `--end` for specific date ranges:

```bash
# YYYYMMDDHHMMSS format
gdelt doc search "elections" --start 20240101000000 --end 20240115235959

# YYYYMMDD shorthand
gdelt doc search "elections" --start 20240101 --end 20240115
```

!!! note
    When using `--start` and `--end`, the `--timespan` option is ignored.

---

## Geographic Filters

### Source Country

Filter by where the news was published:

```bash
# US sources
gdelt doc search "economy" --country US

# UK sources
gdelt doc search "politics" --country GB

# Multiple queries for comparison
gdelt doc search "immigration" --country US
gdelt doc search "immigration" --country DE
```

### Location Mentions

For content mentioning specific locations, use the GEO API:

```bash
gdelt geo search "protests" --location "Paris"
```

---

## Language Filters

Filter by article language:

```bash
# English only
gdelt doc search "technology" --lang en

# Spanish
gdelt doc search "economia" --lang es

# French
gdelt doc search "politique" --lang fr
```

See [ISO 639-1 codes](https://en.wikipedia.org/wiki/List_of_ISO_639-1_codes) for language codes.

---

## Sentiment Analysis

GDELT calculates a "tone" score for each article:

- **Positive tone**: > 0 (favorable coverage)
- **Neutral tone**: around 0
- **Negative tone**: < 0 (critical/negative coverage)

### Filter by Tone

```bash
# Only positive news
gdelt doc search "technology" --tone-min 0

# Only negative news
gdelt doc search "conflict" --tone-max 0

# Strongly positive (tone > 5)
gdelt doc search "innovation" --tone-min 5

# Neutral range (-2 to +2)
gdelt doc search "politics" --tone-min -2 --tone-max 2
```

### Tone Range

The tone scale typically ranges from -10 (extremely negative) to +10 (extremely positive), though most articles fall within -5 to +5.

---

## Domain Filtering

Search within specific websites:

```bash
# Search only Reuters
gdelt doc search "economy" --domain reuters.com

# Search BBC
gdelt doc search "politics" --domain bbc.com
```

---

## Theme Filtering

GDELT tags articles with themes from its taxonomy:

```bash
# Filter by theme
gdelt doc search "policy" --theme ENV_CLIMATECHANGE

# List available themes
gdelt doc themes

# Search themes
gdelt doc themes --filter climate
```

---

## Sorting Results

Control result ordering:

| Sort Option | Description |
|-------------|-------------|
| `date-desc` | Newest first |
| `date-asc` | Oldest first |
| `tone-desc` | Most positive first |
| `tone-asc` | Most negative first |
| `hybrid-rel` | Relevance (default) |

```bash
gdelt doc search "topic" --sort date-desc
gdelt doc search "topic" --sort tone-desc
```

---

## Limiting Results

```bash
# Default is 75
gdelt doc search "topic"

# Get fewer results
gdelt doc search "topic" --max-records 10

# Get more results (max 250)
gdelt doc search "topic" --max-records 250
```

---

## Timeline Analysis

Analyze how coverage changes over time:

```bash
# Volume over time
gdelt doc timeline "bitcoin" --mode vol --timespan 30d

# Average tone over time
gdelt doc timeline "bitcoin" --mode tone --timespan 30d

# Smooth the data
gdelt doc timeline "bitcoin" --mode vol --smooth 7
```

### Timeline Modes

| Mode | Description |
|------|-------------|
| `vol` | Normalized volume (percentage) |
| `volraw` | Raw article counts |
| `tone` | Average tone over time |
| `lang` | Breakdown by language |
| `sourcecountry` | Breakdown by source country |

---

## Word Cloud Data

Get frequently mentioned terms:

```bash
gdelt doc wordcloud "cryptocurrency" --timespan 24h
```

Output includes terms and their frequency, useful for understanding related topics.

---

## Practical Examples

### Comparing Coverage

```bash
# Coverage across countries
gdelt doc search "climate summit" --country US --json > us.json
gdelt doc search "climate summit" --country DE --json > de.json
gdelt doc search "climate summit" --country CN --json > cn.json
```

### Sentiment Tracking

```bash
# Track company sentiment over time
gdelt doc timeline "Tesla" --mode tone --timespan 30d --json
```

### Breaking News Monitoring

```bash
# Latest news, sorted by time
gdelt doc search "breaking" --timespan 1h --sort date-desc --max-records 50
```

### Research Pipeline

```bash
# Export large dataset for analysis
gdelt doc search "AI regulation" \
  --timespan 30d \
  --max-records 250 \
  --csv > ai_regulation_articles.csv
```

---

## Output Examples

### JSON Output

```bash
gdelt doc search "topic" --json
```

```json
{
  "articles": [
    {
      "url": "https://example.com/article",
      "title": "Article Title",
      "source": "example.com",
      "source_country": "US",
      "language": "en",
      "date": "2024-01-15T10:30:00Z",
      "tone": 2.3,
      "themes": ["POLITICS", "ELECTION"]
    }
  ],
  "total_results": 150,
  "query": "topic",
  "timespan": "24h"
}
```

### CSV Output

```bash
gdelt doc search "topic" --csv
```

```csv
url,title,source,source_country,language,date,tone
https://example.com/article,Article Title,example.com,US,en,2024-01-15T10:30:00Z,2.3
```

---

## Enriching Results

### GKG Metadata Enrichment

The DOC API returns basic article metadata (URL, title, date, source). Use the `--enrich` flag to add rich GKG (Global Knowledge Graph) data:

```bash
gdelt doc search "Malaysia trade" --max-records 10 --enrich
```

This adds themes, persons, organizations, locations, and detailed tone scores to each article.

!!! note
    GKG enrichment requires local data. Run `gdelt data sync` first.

### Enriched Output

```json
{
  "articles": [
    {
      "url": "https://example.com/article",
      "title": "Trade Deal Announced",
      "source": "example.com",
      "date": "2026-03-19",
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
      }
    }
  ],
  "enrichment_stats": {
    "total": 10,
    "gkg_found": 8,
    "gkg_local": 8
  }
}
```

### Full Text Fetching

For analysis requiring actual article content:

```bash
gdelt doc search "topic" --max-records 5 --enrich --fetch-text
```

This fetches each article's HTML and extracts the text content.

!!! warning
    Full text fetching is slow (one HTTP request per article). Use sparingly and consider caching. Results are cached automatically.

### Batch Enrichment

For URLs from external sources, use the standalone `enrich` command:

```bash
# Single URL
gdelt enrich "https://example.com/article"

# From a file
cat urls.txt | gdelt enrich --stdin

# With full text
gdelt enrich "https://example.com/article" --fetch-text
```

---

## Best Practices

1. **Start broad, then filter** — Begin with a wide search, then add filters to narrow results

2. **Use timespan wisely** — Longer timespans return more data but may hit rate limits

3. **Cache results** — For repeated queries, let the cache reduce API calls

4. **Export large datasets** — Use CSV or JSONL for datasets you'll analyze offline

5. **Monitor tone** — Sentiment scores help identify bias in coverage

---

## Next Steps

- [enrich command](../reference/commands/enrich.md) — Standalone URL enrichment
- [Geographic Data](geographic-data.md) — Map-based queries
- [TV Coverage](tv-coverage.md) — Television news search
- [Analytics](analytics.md) — Trend and sentiment analysis
