#!/bin/sh
# Local commit gates, chosen from the staged files (ADR 0080, ADR 0142).
#
#   scripts/gates.sh            run the gates the staged files can affect
#   scripts/gates.sh --classify read file names on stdin, print the gates
#   GATES=all scripts/gates.sh  run every gate
#
# The choice is conservative: a file this script does not recognize, an
# empty change list, or a change to the gates themselves runs everything.
set -e

every="test lint bdd"

classify() {
  test=0 lint=0 bdd=0 seen=0
  while IFS= read -r f || [ -n "$f" ]; do
    [ -n "$f" ] || continue
    seen=1
    case "$f" in
      # Prose and agent configuration: nothing in the build reads them.
      docs/*|openspec/*|.agents/*|.claude/*|README.md|AGENTS.md) ;;
      # Only the runner of the features reads these.
      features/*) bdd=1 ;;
      # 6502 and C sources: the linter does not read them.
      rom/*|include/*|examples/*|lib/*|tools/*) test=1 bdd=1 ;;
      # The code, what pins and builds it, the gates, the hooks, the workflow,
      # and anything unrecognized.
      *) test=1 lint=1 bdd=1 ;;
    esac
  done
  if [ "$seen" = 0 ]; then
    echo "$every"
    return
  fi
  out=""
  [ "$test" = 1 ] && out="$out test"
  [ "$lint" = 1 ] && out="$out lint"
  [ "$bdd" = 1 ] && out="$out bdd"
  echo "${out# }"
}

if [ "$1" = "--classify" ]; then
  classify
  exit 0
fi

if [ "$GATES" = "all" ]; then
  gates="$every"
else
  gates="$(git diff --cached --name-only --no-renames | classify)"
fi

if [ -z "$gates" ]; then
  echo "gates: the staged files need none (docs and agent files only)"
  exit 0
fi
echo "gates: running $gates (GATES=all runs every gate)"
if [ "$gates" = "$every" ]; then
  exec make check
fi
for gate in $gates; do
  make "$gate"
done
