# Quick Start

Get up and running with GDELT CLI in 5 minutes.

## Your First Search

Search for recent news articles about a topic:

```bash
gdelt doc search "artificial intelligence"
```

This returns the latest articles mentioning "artificial intelligence" from the past 24 hours.

### Understanding the Output

By default, GDELT CLI outputs a human-readable table in your terminal:

```
┌─────────────────────────────────────────────────────────────────────┐
│ Title                          │ Source       │ Date       │ Tone  │
├─────────────────────────────────────────────────────────────────────┤
│ AI Breakthrough in Healthcare  │ reuters.com  │ 2024-01-15 │  2.3  │
│ Tech Giants Invest in AI       │ bbc.com      │ 2024-01-15 │  1.8  │
│ Concerns Over AI Regulation    │ nytimes.com  │ 2024-01-15 │ -1.2  │
└─────────────────────────────────────────────────────────────────────┘
```

For machine-readable output, add `--json`:

```bash
gdelt doc search "artificial intelligence" --json
```

---

## Common Search Patterns

### Filter by Time

```bash
# Last 7 days
gdelt doc search "elections" --timespan 7d

# Last 24 hours
gdelt doc search "elections" --timespan 24h

# Specific date range
gdelt doc search "elections" --start 20240101 --end 20240115
```

### Filter by Location

```bash
# News from US sources
gdelt doc search "economy" --country US

# News from UK sources
gdelt doc search "economy" --country GB
```

### Filter by Language

```bash
# English articles only
gdelt doc search "climate" --lang en

# Spanish articles
gdelt doc search "clima" --lang es
```

### Filter by Sentiment

```bash
# Positive news (tone > 0)
gdelt doc search "technology" --tone-min 0

# Negative news (tone < 0)
gdelt doc search "conflict" --tone-max 0

# Neutral range
gdelt doc search "politics" --tone-min -2 --tone-max 2
```

### Limit Results

```bash
# Get only 10 results
gdelt doc search "sports" --max-records 10

# Get up to 250 results
gdelt doc search "business" --max-records 250
```

---

## Output Formats

GDELT CLI supports multiple output formats:

=== "JSON"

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
          "date": "2024-01-15T10:30:00Z",
          "tone": 2.3
        }
      ]
    }
    ```

=== "JSON Lines"

    ```bash
    gdelt doc search "topic" --jsonl
    ```

    One JSON object per line, ideal for streaming:

    ```
    {"url":"https://...","title":"...","tone":2.3}
    {"url":"https://...","title":"...","tone":1.8}
    ```

=== "CSV"

    ```bash
    gdelt doc search "topic" --csv
    ```

    ```
    url,title,source,date,tone
    https://...,Article Title,example.com,2024-01-15,2.3
    ```

=== "Table"

    ```bash
    gdelt doc search "topic" --table
    ```

    Human-readable ASCII table (default for TTY).

---

## Geographic Queries

Find events by location:

```bash
# Search with geographic context
gdelt geo search "earthquake"

# Get point data for mapping
gdelt geo points "protests" --timespan 7d

# Country-level aggregation
gdelt geo aggregate "conflict" --level country
```

---

## TV Coverage

Search television news:

```bash
# Search TV captions
gdelt tv search "president" --timespan 24h

# List available stations
gdelt tv stations --country US
```

---

## Local Database

Download GDELT data for offline analysis:

```bash
# Sync latest data (recommended daily)
gdelt data sync

# Download historical data
gdelt data download events --start 2024-01-01 --end 2024-01-31

# Query local events
gdelt events query --country US --limit 100

# Run SQL directly
gdelt db query "SELECT COUNT(*) FROM events"
```

---

## Getting Help

### Command Help

```bash
# General help
gdelt --help

# Help for a specific command
gdelt doc --help
gdelt doc search --help
```

### Machine-Readable Help

For scripts and AI agents:

```bash
# Full schema as JSON
gdelt --help-json

# Command schema
gdelt schema command doc.search

# List all commands
gdelt schema commands
```

---

## Next Steps

Now that you've run your first queries:

- [Configuration](configuration.md) — Set defaults and customize behavior
- [Searching News](../guides/searching-news.md) — Deep dive into the DOC API
- [Local Database](../guides/local-database.md) — Work with offline data
- [MCP Server](../integrations/mcp-server.md) — Use GDELT with AI assistants
