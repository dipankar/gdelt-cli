# Changelog

All notable changes to GDELT CLI are documented in this file. The same history is kept in the documentation at `documentation/docs/appendix/changelog.md`.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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

## [0.1.0] - 2026-03-20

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

[Unreleased]: https://github.com/dipankar/gdelt-cli/compare/v0.1.0...HEAD
[0.1.1]: https://github.com/dipankar/gdelt-cli/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/dipankar/gdelt-cli/releases/tag/v0.1.0
