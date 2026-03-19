# geo

Query geographic event data using the GDELT GEO 2.0 API.

## Synopsis

```
gdelt geo <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `search` | Search with geographic context |
| `points` | Get point data for locations |
| `heatmap` | Get heatmap data |
| `aggregate` | Get aggregated counts |

---

## geo search

Search with geographic context.

### Synopsis

```
gdelt geo search <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span (max 7 days) | `24h` |
| `--location <NAME>` | Filter by location name | - |
| `-c, --country <CODE>` | Filter by country code | - |
| `-n, --max-points <COUNT>` | Maximum points | `250` |

### Examples

```bash
gdelt geo search "earthquake" --timespan 7d
gdelt geo search "protests" --location "Paris"
gdelt geo search "elections" --country US
```

---

## geo points

Get point data for mapping.

### Synopsis

```
gdelt geo points <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span (max 7 days) | `24h` |
| `--resolution <LEVEL>` | Geographic resolution | `0` |

### Resolution Levels

| Level | Description |
|-------|-------------|
| `0` | All locations |
| `1` | No country-level points |
| `2` | Cities only |

### Examples

```bash
# All locations
gdelt geo points "climate" --timespan 7d

# Cities only
gdelt geo points "protests" --resolution 2
```

---

## geo heatmap

Get heatmap density data.

### Synopsis

```
gdelt geo heatmap <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span (max 7 days) | `7d` |

### Examples

```bash
gdelt geo heatmap "COVID" --timespan 7d
```

---

## geo aggregate

Get aggregated counts by country or region.

### Synopsis

```
gdelt geo aggregate <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-l, --level <LEVEL>` | Aggregation level | `country` |
| `-t, --timespan <TIMESPAN>` | Time span (max 7 days) | `7d` |

### Aggregation Levels

| Level | Description |
|-------|-------------|
| `country` | Country-level counts |
| `adm1` | Administrative division (state/province) |

### Examples

```bash
# By country
gdelt geo aggregate "technology" --level country

# By administrative region
gdelt geo aggregate "elections" --level adm1 --timespan 7d
```

---

## See Also

- [Geographic Data Guide](../../guides/geographic-data.md)
- [Output Formats](../output-formats.md)
