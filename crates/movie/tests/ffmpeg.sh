#!/bin/sh
# Takes the place of ffmpeg in the tests. A test links it into a directory,
# where it logs its runs. A file "fail" there names the step that fails.
log="$(dirname "$0")"
step=encode
case " $* " in *" -c:a "*) step=mux ;; esac
printf '%s\n' "$@" >"$log/$step.args"
if [ "$(cat "$log/fail" 2>/dev/null)" = "$step" ]; then
  [ -f "$log/silent" ] || echo "Unknown encoder 'libx264'" >&2
  exit 1
fi
if [ "$step" = encode ]; then
  cat >"$log/frames"
  body=video
else
  # The inputs still exist here; the recorder deletes them later.
  while [ "$#" -gt 1 ]; do
    [ "$1" = -i ] && cp "$2" "$log/"
    shift
  done
  body=movie
fi
for out; do :; done
printf %s "$body" >"$out"
