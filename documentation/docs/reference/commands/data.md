# data

Download and manage GDELT data files.

## Synopsis

```
gdelt data <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `download` | Download historical data |
| `sync` | Sync to latest data |
| `status` | Show download status |
| `list` | List available date ranges |
| `delete` | Delete local data |

---

## data download

Download historical GDELT data.

### Subcommands

| Command | Description |
|---------|-------------|
| `events` | Download events data |
| `gkg` | Download GKG data |
| `mentions` | Download mentions data |

### data download events

```
gdelt data download events [OPTIONS]
```

#### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--start <DATE>` | Start date (YYYY-MM-DD) | - |
| `--end <DATE>` | End date (YYYY-MM-DD) | - |
| `--all` | Download all available data | `false` |
| `--parallel <N>` | Parallel downloads | `4` |

#### Examples

```bash
# Download date range
gdelt data download events --start 2024-01-01 --end 2024-01-31

# With parallelism
gdelt data download events --start 2024-01-01 --end 2024-01-31 --parallel 8
```

### data download gkg

```
gdelt data download gkg [OPTIONS]
```

#### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--start <DATE>` | Start date | - |
| `--end <DATE>` | End date | - |
| `--version <N>` | GKG version (1 or 2) | `2` |
| `--parallel <N>` | Parallel downloads | `4` |

#### Examples

```bash
gdelt data download gkg --start 2024-01-01 --end 2024-01-31
```

### data download mentions

```
gdelt data download mentions [OPTIONS]
```

#### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--start <DATE>` | Start date | - |
| `--end <DATE>` | End date | - |
| `--parallel <N>` | Parallel downloads | `4` |

#### Examples

```bash
gdelt data download mentions --start 2024-01-01 --end 2024-01-31
```

---

## data sync

Sync to latest available data.

### Synopsis

```
gdelt data sync [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --data-type <TYPE>` | Data type to sync | `all` |

### Data Types

| Type | Description |
|------|-------------|
| `all` | All data types |
| `events` | Events only |
| `gkg` | GKG only |
| `mentions` | Mentions only |

### Examples

```bash
# Sync all
gdelt data sync

# Sync only events
gdelt data sync --data-type events
```

---

## data status

Show download and sync status.

### Synopsis

```
gdelt data status [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--detailed` | Show detailed status | `false` |

### Examples

```bash
gdelt data status
gdelt data status --detailed
```

### Output

```
Data Status:
  Events:   2024-01-01 to 2024-06-30 (12,500 files)
  GKG:      2024-01-01 to 2024-06-30 (12,500 files)
  Mentions: Not downloaded

Last Sync: 2024-06-30 15:30:00 UTC
```

---

## data list

List available date ranges.

### Synopsis

```
gdelt data list [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --data-type <TYPE>` | Data type to list | `all` |

### Examples

```bash
# List all available data
gdelt data list

# List events only
gdelt data list --data-type events
```

---

## data delete

Delete local data.

### Synopsis

```
gdelt data delete --data-type <TYPE> [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --data-type <TYPE>` | Data type (required) | - |
| `--start <DATE>` | Start date | - |
| `--end <DATE>` | End date | - |
| `--all` | Delete all data of this type | `false` |

### Examples

```bash
# Delete specific date range
gdelt data delete --data-type events --start 2024-01-01 --end 2024-01-31

# Delete all events
gdelt data delete --data-type events --all
```

---

## Storage Information

| Data Type | Approximate Size |
|-----------|------------------|
| Events (1 day) | ~50-100 MB |
| GKG (1 day) | ~200-400 MB |
| Mentions (1 day) | ~100-200 MB |
| Events (1 month) | ~2-4 GB |

---

## See Also

- [Local Database Guide](../../guides/local-database.md)
- [db command](db.md)
