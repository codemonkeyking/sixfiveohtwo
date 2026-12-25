#!/bin/sh
# Compares the Go and the Rust processor (ADR 0133).
#
#   scripts/parity.sh GO RUST [option ...]
#
# GO and RUST are the two cputrace programs. Both run at once with the
# options, and must print the same digests. For the first that differs, both
# print that block in full, and the first case that differs is shown.
set -u

if [ "$#" -lt 2 ]; then
  echo "usage: parity.sh GO RUST [option ...]" >&2
  exit 2
fi
go="$1" rust="$2"
shift 2

# The traces stay here for a look, until the next run writes over them.
work="${PARITY_WORK:-target/parity}"
mkdir -p "$work" || exit 1
trap 'kill $(jobs -p) 2>/dev/null; exit 130' INT TERM

# both FILE [option ...]: run the two programs into FILE-go.txt and
# FILE-rust.txt. A name in .go would be source code to `go vet ./...`.
both() {
  file="$1"
  shift
  "$go" "$@" >"$work/$file-go.txt" & go_pid=$!
  "$rust" "$@" >"$work/$file-rust.txt" & rust_pid=$!
  wait "$go_pid"; go_status=$?
  wait "$rust_pid"; rust_status=$?
  if [ "$go_status" -ne 0 ] || [ "$rust_status" -ne 0 ]; then
    echo "parity: a trace failed: Go exit $go_status, Rust exit $rust_status" >&2
    exit 1
  fi
}

# differs FILE: print the number of the first line that differs.
differs() {
  awk -v other="$work/$1-rust.txt" '
    { more = (getline line < other); if (more < 1 || line "" != $0 "") { print NR; found = 1; exit } }
    END { if (!found && (getline line < other) > 0) print NR + 1 }
  ' "$work/$1-go.txt"
}

show() {
  echo "  Go:   $(sed -n "$2p" "$work/$1-go.txt")" >&2
  echo "  Rust: $(sed -n "$2p" "$work/$1-rust.txt")" >&2
}

both digests "$@"
at="$(differs digests)"
if [ -z "$at" ]; then
  end="$(tail -n 1 "$work/digests-go.txt")"
  case "$end" in
    "end: "*) echo "parity: Go and Rust agree (${end#end: })"; exit 0 ;;
  esac
  echo "parity: both traces ended early, after: $end" >&2
  exit 1
fi

for side in go rust; do
  block="$(sed -n "${at}s/: .*//p" "$work/digests-$side.txt")"
  [ -n "$block" ] && [ "$block" != end ] && break
done
echo "parity: Go and Rust differ in block '$block'" >&2
show digests "$at"
if [ -n "$block" ] && [ "$block" != "rom end" ] && [ "$block" != end ]; then
  both cases -block "$block" "$@"
  at="$(differs cases)"
  if [ -n "$at" ]; then
    echo "first case that differs, line $at:" >&2
    show cases "$at"
  fi
fi
exit 1
