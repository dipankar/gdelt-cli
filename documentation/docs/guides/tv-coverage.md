# TV Coverage

Search and analyze television news coverage from US networks using the TV 2.0 API.

## Overview

GDELT monitors television news broadcasts, transcribing captions and analyzing coverage. The TV API gives you access to:

- Caption search across networks
- Video clip discovery
- Timeline analysis of TV coverage
- Station-level breakdowns

---

## Basic TV Search

```bash
gdelt tv search "president"
```

Searches TV captions for mentions of "president" in the past 7 days.

---

## Search Captions

### Simple Search

```bash
gdelt tv search "climate change"
```

### With Time Filter

```bash
# Last 24 hours
gdelt tv search "elections" --timespan 24h

# Last 30 days
gdelt tv search "economy" --timespan 30d
```

### Filter by Station

```bash
# Search specific station
gdelt tv search "politics" --station CNN
gdelt tv search "politics" --station FOXNEWS
gdelt tv search "politics" --station MSNBC
```

### Limit Results

```bash
gdelt tv search "topic" --max-records 50
```

---

## Video Clips

Get video clip references for your search:

```bash
gdelt tv clips "breaking news" --timespan 24h
```

Returns clip metadata including timestamps and URLs.

---

## Timeline Analysis

Track TV coverage over time:

```bash
# Basic timeline
gdelt tv timeline "bitcoin" --timespan 30d

# Breakdown by station
gdelt tv timeline "elections" --timespan 30d --by-station
```

This shows how coverage volume changes over time, useful for identifying news cycles.

---

## Available Stations

List monitored TV stations:

```bash
# All stations
gdelt tv stations

# Filter by country
gdelt tv stations --country US
```

### Major US Networks

| Station Code | Network |
|-------------|---------|
| CNN | CNN |
| FOXNEWS | Fox News |
| MSNBC | MSNBC |
| CSPAN | C-SPAN |
| BBCNEWS | BBC World News |

---

## AI-Enhanced Search (TV AI API)

GDELT's TV AI API provides additional capabilities using computer vision and AI:

### Caption Search

```bash
gdelt tvai search "artificial intelligence" --captions
```

### OCR Text Search

Search on-screen text (lower thirds, graphics):

```bash
gdelt tvai search "stock market" --ocr
```

### ASR Search

Search automatic speech recognition transcripts:

```bash
gdelt tvai search "economy" --asr
```

### Visual Concept Search

Search by visual concepts identified by AI:

```bash
gdelt tvai concepts "protest"
gdelt tvai concepts "wildfire"
```

### Visual Entity Search

Search for specific visual entities:

```bash
gdelt tvai visual "White House"
```

---

## Output Format

### Search Results

```json
{
  "clips": [
    {
      "station": "CNN",
      "show": "Anderson Cooper 360",
      "date": "2024-01-15T21:00:00Z",
      "duration_seconds": 45,
      "preview_url": "https://...",
      "transcript_snippet": "...mentioned topic..."
    }
  ]
}
```

### Timeline Results

```json
{
  "timeline": [
    {
      "date": "2024-01-15",
      "mentions": 45,
      "stations": {
        "CNN": 15,
        "FOXNEWS": 18,
        "MSNBC": 12
      }
    }
  ]
}
```

---

## Practical Examples

### Comparing Network Coverage

```bash
# Same topic, different stations
gdelt tv search "immigration" --station CNN --json > cnn.json
gdelt tv search "immigration" --station FOXNEWS --json > fox.json
gdelt tv search "immigration" --station MSNBC --json > msnbc.json
```

### Tracking Breaking News

```bash
# Recent coverage, sorted by time
gdelt tv search "breaking" --timespan 24h
```

### Coverage Timeline

```bash
# How coverage evolved over a month
gdelt tv timeline "election results" --timespan 30d --by-station --json
```

### Finding Clips

```bash
# Get video clips for research
gdelt tv clips "climate summit" --timespan 7d --json > clips.json
```

---

## Best Practices

1. **Use station filters** — Compare coverage across networks for media analysis

2. **Check timelines** — Identify when topics peaked in coverage

3. **Combine with DOC** — Cross-reference TV coverage with print/online news

4. **Export clips** — Save clip metadata for later review

5. **Monitor breaking news** — TV often covers breaking stories first

---

## Limitations

- Primarily covers US television networks
- Caption accuracy varies by source
- Video clips are references, not actual video files
- AI features may have varying accuracy

---

## Next Steps

- [Local Database](local-database.md) — Store and query data locally
- [Analytics](analytics.md) — Analyze trends across sources
- [Searching News](searching-news.md) — Compare with online coverage
