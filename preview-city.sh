#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
preview=$(mktemp -d)
trap 'rm -rf -- "$preview"' EXIT
mkdir -p "$preview/slop-meter"
cat > "$preview/slop-meter/config.toml" <<'TOML'
[experiments]
clickable_periods = true
company = ["town", "harbor"]
team = ["town"]
demolition_crew = true
ghost_town = true
developer_profiles = true
district_wars = true
hall_of_fame = true
ai_factories = false
TOML
XDG_CONFIG_HOME="$preview" TMPDIR="$preview" cargo run --locked -- --mock
