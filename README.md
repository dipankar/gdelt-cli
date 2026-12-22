# gdelt-cli

A command-line interface to the GDELT Project's news, geographic and TV APIs, with a local DuckDB store for offline analysis, built for AI agents and scripts.

Unofficial. Not affiliated with or endorsed by the GDELT Project.

[![crates.io](https://img.shields.io/crates/v/gdelt.svg)](https://crates.io/crates/gdelt)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Why

The [GDELT Project](https://www.gdeltproject.org/) monitors news media worldwide in 100+ languages and publishes updates every 15 minutes. Using it directly means hand-built API URLs and bulk-file wrangling. `gdelt` wraps that:

- **Agent-friendly output**: JSON, JSONL, CSV, Markdown or table output; JSON help (`--help-json`); documented exit codes.
- **API commands**: `doc` (articles), `geo` (geographic), `tv` and `tvai` (television news).
- **Local analytics**: `data` downloads event and GKG files into DuckDB; `events`, `gkg`, `analytics` and `db` query them without API limits.
- **Response cache**: a SQLite cache avoids repeating identical API calls.
- **MCP server** (optional `mcp` feature): exposes search and query tools to MCP clients such as Claude Desktop.

## Install

```bash
# From crates.io (the crate is named `gdelt`)
cargo install gdelt

# With the MCP server
cargo install gdelt --features mcp

# Latest from GitHub
cargo install --git https://github.com/dipankar/gdelt-cli
```

Install script (downloads a release binary when one exists for your platform, otherwise builds from source; v0.1.0 ships a Linux x86_64 binary only):

```bash
curl -fsSL https://raw.githubusercontent.com/dipankar/gdelt-cli/main/install.sh | bash
```

Build from source:

```bash
git clone https://github.com/dipankar/gdelt-cli
cd gdelt-cli
cargo build --release            # add --features mcp for the MCP server
# binary: target/release/gdelt
```

## Quick start

```bash
# Search recent news
gdelt doc search "climate change" --max-records 10

# Geographic data for events
gdelt geo search "protests" --timespan 7d

# Download the last 7 days of data, then query it locally
gdelt data sync --days 7
gdelt events query --country US --limit 20

# Machine-readable help
gdelt --help-json
```

## Usage

### Output formats

```bash
gdelt doc search "elections" -o json    # default when piped
gdelt doc search "elections" -o jsonl   # streaming
gdelt doc search "elections" -o csv
gdelt doc search "elections" -o table   # default in a terminal
```

### Schema introspection

```bash
gdelt schema command doc.search   # schema for one command
gdelt schema tools                # tool list in MCP format
```

### Exit codes

Exit codes are grouped by cause: `0` success, `1`-`5` general, usage, not-found, validation and permission errors, `10`-`13` network, timeout, rate-limit and API errors, `20`-`21` cache, `30`-`31` config, `40` database, `60`-`61` download and import. `100` partial success (some downloads failed). Run `gdelt schema codes` for the full list, or see the [exit code reference](documentation/docs/reference/exit-codes.md).

In JSON mode, errors are a single JSON object on stderr: `{"error": {"code", "exit_code", "message", "hint", "retryable"}}`. Rate limits (429), 5xx responses, timeouts and connection errors are retried with backoff (`--retries`, `--wait-on-rate-limit`).

### API commands

```bash
gdelt doc search "AI" --timespan 7d --country US --lang english --max-records 100
gdelt doc timeline "bitcoin" --mode tone --timespan 30d
gdelt doc wordcloud "cryptocurrency" --timespan 24h
gdelt tv search "president" --timespan 24h
```

### Local data and analytics

```bash
gdelt data download events --start 2024-01-01 --end 2024-01-31
gdelt events query --actor USA --event-code 14* --limit 100
gdelt gkg query --theme POLITICS
gdelt analytics trends "Ukraine" --timespan 90d --granularity day
gdelt db query "SELECT COUNT(*) FROM events WHERE quad_class = 4"
gdelt events codes describe 14    # CAMEO event code lookup
```

### MCP server

Requires a build with `--features mcp`.

```bash
gdelt serve                          # stdio (default)
gdelt serve --transport http --port 8080
```

Tools: `gdelt_doc_search`, `gdelt_events_query`, `gdelt_gkg_query`, `gdelt_analytics_trends`, `gdelt_analytics_sentiment`, `gdelt_geo_search`, `gdelt_tv_search`.

Claude Desktop config:

```json
{
  "mcpServers": {
    "gdelt": { "command": "gdelt", "args": ["serve"] }
  }
}
```

### Background daemon

```bash
gdelt daemon start --sync --mcp
gdelt daemon status
gdelt daemon install --service-type systemd   # or launchd on macOS
```

### Country briefings

`gdelt-briefing.sh <country> [capital]` drives Claude Code (with the bundled `/briefing` skill) over GDELT data to write a country briefing to `briefings/<country>/`. Requires the `claude` CLI.

### Configuration and storage

| Path | Contents |
|------|----------|
| `~/.config/gdelt/config.toml` | Configuration |
| `~/.local/share/gdelt/` | DuckDB database, downloaded files |
| `~/.cache/gdelt/` | API response cache (SQLite) |

Set `GDELT_CONFIG` (or `--config`) to use a different config file.

## Documentation

Full documentation (command reference, guides, CAMEO codes, configuration options) is in [`documentation/docs/`](documentation/docs/). Preview it locally with `mkdocs serve` from the `documentation/` directory.

## Releasing

1. Move the `[Unreleased]` entries in `CHANGELOG.md` into a new `## [X.Y.Z] - YYYY-MM-DD` section, and update `documentation/docs/appendix/changelog.md` to match.
2. Tag the release and push the tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. The release workflow builds the binaries and creates a draft GitHub Release whose notes include that CHANGELOG section; review and publish the draft. If the section is missing, the release job fails.

## License

MIT. See [LICENSE](LICENSE).
