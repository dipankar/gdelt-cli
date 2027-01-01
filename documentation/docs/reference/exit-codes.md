# Exit Codes

GDELT CLI uses consistent exit codes for programmatic error handling. The authoritative list is `ExitStatus` in `src/error/exit_codes.rs`; `gdelt schema codes` prints it as JSON.

## Exit Code Reference

| Code | Name | Description | Retry? |
|------|------|-------------|--------|
| 0 | Success | Command completed successfully | |
| 1 | General Error | Unspecified error | |
| 2 | Usage Error | Invalid arguments or command syntax | |
| 3 | Not Found | Requested resource not found (including HTTP 404 from GDELT) | |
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
| 60 | Download Error | Data download failed (`data download`/`data sync`: every file failed) | Yes |
| 61 | Import Error | Data import failed | |
| 100 | Partial Success | Some operations succeeded, some failed (`data download`/`data sync`: see `errors` in the output) | |
| 110 | Daemon Already Running | `daemon start` while a daemon is running | |
| 111 | Daemon Not Running | Daemon command needs a running daemon | |
| 130 | Interrupted | User interrupted (Ctrl+C) | |

---

## Error Output

When output is JSON (`--json`, `--jsonl`, `-o json`, or the default `auto` mode with stdout not a terminal), a failing command prints exactly one JSON object on stderr and nothing on stdout:

```json
{"error": {"code": "RATE_LIMITED", "exit_code": 12, "message": "Rate limited: retry after 60 seconds", "hint": "GDELT allows about one request every 5 seconds. Wait 60s, or pass --wait-on-rate-limit to wait automatically", "retryable": true, "retry_after_secs": 60}}
```

`code` is the exit-code name from the table above. `retryable` says whether running the same command again later may succeed. `retry_after_secs` appears for rate limits and `http_status` for HTTP errors. Usage errors (bad arguments) use the same shape with code `USAGE_ERROR`. In `table`, `csv` and `markdown` modes errors are plain text (`error: ...` and `hint: ...`).

Logs (`-v`, `--debug`) always go to stderr, so stdout only ever carries the result.

## Retries and HTTP Status Mapping

GDELT is rate limited and occasionally flaky, so API requests are retried before an error is reported:

| Condition | Retried? | Exit code if it persists |
|-----------|----------|--------------------------|
| Connection error, reset or truncated body | Yes, with exponential backoff and jitter | 10 |
| API or file-list request timeout (`--timeout`, default 30s) | Yes | 11 |
| Data download idle timeout (60s without progress) | Yes | 11 |
| HTTP 429, or GDELT's "Please limit requests" text | Yes if the wait (`Retry-After`, default 5s) is 10s or less; with `--wait-on-rate-limit`, waits up to `--max-rate-limit-wait` seconds | 12 |
| HTTP 500, 502, 503, 504 | Yes, honouring `Retry-After` | 13 |
| HTTP 404 | No | 3 |
| Other HTTP 4xx | No | 13 |

`--retries N` (default 3) sets how many retries follow the first attempt; `--retries 0` disables them.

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
