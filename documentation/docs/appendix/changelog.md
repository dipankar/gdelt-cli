# Changelog

All notable changes to GDELT CLI will be documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/).

---

## [Unreleased]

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
