# tv

Search television news coverage using the GDELT TV 2.0 API.

## Synopsis

```
gdelt tv <SUBCOMMAND>
```

## Subcommands

| Command | Description |
|---------|-------------|
| `search` | Search TV captions |
| `clips` | Get video clips |
| `timeline` | TV coverage timeline |
| `stations` | List available stations |

---

## tv search

Search TV captions.

### Synopsis

```
gdelt tv search <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span | `7d` |
| `--station <STATION>` | Filter by station | - |
| `-n, --max-records <COUNT>` | Maximum results | `250` |

### Examples

```bash
# Basic search
gdelt tv search "president" --timespan 24h

# Filter by station
gdelt tv search "economy" --station CNN
gdelt tv search "politics" --station FOXNEWS
```

---

## tv clips

Get video clip references.

### Synopsis

```
gdelt tv clips <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span | `24h` |

### Examples

```bash
gdelt tv clips "breaking news" --timespan 24h
```

---

## tv timeline

Get TV coverage timeline data.

### Synopsis

```
gdelt tv timeline <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `QUERY` | Search query string (required) |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --timespan <TIMESPAN>` | Time span | `30d` |
| `--by-station` | Break down by station | `false` |

### Examples

```bash
# Basic timeline
gdelt tv timeline "elections" --timespan 30d

# By station breakdown
gdelt tv timeline "climate" --timespan 30d --by-station
```

---

## tv stations

List available TV stations.

### Synopsis

```
gdelt tv stations [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-c, --country <COUNTRY>` | Filter by country | - |

### Examples

```bash
# All stations
gdelt tv stations

# US stations only
gdelt tv stations --country US
```

---

## TV AI Commands

GDELT also provides AI-enhanced TV search:

### tvai search

```bash
gdelt tvai search <QUERY> [OPTIONS]
  --captions    Search in captions (default)
  --ocr         Search in OCR text
  --asr         Search in ASR transcripts
```

### tvai concepts

```bash
gdelt tvai concepts <CONCEPT> --timespan 7d
```

### tvai visual

```bash
gdelt tvai visual <ENTITY> --timespan 7d
```

---

## See Also

- [TV Coverage Guide](../../guides/tv-coverage.md)
- [Output Formats](../output-formats.md)
