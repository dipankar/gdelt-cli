# GDELT CLI

<div class="hero" markdown>

**The command-line interface for the GDELT Project**

*Built for agents, optimized for automation*

[:octicons-download-16: Install](getting-started/installation.md){ .md-button .md-button--primary }
[:octicons-book-16: Quick Start](getting-started/quickstart.md){ .md-button }

</div>

---

## What is GDELT?

The [GDELT Project](https://www.gdeltproject.org/) monitors news media from nearly every country in 100+ languages, updating every 15 minutes. It tracks events, sentiment, themes, and entities across the world's news.

**GDELT CLI** gives you access to this data from your terminal. It is an unofficial tool, not affiliated with or endorsed by the GDELT Project.

---

## Key Features

<div class="feature-grid" markdown>

<div class="feature-card" markdown>
### :material-robot: Agent-First Design
Structured JSON output, machine-readable help (`--help-json`), predictable exit codes. Perfect for AI agents, scripts, and automation pipelines.
</div>

<div class="feature-card" markdown>
### :material-database: Local Analytics
Download GDELT data and query it locally with DuckDB. No API limits, full SQL access, export to Parquet/CSV.
</div>

<div class="feature-card" markdown>
### :material-cached: Smart Caching
SQLite-backed cache reduces redundant API calls. Configurable TTL per endpoint, automatic cache invalidation.
</div>

<div class="feature-card" markdown>
### :material-connection: MCP Server
Expose GDELT as tools for AI assistants like Claude. Seamless integration with Claude Desktop and other MCP clients.
</div>

</div>

---

## Quick Example

```bash
# Search recent news about climate change
gdelt doc search "climate change" --timespan 7d --country US

# Get geographic event data
gdelt geo search "protests" --timespan 24h

# Download and query local data
gdelt data sync --days 7
gdelt events query --country US --start 2024-01-01

# Run as MCP server for Claude
gdelt serve
```

---

## Installation

=== "One-liner"

    ```bash
    curl -fsSL https://raw.githubusercontent.com/dipankar/gdelt-cli/main/install.sh | bash
    ```

=== "Cargo"

    ```bash
    cargo install gdelt          # from crates.io
    cargo install --git https://github.com/dipankar/gdelt-cli   # latest main
    ```

=== "From Source"

    ```bash
    git clone https://github.com/dipankar/gdelt-cli
    cd gdelt-cli
    cargo build --release
    ```

See the full [Installation Guide](getting-started/installation.md) for details.

---

## Documentation Overview

| Section | Description |
|---------|-------------|
| [Getting Started](getting-started/installation.md) | Installation, first commands, configuration |
| [Guides](guides/searching-news.md) | Task-focused tutorials for common workflows |
| [Integrations](integrations/mcp-server.md) | MCP server, Claude Desktop, background daemon |
| [Reference](reference/commands/doc.md) | Complete command reference with all options |

---

## Data Sources

GDELT CLI provides access to multiple GDELT APIs:

| API | Description | Update Frequency |
|-----|-------------|------------------|
| **DOC 2.0** | Full-text news article search | Real-time |
| **GEO 2.0** | Geographic event mapping | Real-time |
| **TV 2.0** | Television news captions | 15 minutes |
| **Events** | Structured event database | 15 minutes |
| **GKG** | Global Knowledge Graph | 15 minutes |

---

## License

MIT License — [View on GitHub](https://github.com/dipankar/gdelt-cli)

---

## Links

- [:fontawesome-brands-github: GitHub Repository](https://github.com/dipankar/gdelt-cli)
- [:material-bug: Report Issues](https://github.com/dipankar/gdelt-cli/issues)
- [:material-earth: GDELT Project](https://www.gdeltproject.org/)
- [:material-file-document: GDELT Documentation](https://blog.gdeltproject.org/gdelt-2-0-our-global-world-in-realtime/)
