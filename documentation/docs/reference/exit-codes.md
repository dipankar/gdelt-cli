# Exit Codes

GDELT CLI uses consistent exit codes for programmatic error handling. The authoritative list is `ExitStatus` in `src/error/exit_codes.rs`; `gdelt schema codes` prints it as JSON.

## Exit Code Reference

| Code | Name | Description | Retry? |
|------|------|-------------|--------|
| 0 | Success | Command completed successfully | |
| 1 | General Error | Unspecified error | |
| 2 | Usage Error | Invalid arguments or command syntax | |
| 3 | Not Found | Requested resource not found | |
| 4 | Validation Error | Input validation failed (dates, country codes, etc.) | |
| 5 | Permission Denied | Authentication or authorization failed | |
| 10 | Network Error | Network connectivity issue | Yes |
| 11 | Timeout | Request timed out | Yes |
| 12 | Rate Limited | API rate limit exceeded | Yes |
| 13 | API Error | GDELT API returned an error | |
| 20 | Cache Error | Cache read/write failed | |
| 21 | Cache Miss | No cached result and `--cache-only` was given | |
| 30 | Config Error | Configuration file error | |
| 31 | Config Not Found | Configuration file not found | |
| 40 | Database Error | Local DuckDB database error | |
| 50 | Analytics Error | Analytics computation failed | |
| 60 | Download Error | Data download failed | Yes |
| 61 | Import Error | Data import failed | |
| 100 | Partial Success | Some operations succeeded, some failed | |
| 110 | Daemon Already Running | `daemon start` while a daemon is running | |
| 111 | Daemon Not Running | Daemon command needs a running daemon | |
| 130 | Interrupted | User interrupted (Ctrl+C) | |

---

## Error Handling Examples

### Bash: retry with backoff

```bash
#!/bin/bash
retry_delay=2
for attempt in 1 2 3; do
  if gdelt doc search "climate change" -o json > results.json; then
    break
  fi
  exit_code=$?

  # Only retry on network, timeout and rate-limit errors
  if [[ $exit_code -ne 10 && $exit_code -ne 11 && $exit_code -ne 12 ]]; then
    echo "Non-retryable error: $exit_code"
    exit $exit_code
  fi

  echo "Attempt $attempt failed. Retrying in ${retry_delay}s..."
  sleep $retry_delay
  retry_delay=$((retry_delay * 2))
done
```

### Python

```python
import subprocess
import time

RETRYABLE = {10, 11, 12}

def search_gdelt(query, max_retries=3):
    for attempt in range(max_retries):
        result = subprocess.run(
            ["gdelt", "doc", "search", query, "-o", "json"],
            capture_output=True,
            text=True,
        )
        if result.returncode == 0:
            return result.stdout
        if result.returncode == 3:
            return None  # not found
        if result.returncode in (2, 4):
            raise ValueError(f"Invalid input: {result.stderr}")
        if result.returncode in RETRYABLE:
            time.sleep(2 ** attempt)
            continue
        raise RuntimeError(f"gdelt exited {result.returncode}: {result.stderr}")
    raise RuntimeError("Max retries exceeded")
```

---

## Machine-Readable Exit Codes

```bash
gdelt schema codes
```

---

## See Also

- [Automation Guide](../guides/automation.md)
- [Troubleshooting](../appendix/troubleshooting.md)
