# gkg

Query the local Global Knowledge Graph database.

## Synopsis

```
gdelt gkg <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `query` | Query GKG records |
| `themes` | Query by themes |
| `persons` | Query person mentions |
| `organizations` | Query organization mentions |
| `locations` | Query location mentions |

---

## gkg query

Query GKG records with filters.

### Synopsis

```
gdelt gkg query [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --theme <THEME>` | Filter by theme | - |
| `-p, --person <NAME>` | Filter by person | - |
| `-o, --org <ORG>` | Filter by organization | - |
| `--start <DATE>` | Start date (YYYY-MM-DD) | - |
| `--end <DATE>` | End date (YYYY-MM-DD) | - |
| `-n, --limit <COUNT>` | Maximum results | `100` |

### Examples

```bash
# Basic query
gdelt gkg query --limit 50

# Filter by theme
gdelt gkg query --theme POLITICS --limit 100

# Filter by person
gdelt gkg query --person "Biden" --limit 100

# Filter by organization
gdelt gkg query --org "United Nations" --limit 100

# Combined filters
gdelt gkg query \
  --theme ENV_CLIMATECHANGE \
  --start 2024-01-01 \
  --end 2024-01-31 \
  --limit 200
```

---

## gkg themes

Query by themes.

### Synopsis

```
gdelt gkg themes [PATTERN] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `PATTERN` | Theme pattern to search (optional) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--min-count <N>` | Minimum occurrence count | `10` |
| `--start <DATE>` | Date range start | - |
| `--end <DATE>` | Date range end | - |

### Examples

```bash
# Top themes
gdelt gkg themes --min-count 100

# Search pattern
gdelt gkg themes "CLIMATE" --min-count 50

# With date range
gdelt gkg themes --start 2024-01-01 --end 2024-01-31
```

---

## gkg persons

Query person mentions.

### Synopsis

```
gdelt gkg persons [PATTERN] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `PATTERN` | Person name pattern (optional) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--min-count <N>` | Minimum occurrence count | `5` |
| `-n, --limit <COUNT>` | Limit results | `50` |

### Examples

```bash
# Top persons mentioned
gdelt gkg persons --min-count 50 --limit 100

# Search for specific person
gdelt gkg persons "Biden"

# Pattern search
gdelt gkg persons "Trump"
```

---

## gkg organizations

Query organization mentions.

### Synopsis

```
gdelt gkg organizations [PATTERN] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `PATTERN` | Organization name pattern (optional) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--min-count <N>` | Minimum occurrence count | `5` |
| `-n, --limit <COUNT>` | Limit results | `50` |

### Examples

```bash
# Top organizations
gdelt gkg organizations --min-count 50 --limit 100

# Search specific organization
gdelt gkg organizations "United Nations"

# Pattern search
gdelt gkg organizations "World"
```

---

## gkg locations

Query location mentions.

### Synopsis

```
gdelt gkg locations [PATTERN] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `PATTERN` | Location name pattern (optional) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-c, --country <CODE>` | Filter by country | - |
| `-n, --limit <COUNT>` | Limit results | `50` |

### Examples

```bash
# All locations
gdelt gkg locations --limit 100

# Filter by country
gdelt gkg locations --country US --limit 50

# Search pattern
gdelt gkg locations "New York"
```

---

## See Also

- [Local Database Guide](../../guides/local-database.md)
- [Analytics Guide](../../guides/analytics.md)
