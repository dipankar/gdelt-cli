# Automation

Use GDELT CLI in scripts, pipelines, and automated workflows.

## Agent-Friendly Features

GDELT CLI is designed for automation:

| Feature | Description |
|---------|-------------|
| Structured output | JSON, JSONL, CSV formats |
| Machine-readable help | `--help-json` for schema discovery |
| Predictable exit codes | Programmatic error handling |
| Quiet mode | Suppress interactive output |
| Caching | Reduce redundant API calls |

---

## Output Formats for Automation

### JSON (Structured Data)

```bash
gdelt doc search "topic" --json
```

Best for:
- Parsing with jq
- Loading into Python/Node.js
- Storing complete results

### JSONL (Streaming)

```bash
gdelt doc search "topic" --jsonl
```

Best for:
- Processing line-by-line
- Large datasets
- Piping to other tools

### CSV (Tabular)

```bash
gdelt doc search "topic" --csv
```

Best for:
- Spreadsheet analysis
- Database imports
- Simple transformations

---

## Exit Codes

Handle errors programmatically:

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Success | Continue |
| 1 | General error | Log and retry |
| 2 | Validation error | Fix input |
| 3 | Network error | Retry with backoff |
| 4 | API error | Check API status |
| 5 | Rate limited | Wait and retry |
| 10 | Database error | Check disk/permissions |
| 11 | Cache error | Clear cache |
| 20 | Not found | Handle empty result |

### Bash Example

```bash
#!/bin/bash

gdelt doc search "topic" --json > results.json
exit_code=$?

case $exit_code in
  0)
    echo "Success"
    ;;
  10|11|12)
    echo "Network issue or rate limit, retrying..."
    sleep 60
    gdelt doc search "topic" --json > results.json
    ;;
  3)
    echo "Not found"
    ;;
  *)
    echo "Error: $exit_code"
    exit $exit_code
    ;;
esac
```

---

## Environment Variables

Configure behavior without modifying scripts:

```bash
# Automation-friendly defaults
export GDELT_OUTPUT=jsonl
export GDELT_QUIET=1
export GDELT_NO_CACHE=0
export GDELT_TIMEOUT=120

# Run your script
./my_gdelt_script.sh
```

---

## Machine-Readable Help

Discover commands programmatically:

```bash
# Full CLI schema
gdelt --help-json

# List all commands
gdelt schema commands

# Get specific command schema
gdelt schema command doc.search

# Get output schema
gdelt schema output doc.search

# List MCP tools
gdelt schema tools
```

---

## Shell Script Examples

### Daily Data Collection

```bash
#!/bin/bash
# daily_collect.sh - Run via cron

DATE=$(date +%Y-%m-%d)
OUTPUT_DIR="/data/gdelt/$DATE"
mkdir -p "$OUTPUT_DIR"

# Sync latest data
gdelt data sync 2>&1 | tee "$OUTPUT_DIR/sync.log"

# Export today's events
gdelt events query --start "$DATE" --json > "$OUTPUT_DIR/events.json"

# Generate daily report
gdelt analytics report daily --output "$OUTPUT_DIR/report.md"
```

### Topic Monitor

```bash
#!/bin/bash
# monitor_topic.sh <topic>

TOPIC="$1"
ALERT_THRESHOLD=100
OUTPUT=$(gdelt doc search "$TOPIC" --timespan 1h --json)
COUNT=$(echo "$OUTPUT" | jq '.total_results')

if [ "$COUNT" -gt "$ALERT_THRESHOLD" ]; then
  echo "Alert: $TOPIC has $COUNT mentions in the last hour"
  # Send notification
fi
```

### Multi-Country Comparison

```bash
#!/bin/bash
# compare_countries.sh <topic>

TOPIC="$1"
COUNTRIES=("US" "GB" "DE" "FR" "JP")
OUTPUT_FILE="comparison_$(date +%Y%m%d).csv"

echo "country,count,avg_tone" > "$OUTPUT_FILE"

for country in "${COUNTRIES[@]}"; do
  result=$(gdelt doc search "$TOPIC" --country "$country" --json 2>/dev/null)
  count=$(echo "$result" | jq '.total_results // 0')
  tone=$(echo "$result" | jq '[.articles[].tone] | add / length // 0')
  echo "$country,$count,$tone" >> "$OUTPUT_FILE"
done
```

---

## Python Integration

### Using subprocess

```python
import subprocess
import json

def search_gdelt(query, timespan="24h"):
    result = subprocess.run(
        ["gdelt", "doc", "search", query, "--timespan", timespan, "--json"],
        capture_output=True,
        text=True
    )

    if result.returncode != 0:
        raise Exception(f"GDELT error: {result.stderr}")

    return json.loads(result.stdout)

# Usage
articles = search_gdelt("climate change", "7d")
for article in articles["articles"]:
    print(f"{article['title']} - Tone: {article['tone']}")
```

### Processing JSONL Streams

```python
import subprocess
import json

def stream_gdelt(query):
    process = subprocess.Popen(
        ["gdelt", "doc", "search", query, "--jsonl"],
        stdout=subprocess.PIPE,
        text=True
    )

    for line in process.stdout:
        yield json.loads(line)

# Process large results efficiently
for article in stream_gdelt("technology"):
    process_article(article)
```

---

## Cron Jobs

### Daily Sync

```cron
# Sync GDELT data daily at 2 AM
0 2 * * * /usr/local/bin/gdelt data sync >> /var/log/gdelt/sync.log 2>&1

# Generate weekly report every Monday
0 8 * * 1 /usr/local/bin/gdelt analytics report weekly --output /reports/weekly_$(date +\%Y\%m\%d).md
```

### Continuous Monitoring

```cron
# Check for breaking news every 15 minutes
*/15 * * * * /home/user/scripts/breaking_news_check.sh
```

---

## Docker Usage

### One-off Commands

```bash
docker run --rm gdelt-cli doc search "topic" --json
```

### With Data Persistence

```bash
docker run --rm \
  -v ~/.local/share/gdelt:/root/.local/share/gdelt \
  -v ~/.cache/gdelt:/root/.cache/gdelt \
  gdelt-cli data sync
```

### Docker Compose

```yaml
version: '3'
services:
  gdelt:
    image: gdelt-cli
    volumes:
      - gdelt-data:/root/.local/share/gdelt
      - gdelt-cache:/root/.cache/gdelt
    command: daemon start --sync

volumes:
  gdelt-data:
  gdelt-cache:
```

---

## Pipeline Integration

### With jq

```bash
# Extract URLs from search results
gdelt doc search "topic" --json | jq -r '.articles[].url'

# Filter by tone
gdelt doc search "topic" --json | jq '.articles | map(select(.tone > 0))'

# Get statistics
gdelt doc search "topic" --json | jq '{
  total: .total_results,
  avg_tone: ([.articles[].tone] | add / length),
  sources: [.articles[].source] | unique | length
}'
```

### With awk/sed

```bash
# Process CSV output
gdelt doc search "topic" --csv | awk -F',' 'NR>1 {print $2}'

# Extract dates
gdelt events query --csv | cut -d',' -f4 | sort | uniq -c
```

### With GNU Parallel

```bash
# Search multiple topics in parallel
echo -e "climate\neconomy\npolitics" | parallel -j3 'gdelt doc search {} --json > {}.json'
```

---

## Error Handling Patterns

### Retry with Exponential Backoff

```bash
#!/bin/bash
max_retries=5
retry_delay=1

for i in $(seq 1 $max_retries); do
  if gdelt doc search "topic" --json > results.json; then
    break
  fi

  echo "Retry $i/$max_retries in ${retry_delay}s..."
  sleep $retry_delay
  retry_delay=$((retry_delay * 2))
done
```

### Graceful Degradation

```bash
#!/bin/bash
# Try API, fall back to cache
if ! gdelt doc search "topic" --json > results.json 2>/dev/null; then
  echo "API failed, using cached data"
  gdelt doc search "topic" --cache-only --json > results.json
fi
```

---

## Best Practices

1. **Use JSONL for large datasets** — Enables streaming processing

2. **Set timeouts** — Prevent hanging in automation

3. **Handle all exit codes** — Don't assume success

4. **Enable caching** — Reduce API load in repeated runs

5. **Use quiet mode** — Clean output for parsing

6. **Log everything** — Redirect stderr for debugging

7. **Rate limit yourself** — Don't overwhelm the API

---

## Next Steps

- [MCP Server](../integrations/mcp-server.md) — Integrate with AI assistants
- [Background Daemon](../integrations/daemon.md) — Continuous data sync
- [Exit Codes](../reference/exit-codes.md) — Full exit code reference
