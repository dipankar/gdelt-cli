# Output Formats

GDELT CLI supports multiple output formats for different use cases.

## Available Formats

| Format | Flag | Use Case |
|--------|------|----------|
| Auto | `--output auto` | Automatic detection |
| JSON | `--json` or `--output json` | Programmatic access |
| JSON Lines | `--jsonl` or `--output jsonl` | Streaming processing |
| CSV | `--csv` or `--output csv` | Spreadsheets, databases |
| Table | `--table` or `--output table` | Human reading |
| Markdown | `--markdown` or `--output markdown` | Documentation |

---

## Auto (Default)

When no format is specified, GDELT CLI automatically selects:

- **Table** when outputting to a terminal (TTY)
- **JSON** when outputting to a pipe or file

```bash
# Table output (terminal)
gdelt doc search "topic"

# JSON output (piped)
gdelt doc search "topic" | jq .
```

---

## JSON

Pretty-printed JSON, ideal for programmatic access.

```bash
gdelt doc search "climate change" --json
```

### Example Output

```json
{
  "articles": [
    {
      "url": "https://example.com/article-1",
      "title": "Climate Change Report Released",
      "source": "example.com",
      "source_country": "US",
      "language": "en",
      "date": "2024-01-15T10:30:00Z",
      "tone": 2.35,
      "themes": ["ENV_CLIMATECHANGE", "POLITICS"]
    },
    {
      "url": "https://example.com/article-2",
      "title": "Global Temperature Records",
      "source": "news.org",
      "source_country": "GB",
      "language": "en",
      "date": "2024-01-15T09:15:00Z",
      "tone": -1.2,
      "themes": ["ENV_CLIMATECHANGE", "SCIENCE"]
    }
  ],
  "total_results": 150,
  "query": "climate change",
  "timespan": "24h"
}
```

### Formatting Options

```bash
# Pretty print (default)
gdelt doc search "topic" --json --pretty

# Compact (no whitespace)
gdelt doc search "topic" --json --compact
```

---

## JSON Lines (JSONL)

One JSON object per line, ideal for streaming and large datasets.

```bash
gdelt doc search "topic" --jsonl
```

### Example Output

```
{"url":"https://example.com/1","title":"Article 1","tone":2.3}
{"url":"https://example.com/2","title":"Article 2","tone":1.8}
{"url":"https://example.com/3","title":"Article 3","tone":-0.5}
```

### Use Cases

- **Streaming processing**: Process results as they arrive
- **Large datasets**: Don't need to load entire result in memory
- **Line-by-line tools**: Works with `grep`, `awk`, `wc -l`

### Example: Count Results

```bash
gdelt doc search "topic" --jsonl | wc -l
```

### Example: Filter with jq

```bash
gdelt doc search "topic" --jsonl | jq -s 'map(select(.tone > 0))'
```

---

## CSV

Comma-separated values for spreadsheets and databases.

```bash
gdelt doc search "topic" --csv
```

### Example Output

```csv
url,title,source,source_country,language,date,tone
https://example.com/1,Article Title,example.com,US,en,2024-01-15T10:30:00Z,2.35
https://example.com/2,Another Article,news.org,GB,en,2024-01-15T09:15:00Z,-1.2
```

### Use Cases

- **Excel/Google Sheets**: Import directly
- **Database import**: Load into SQL databases
- **Data analysis**: Use with pandas, R

### Example: Open in Spreadsheet

```bash
gdelt doc search "topic" --csv > articles.csv
open articles.csv  # macOS
```

### Example: Import to SQLite

```bash
gdelt doc search "topic" --csv > articles.csv
sqlite3 data.db ".import --csv articles.csv articles"
```

---

## Table

Human-readable ASCII table with ANSI colors.

```bash
gdelt doc search "topic" --table
```

### Example Output

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ Title                              │ Source      │ Date       │ Tone        │
├──────────────────────────────────────────────────────────────────────────────┤
│ Climate Change Report Released     │ example.com │ 2024-01-15 │  2.35       │
│ Global Temperature Records         │ news.org    │ 2024-01-15 │ -1.20       │
│ Environmental Policy Debate        │ politics.io │ 2024-01-14 │  0.50       │
└──────────────────────────────────────────────────────────────────────────────┘

Showing 3 of 150 results
```

### Features

- Automatic column width adjustment
- Color highlighting for tone values
- Truncation for long values
- Row counts

---

## Markdown

JSON wrapped in markdown code blocks.

```bash
gdelt doc search "topic" --markdown
```

### Example Output

````markdown
## Search Results

Query: `topic`
Timespan: 24h
Total Results: 150

```json
{
  "articles": [
    {
      "url": "https://example.com/article",
      "title": "Article Title",
      "tone": 2.35
    }
  ]
}
```
````

### Use Cases

- **Documentation**: Embed in markdown files
- **Reports**: Include in generated reports
- **Note-taking**: Copy to Obsidian, Notion, etc.

---

## Global Options

These options work with all output formats:

### --pretty

Force pretty-printed output (with whitespace).

```bash
gdelt doc search "topic" --json --pretty
```

### --compact

Force compact output (no extra whitespace).

```bash
gdelt doc search "topic" --json --compact
```

### --quiet

Suppress metadata, show only data.

```bash
gdelt doc search "topic" --json --quiet
```

---

## Combining with Shell Tools

### With jq (JSON processing)

```bash
# Extract URLs
gdelt doc search "topic" --json | jq -r '.articles[].url'

# Filter positive articles
gdelt doc search "topic" --json | jq '.articles | map(select(.tone > 0))'

# Get statistics
gdelt doc search "topic" --json | jq '{
  total: .total_results,
  avg_tone: ([.articles[].tone] | add / length)
}'
```

### With grep/awk (JSONL)

```bash
# Count articles per source
gdelt doc search "topic" --jsonl | jq -r '.source' | sort | uniq -c

# Filter by tone
gdelt doc search "topic" --jsonl | jq 'select(.tone > 0)'
```

### With CSV tools

```bash
# Sort by tone
gdelt doc search "topic" --csv | sort -t',' -k7 -n

# Extract column
gdelt doc search "topic" --csv | cut -d',' -f2
```

---

## Programming Language Examples

### Python

```python
import subprocess
import json

result = subprocess.run(
    ["gdelt", "doc", "search", "topic", "--json"],
    capture_output=True,
    text=True
)
data = json.loads(result.stdout)
for article in data["articles"]:
    print(article["title"])
```

### JavaScript/Node.js

```javascript
const { execSync } = require('child_process');

const result = execSync('gdelt doc search "topic" --json');
const data = JSON.parse(result.toString());
data.articles.forEach(article => {
  console.log(article.title);
});
```

### Bash

```bash
#!/bin/bash
gdelt doc search "topic" --jsonl | while read -r line; do
  title=$(echo "$line" | jq -r '.title')
  echo "Processing: $title"
done
```

---

## See Also

- [Automation Guide](../guides/automation.md)
- [Exit Codes](exit-codes.md)
