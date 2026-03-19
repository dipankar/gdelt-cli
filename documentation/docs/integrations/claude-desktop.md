# Claude Desktop Integration

Set up GDELT CLI as an MCP server for Claude Desktop, enabling Claude to search and analyze global news data.

## Prerequisites

- GDELT CLI installed and working
- Claude Desktop application installed
- Basic familiarity with JSON configuration

---

## Quick Setup

### Step 1: Verify GDELT CLI

Make sure GDELT CLI is installed and accessible:

```bash
gdelt --version
```

### Step 2: Find the Binary Path

```bash
which gdelt
# Example output: /home/user/.local/bin/gdelt
```

### Step 3: Configure Claude Desktop

Edit Claude Desktop's configuration file:

=== "macOS"

    ```bash
    # Open config file
    open ~/Library/Application\ Support/Claude/claude_desktop_config.json
    ```

=== "Linux"

    ```bash
    # Open config file
    nano ~/.config/claude/claude_desktop_config.json
    ```

=== "Windows"

    ```powershell
    # Open config file
    notepad %APPDATA%\Claude\claude_desktop_config.json
    ```

### Step 4: Add GDELT Configuration

Add the GDELT server to your configuration:

```json
{
  "mcpServers": {
    "gdelt": {
      "command": "/home/user/.local/bin/gdelt",
      "args": ["serve"]
    }
  }
}
```

!!! important
    Replace `/home/user/.local/bin/gdelt` with the actual path from Step 2.

### Step 5: Restart Claude Desktop

Close and reopen Claude Desktop for changes to take effect.

---

## Full Configuration Example

```json
{
  "mcpServers": {
    "gdelt": {
      "command": "/home/user/.local/bin/gdelt",
      "args": ["serve"],
      "env": {
        "GDELT_QUIET": "1"
      }
    }
  }
}
```

### Configuration Options

| Field | Description |
|-------|-------------|
| `command` | Path to the gdelt binary |
| `args` | Arguments to pass (usually just `["serve"]`) |
| `env` | Environment variables |

### With Custom Config

```json
{
  "mcpServers": {
    "gdelt": {
      "command": "/home/user/.local/bin/gdelt",
      "args": ["serve", "--config", "/home/user/gdelt-mcp.toml"]
    }
  }
}
```

---

## Verifying the Integration

### Check Server Status

In Claude Desktop, the GDELT server should appear in the MCP servers list. Look for a green status indicator.

### Test with a Query

Ask Claude:

> "Use GDELT to search for recent news about artificial intelligence"

Claude should:
1. Recognize the request requires GDELT
2. Call the `gdelt_doc_search` tool
3. Present the results

---

## Example Prompts

Once configured, you can ask Claude things like:

### News Search
> "Search GDELT for news about climate change in the last week"

### Geographic Data
> "Find news about protests with location data from the past 24 hours"

### Trend Analysis
> "Analyze the trend for 'bitcoin' over the last 30 days using GDELT"

### Sentiment Analysis
> "What's the sentiment around Tesla in recent news?"

### Event Queries
> "Query GDELT events involving the US and China from January 2024"

### TV Coverage
> "Search TV news coverage for mentions of the election"

---

## Troubleshooting

### Server Not Starting

1. **Check the path**

   ```bash
   # Verify binary exists
   ls -la /home/user/.local/bin/gdelt
   ```

2. **Check permissions**

   ```bash
   # Make sure it's executable
   chmod +x /home/user/.local/bin/gdelt
   ```

3. **Test manually**

   ```bash
   # Run the server directly
   gdelt serve
   # Should start without errors
   ```

### Server Crashes

Check Claude Desktop logs for error messages:

=== "macOS"

    ```bash
    cat ~/Library/Logs/Claude/mcp*.log
    ```

=== "Linux"

    ```bash
    cat ~/.local/share/claude/logs/mcp*.log
    ```

### Connection Refused

The MCP server uses stdio transport by default, which should work automatically. If there are connection issues:

1. Ensure no other process is interfering
2. Try restarting Claude Desktop
3. Check if GDELT CLI runs correctly standalone

### Tool Not Found

If Claude doesn't recognize GDELT tools:

1. Verify the config file is valid JSON
2. Make sure `"serve"` is in the args
3. Restart Claude Desktop completely

### Empty Results

If searches return no results:

- Check your internet connection
- Try a broader search query
- Verify GDELT's APIs are accessible

---

## Advanced Configuration

### With Background Data Sync

Keep local data updated:

```json
{
  "mcpServers": {
    "gdelt": {
      "command": "/home/user/.local/bin/gdelt",
      "args": ["serve"],
      "env": {
        "GDELT_SYNC": "1"
      }
    }
  }
}
```

### Multiple Profiles

```json
{
  "mcpServers": {
    "gdelt-research": {
      "command": "/home/user/.local/bin/gdelt",
      "args": ["serve", "--profile", "research"]
    },
    "gdelt-quick": {
      "command": "/home/user/.local/bin/gdelt",
      "args": ["serve", "--profile", "fast"]
    }
  }
}
```

---

## Best Practices

1. **Use quiet mode** — Set `GDELT_QUIET=1` to reduce noise in logs

2. **Enable caching** — Reduces API calls for repeated queries

3. **Sync local data** — For faster historical queries, run `gdelt data sync` periodically

4. **Be specific** — More specific prompts yield better results

5. **Check rate limits** — Don't overwhelm the GDELT API

---

## Next Steps

- [MCP Server](mcp-server.md) — Learn about available tools
- [Background Daemon](daemon.md) — Run as a system service
- [Configuration](../getting-started/configuration.md) — Customize GDELT CLI
