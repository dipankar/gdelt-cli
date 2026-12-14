# Changelog

All notable changes to GDELT CLI will be documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/).

---

## [Unreleased]

## [0.1.1]

### Fixed
- `--retries`, `--wait-on-rate-limit` and `--max-rate-limit-wait` were parsed but ignored; they now configure the HTTP client
- `doc search --lang/--country/--domain/--theme/--tone-min/--tone-max` were sent as URL parameters that GDELT ignores; they are now DOC 2.0 query operators (`sourcelang:`, `sourcecountry:`, `domain:`, `theme:`, `tone>`, `tone<`)
- `doc search --start/--end` now take precedence over `--timespan`, as documented
- `doc timeline --smooth` now sends GDELT's `timelinesmooth` parameter
- `doc timeline` now parses GDELT's `{"series", "data": [...]}` timeline shape (output stays a flat list of `{date, value, series}`)
- Log output went to stdout and could corrupt JSON results; logs now go to stderr
- A panic when truncating long non-ASCII API error text
- `data download --start/--end` silently ignored malformed dates; they are now a validation error (exit 4)
- `data download`/`data sync` exited 0 when files failed; they now exit 100 (some failed) or 60 (all failed) and list the failures under `errors`

### Changed
- HTTP retries now cover 429 (honouring `Retry-After`), 500/502/503/504, connection errors, timeouts and truncated bodies, with exponential backoff and jitter; GDELT's plain-text "Please limit requests" reply is treated as a rate limit
- In JSON mode, errors (including usage errors) are printed as one JSON object on stderr
- Request timeouts exit 11 (`TIMEOUT`) instead of 10, and HTTP 404 exits 3 (`NOT_FOUND`) instead of 13

### Added
- Article enrichment system with GKG metadata lookup
- `--enrich` flag for `doc search` — adds themes, persons, organizations, tone
- `--fetch-text` flag — fetches full article text content
- `--fetch-concurrency` flag — controls parallel text fetching
- New `enrich` command for standalone URL enrichment
- Article content caching for faster repeated lookups
- Initial public release
- DOC 2.0 API client for news article search
- GEO 2.0 API client for geographic queries
- TV 2.0 API client for television news
- TV AI API for AI-enhanced TV analysis
- Local DuckDB database for offline analytics
- SQLite caching for API responses
- MCP server for AI assistant integration
- Background daemon with auto-sync
- Multiple output formats (JSON, JSONL, CSV, Table, Markdown)
- Machine-readable help (`--help-json`)
- Structured exit codes for automation
- Configuration via TOML file
- Profile support for different use cases
- CAMEO event code reference
- Shell completions (Bash, Zsh, Fish, PowerShell)
- Install/uninstall scripts

### Security
- SQL injection prevention in database queries
- Input validation for all parameters
- Read-only MCP server

---

## Version History

### v0.1.0 — Initial Release

**Features:**
- Core API clients (DOC, GEO, TV)
- Local database support
- MCP server
- CLI with structured output

**Commands:**
- `doc` — News article search
- `geo` — Geographic queries
- `tv` — Television news
- `events` — Local events database
- `gkg` — Global Knowledge Graph
- `analytics` — Trend and sentiment analysis
- `enrich` — Article URL enrichment
- `data` — Download and sync
- `db` — Database management
- `daemon` — Background service
- `serve` — MCP server
- `config` — Configuration management
- `schema` — Schema introspection
- `completions` — Shell completions

---

## Upcoming Features

Planned for future releases:

- [ ] Additional output formats
- [ ] Enhanced analytics
- [ ] More MCP tools
- [ ] Web dashboard
- [ ] Docker image
- [ ] Homebrew formula
- [ ] Additional platform binaries

---

## Contributing

See the [GitHub repository](https://github.com/dipankar/gdelt-cli) for:
- How to contribute
- Development setup
- Issue tracker

---

## Links

- [GitHub Releases](https://github.com/dipankar/gdelt-cli/releases)
- [Issue Tracker](https://github.com/dipankar/gdelt-cli/issues)
