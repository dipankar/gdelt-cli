# daemon

Manage the GDELT background daemon.

## Synopsis

```
gdelt daemon <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `start` | Start the daemon |
| `stop` | Stop the daemon |
| `restart` | Restart the daemon |
| `status` | Show daemon status |
| `logs` | View daemon logs |
| `install` | Install as system service |
| `uninstall` | Uninstall system service |
| `run` | Run in foreground |

---

## daemon start

Start the background daemon.

### Synopsis

```
gdelt daemon start [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--mcp` | Enable MCP server | `true` |
| `--sync` | Enable background sync | `false` |
| `--port <PORT>` | HTTP port (if using HTTP MCP) | `8080` |

### Examples

```bash
# Basic start
gdelt daemon start

# With sync enabled
gdelt daemon start --sync

# With MCP and sync
gdelt daemon start --mcp --sync

# Custom port
gdelt daemon start --mcp --port 3000
```

---

## daemon stop

Stop the running daemon.

### Synopsis

```
gdelt daemon stop
```

### Examples

```bash
gdelt daemon stop
```

---

## daemon restart

Restart the daemon.

### Synopsis

```
gdelt daemon restart
```

### Examples

```bash
gdelt daemon restart
```

---

## daemon status

Show daemon status.

### Synopsis

```
gdelt daemon status
```

### Output Example

```
Daemon Status: Running
  PID: 12345
  Uptime: 2h 15m
  MCP Server: Active (stdio)
  Sync: Enabled
  Last Sync: 2024-06-30 15:30:00 UTC
```

---

## daemon logs

View daemon logs.

### Synopsis

```
gdelt daemon logs [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-n, --tail <N>` | Number of lines | `50` |
| `-f, --follow` | Follow log output | `false` |

### Examples

```bash
# Last 50 lines
gdelt daemon logs

# Last 100 lines
gdelt daemon logs --tail 100

# Follow in real-time
gdelt daemon logs --follow
```

---

## daemon install

Install as system service.

### Synopsis

```
gdelt daemon install [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--service-type <TYPE>` | Service manager type | auto-detect |

### Service Types

| Type | Platform | Description |
|------|----------|-------------|
| `systemd` | Linux | systemd unit file |
| `launchd` | macOS | launchd plist |

### Examples

```bash
# Auto-detect (recommended)
gdelt daemon install

# Explicit type
gdelt daemon install --systemd
gdelt daemon install --launchd
```

### Post-Installation

#### Linux (systemd)

```bash
# Enable start on boot
systemctl --user enable gdelt

# Start now
systemctl --user start gdelt

# Check status
systemctl --user status gdelt
```

#### macOS (launchd)

```bash
# Load and start
launchctl load ~/Library/LaunchAgents/com.gdelt.cli.plist

# Start
launchctl start com.gdelt.cli
```

---

## daemon uninstall

Uninstall system service.

### Synopsis

```
gdelt daemon uninstall
```

### Examples

```bash
gdelt daemon uninstall
```

---

## daemon run

Run daemon in foreground (for debugging).

### Synopsis

```
gdelt daemon run [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--mcp` | Enable MCP server | `true` |
| `--sync` | Enable background sync | `false` |

### Examples

```bash
# Run in foreground
gdelt daemon run --mcp --sync
```

---

## Configuration

Configure daemon in `~/.config/gdelt/config.toml`:

```toml
[daemon]
pid_file = "~/.local/share/gdelt/gdelt.pid"
log_file = "~/.local/share/gdelt/daemon.log"

[daemon.mcp]
enabled = true
transport = "stdio"
port = 8080

[daemon.sync]
enabled = true
interval_minutes = 15
sync_events = true
sync_gkg = true
sync_mentions = false
```

---

## See Also

- [Background Daemon Guide](../../integrations/daemon.md)
- [MCP Server](../../integrations/mcp-server.md)
