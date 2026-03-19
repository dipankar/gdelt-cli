# Geographic Data

The GEO 2.0 API provides location-aware event data for mapping and geographic analysis.

## Overview

GDELT extracts location mentions from news articles, geocoding them to precise coordinates. The GEO API gives you access to this data for:

- Mapping events on a globe or map
- Analyzing regional coverage patterns
- Creating heatmaps of news activity
- Comparing coverage across countries

---

## Basic Geographic Search

```bash
gdelt geo search "protests"
```

This returns location data for articles mentioning "protests" in the past 24 hours.

---

## Query Types

### Point Data

Get individual event locations:

```bash
gdelt geo points "earthquake" --timespan 7d
```

Returns GeoJSON-compatible point data with coordinates.

### Heatmap Data

Get aggregated density data:

```bash
gdelt geo heatmap "protests" --timespan 7d
```

Returns data suitable for heatmap visualization.

### Country Aggregation

Get counts per country:

```bash
gdelt geo aggregate "climate" --level country --timespan 30d
```

### Administrative Region Aggregation

Get counts per administrative division (state/province level):

```bash
gdelt geo aggregate "elections" --level adm1 --timespan 7d
```

---

## Filtering Options

### Time Filter

```bash
# Last 24 hours (default)
gdelt geo search "topic"

# Last 7 days
gdelt geo search "topic" --timespan 7d
```

!!! warning
    GEO API is limited to 7 days maximum timespan.

### Location Filter

Filter by location name:

```bash
gdelt geo search "protests" --location "Paris"
gdelt geo search "earthquake" --location "California"
```

### Country Filter

Filter by country code:

```bash
gdelt geo search "elections" --country US
gdelt geo search "politics" --country GB
```

### Point Limit

Control the number of points returned:

```bash
gdelt geo points "topic" --max-points 100
gdelt geo points "topic" --max-points 500
```

---

## Resolution Levels

Control the geographic precision:

| Resolution | Description |
|------------|-------------|
| `0` | All locations (default) |
| `1` | No country-level points |
| `2` | Cities only |

```bash
# Cities only (most precise)
gdelt geo points "topic" --resolution 2
```

---

## Output Format

### Point Data Response

```json
{
  "type": "FeatureCollection",
  "features": [
    {
      "type": "Feature",
      "geometry": {
        "type": "Point",
        "coordinates": [-122.4194, 37.7749]
      },
      "properties": {
        "name": "San Francisco",
        "country": "US",
        "count": 45,
        "url": "https://example.com/article"
      }
    }
  ]
}
```

### Aggregation Response

```json
{
  "aggregations": [
    {
      "code": "US",
      "name": "United States",
      "count": 1250,
      "percentage": 35.2
    },
    {
      "code": "GB",
      "name": "United Kingdom",
      "count": 480,
      "percentage": 13.5
    }
  ]
}
```

---

## Mapping Examples

### Export for Mapping Tools

```bash
# Export GeoJSON for QGIS, Mapbox, etc.
gdelt geo points "climate protests" --timespan 7d --json > protests.geojson
```

### Heatmap Data for Visualization

```bash
gdelt geo heatmap "COVID" --timespan 7d --json > covid_heatmap.json
```

### Country Comparison

```bash
# Compare coverage across regions
gdelt geo aggregate "technology" --level country --json
```

---

## Practical Workflows

### Event Mapping Pipeline

```bash
# 1. Get location data
gdelt geo points "earthquake" --timespan 24h --json > earthquakes.json

# 2. Process with jq (example)
cat earthquakes.json | jq '.features[] | {name: .properties.name, coords: .geometry.coordinates}'
```

### Regional Analysis

```bash
# Coverage by country
gdelt geo aggregate "elections" --level country --timespan 30d --csv > coverage.csv
```

### Monitoring Specific Regions

```bash
# Watch events in a specific area
gdelt geo search "protest" --location "Hong Kong" --timespan 24h
```

---

## Combining with Other Data

### With DOC API

```bash
# Get articles about a location
gdelt doc search "Paris protests" --timespan 7d

# Get geographic data for the same topic
gdelt geo points "Paris protests" --timespan 7d
```

### With Local Database

```bash
# Download events data
gdelt data sync

# Query events by location
gdelt events query --country FR --limit 100
```

---

## Best Practices

1. **Respect the 7-day limit** — GEO API only supports up to 7 days of data

2. **Use appropriate resolution** — Higher resolution (cities only) reduces noise but may miss relevant data

3. **Aggregate for trends** — Use country/adm1 aggregation for pattern analysis

4. **Export as GeoJSON** — Most mapping tools support GeoJSON natively

5. **Combine with sentiment** — Pair geographic data with DOC API tone analysis

---

## Next Steps

- [TV Coverage](tv-coverage.md) — Television news search
- [Local Database](local-database.md) — Query historical events by location
- [Analytics](analytics.md) — Analyze geographic patterns
