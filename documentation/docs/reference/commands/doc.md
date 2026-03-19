# doc

Search news articles using the GDELT DOC 2.0 API.

## Synopsis

```
gdelt doc <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `search` | Search for articles |
| `timeline` | Get timeline data |
| `wordcloud` | Get word cloud data |
| `themes` | List available themes |

---

## doc search

Search for news articles matching a query.

### Synopsis

```
gdelt doc search <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span (e.g., "24h", "7d", "3m") | `24h` |
| `--start <DATETIME>` | Start datetime (YYYYMMDDHHMMSS) | - |
| `--end <DATETIME>` | End datetime (YYYYMMDDHHMMSS) | - |
| `-n, --max-records <COUNT>` | Maximum records to return | `75` |
| `-s, --sort <ORDER>` | Sort order | `hybrid-rel` |
| `-l, --lang <LANG>` | Filter by language (ISO 639-1) | - |
| `-c, --country <COUNTRY>` | Filter by source country (FIPS) | - |
| `-d, --domain <DOMAIN>` | Filter by domain | - |
| `--theme <THEME>` | Filter by GKG theme | - |
| `--tone-min <SCORE>` | Minimum tone score (-10 to 10) | - |
| `--tone-max <SCORE>` | Maximum tone score (-10 to 10) | - |

### Sort Options

| Value | Description |
|-------|-------------|
| `date-desc` | Newest first |
| `date-asc` | Oldest first |
| `tone-desc` | Most positive first |
| `tone-asc` | Most negative first |
| `hybrid-rel` | Relevance (default) |

### Examples

```bash
# Basic search
gdelt doc search "climate change"

# Search with filters
gdelt doc search "AI" --timespan 7d --country US --max-records 100

# Search with tone filter
gdelt doc search "technology" --tone-min 0 --sort tone-desc

# Search specific date range
gdelt doc search "elections" --start 20240101 --end 20240131
```

---

## doc timeline

Get timeline data showing volume or tone over time.

### Synopsis

```
gdelt doc timeline <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-m, --mode <MODE>` | Timeline mode | `vol` |
| `-t, --timespan <TIMESPAN>` | Time span | `30d` |
| `--smooth <N>` | Smoothing window (1-30) | - |

### Timeline Modes

| Mode | Description |
|------|-------------|
| `vol` | Normalized volume (percentage) |
| `volraw` | Raw article counts |
| `tone` | Average tone over time |
| `lang` | Breakdown by language |
| `sourcecountry` | Breakdown by source country |

### Examples

```bash
# Volume over time
gdelt doc timeline "bitcoin" --timespan 30d

# Tone trend
gdelt doc timeline "Tesla" --mode tone --timespan 90d

# Smoothed data
gdelt doc timeline "COVID" --mode vol --smooth 7
```

---

## doc wordcloud

Get word cloud data for a topic.

### Synopsis

```
gdelt doc wordcloud <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span | `24h` |

### Examples

```bash
gdelt doc wordcloud "cryptocurrency" --timespan 7d
```

---

## doc themes

List available GKG themes.

### Synopsis

```
gdelt doc themes [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-f, --filter <PATTERN>` | Filter themes by pattern | - |

### Examples

```bash
# List all themes
gdelt doc themes

# Search themes
gdelt doc themes --filter climate
gdelt doc themes --filter ECON
```

---

## See Also

- [Searching News Guide](../../guides/searching-news.md)
- [Output Formats](../output-formats.md)
