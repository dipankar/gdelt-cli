# MCP Server

GDELT CLI can run as a Model Context Protocol (MCP) server, exposing GDELT data as tools for AI assistants.

## What is MCP?

The [Model Context Protocol](https://modelcontextprotocol.io/) is a standard for connecting AI assistants to external tools and data sources. When GDELT CLI runs as an MCP server, AI assistants like Claude can:

- Search news articles
- Query geographic data
- Analyze trends and sentiment
- Access the local events database

---

## Starting the Server

### Basic Usage

```bash
gdelt serve
```

This starts an MCP server using stdio transport (standard input/output), which is the default for Claude Desktop.

### Transport Options

```bash
# stdio transport (default)
gdelt serve --transport stdio

# HTTP transport
gdelt serve --transport http --port 8080

# SSE transport
gdelt serve --transport sse --port 8080
```

### Configuration

```bash
# Custom port
gdelt serve --transport http --port 3000

# Custom host binding
gdelt serve --transport http --host 0.0.0.0 --port 8080
```

---

## Available Tools

When running as an MCP server, GDELT CLI exposes these tools:

### gdelt_doc_search

Search news articles.

**Parameters:**
- `query` (required) — Search query string
- `timespan` — Time span (e.g., "24h", "7d")
- `country` — Filter by source country code
- `language` — Filter by language code
- `max_records` — Maximum results (default: 75)

**Example use by AI:**
> "Search for news about climate change in the last 7 days"

### gdelt_geo_search

Search with geographic context.

**Parameters:**
- `query` (required) — Search query
- `timespan` — Time span (max 7 days)
- `location` — Filter by location name
- `country` — Filter by country code

**Example use by AI:**
> "Find news about protests with location data"

### gdelt_tv_search

Search TV news coverage.

**Parameters:**
- `query` (required) — Search query
- `timespan` — Time span
- `station` — Filter by TV station
- `max_records` — Maximum results

**Example use by AI:**
> "Search TV coverage of the presidential debate"

### gdelt_events_query

Query local events database.

**Parameters:**
- `actor` — Filter by actor code
- `country` — Filter by country
- `event_code` — Filter by CAMEO event code
- `start` — Start date (YYYY-MM-DD)
- `end` — End date (YYYY-MM-DD)
- `limit` — Maximum results

**Example use by AI:**
> "Query events involving China in January 2024"

### gdelt_gkg_query

Query Global Knowledge Graph.

**Parameters:**
- `theme` — Filter by theme
- `person` — Filter by person name
- `org` — Filter by organization
- `start` — Start date
- `end` — End date
- `limit` — Maximum results

**Example use by AI:**
> "Find GKG records mentioning Biden"

### gdelt_analytics_trends

Analyze topic trends.

**Parameters:**
- `topics` (required) — Topics to analyze (array)
- `timespan` — Time span
- `granularity` — hour/day/week/month

**Example use by AI:**
> "Show me the trend for bitcoin over the last 30 days"

### gdelt_analytics_sentiment

Analyze sentiment.

**Parameters:**
- `topic` (required) — Topic to analyze
- `dimension` — time/region/source/entity
- `timespan` — Time span

**Example use by AI:**
> "Analyze sentiment for Tesla stock over time"

---

## Tool Discovery

The MCP server supports standard tool discovery:

```bash
# List available tools (for debugging)
gdelt schema tools
```

AI assistants automatically discover available tools through the MCP protocol.

---

## Server Configuration

### Config File Settings

Add to `~/.config/gdelt/config.toml`:

```toml
[mcp]
# Default transport
transport = "stdio"

# HTTP/SSE settings
port = 8080
host = "127.0.0.1"

# Tool settings
default_max_records = 75
enable_local_queries = true
```

### Environment Variables

```bash
export GDELT_MCP_PORT=8080
export GDELT_MCP_HOST=0.0.0.0
```

---

## Security Considerations

### Local Only (Default)

By default, HTTP transport binds to `127.0.0.1`, accessible only from localhost.

### Network Exposure

If exposing to network:

```bash
# Bind to all interfaces (use with caution)
gdelt serve --transport http --host 0.0.0.0 --port 8080
```

!!! warning
    Only expose the MCP server on trusted networks. There is no built-in authentication.

### Read-Only

The MCP server is read-only — it cannot modify data or execute arbitrary commands.

---

## Debugging

### Test the Server

```bash
# Start server and watch for errors
gdelt serve --transport stdio 2>&1

# Test with manual JSON-RPC
echo '{"jsonrpc":"2.0","method":"tools/list","id":1}' | gdelt serve
```

### Logging

```bash
# Enable debug logging
gdelt serve --debug

# Enable trace logging
gdelt serve --trace
```

### Check Tool Schemas

```bash
gdelt schema tools
```

---

## Example Session

When an AI assistant connects, a typical interaction might be:

1. **AI discovers tools** via `tools/list`
2. **User asks**: "What's the latest news about AI?"
3. **AI calls** `gdelt_doc_search` with `{"query": "artificial intelligence", "timespan": "24h"}`
4. **GDELT returns** search results
5. **AI summarizes** the results for the user

---

## Next Steps

- [Claude Desktop](claude-desktop.md) — Set up GDELT with Claude Desktop
- [Background Daemon](daemon.md) — Run MCP server as a service
- [Automation](../guides/automation.md) — Scripting with GDELT
