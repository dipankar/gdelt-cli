# Exit Codes

GDELT CLI uses consistent exit codes for programmatic error handling.

## Exit Code Reference

| Code | Name | Description |
|------|------|-------------|
| 0 | Success | Command completed successfully |
| 1 | General Error | Unspecified error |
| 2 | Validation Error | Invalid input or arguments |
| 3 | Network Error | Network connectivity issues |
| 4 | API Error | GDELT API returned an error |
| 5 | Rate Limited | Too many requests |
| 10 | Database Error | DuckDB database error |
| 11 | Cache Error | SQLite cache error |
| 20 | Not Found | Requested resource not found |

---

## Detailed Descriptions

### 0 — Success

The command completed successfully. Output contains the requested data.

```bash
gdelt doc search "topic"
echo $?  # 0
```

### 1 — General Error

An unspecified error occurred. Check stderr for details.

```bash
gdelt doc search
echo $?  # 1 (missing required argument)
```

### 2 — Validation Error

The input failed validation. Common causes:

- Invalid date format
- Invalid country code
- Invalid sort option
- Missing required argument

```bash
gdelt doc search "topic" --country INVALID
echo $?  # 2
```

### 3 — Network Error

Network connectivity issues. Common causes:

- No internet connection
- DNS resolution failure
- Connection timeout
- Proxy issues

```bash
# When offline
gdelt doc search "topic"
echo $?  # 3
```

### 4 — API Error

The GDELT API returned an error. Common causes:

- Invalid API parameters
- API service issues
- Malformed request

```bash
gdelt doc search "topic" --timespan invalid
echo $?  # 4
```

### 5 — Rate Limited

Too many requests to the GDELT API. Actions:

- Wait before retrying
- Reduce request frequency
- Enable caching

```bash
# After many rapid requests
gdelt doc search "topic"
echo $?  # 5
```

### 10 — Database Error

DuckDB database error. Common causes:

- Database file corrupted
- Disk full
- Permission denied
- Invalid SQL query

```bash
gdelt db query "SELECT * FROM nonexistent"
echo $?  # 10
```

### 11 — Cache Error

SQLite cache error. Common causes:

- Cache file corrupted
- Disk full
- Permission denied

```bash
# With corrupted cache
gdelt doc search "topic"
echo $?  # 11
```

### 20 — Not Found

The requested resource was not found. Common causes:

- Event ID doesn't exist
- No results for query
- File not found

```bash
gdelt events lookup 999999999999
echo $?  # 20
```

---

## Error Handling Examples

### Bash Script

```bash
#!/bin/bash
set -e

gdelt doc search "topic" --json > results.json
exit_code=$?

case $exit_code in
  0)
    echo "Success!"
    process_results results.json
    ;;
  2)
    echo "Invalid input. Check your parameters."
    exit 1
    ;;
  3)
    echo "Network error. Retrying in 30 seconds..."
    sleep 30
    gdelt doc search "topic" --json > results.json
    ;;
  4)
    echo "API error. Check GDELT status."
    exit 1
    ;;
  5)
    echo "Rate limited. Waiting 60 seconds..."
    sleep 60
    gdelt doc search "topic" --json > results.json
    ;;
  10)
    echo "Database error. Run: gdelt db vacuum"
    exit 1
    ;;
  20)
    echo "No results found."
    # Handle empty results
    ;;
  *)
    echo "Unknown error: $exit_code"
    exit $exit_code
    ;;
esac
```

### Retry with Backoff

```bash
#!/bin/bash

max_retries=5
retry_delay=1

for attempt in $(seq 1 $max_retries); do
  if gdelt doc search "topic" --json > results.json 2>/dev/null; then
    echo "Success on attempt $attempt"
    break
  fi

  exit_code=$?

  # Only retry on network/rate-limit errors
  if [[ $exit_code -ne 3 && $exit_code -ne 5 ]]; then
    echo "Non-retryable error: $exit_code"
    exit $exit_code
  fi

  echo "Attempt $attempt failed. Retrying in ${retry_delay}s..."
  sleep $retry_delay
  retry_delay=$((retry_delay * 2))
done
```

### Python Error Handling

```python
import subprocess
import sys
import time

def search_gdelt(query, max_retries=3):
    for attempt in range(max_retries):
        result = subprocess.run(
            ["gdelt", "doc", "search", query, "--json"],
            capture_output=True,
            text=True
        )

        if result.returncode == 0:
            return result.stdout

        if result.returncode == 2:
            raise ValueError(f"Invalid input: {result.stderr}")

        if result.returncode == 20:
            return None  # No results

        if result.returncode in (3, 5):
            # Retry on network/rate-limit
            delay = 2 ** attempt
            print(f"Retrying in {delay}s...")
            time.sleep(delay)
            continue

        raise RuntimeError(f"GDELT error {result.returncode}: {result.stderr}")

    raise RuntimeError("Max retries exceeded")

try:
    results = search_gdelt("climate change")
    if results:
        print(results)
    else:
        print("No results found")
except Exception as e:
    print(f"Error: {e}")
    sys.exit(1)
```

---

## Checking Exit Codes

### Bash

```bash
gdelt doc search "topic"
echo "Exit code: $?"
```

### Python

```python
import subprocess
result = subprocess.run(["gdelt", "doc", "search", "topic"])
print(f"Exit code: {result.returncode}")
```

### Node.js

```javascript
const { spawnSync } = require('child_process');
const result = spawnSync('gdelt', ['doc', 'search', 'topic']);
console.log(`Exit code: ${result.status}`);
```

---

## Machine-Readable Error Schema

Get exit code schema:

```bash
gdelt schema codes
```

Output:

```json
{
  "exit_codes": [
    {"code": 0, "name": "success", "description": "Command completed successfully"},
    {"code": 1, "name": "general_error", "description": "Unspecified error"},
    {"code": 2, "name": "validation_error", "description": "Invalid input"},
    {"code": 3, "name": "network_error", "description": "Network issues"},
    {"code": 4, "name": "api_error", "description": "API error"},
    {"code": 5, "name": "rate_limited", "description": "Too many requests"},
    {"code": 10, "name": "database_error", "description": "Database error"},
    {"code": 11, "name": "cache_error", "description": "Cache error"},
    {"code": 20, "name": "not_found", "description": "Resource not found"}
  ]
}
```

---

## See Also

- [Automation Guide](../guides/automation.md)
- [Troubleshooting](../appendix/troubleshooting.md)
