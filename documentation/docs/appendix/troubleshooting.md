# Troubleshooting

Solutions for common issues with GDELT CLI.

---

## Installation Issues

### Binary not found after installation

**Symptom**: `command not found: gdelt`

**Solution**: Add the installation directory to your PATH.

```bash
# Find where gdelt is installed
which gdelt || find ~/.local -name gdelt 2>/dev/null

# Add to PATH (add to ~/.bashrc or ~/.zshrc)
export PATH="$PATH:$HOME/.local/bin"

# Reload shell
source ~/.bashrc  # or source ~/.zshrc
```

### Permission denied

**Symptom**: `Permission denied` when running gdelt

**Solution**: Make the binary executable.

```bash
chmod +x ~/.local/bin/gdelt
```

### Build fails with Cargo

**Symptom**: Compilation errors when building from source

**Solutions**:

1. **Update Rust**:
   ```bash
   rustup update stable
   rustc --version  # Should be 1.75+
   ```

2. **Install dependencies** (Linux):
   ```bash
   # Ubuntu/Debian
   sudo apt install build-essential pkg-config libssl-dev

   # Fedora
   sudo dnf install gcc openssl-devel
   ```

3. **Clean and rebuild**:
   ```bash
   cargo clean
   cargo build --release
   ```

---

## Network Issues

### Connection refused / Network error (exit code 10)

**Symptom**: `Network error: connection refused` or timeout

**Solutions**:

1. **Check internet connection**:
   ```bash
   curl -I https://api.gdeltproject.org/
   ```

2. **Check DNS**:
   ```bash
   nslookup api.gdeltproject.org
   ```

3. **Increase timeout**:
   ```bash
   gdelt doc search "topic" --timeout 120
   ```

4. **Configure proxy** (if behind corporate firewall):
   ```toml
   # ~/.config/gdelt/config.toml
   [network]
   proxy = "http://proxy.company.com:8080"
   ```

### Rate limited (exit code 12)

**Symptom**: `Rate limited` error

**Solutions**:

1. **Wait and retry**:
   ```bash
   sleep 60
   gdelt doc search "topic"
   ```

2. **Enable caching** (default is enabled):
   ```toml
   [cache]
   enabled = true
   ```

3. **Use local database** for repeated queries:
   ```bash
   gdelt data sync
   gdelt events query --country US
   ```

4. **Reduce request rate**:
   ```toml
   [network]
   rate_limit_rps = 2.0
   ```

### SSL/TLS errors

**Symptom**: `SSL certificate problem` or `TLS handshake failed`

**Solutions**:

1. **Update CA certificates**:
   ```bash
   # Ubuntu/Debian
   sudo apt update && sudo apt install ca-certificates

   # macOS
   brew update && brew install ca-certificates
   ```

2. **Check system time** (SSL fails if clock is wrong):
   ```bash
   date
   ```

---

## API Issues

### Empty results

**Symptom**: Query returns no results

**Solutions**:

1. **Broaden the search**:
   ```bash
   # Instead of very specific
   gdelt doc search "specific rare term"

   # Try broader
   gdelt doc search "related broader term"
   ```

2. **Extend timespan**:
   ```bash
   gdelt doc search "topic" --timespan 7d
   # instead of --timespan 24h
   ```

3. **Check filters**:
   ```bash
   # Make sure country code is valid
   gdelt doc search "topic" --country US  # not "USA"
   ```

4. **Bypass cache**:
   ```bash
   gdelt doc search "topic" --no-cache
   ```

### Invalid parameters (exit code 2 or 4)

**Symptom**: `Validation error: invalid parameter`

**Solutions**:

1. **Check date format**: Use YYYYMMDD or YYYY-MM-DD
2. **Check country codes**: Use 2-letter FIPS codes (US, GB, DE)
3. **Check language codes**: Use ISO 639-1 (en, es, fr)
4. **Check sort options**: Use valid values (date-desc, tone-asc, etc.)

### API error (exit code 13)

**Symptom**: `API error` response

**Solutions**:

1. **Check GDELT status**: Visit [gdeltproject.org](https://www.gdeltproject.org/)
2. **Simplify query**: Remove filters one by one
3. **Check query syntax**: Ensure proper quoting

---

## Database Issues

### Database error (exit code 40)

**Symptom**: `Database error` when querying

**Solutions**:

1. **Check disk space**:
   ```bash
   df -h ~/.local/share/gdelt/
   ```

2. **Check file permissions**:
   ```bash
   ls -la ~/.local/share/gdelt/
   ```

3. **Repair database**:
   ```bash
   gdelt db vacuum --analyze
   ```

4. **Rebuild database** (last resort):
   ```bash
   rm ~/.local/share/gdelt/gdelt.duckdb
   gdelt data sync
   ```

### Database too large

**Symptom**: Running out of disk space

**Solutions**:

1. **Delete old data**:
   ```bash
   gdelt data delete --data-type events --start 2023-01-01 --end 2023-06-30
   ```

2. **Vacuum to reclaim space**:
   ```bash
   gdelt db vacuum
   ```

3. **Move to larger disk**:
   ```toml
   [database]
   path = "/mnt/large-disk/gdelt.duckdb"
   ```

### Slow queries

**Symptom**: Queries taking too long

**Solutions**:

1. **Add filters**:
   ```bash
   gdelt events query --country US --start 2024-01-01 --limit 100
   ```

2. **Increase memory**:
   ```toml
   [database]
   memory_limit = "4GB"
   ```

3. **Analyze tables**:
   ```bash
   gdelt db vacuum --analyze
   ```

---

## Cache Issues

### Cache error (exit code 20)

**Symptom**: `Cache error` message

**Solutions**:

1. **Clear cache**:
   ```bash
   rm -rf ~/.cache/gdelt/
   ```

2. **Bypass cache**:
   ```bash
   gdelt doc search "topic" --no-cache
   ```

3. **Disable cache temporarily**:
   ```bash
   GDELT_NO_CACHE=1 gdelt doc search "topic"
   ```

### Stale cached data

**Symptom**: Getting old results

**Solutions**:

1. **Bypass cache**:
   ```bash
   gdelt doc search "topic" --no-cache
   ```

2. **Reduce TTL**:
   ```toml
   [cache.ttl]
   doc_search = "15m"
   ```

3. **Clear cache**:
   ```bash
   rm -rf ~/.cache/gdelt/
   ```

---

## MCP / Claude Desktop Issues

### MCP server won't start

**Symptom**: Claude Desktop shows GDELT as disconnected

**Solutions**:

1. **Verify binary path**:
   ```bash
   which gdelt
   # Use this exact path in config
   ```

2. **Test manually**:
   ```bash
   gdelt serve
   # Should start without errors
   ```

3. **Check config JSON**:
   ```json
   {
     "mcpServers": {
       "gdelt": {
         "command": "/full/path/to/gdelt",
         "args": ["serve"]
       }
     }
   }
   ```

4. **Restart Claude Desktop completely**

### Tools not appearing

**Symptom**: Claude doesn't see GDELT tools

**Solutions**:

1. Verify JSON is valid (no trailing commas)
2. Ensure "serve" is in args
3. Check Claude Desktop logs
4. Try `gdelt schema tools` to verify tools exist

---

## Daemon Issues

### Daemon won't start

**Symptom**: `gdelt daemon start` fails

**Solutions**:

1. **Check if already running**:
   ```bash
   gdelt daemon status
   pgrep -f "gdelt daemon"
   ```

2. **Remove stale PID file**:
   ```bash
   rm ~/.local/share/gdelt/gdelt.pid
   ```

3. **Check logs**:
   ```bash
   cat ~/.local/share/gdelt/daemon.log
   ```

### Sync not working

**Symptom**: Data not being updated

**Solutions**:

1. **Check daemon status**:
   ```bash
   gdelt daemon status
   ```

2. **Check network**:
   ```bash
   curl -I https://data.gdeltproject.org/
   ```

3. **Check logs**:
   ```bash
   gdelt daemon logs --tail 100
   ```

---

## Getting Help

### Collect diagnostic information

```bash
# Version
gdelt --version

# Configuration
gdelt config show

# Database stats
gdelt db stats

# Test connectivity
curl -I https://api.gdeltproject.org/

# System info
uname -a
```

### Report an issue

Include:
- GDELT CLI version
- Operating system
- Full error message
- Steps to reproduce
- Relevant config (redact sensitive info)

Open issue at: [github.com/dipankar/gdelt-cli/issues](https://github.com/dipankar/gdelt-cli/issues)

---

## See Also

- [FAQ](faq.md) — Common questions
- [Exit Codes](../reference/exit-codes.md) — Error code reference
- [Configuration](../getting-started/configuration.md) — Config options
