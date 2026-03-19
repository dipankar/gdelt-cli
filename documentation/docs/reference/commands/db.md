# db

Manage and query the local DuckDB database.

## Synopsis

```
gdelt db <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `stats` | Show database statistics |
| `vacuum` | Optimize database |
| `export` | Export data to file |
| `import` | Import data from file |
| `query` | Run raw SQL query |

---

## db stats

Show database statistics.

### Synopsis

```
gdelt db stats [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--detailed` | Show detailed statistics | `false` |

### Examples

```bash
# Summary stats
gdelt db stats

# Detailed breakdown
gdelt db stats --detailed
```

### Output Example

```
Database Statistics:
  Location: ~/.local/share/gdelt/gdelt.duckdb
  Size: 2.4 GB

  Events:   1,250,000 records (2024-01-01 to 2024-06-30)
  GKG:        450,000 records (2024-01-01 to 2024-06-30)
  Mentions:   850,000 records (2024-01-01 to 2024-06-30)
```

---

## db vacuum

Optimize and reclaim space in the database.

### Synopsis

```
gdelt db vacuum [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--analyze` | Also analyze tables | `false` |

### Examples

```bash
# Basic vacuum
gdelt db vacuum

# Vacuum and analyze
gdelt db vacuum --analyze
```

---

## db export

Export data to a file.

### Synopsis

```
gdelt db export <TABLE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `TABLE` | Table to export (events, gkg, mentions) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-o, --output <PATH>` | Output file path (required) | - |
| `-f, --format <FORMAT>` | Export format | `parquet` |
| `--filter <QUERY>` | Filter (WHERE clause) | - |

### Export Formats

| Format | Description |
|--------|-------------|
| `parquet` | Apache Parquet (efficient, columnar) |
| `csv` | Comma-separated values |
| `json` | JSON |

### Examples

```bash
# Export to Parquet
gdelt db export events --format parquet --output events.parquet

# Export to CSV
gdelt db export events --format csv --output events.csv

# Export with filter
gdelt db export events \
  --format parquet \
  --output us_events.parquet \
  --filter "action_geo_country_code = 'US'"

# Export GKG
gdelt db export gkg --format json --output gkg.json
```

---

## db import

Import data from a file.

### Synopsis

```
gdelt db import <INPUT> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `INPUT` | Input file path |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --table <TABLE>` | Target table (required) | - |
| `-f, --format <FORMAT>` | Import format | auto-detect |

### Examples

```bash
# Import Parquet
gdelt db import events.parquet --table events

# Import CSV
gdelt db import data.csv --table events --format csv
```

---

## db query

Run a raw SQL query.

### Synopsis

```
gdelt db query <QUERY>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | SQL query to execute |

### Safety

Destructive queries are blocked:
- `DROP`
- `DELETE`
- `TRUNCATE`
- `ALTER`

### Examples

```bash
# Count events
gdelt db query "SELECT COUNT(*) FROM events"

# Events by country
gdelt db query "SELECT action_geo_country_code, COUNT(*) as cnt FROM events GROUP BY 1 ORDER BY 2 DESC LIMIT 20"

# Average tone by actor
gdelt db query "SELECT actor1_code, AVG(avg_tone) as avg_tone FROM events WHERE actor1_code IS NOT NULL GROUP BY 1 ORDER BY 2 DESC LIMIT 20"

# Events per day
gdelt db query "SELECT sql_date, COUNT(*) FROM events GROUP BY 1 ORDER BY 1 DESC LIMIT 30"

# Complex query
gdelt db query "
  SELECT
    actor1_code,
    quad_class,
    COUNT(*) as event_count,
    AVG(goldstein_scale) as avg_goldstein
  FROM events
  WHERE sql_date >= 20240101
  GROUP BY 1, 2
  ORDER BY event_count DESC
  LIMIT 50
"
```

---

## Database Schema

### Events Table

Key columns:

| Column | Type | Description |
|--------|------|-------------|
| `global_event_id` | INTEGER | Unique event ID |
| `sql_date` | INTEGER | Date (YYYYMMDD) |
| `actor1_code` | VARCHAR | Actor 1 code |
| `actor2_code` | VARCHAR | Actor 2 code |
| `event_code` | VARCHAR | CAMEO event code |
| `event_root_code` | VARCHAR | Root event code |
| `quad_class` | INTEGER | Quad class (1-4) |
| `goldstein_scale` | FLOAT | Goldstein scale (-10 to 10) |
| `num_mentions` | INTEGER | Number of mentions |
| `num_sources` | INTEGER | Number of sources |
| `num_articles` | INTEGER | Number of articles |
| `avg_tone` | FLOAT | Average tone |
| `action_geo_country_code` | VARCHAR | Action country |
| `action_geo_lat` | FLOAT | Latitude |
| `action_geo_long` | FLOAT | Longitude |

### GKG Table

Key columns:

| Column | Type | Description |
|--------|------|-------------|
| `gkg_record_id` | VARCHAR | Unique record ID |
| `date` | INTEGER | Date |
| `source_url` | VARCHAR | Source URL |
| `themes` | VARCHAR[] | Theme array |
| `persons` | VARCHAR[] | Person array |
| `organizations` | VARCHAR[] | Organization array |
| `tone` | FLOAT | Tone score |

---

## See Also

- [Local Database Guide](../../guides/local-database.md)
- [data command](data.md)
