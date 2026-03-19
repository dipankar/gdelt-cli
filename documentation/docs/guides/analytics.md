# Analytics

Perform trend analysis, sentiment tracking, and entity extraction using GDELT CLI's built-in analytics tools.

## Overview

GDELT CLI provides analytics capabilities for:

- **Trend Analysis** — Track topic volume over time
- **Sentiment Analysis** — Measure coverage tone
- **Entity Extraction** — Identify key people, organizations, places
- **Comparison** — Compare topics head-to-head
- **Reports** — Generate summary reports

---

## Trend Analysis

Track how topics are covered over time.

### Basic Trends

```bash
gdelt analytics trends "artificial intelligence"
```

### Multiple Topics

```bash
gdelt analytics trends "bitcoin" "ethereum" "dogecoin"
```

### Time Configuration

```bash
# Last 30 days (default)
gdelt analytics trends "topic" --timespan 30d

# Last 90 days
gdelt analytics trends "topic" --timespan 90d
```

### Granularity

| Granularity | Use Case |
|-------------|----------|
| `hour` | Breaking news, short-term |
| `day` | Default, daily patterns |
| `week` | Medium-term trends |
| `month` | Long-term patterns |

```bash
gdelt analytics trends "topic" --granularity day
gdelt analytics trends "topic" --granularity week
```

### Data Source

```bash
# From DOC API (online news)
gdelt analytics trends "topic" --source doc

# From TV API
gdelt analytics trends "topic" --source tv

# From local events database
gdelt analytics trends "topic" --source events

# From local GKG database
gdelt analytics trends "topic" --source gkg
```

### Normalization

Normalize values to percentages for comparison:

```bash
gdelt analytics trends "bitcoin" "ethereum" --normalize
```

### Anomaly Detection

Detect unusual spikes or drops:

```bash
gdelt analytics trends "topic" --detect-anomalies
```

---

## Sentiment Analysis

Analyze the tone of coverage.

### Basic Sentiment

```bash
gdelt analytics sentiment "company name"
```

### Dimensions

Aggregate sentiment by different dimensions:

```bash
# Over time (default)
gdelt analytics sentiment "topic" --dimension time

# By region
gdelt analytics sentiment "topic" --dimension region

# By source
gdelt analytics sentiment "topic" --dimension source

# By entity
gdelt analytics sentiment "topic" --dimension entity
```

### Time Configuration

```bash
gdelt analytics sentiment "topic" --timespan 30d --granularity day
```

### Comparative Sentiment

Compare sentiment between topics:

```bash
gdelt analytics sentiment "Tesla" --compare-with "Ford"
```

---

## Entity Extraction

Identify frequently mentioned entities.

### Extract All Entities

```bash
gdelt analytics entities --timespan 7d
```

### Filter by Entity Type

```bash
# People
gdelt analytics entities --entity-type person --limit 50

# Organizations
gdelt analytics entities --entity-type organization --limit 50

# Locations
gdelt analytics entities --entity-type location --limit 50

# Actors (from events)
gdelt analytics entities --entity-type actor --limit 50

# Themes
gdelt analytics entities --entity-type theme --limit 50
```

### Minimum Count Threshold

```bash
# Only entities mentioned 10+ times
gdelt analytics entities --min-count 10
```

### Data Source

```bash
gdelt analytics entities --source doc --timespan 7d
gdelt analytics entities --source gkg --timespan 7d
```

---

## Topic Comparison

Compare two topics head-to-head.

```bash
gdelt analytics compare "renewable energy" "fossil fuels"
```

### With Time Period

```bash
gdelt analytics compare "topic A" "topic B" --timespan 30d
```

Output includes:
- Volume comparison
- Sentiment comparison
- Trend correlation
- Key differences

---

## Report Generation

Generate formatted reports.

### Daily Report

```bash
gdelt analytics report daily
```

### Weekly Report

```bash
gdelt analytics report weekly
```

### Custom Report

```bash
gdelt analytics report custom \
  --start 2024-01-01 \
  --end 2024-01-31 \
  --topics "AI" "climate" "economy"
```

### Save to File

```bash
gdelt analytics report daily --output report.md
gdelt analytics report weekly --output report.json
```

---

## Output Formats

All analytics commands support standard output formats:

```bash
# JSON (default for pipes)
gdelt analytics trends "topic" --json

# CSV
gdelt analytics trends "topic" --csv

# Table (default for terminal)
gdelt analytics trends "topic" --table
```

---

## Example: Complete Analysis Workflow

### Step 1: Identify Trending Topics

```bash
gdelt analytics entities --entity-type theme --min-count 100 --timespan 7d
```

### Step 2: Analyze Trend

```bash
gdelt analytics trends "identified_theme" --timespan 30d --detect-anomalies
```

### Step 3: Check Sentiment

```bash
gdelt analytics sentiment "identified_theme" --dimension time --timespan 30d
```

### Step 4: Compare Related Topics

```bash
gdelt analytics compare "theme_a" "theme_b" --timespan 30d
```

### Step 5: Generate Report

```bash
gdelt analytics report custom \
  --start 2024-01-01 \
  --end 2024-01-31 \
  --topics "theme_a" "theme_b" \
  --output analysis_report.md
```

---

## Combining with Local Data

For more powerful analysis, use local data:

```bash
# Sync data first
gdelt data sync --days 30

# Run analytics on local data
gdelt analytics trends "topic" --source events
gdelt analytics entities --source gkg
```

---

## Best Practices

1. **Use normalization for comparison** — Raw counts can be misleading

2. **Set appropriate granularity** — Hourly for breaking news, weekly for long-term

3. **Check multiple sources** — Compare DOC, TV, and local data

4. **Monitor anomalies** — Unexpected spikes often indicate significant events

5. **Export for further analysis** — Use JSON/CSV for external tools

---

## Next Steps

- [Automation](automation.md) — Automate analytics pipelines
- [Local Database](local-database.md) — Query historical data
- [Reference: analytics](../reference/commands/analytics.md) — Full command reference
