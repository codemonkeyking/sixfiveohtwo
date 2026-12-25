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
  test=0 lint=0 bdd=0 rust=0 all=0 seen=0
  while IFS= read -r f || [ -n "$f" ]; do
    [ -n "$f" ] || continue
    seen=1
    case "$f" in
      # Prose and agent configuration: nothing in the build reads them.
      docs/*|openspec/*|.agents/*|.claude/*|README.md|AGENTS.md) ;;
      # The gates, the hooks and the workflow.
      .github/*|scripts/*|.husky/*) all=1 ;;
      # Rust code: nothing in Go reads it (ADR 0133).
      crates/*|Cargo.toml|Cargo.lock) rust=1 ;;
      # The window and the speaker have no Rust version yet.
      internal/display/window/*|internal/sound/speaker/*) test=1 lint=1 bdd=1 ;;
      # What pins and builds everything, and the Go packages that have a Rust
      # version to agree with.
      mise.toml|Makefile|cmd/go65/*|internal/parity/*|\
      internal/assemble/*|internal/cc/*|internal/clock/*|internal/computer/*|\
      internal/cpu/*|internal/display/*|internal/keyboard/*|internal/load/*|\
      internal/monitor/*|internal/movie/*|internal/osfs/*|internal/sound/*|internal/soundtest/*|\
      internal/testroot/*|internal/text/*|internal/tty/*|internal/video/*|rom/*.go|\
      third_party/go-mp3/*)
        test=1 lint=1 bdd=1 rust=1 ;;
      # Go code and what lints or pins it.
      *.go|go.mod|go.sum|.golangci.yml|cmd/*|internal/*)
        test=1 lint=1 bdd=1 ;;
      # 6502 and C sources: tests and BDD read them, and so does the parity
      # check of the assemblers; golangci-lint does not.
      rom/*|include/*|examples/*|lib/*)
        test=1 bdd=1 rust=1 ;;
      # The features that run them.
      features/*|tools/*)
        test=1 bdd=1 ;;
      # Anything unrecognized.
      *) all=1 ;;
    esac
  done
  if [ "$seen" = 0 ] || [ "$all" = 1 ]; then
    test=1 lint=1 bdd=1 rust=1
  fi
  out=""
  [ "$test" = 1 ] && out="$out test"
  [ "$lint" = 1 ] && out="$out lint"
  [ "$bdd" = 1 ] && out="$out bdd"
  [ "$rust" = 1 ] && out="$out rust"
  echo "${out# }"
}

if [ "$1" = "--classify" ]; then
  classify
  exit 0
fi

if [ "$GATES" = "all" ]; then
  gates="test lint bdd rust"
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
