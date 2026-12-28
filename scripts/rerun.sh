#!/bin/sh
# Starts the jobs of a run again that GitHub gave no runner (ADR 0184).
#
#   scripts/rerun.sh run        do it, if that is all that failed
#   scripts/rerun.sh --classify read jobs on stdin, print "rerun" or nothing
#
# A job is a line with its conclusion, how many steps it began, and its name.
# One without a runner is cancelled or failed with no step.
set -e

classify() {
  waited=0 failed=0
  while read -r conclusion steps name; do
    case "$conclusion" in
      ""|success|skipped|neutral) ;;
      *) if [ "$steps" = 0 ]; then waited=1; else failed=1; fi ;;
    esac
  done
  if [ "$waited" = 1 ] && [ "$failed" = 0 ]; then
    echo rerun
  fi
}

if [ "$1" = "--classify" ]; then
  classify
  exit 0
fi

jobs="$(gh api --paginate "repos/$GH_REPO/actions/runs/$1/jobs" \
  --jq '.jobs[] | "\(.conclusion) \(.steps | length) \(.name)"')"
printf '%s\n' "$jobs"
if [ "$(printf '%s\n' "$jobs" | classify)" = rerun ]; then
  gh run rerun "$1" --failed
fi
