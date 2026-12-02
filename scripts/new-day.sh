#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 || ! "$1" =~ ^[0-9]{1,2}$ ]]; then
    echo "Usage: bash scripts/new-day.sh <day: 1..25>" >&2
    exit 1
fi

day=$((10#$1))
if (( day < 1 || day > 25 )); then
    echo "Day must be between 1 and 25." >&2
    exit 1
fi

printf -v day '%02d' "$day"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
target="$root/src/bin/day$day.rs"

if [[ -e "$target" ]]; then
    echo "Already exists: $target (not overwritten)" >&2
    exit 1
fi

mkdir -p "$root/src/bin" "$root/examples" "$root/inputs"
sed "s/__DAY__/$day/g" "$root/templates/day.rs" > "$target"
touch "$root/examples/day$day.txt"

echo "Created src/bin/day$day.rs and examples/day$day.txt"
echo "Save your input to inputs/day$day.txt"
echo "Run: cargo run --bin day$day"
