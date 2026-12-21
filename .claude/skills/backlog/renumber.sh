#!/usr/bin/env bash
# Renumber the backlog items in docs/backlog.md sequentially from 1.
# Updates cross-references like "item 7", "images (16)", and range
# references like "items (8–12)" or "devices (11–15)" to match.
set -euo pipefail

file="${1:-docs/backlog.md}"

if [[ ! -f "$file" ]]; then
  echo "error: $file not found" >&2
  exit 1
fi

python3 -I -c '
import re, sys

path = sys.argv[1]
with open(path) as f:
    text = f.read()

# Build old->new map from numbered list items
mapping = {}
n = 0
for m in re.finditer(r"^(\d+)\. \*\*", text, re.MULTILINE):
    n += 1
    mapping[int(m.group(1))] = n

def repl_num(old):
    old = int(old)
    return str(mapping.get(old, old))

# Renumber list items
text = re.sub(
    r"^(\d+)(\. \*\*)",
    lambda m: repl_num(m.group(1)) + m.group(2),
    text, flags=re.MULTILINE
)

# Fix "item N" references
text = re.sub(
    r"(item )(\d+)",
    lambda m: m.group(1) + repl_num(m.group(2)),
    text
)

# Fix "images (N)" references
text = re.sub(
    r"(images \()(\d+)(\))",
    lambda m: m.group(1) + repl_num(m.group(2)) + m.group(3),
    text
)

# Fix range references like "items (8–12)" or "devices (11–15)"
# Handles both en-dash and hyphen
text = re.sub(
    r"((?:items|devices) \()(\d+)([–-])(\d+)(\))",
    lambda m: m.group(1) + repl_num(m.group(2)) + m.group(3) + repl_num(m.group(4)) + m.group(5),
    text
)

with open(path, "w") as f:
    f.write(text)

print(f"Renumbered {n} items in {path}")
' "$file"
