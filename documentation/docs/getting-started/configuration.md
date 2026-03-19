# Configuration

GDELT CLI can be configured via a TOML file, environment variables, or command-line flags.

## Configuration File

The default configuration file location is `~/.config/gdelt/config.toml`.

### Creating a Config File

```bash
# Create config directory
mkdir -p ~/.config/gdelt

# Create config file
cat > ~/.config/gdelt/config.toml << 'EOF'
[general]
default_format = "json"
timezone = "UTC"

[network]
timeout_secs = 30
retries = 3

[cache]
enabled = true
max_size_mb = 500

[defaults.doc]
timespan = "24h"
max_records = 75
EOF
```

### Full Configuration Reference

```toml
# ~/.config/gdelt/config.toml

[general]
# Default output format: auto, json, jsonl, csv, table, markdown
default_format = "auto"

# Timezone for date display
timezone = "UTC"

# Enable colored output
color = true

# Suppress non-essential output
quiet = false

[network]
# Request timeout in seconds
timeout_secs = 30

# Number of retry attempts for failed requests
retries = 3

# Rate limit (requests per second)
rate_limit_rps = 5.0

# HTTP proxy URL (optional)
# proxy = "http://proxy.example.com:8080"

# Custom user agent (optional)
# user_agent = "my-app/1.0"

[cache]
# Enable API response caching
enabled = true

# Maximum cache size in MB
max_size_mb = 500

# Cache TTL per endpoint type
[cache.ttl]
doc_search = "1h"
geo = "24h"
tv = "6h"
events = "15m"

[database]
# Memory limit for DuckDB analytics
memory_limit = "2GB"

# Number of threads for queries
threads = 4

# Default database location (optional, uses XDG by default)
# path = "/custom/path/gdelt.duckdb"

[defaults.doc]
# Default timespan for doc commands
timespan = "24h"

# Default max records
max_records = 75

# Default sort order: date-desc, date-asc, tone-desc, tone-asc, hybrid-rel
sort = "hybrid-rel"

[defaults.geo]
# Default timespan for geo commands
timespan = "24h"

# Default max points
max_points = 250

[defaults.tv]
# Default timespan for TV commands
timespan = "7d"

# Default max records
max_records = 250

# Configuration profiles for different use cases
[profiles.research]
# Override settings for research workflows
[profiles.research.network]
timeout_secs = 120
retries = 5

[profiles.research.defaults.doc]
max_records = 250

[profiles.automation]
# Override settings for automated pipelines
[profiles.automation.general]
quiet = true
default_format = "jsonl"
```

---

## Environment Variables

Environment variables override config file settings:

| Variable | Description | Example |
|----------|-------------|---------|
| `GDELT_CONFIG` | Config file path | `~/.config/gdelt/custom.toml` |
| `GDELT_OUTPUT` | Default output format | `json`, `csv`, `table` |
| `GDELT_QUIET` | Suppress output | `1` or `true` |
| `GDELT_NO_CACHE` | Disable caching | `1` or `true` |
| `GDELT_TIMEOUT` | Request timeout (seconds) | `60` |
| `GDELT_DEBUG` | Enable debug logging | `1` or `true` |

```bash
# Example: Run with JSON output and no cache
GDELT_OUTPUT=json GDELT_NO_CACHE=1 gdelt doc search "topic"

# Example: Use a custom config file
GDELT_CONFIG=~/work/gdelt.toml gdelt doc search "topic"
```

---

## Command-Line Flags

Command-line flags have the highest priority:

```bash
# Output format
gdelt doc search "topic" --output json
gdelt doc search "topic" --json  # shorthand

# Verbosity
gdelt doc search "topic" --quiet
gdelt doc search "topic" --verbose
gdelt doc search "topic" -vvv  # max verbosity

# Caching
gdelt doc search "topic" --no-cache
gdelt doc search "topic" --cache-only

# Network
gdelt doc search "topic" --timeout 60
gdelt doc search "topic" --retries 5

# Configuration
gdelt doc search "topic" --config ~/custom.toml
gdelt doc search "topic" --profile research
```

---

## Configuration Precedence

Settings are applied in this order (later overrides earlier):

1. Built-in defaults
2. Config file (`~/.config/gdelt/config.toml`)
3. Profile settings (`--profile`)
4. Environment variables
5. Command-line flags

---

## Managing Configuration

### View Current Config

```bash
# Show all configuration
gdelt config show

# Get a specific value
gdelt config get network.timeout_secs
gdelt config get defaults.doc.timespan
```

### Modify Config

```bash
# Set a value
gdelt config set network.timeout_secs 60
gdelt config set defaults.doc.max_records 100

# Reset to defaults
gdelt config reset
```

### Validate Config

```bash
# Check config file for errors
gdelt config validate
```

---

## Using Profiles

Profiles allow switching between different configurations:

```toml
# In config.toml
[profiles.fast]
[profiles.fast.network]
timeout_secs = 10

[profiles.thorough]
[profiles.thorough.network]
timeout_secs = 120
retries = 10
```

```bash
# Use a profile
gdelt doc search "topic" --profile fast
gdelt doc search "topic" --profile thorough
```

---

## Data Directories

GDELT CLI follows XDG conventions:

| Directory | Purpose | Default |
|-----------|---------|---------|
| Config | Configuration files | `~/.config/gdelt/` |
| Data | DuckDB database, downloads | `~/.local/share/gdelt/` |
| Cache | API response cache | `~/.cache/gdelt/` |

Override with environment variables:

```bash
export XDG_CONFIG_HOME=~/custom/config
export XDG_DATA_HOME=~/custom/data
export XDG_CACHE_HOME=~/custom/cache
```

---

## Next Steps

- [Searching News](../guides/searching-news.md) — Use your configuration
- [Local Database](../guides/local-database.md) — Configure database settings
- [Reference: Config Options](../reference/config-options.md) — Full option reference
