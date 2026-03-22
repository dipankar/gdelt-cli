#!/bin/bash
# GDELT Diplomatic Briefing Generator
# Generates intelligence cables in the style of Digital Embassy
#
# Usage: ./gdelt-briefing.sh <country> [capital]
# Example: ./gdelt-briefing.sh Indonesia Jakarta

set -e

COUNTRY="${1:?Usage: gdelt-briefing.sh <country> [capital]}"
CAPITAL="${2:-}"

echo "============================================"
echo "  GDELT Diplomatic Briefing Generator"
echo "============================================"
echo ""
echo "Country: $COUNTRY"
[ -n "$CAPITAL" ] && echo "Capital: $CAPITAL"
echo ""
echo "Generating intelligence cable..."
echo ""

# Run Claude Code with the briefing skill
claude -p "/briefing $COUNTRY $CAPITAL" \
  --dangerously-skip-permissions \
  --max-turns 40

echo ""
echo "============================================"
echo "  Briefing generation complete!"
echo "  Check: briefings/$(echo "$COUNTRY" | tr '[:upper:]' '[:lower:]')/"
echo "============================================"
