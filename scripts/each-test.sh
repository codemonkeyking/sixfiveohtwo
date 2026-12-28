#!/bin/sh
# Runs each test of a Rust test binary in a process of its own, several at once.
#
#   each-test.sh BINARY [option ...]
#
# cargo calls it as its runner for coverage. Test threads of one process share
# the coverage counters, and wait for each other's cache lines at every branch:
# a test of 14 seconds takes 150 that way.
set -u

binary="$1"
tests="$("$binary" --list --format terse)" || exit 1
ignored="$("$binary" --list --ignored --format terse)" || exit 1
tests="$(printf '%s\n' "$tests" | grep ': test$' | grep -vxF -- "${ignored:-:}" | sed 's/: test$//')"
[ -n "$tests" ] || exit 0
jobs="$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)"
name="$(basename "$binary" | sed 's/-[0-9a-f]\{16\}$//')"

# Each test says when it begins and ends, so that a log shows which one is
# stuck (ADR 0194). Only a test that fails shows its output. xargs goes on after
# a failure, and reports it at the end.
printf '%s\n' "$tests" | tr '\n' '\0' | xargs -0 -n 1 -P "$jobs" sh -c '
  start="$(date +%s)"
  printf "begins %s %s\n" "$1" "$2"
  out="$("$0" "$2" --exact 2>&1)"
  status=$?
  took="$(($(date +%s) - start))"
  [ "$status" = 0 ] && { printf "passed %s %s (%s s)\n" "$1" "$2" "$took"; exit; }
  printf "%s\nFAILED %s %s (%s s, exit status %s)\n" "$out" "$1" "$2" "$took" "$status"
  exit 1
' "$binary" "$name" || exit 1
echo "$(printf '%s\n' "$tests" | wc -l | tr -d ' ') tests passed"
