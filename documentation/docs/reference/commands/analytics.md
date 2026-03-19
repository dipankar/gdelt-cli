# analytics

Perform trend, sentiment, and entity analysis.

## Synopsis

```
gdelt analytics <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `trends` | Trend analysis over time |
| `entities` | Entity extraction |
| `sentiment` | Sentiment analysis |
| `compare` | Compare topics |
| `report` | Generate reports |

---

## analytics trends

Analyze trends over time.

### Synopsis

```
gdelt analytics trends <TOPICS...> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `TOPICS` | One or more topics to analyze (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-s, --source <SOURCE>` | Data source | `doc` |
| `-t, --timespan <TIMESPAN>` | Time span | `30d` |
| `-g, --granularity <GRAN>` | Time granularity | `day` |
| `--normalize` | Normalize to percentage | `false` |
| `--detect-anomalies` | Detect anomalies | `false` |

### Data Sources

| Source | Description |
|--------|-------------|
| `doc` | DOC API (online news) |
| `tv` | TV API |
| `events` | Local events database |
| `gkg` | Local GKG database |

### Granularity

| Value | Description |
|-------|-------------|
| `hour` | Hourly data points |
| `day` | Daily data points |
| `week` | Weekly data points |
| `month` | Monthly data points |

### Examples

```bash
# Single topic
gdelt analytics trends "bitcoin"

# Multiple topics
gdelt analytics trends "bitcoin" "ethereum" "dogecoin"

# With normalization
gdelt analytics trends "AI" "ML" --normalize

# Anomaly detection
gdelt analytics trends "topic" --detect-anomalies

# From local events
gdelt analytics trends "protest" --source events --timespan 90d
```

---

## analytics entities

Extract and analyze entities.

### Synopsis

```
gdelt analytics entities [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-s, --source <SOURCE>` | Data source | `doc` |
| `-t, --entity-type <TYPE>` | Entity type | `all` |
| `--min-count <N>` | Minimum occurrence count | `5` |
| `-n, --limit <COUNT>` | Maximum entities | `50` |
| `--timespan <TIMESPAN>` | Time span | `7d` |

### Entity Types

| Type | Description |
|------|-------------|
| `all` | All entity types |
| `person` | People |
| `organization` | Organizations |
| `location` | Locations |
| `actor` | Actors (from events) |
| `theme` | Themes |

### Examples

```bash
# All entities
gdelt analytics entities --timespan 7d

# People only
gdelt analytics entities --entity-type person --limit 100

# Organizations with minimum count
gdelt analytics entities --entity-type organization --min-count 20

# From GKG database
gdelt analytics entities --source gkg --entity-type theme
```

---

## analytics sentiment

Analyze sentiment for a topic.

### Synopsis

```
gdelt analytics sentiment <TOPIC> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `TOPIC` | Topic to analyze (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-d, --dimension <DIM>` | Aggregation dimension | `time` |
| `-t, --timespan <TIMESPAN>` | Time span | `30d` |
| `-g, --granularity <GRAN>` | Granularity (for time) | `day` |
| `--compare-with <TOPIC>` | Compare with another topic | - |

### Dimensions

| Dimension | Description |
|-----------|-------------|
| `time` | Over time |
| `region` | By geographic region |
| `source` | By news source |
| `entity` | By related entity |

### Examples

```bash
# Sentiment over time
gdelt analytics sentiment "Tesla"

# By region
gdelt analytics sentiment "climate" --dimension region

# Comparison
gdelt analytics sentiment "Tesla" --compare-with "Ford"
```

---

## analytics compare

Compare two topics.

### Synopsis

```
gdelt analytics compare <TOPIC_A> <TOPIC_B> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `TOPIC_A` | First topic (required) |
| `TOPIC_B` | Second topic (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span | `30d` |

### Examples

```bash
gdelt analytics compare "renewable energy" "fossil fuels"
gdelt analytics compare "Apple" "Microsoft" --timespan 90d
```

---

## analytics report

Generate formatted reports.

### Subcommands

| Command | Description |
|---------|-------------|
| `daily` | Generate daily report |
| `weekly` | Generate weekly report |
| `custom` | Generate custom report |

### analytics report daily

```
gdelt analytics report daily [OPTIONS]
  --topics <TOPICS>   Topics to include
  -o, --output <PATH> Output file
```

### analytics report weekly

```
gdelt analytics report weekly [OPTIONS]
  --topics <TOPICS>   Topics to include
  -o, --output <PATH> Output file
```

### analytics report custom

```
gdelt analytics report custom [OPTIONS]
  --start <DATE>      Start date (required)
  --end <DATE>        End date (required)
  --topics <TOPICS>   Topics to include
  -o, --output <PATH> Output file
```

### Examples

```bash
# Daily report
gdelt analytics report daily

# Weekly report with topics
gdelt analytics report weekly --topics "AI" "climate"

# Custom report
gdelt analytics report custom \
  --start 2024-01-01 \
  --end 2024-01-31 \
  --topics "topic1" "topic2" \
  --output report.md
```

---

## See Also

- [Analytics Guide](../../guides/analytics.md)
- [Automation Guide](../../guides/automation.md)
