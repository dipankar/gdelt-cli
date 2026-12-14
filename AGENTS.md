# AGENTS.md

Guidance for coding agents (and people) working in this repository. See also the shared [CONTRIBUTING.md](https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md).

gdelt-cli (crate `gdelt`, binary `gdelt`) is an unofficial Rust CLI for the GDELT DOC, GEO and TV APIs. It has a local DuckDB store for downloaded event/GKG/mention files, analytics, a SQLite response cache, a background sync daemon and an optional MCP server.

## Commands

There is no CI workflow for pushes or pull requests yet (see #6); `.github/workflows/release.yml` only builds release binaries (with `--features full`) for `v*` tags. Run these before opening a PR:

```sh
cargo build                       # first build compiles bundled DuckDB and SQLite; it takes a while
cargo build --features full       # includes the MCP server (feature `mcp`)
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test                        # unit tests + tests/*.rs (wiremock and fixtures, no network)
```

## Layout

- `src/main.rs`: entry point, error reporting, `--help-json`.
- `src/cli/args.rs`: clap definitions and `GlobalArgs` (output format, `--timeout`, `--retries`, `--dry-run`, ...).
- `src/cli/handlers/`: one module per command group (`doc`, `geo`, `tv`, `data`, `db`, `events`, `gkg`, `analytics`, `enrich`, `daemon`, `serve`, `config`, `schema`, `skill`).
- `src/cli/output/`: JSON, JSONL, CSV, table and Markdown writers (`OutputWriter`).
- `src/api/`: HTTP client with retries (`client.rs`) and the DOC/GEO/TV endpoints.
- `src/data/`: master file list, downloader and importer for GDELT data files.
- `src/db/`: DuckDB store (`duckdb.rs`) and SQLite cache (`cache.rs`).
- `src/analytics/`, `src/enrich/`, `src/daemon/`, `src/mcp/` (feature `mcp`), `src/skill/`, `src/config/`, `src/models/`.
- `src/error/`: `GdeltError`, `exit_codes.rs`, the JSON error envelope.
- `tests/`: `cli_tests.rs` (binary output contract), `http_tests.rs` (wiremock), `db_tests.rs`, `validation_tests.rs`, and `fixtures/`.
- `documentation/`: MkDocs site. `.claude/skills/briefing/`: an example agent skill that uses the CLI.

## Conventions

- Results go to stdout. With `--json`/`--jsonl`, or when stdout isn't a terminal, errors are JSON on stderr: `{"error": {"code", "exit_code", "message", "hint", "retryable", ...}}`. Otherwise errors are plain text (`error:` / `hint:` lines).
- Known deviation from the shared CLI contract: exit codes are gdelt-specific (`src/error/exit_codes.rs`): for example `3` not found, `4` validation, `10` network, `11` timeout, `12` rate limited, `13` API error, `30` config. The shared contract uses `3` auth, `4` not found, `5` rate limited, `6` network. Don't renumber them in passing; this is being decided in https://github.com/dipankar/.github/discussions/3.
- Tests must not call the live GDELT API. Use `wiremock` (see `tests/http_tests.rs`) or the fixtures in `tests/fixtures/`.
- Code behind the `mcp` feature must keep compiling: check with `--features full`.

## What not to touch

- The version in `Cargo.toml`, `release.sh`, `install.sh`/`uninstall.sh` and `.github/workflows/release.yml`: releases are done by the maintainer.
- Exit code numbers and the error JSON field names, until the RFC above is settled.

## Picking work

Open issues labelled [`agent-ready`](https://github.com/dipankar/gdelt-cli/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready) name the files involved and say what "done" means. All work is on the roadmap board: https://github.com/users/dipankar/projects/4. Comment on the issue to claim it before starting.
