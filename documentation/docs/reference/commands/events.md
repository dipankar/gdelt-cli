# events

Query the local GDELT events database.

## Synopsis

```
gdelt events <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `query` | Query events with filters |
| `lookup` | Look up event by ID |
| `actors` | Query by actor |
| `countries` | Query by country |
| `codes` | CAMEO code reference |

---

## events query

Query events with filters.

### Synopsis

```
gdelt events query [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-a, --actor <CODE>` | Filter by actor code | - |
| `-e, --event-code <CODE>` | Filter by event code | - |
| `--quad-class <N>` | Filter by quad class (1-4) | - |
| `-c, --country <CODE>` | Filter by country | - |
| `--start <DATE>` | Start date (YYYY-MM-DD) | - |
| `--end <DATE>` | End date (YYYY-MM-DD) | - |
| `--goldstein-min <SCORE>` | Minimum Goldstein scale | - |
| `--goldstein-max <SCORE>` | Maximum Goldstein scale | - |
| `-n, --limit <COUNT>` | Maximum results | `100` |
| `--offset <N>` | Offset for pagination | `0` |

### Quad Classes

| Class | Meaning |
|-------|---------|
| 1 | Verbal cooperation |
| 2 | Material cooperation |
| 3 | Verbal conflict |
| 4 | Material conflict |

### Examples

```bash
# Basic query
gdelt events query --limit 50

# Filter by actor
gdelt events query --actor USA --limit 100

# Filter by event type (protests)
gdelt events query --event-code "14*" --limit 100

# Conflict events
gdelt events query --quad-class 4 --goldstein-max -5

# Date range
gdelt events query --start 2024-01-01 --end 2024-01-31

# Combined filters
gdelt events query \
  --actor USA \
  --country RU \
  --event-code "14*" \
  --limit 500
```

---

## events lookup

Look up a specific event by ID.

### Synopsis

```
gdelt events lookup <EVENT_ID>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `EVENT_ID` | Global event ID (required) |

### Examples

```bash
gdelt events lookup 1234567890
```

---

## events actors

Query events by actor.

### Synopsis

```
gdelt events actors [ACTOR] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `ACTOR` | Actor code pattern (optional) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--stats` | Include statistics | `false` |
| `-n, --limit <COUNT>` | Limit results | `50` |

### Examples

```bash
# List active actors
gdelt events actors --stats --limit 50

# Search specific actor
gdelt events actors USA --stats

# Pattern match
gdelt events actors "US*" --stats
```

---

## events countries

Query events by country.

### Synopsis

```
gdelt events countries [COUNTRY] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `COUNTRY` | Country code (optional) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--start <DATE>` | Start date | - |
| `--end <DATE>` | End date | - |

### Examples

```bash
# List all countries
gdelt events countries

# Specific country
gdelt events countries US

# With date range
gdelt events countries US --start 2024-01-01 --end 2024-06-30
```

---

## events codes

CAMEO event code reference.

### Subcommands

| Command | Description |
|---------|-------------|
| `list` | List codes |
| `search` | Search codes |
| `describe` | Describe a code |

### events codes list

```
gdelt events codes list [OPTIONS]
  -t, --code-type <TYPE>   Code type (event, actor, country, ethnic, religion)
```

### events codes search

```
gdelt events codes search <PATTERN>
```

### events codes describe

```
gdelt events codes describe <CODE>
```

### Examples

```bash
# List event codes
gdelt events codes list --code-type event

# Search for protest codes
gdelt events codes search "protest"

# Describe specific code
gdelt events codes describe 14
```

---

## See Also

- [Local Database Guide](../../guides/local-database.md)
- [CAMEO Codes Reference](../cameo-codes.md)
