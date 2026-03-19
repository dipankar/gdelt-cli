# Local Database

Download GDELT data and query it locally using DuckDB for unlimited analysis without API limits.

## Why Use Local Data?

| API Queries | Local Database |
|-------------|----------------|
| Rate limited | No limits |
| Network dependent | Offline capable |
| Real-time only | Historical analysis |
| Limited query options | Full SQL access |
| JSON responses | Export to Parquet, CSV |

---

## Getting Started

### Sync Latest Data

The easiest way to start is syncing recent data:

```bash
# Sync all data types from the last 24 hours
gdelt data sync

# Sync specific data types
gdelt data sync --data-type events
gdelt data sync --data-type gkg
gdelt data sync --data-type mentions
```

### Check Status

```bash
gdelt data status
```

Shows what data you have locally and when it was last updated.

---

## Downloading Historical Data

### Events Data

```bash
# Download specific date range
gdelt data download events --start 2024-01-01 --end 2024-01-31

# Download with parallelism
gdelt data download events --start 2024-01-01 --end 2024-01-31 --parallel 8
```

### GKG (Global Knowledge Graph)

```bash
gdelt data download gkg --start 2024-01-01 --end 2024-01-31

# GKG version 2 (default) or version 1
gdelt data download gkg --start 2024-01-01 --end 2024-01-31 --version 2
```

### Mentions

```bash
gdelt data download mentions --start 2024-01-01 --end 2024-01-31
```

---

## Querying Events

### Basic Query

```bash
gdelt events query --limit 100
```

### Filter by Actor

```bash
# Events involving the US
gdelt events query --actor USA --limit 100

# Events involving specific actors
gdelt events query --actor CHN --limit 100
```

### Filter by Country

```bash
# Events in a specific country
gdelt events query --country US --limit 100
```

### Filter by Event Type

```bash
# Protests (CAMEO code 14*)
gdelt events query --event-code "14*" --limit 100

# Violent events (codes 18, 19, 20)
gdelt events query --event-code "18*" --limit 100
```

### Filter by Date

```bash
gdelt events query --start 2024-01-01 --end 2024-01-15 --limit 100
```

### Filter by Goldstein Scale

The Goldstein scale measures event impact (-10 to +10):

```bash
# Highly negative events
gdelt events query --goldstein-min -10 --goldstein-max -5 --limit 100

# Positive cooperative events
gdelt events query --goldstein-min 5 --goldstein-max 10 --limit 100
```

### Filter by Quad Class

| Class | Meaning |
|-------|---------|
| 1 | Verbal cooperation |
| 2 | Material cooperation |
| 3 | Verbal conflict |
| 4 | Material conflict |

```bash
# Material conflict events
gdelt events query --quad-class 4 --limit 100
```

### Combine Filters

```bash
gdelt events query \
  --actor USA \
  --country RU \
  --event-code "14*" \
  --start 2024-01-01 \
  --end 2024-06-30 \
  --limit 500
```

---

## Querying GKG

### Basic Query

```bash
gdelt gkg query --limit 100
```

### Filter by Theme

```bash
gdelt gkg query --theme POLITICS --limit 100
gdelt gkg query --theme ENV_CLIMATECHANGE --limit 100
```

### Filter by Person

```bash
gdelt gkg query --person "Biden" --limit 100
```

### Filter by Organization

```bash
gdelt gkg query --org "United Nations" --limit 100
```

### Explore Entities

```bash
# Top themes
gdelt gkg themes --min-count 100

# Top persons mentioned
gdelt gkg persons --min-count 50 --limit 100

# Top organizations
gdelt gkg organizations --min-count 50 --limit 100

# Locations mentioned
gdelt gkg locations --country US --limit 100
```

---

## Looking Up Events

### By Event ID

```bash
gdelt events lookup 123456789
```

### Actor Statistics

```bash
# List active actors
gdelt events actors --stats --limit 50

# Search for specific actor
gdelt events actors USA --stats
```

### Country Statistics

```bash
gdelt events countries
gdelt events countries US --start 2024-01-01 --end 2024-06-30
```

---

## Raw SQL Queries

For maximum flexibility, run SQL directly:

```bash
# Count events by country
gdelt db query "SELECT action_geo_country_code, COUNT(*) as cnt FROM events GROUP BY 1 ORDER BY 2 DESC LIMIT 20"

# Average tone by actor
gdelt db query "SELECT actor1_code, AVG(avg_tone) as avg_tone FROM events WHERE actor1_code IS NOT NULL GROUP BY 1 ORDER BY 2 DESC LIMIT 20"

# Events per day
gdelt db query "SELECT sql_date, COUNT(*) FROM events GROUP BY 1 ORDER BY 1 DESC LIMIT 30"
```

!!! warning
    Destructive queries (DROP, DELETE, TRUNCATE, ALTER) are blocked for safety.

---

## Database Statistics

```bash
# Summary stats
gdelt db stats

# Detailed breakdown
gdelt db stats --detailed
```

Shows:
- Total events, GKG records, mentions
- Date range of data
- Database size on disk

---

## Exporting Data

### Export to Parquet

```bash
gdelt db export events --format parquet --output events.parquet

# With filter
gdelt db export events --format parquet --output us_events.parquet --filter "action_geo_country_code = 'US'"
```

### Export to CSV

```bash
gdelt db export events --format csv --output events.csv
```

### Export to JSON

```bash
gdelt db export gkg --format json --output gkg.json
```

---

## Importing Data

Import external data files:

```bash
# Import Parquet file
gdelt db import events.parquet --table events --format parquet

# Import CSV
gdelt db import data.csv --table events --format csv
```

---

## Database Maintenance

### Optimize Database

```bash
# Vacuum (reclaim space)
gdelt db vacuum

# Analyze (update statistics)
gdelt db vacuum --analyze
```

### View Database Path

```bash
gdelt config show
```

Default location: `~/.local/share/gdelt/gdelt.duckdb`

---

## Storage Considerations

| Data Type | Approximate Size |
|-----------|------------------|
| Events (1 day) | ~50-100 MB |
| GKG (1 day) | ~200-400 MB |
| Mentions (1 day) | ~100-200 MB |
| Events (1 month) | ~2-4 GB |
| Events (1 year) | ~25-50 GB |

Configure memory limits in your config:

```toml
[database]
memory_limit = "4GB"
```

---

## Best Practices

1. **Start with sync** — Use `gdelt data sync` for regular updates

2. **Download incrementally** — Don't try to download years at once

3. **Use filters early** — Filter in SQL, not after export

4. **Export for analysis** — Use Parquet for large datasets

5. **Monitor disk space** — GDELT data grows quickly

6. **Vacuum regularly** — Reclaim space after deletes

---

## Next Steps

- [Analytics](analytics.md) — Analyze local data
- [CAMEO Codes](../reference/cameo-codes.md) — Understand event codes
- [Reference: db](../reference/commands/db.md) — Full database command reference
