# Configuration Options

Complete reference for all GDELT CLI configuration options.

## Configuration File

Default location: `~/.config/gdelt/config.toml`

Override with: `--config <PATH>` or `GDELT_CONFIG` environment variable

---

## [general]

General application settings.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `default_format` | string | `"auto"` | Default output format |
| `timezone` | string | `"UTC"` | Timezone for date display |
| `color` | bool | `true` | Enable colored output |
| `quiet` | bool | `false` | Suppress non-essential output |

### default_format

Output format when not specified:

| Value | Description |
|-------|-------------|
| `auto` | Table for TTY, JSON for pipes |
| `json` | Pretty-printed JSON |
| `jsonl` | JSON Lines (streaming) |
| `csv` | Comma-separated values |
| `table` | ASCII table |
| `markdown` | Markdown formatted |

```toml
[general]
default_format = "json"
timezone = "America/New_York"
color = true
quiet = false
```

---

## [network]

Network and HTTP settings.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `timeout_secs` | integer | `30` | Request timeout in seconds |
| `retries` | integer | `3` | Number of retry attempts |
| `rate_limit_rps` | float | `5.0` | Rate limit (requests/second) |
| `proxy` | string | `null` | HTTP proxy URL |
| `user_agent` | string | auto | Custom user agent |

```toml
[network]
timeout_secs = 60
retries = 5
rate_limit_rps = 2.0
proxy = "http://proxy.example.com:8080"
user_agent = "my-app/1.0"
```

---

## [cache]

API response caching settings.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `enabled` | bool | `true` | Enable caching |
| `max_size_mb` | integer | `500` | Maximum cache size in MB |

### [cache.ttl]

Cache time-to-live per endpoint type.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `doc_search` | string | `"1h"` | DOC search results |
| `geo` | string | `"24h"` | GEO API results |
| `tv` | string | `"6h"` | TV API results |
| `events` | string | `"15m"` | Events queries |

```toml
[cache]
enabled = true
max_size_mb = 1000

[cache.ttl]
doc_search = "2h"
geo = "12h"
tv = "1h"
events = "30m"
```

---

## [database]

DuckDB analytics database settings.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `memory_limit` | string | `"2GB"` | Memory limit for queries |
| `threads` | integer | auto | Number of query threads |
| `path` | string | XDG | Custom database path |

```toml
[database]
memory_limit = "4GB"
threads = 8
path = "/data/gdelt/gdelt.duckdb"
```

---

## [defaults.doc]

Default options for `doc` commands.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `timespan` | string | `"24h"` | Default time span |
| `max_records` | integer | `75` | Default max records |
| `sort` | string | `"hybrid-rel"` | Default sort order |

```toml
[defaults.doc]
timespan = "7d"
max_records = 100
sort = "date-desc"
```

---

## [defaults.geo]

Default options for `geo` commands.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `timespan` | string | `"24h"` | Default time span |
| `max_points` | integer | `250` | Default max points |

```toml
[defaults.geo]
timespan = "7d"
max_points = 500
```

---

## [defaults.tv]

Default options for `tv` commands.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `timespan` | string | `"7d"` | Default time span |
| `max_records` | integer | `250` | Default max records |

```toml
[defaults.tv]
timespan = "30d"
max_records = 100
```

---

## [daemon]

Background daemon settings.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `pid_file` | string | XDG | PID file location |
| `log_file` | string | XDG | Log file location |

### [daemon.mcp]

MCP server settings for daemon.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `enabled` | bool | `true` | Enable MCP server |
| `transport` | string | `"stdio"` | Transport type |
| `port` | integer | `8080` | HTTP/SSE port |

### [daemon.sync]

Automatic sync settings.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `enabled` | bool | `false` | Enable auto sync |
| `interval_minutes` | integer | `15` | Sync interval |
| `sync_events` | bool | `true` | Sync events data |
| `sync_gkg` | bool | `true` | Sync GKG data |
| `sync_mentions` | bool | `false` | Sync mentions data |
| `parallel` | integer | `4` | Parallel downloads |

```toml
[daemon]
pid_file = "~/.local/share/gdelt/gdelt.pid"
log_file = "~/.local/share/gdelt/daemon.log"

[daemon.mcp]
enabled = true
transport = "stdio"
port = 8080

[daemon.sync]
enabled = true
interval_minutes = 15
sync_events = true
sync_gkg = true
sync_mentions = false
parallel = 4
```

---

## [profiles]

Named configuration profiles.

```toml
[profiles.research]
[profiles.research.network]
timeout_secs = 120
retries = 10

[profiles.research.defaults.doc]
timespan = "30d"
max_records = 250

[profiles.automation]
[profiles.automation.general]
quiet = true
default_format = "jsonl"

[profiles.automation.cache]
enabled = true
```

Use with: `gdelt --profile research doc search "topic"`

---

## Environment Variables

Override config with environment variables:

| Variable | Config Equivalent |
|----------|-------------------|
| `GDELT_CONFIG` | Config file path |
| `GDELT_OUTPUT` | `general.default_format` |
| `GDELT_QUIET` | `general.quiet` |
| `GDELT_NO_CACHE` | `cache.enabled` (inverted) |
| `GDELT_TIMEOUT` | `network.timeout_secs` |
| `GDELT_DEBUG` | Enable debug logging |
| `GDELT_TRACE` | Enable trace logging |

---

## Full Example

```toml
# ~/.config/gdelt/config.toml

[general]
default_format = "auto"
timezone = "UTC"
color = true
quiet = false

[network]
timeout_secs = 30
retries = 3
rate_limit_rps = 5.0
# proxy = "http://proxy:8080"

[cache]
enabled = true
max_size_mb = 500

[cache.ttl]
doc_search = "1h"
geo = "24h"
tv = "6h"
events = "15m"

[database]
memory_limit = "2GB"
threads = 4

[defaults.doc]
timespan = "24h"
max_records = 75
sort = "hybrid-rel"

[defaults.geo]
timespan = "24h"
max_points = 250

[defaults.tv]
timespan = "7d"
max_records = 250

[daemon]
pid_file = "~/.local/share/gdelt/gdelt.pid"
log_file = "~/.local/share/gdelt/daemon.log"

[daemon.mcp]
enabled = true
transport = "stdio"
port = 8080

[daemon.sync]
enabled = false
interval_minutes = 15

# Profiles
[profiles.research]
[profiles.research.network]
timeout_secs = 120

[profiles.research.defaults.doc]
max_records = 250

[profiles.automation]
[profiles.automation.general]
quiet = true
default_format = "jsonl"
```

---

## See Also

- [Configuration Guide](../getting-started/configuration.md)
- [Automation Guide](../guides/automation.md)
