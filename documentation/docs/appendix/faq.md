# Frequently Asked Questions

Common questions about GDELT CLI.

---

## General

### What is GDELT?

GDELT (Global Database of Events, Language, and Tone) is the largest open database of global human society. It monitors news media from nearly every country in 100+ languages, updating every 15 minutes.

### Is GDELT CLI free?

Yes. GDELT CLI is open source (MIT license) and the GDELT Project data is freely available.

### What platforms are supported?

- Linux (x86_64, aarch64)
- macOS (x86_64, Apple Silicon)
- Windows (via WSL)

### What's the difference between API queries and local database?

| Feature | API Queries | Local Database |
|---------|-------------|----------------|
| Data freshness | Real-time | As of last sync |
| Rate limits | Yes | No |
| Query flexibility | Limited | Full SQL |
| Network required | Yes | No |
| Setup | None | Download data |

---

## Installation

### How do I install GDELT CLI?

The quickest way:

```bash
curl -fsSL https://raw.githubusercontent.com/dipankar/gdelt-cli/main/install.sh | bash
```

Or with Cargo:

```bash
cargo install --git https://github.com/dipankar/gdelt-cli
```

### Where is GDELT CLI installed?

By default: `~/.local/bin/gdelt` or `/usr/local/bin/gdelt`

### How do I update GDELT CLI?

Run the install script again, or:

```bash
cargo install --git https://github.com/dipankar/gdelt-cli --force
```

### How do I uninstall?

```bash
curl -fsSL https://raw.githubusercontent.com/dipankar/gdelt-cli/main/uninstall.sh | bash
```

---

## Data & Storage

### Where is data stored?

| Type | Location |
|------|----------|
| Config | `~/.config/gdelt/` |
| Database | `~/.local/share/gdelt/` |
| Cache | `~/.cache/gdelt/` |

### How much disk space does GDELT need?

| Data Range | Approximate Size |
|------------|------------------|
| 1 day | ~500 MB |
| 1 week | ~3-4 GB |
| 1 month | ~15-20 GB |
| 1 year | ~200+ GB |

### Can I change the data location?

Yes, set in config:

```toml
[database]
path = "/custom/path/gdelt.duckdb"
```

### How do I clear the cache?

```bash
rm -rf ~/.cache/gdelt/
```

### How do I delete all local data?

```bash
rm -rf ~/.local/share/gdelt/
rm -rf ~/.cache/gdelt/
```

---

## API Usage

### What are the API rate limits?

GDELT doesn't publish official rate limits, but GDELT CLI defaults to 5 requests/second. If rate limited (exit code 5), wait and retry.

### Can I use GDELT CLI without internet?

Yes, if you have downloaded local data:

```bash
# Download data first
gdelt data sync

# Query locally (no network needed)
gdelt events query --country US
```

### Why am I getting empty results?

Common causes:

1. **Too narrow filters** — Broaden your search
2. **Wrong timespan** — Try a longer period
3. **Invalid codes** — Check country/language codes
4. **Cache returning old data** — Try `--no-cache`

### How do I search with Boolean operators?

```bash
# OR
gdelt doc search "bitcoin OR ethereum"

# NOT
gdelt doc search "climate NOT politics"

# Grouping
gdelt doc search "(AI OR ML) AND healthcare"
```

---

## MCP Integration

### What is MCP?

Model Context Protocol — a standard for connecting AI assistants to external tools. When GDELT runs as an MCP server, AI assistants can use GDELT data.

### How do I set up Claude Desktop?

1. Install GDELT CLI
2. Add to `~/.config/claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "gdelt": {
      "command": "/path/to/gdelt",
      "args": ["serve"]
    }
  }
}
```

3. Restart Claude Desktop

### Can I use GDELT with other AI assistants?

Yes, any MCP-compatible client can connect to `gdelt serve`.

### Why isn't Claude seeing GDELT tools?

1. Check the binary path in config
2. Verify `gdelt serve` works manually
3. Restart Claude Desktop completely
4. Check Claude Desktop logs

---

## Local Database

### What database does GDELT use?

- **DuckDB** for analytics (events, GKG, mentions)
- **SQLite** for caching

### Can I run custom SQL queries?

Yes:

```bash
gdelt db query "SELECT COUNT(*) FROM events WHERE quad_class = 4"
```

### Can I export data?

Yes, to Parquet, CSV, or JSON:

```bash
gdelt db export events --format parquet --output events.parquet
gdelt db export events --format csv --output events.csv
```

### How do I optimize the database?

```bash
gdelt db vacuum --analyze
```

---

## Troubleshooting

### Command not found after installation

Add to PATH:

```bash
export PATH="$PATH:$HOME/.local/bin"
```

### Network errors

1. Check internet connection
2. Check if behind proxy (set `network.proxy` in config)
3. Increase timeout: `--timeout 60`
4. Check GDELT API status

### Database errors

1. Check disk space: `df -h ~/.local/share/gdelt/`
2. Check permissions
3. Try vacuum: `gdelt db vacuum`
4. Rebuild: Delete and re-download

### Rate limiting (exit code 5)

1. Wait 60 seconds
2. Enable caching
3. Reduce request frequency
4. Use local database for repeated queries

---

## Performance

### How can I speed up queries?

1. **Use local database** — No network latency
2. **Enable caching** — Avoid redundant API calls
3. **Use filters** — Reduce data volume
4. **Export to Parquet** — Efficient for analytics

### How much memory does GDELT use?

Configurable in config:

```toml
[database]
memory_limit = "2GB"
```

### Can I run queries in parallel?

For API queries, respect rate limits. For local queries, DuckDB handles parallelization automatically.

---

## Contributing

### How do I report a bug?

Open an issue: [github.com/dipankar/gdelt-cli/issues](https://github.com/dipankar/gdelt-cli/issues)

### How do I request a feature?

Open an issue with the "feature request" label.

### How do I contribute code?

1. Fork the repository
2. Create a branch
3. Make changes
4. Run tests: `cargo test`
5. Submit a pull request

---

## See Also

- [Troubleshooting](troubleshooting.md) — Detailed error resolution
- [Installation](../getting-started/installation.md) — Setup guide
- [Configuration](../getting-started/configuration.md) — Config reference
