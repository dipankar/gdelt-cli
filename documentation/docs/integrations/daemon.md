# Background Daemon

Run GDELT CLI as a background service for automatic data sync and persistent MCP server.

## Overview

The daemon provides:

- **Automatic data sync** — Keep local data up-to-date
- **Persistent MCP server** — Always available for AI assistants
- **System service integration** — Start on boot
- **Log management** — Centralized logging

---

## Quick Start

### Start the Daemon

```bash
# Start with MCP server and sync enabled
gdelt daemon start --mcp --sync
```

### Check Status

```bash
gdelt daemon status
```

### Stop the Daemon

```bash
gdelt daemon stop
```

---

## Daemon Commands

### start

Start the background daemon:

```bash
# Basic start
gdelt daemon start

# With MCP server
gdelt daemon start --mcp

# With automatic sync
gdelt daemon start --sync

# Both MCP and sync
gdelt daemon start --mcp --sync

# Custom port for HTTP MCP
gdelt daemon start --mcp --port 8080
```

### stop

Stop the running daemon:

```bash
gdelt daemon stop
```

### restart

Restart the daemon:

```bash
gdelt daemon restart
```

### status

Check daemon status:

```bash
gdelt daemon status
```

Output includes:
- Running state
- PID (process ID)
- Uptime
- MCP server status
- Sync status
- Last sync time

### logs

View daemon logs:

```bash
# Last 50 lines (default)
gdelt daemon logs

# Custom number of lines
gdelt daemon logs --tail 100

# Follow logs in real-time
gdelt daemon logs --follow
```

---

## Automatic Sync

When sync is enabled, the daemon automatically:

1. Checks for new GDELT data files every 15 minutes
2. Downloads new events, GKG, and mentions data
3. Imports data into the local DuckDB database

### Configure Sync

In `~/.config/gdelt/config.toml`:

```toml
[daemon.sync]
# Sync interval in minutes
interval_minutes = 15

# Data types to sync
sync_events = true
sync_gkg = true
sync_mentions = false

# Parallel downloads
parallel = 4
```

---

## System Service Installation

### Linux (systemd)

Install as a systemd service:

```bash
# Install service
gdelt daemon install --systemd

# The service will be created at:
# /etc/systemd/system/gdelt.service
# or
# ~/.config/systemd/user/gdelt.service
```

Then manage with systemctl:

```bash
# Enable start on boot
systemctl --user enable gdelt

# Start service
systemctl --user start gdelt

# Check status
systemctl --user status gdelt

# View logs
journalctl --user -u gdelt -f
```

### macOS (launchd)

Install as a launchd service:

```bash
# Install service
gdelt daemon install --launchd

# The plist will be created at:
# ~/Library/LaunchAgents/com.gdelt.cli.plist
```

Then manage with launchctl:

```bash
# Load service
launchctl load ~/Library/LaunchAgents/com.gdelt.cli.plist

# Start service
launchctl start com.gdelt.cli

# Check status
launchctl list | grep gdelt
```

### Uninstall Service

```bash
# Remove system service
gdelt daemon uninstall
```

---

## Configuration

### Daemon Settings

Add to `~/.config/gdelt/config.toml`:

```toml
[daemon]
# PID file location
pid_file = "~/.local/share/gdelt/gdelt.pid"

# Log file location
log_file = "~/.local/share/gdelt/daemon.log"

# MCP server settings
[daemon.mcp]
enabled = true
transport = "stdio"
port = 8080

# Sync settings
[daemon.sync]
enabled = true
interval_minutes = 15
sync_events = true
sync_gkg = true
sync_mentions = false
parallel = 4

# Retention settings
[daemon.retention]
# Keep data for 30 days
max_age_days = 30
# Auto-prune old data
auto_prune = true
```

### Environment Variables

```bash
export GDELT_DAEMON_MCP=1
export GDELT_DAEMON_SYNC=1
export GDELT_DAEMON_PORT=8080
```

---

## Log Management

### Log Location

Default: `~/.local/share/gdelt/daemon.log`

### Log Rotation

The daemon automatically rotates logs when they exceed 10 MB.

### Log Levels

Set via config or environment:

```bash
# Debug logging
GDELT_DEBUG=1 gdelt daemon start

# Trace logging
GDELT_TRACE=1 gdelt daemon start
```

---

## Running in Foreground

For debugging, run the daemon in foreground:

```bash
gdelt daemon run --mcp --sync
```

This runs the daemon in the current terminal, showing all output.

---

## Health Checks

### Status Check Script

```bash
#!/bin/bash
status=$(gdelt daemon status --json)
running=$(echo "$status" | jq -r '.running')

if [ "$running" != "true" ]; then
  echo "GDELT daemon is not running, restarting..."
  gdelt daemon start --mcp --sync
fi
```

### With systemd

Systemd automatically restarts the service on failure when configured:

```ini
[Service]
Restart=always
RestartSec=10
```

---

## Integration with Claude Desktop

When running the daemon with `--mcp`, configure Claude Desktop to connect:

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

!!! note
    For Claude Desktop, you typically run `gdelt serve` directly rather than through the daemon, as Claude Desktop manages the process lifecycle.

---

## Troubleshooting

### Daemon Won't Start

1. **Check existing process**

   ```bash
   gdelt daemon status
   pgrep -f "gdelt daemon"
   ```

2. **Check PID file**

   ```bash
   cat ~/.local/share/gdelt/gdelt.pid
   # If stale, remove it
   rm ~/.local/share/gdelt/gdelt.pid
   ```

3. **Check logs**

   ```bash
   gdelt daemon logs --tail 100
   ```

### Sync Not Working

1. **Check network**

   ```bash
   curl -I https://data.gdeltproject.org/
   ```

2. **Check disk space**

   ```bash
   df -h ~/.local/share/gdelt/
   ```

3. **Check permissions**

   ```bash
   ls -la ~/.local/share/gdelt/
   ```

### High Memory Usage

Configure memory limits:

```toml
[database]
memory_limit = "1GB"
```

### Service Fails on Boot

Check systemd/launchd logs:

```bash
# Linux
journalctl --user -u gdelt

# macOS
log show --predicate 'subsystem == "com.gdelt.cli"' --last 1h
```

---

## Best Practices

1. **Use system services** — For production, install as systemd/launchd service

2. **Monitor logs** — Regularly check for errors

3. **Set memory limits** — Prevent runaway memory usage

4. **Enable auto-prune** — Keep disk usage manageable

5. **Test sync manually first** — Run `gdelt data sync` before enabling daemon sync

---

## Next Steps

- [MCP Server](mcp-server.md) — Available tools
- [Claude Desktop](claude-desktop.md) — AI assistant integration
- [Local Database](../guides/local-database.md) — Query synced data
