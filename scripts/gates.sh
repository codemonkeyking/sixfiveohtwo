#!/bin/sh
# Local commit gates, chosen from the staged files (ADR 0080).
#
#   scripts/gates.sh            run the gates the staged files can affect
#   scripts/gates.sh --classify read file names on stdin, print the gates
#   GATES=all scripts/gates.sh  run every gate
#
# The choice is conservative: a file this script does not recognize, an
# empty change list, or a change to the gates themselves runs everything.
set -e

classify() {
  test=0 lint=0 bdd=0 all=0 seen=0
  while IFS= read -r f || [ -n "$f" ]; do
    [ -n "$f" ] || continue
    seen=1
    case "$f" in
      # Prose and agent configuration: nothing in the build reads them.
      docs/*|openspec/*|.agents/*|.claude/*|README.md|AGENTS.md) ;;
      # Go code and what builds, lints, or pins it.
      *.go|go.mod|go.sum|.golangci.yml|mise.toml|Makefile|cmd/*|internal/*)
        test=1 lint=1 bdd=1 ;;
      # 6502 and C sources and the features that run them: tests and BDD read
      # them, golangci-lint does not.
      rom/*|include/*|examples/*|lib/*|features/*|tools/*)
        test=1 bdd=1 ;;
      # The gates, the hooks, the workflow, and anything unrecognized.
      .github/*|scripts/*|.husky/*) all=1 ;;
      *) all=1 ;;
    esac
  done
  if [ "$seen" = 0 ] || [ "$all" = 1 ]; then
    test=1 lint=1 bdd=1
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
  gates="test lint bdd"
else
  gates="$(git diff --cached --name-only --no-renames | classify)"
fi

if [ -z "$gates" ]; then
  echo "gates: the staged files need none (docs and agent files only)"
  exit 0
fi
echo "gates: running $gates (GATES=all runs every gate)"
for gate in $gates; do
  make "$gate"
done
