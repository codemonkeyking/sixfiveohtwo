#!/bin/sh
# Local commit gates, chosen from the staged files (ADR 0080, ADR 0142, ADR 0199).
#
#   scripts/gates.sh            run the gates the staged files can affect
#   scripts/gates.sh --classify read file names on stdin, print the gates
#   scripts/gates.sh --macos    read file names on stdin, print whether the
#                               check on macOS is needed, true or false (ADR 0197)
#   GATES=all scripts/gates.sh  run every gate
#
# The choice is conservative: a file this script does not recognize, an
# empty change list, or a change to the gates themselves runs everything.
set -e

every="test lint bdd specs"

classify() {
  test=0 lint=0 bdd=0 specs=0 seen=0
  while IFS= read -r f || [ -n "$f" ]; do
    [ -n "$f" ] || continue
    seen=1
    case "$f" in
      # A test compares its tables with the recorded numbers (ADR 0205).
      docs/processors.md) test=1 ;;
      # Prose and agent configuration: nothing in the build reads them.
      docs/*|.agents/*|.claude/*|README.md|AGENTS.md) ;;
      # Only the strict check of OpenSpec reads these.
      openspec/*) specs=1 ;;
      # Only the runner of the features reads these.
      features/*) bdd=1 ;;
      # 6502 and C sources: the linter does not read them.
      rom/*|include/*|examples/*) test=1 bdd=1 ;;
      # The code, and what it depends on.
      crates/*|Cargo.toml|Cargo.lock) test=1 lint=1 bdd=1 ;;
      # What pins the tools, the gates, the hooks, the workflow, and anything
      # unrecognized.
      *) test=1 lint=1 bdd=1 specs=1 ;;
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
  [ "$specs" = 1 ] && out="$out specs"
  echo "${out# }"
}

# What the Linux jobs cannot stand in for. A new crate with code for macOS only
# belongs in the first list; a test looks for those.
macos() {
  need=false seen=0
  while IFS= read -r f || [ -n "$f" ]; do
    [ -n "$f" ] || continue
    seen=1
    case "$f" in
      # The window, the sound, the terminal, and the app with its first start.
      crates/window/*|crates/sound/*|crates/speaker/*|crates/tty/*|crates/bundle/*|crates/six/*) need=true ;;
      # A dependency may build differently there.
      crates/*/Cargo.toml) need=true ;;
      crates/*|rom/*|include/*|examples/*|features/*) ;;
      # Prose; the app only copies the last two.
      docs/*|openspec/*|.agents/*|.claude/*|README.md|AGENTS.md|NOTICE|LICENSE) ;;
      # The versions, scripts and workflow, and anything unrecognized.
      *) need=true ;;
    esac
  done
  [ "$seen" = 1 ] || need=true
  echo "$need"
}

case "$1" in
  --classify) classify; exit 0 ;;
  --macos) macos; exit 0 ;;
esac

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
exec make check CHECKS="$gates"
