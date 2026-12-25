#!/bin/sh
# Checks that the Go and the Rust version can use each other's compile cache
# (ADR 0138).
#
#   scripts/shared-cache.sh GO RUST TOOLCHAIN SOURCE
#
# GO and RUST are the two sessiontrace programs. One compiles SOURCE and saves
# the image, a mark takes the image's place, and the other must give the mark:
# then it ran no compiler.
set -u

if [ "$#" -ne 4 ]; then
  echo "usage: shared-cache.sh GO RUST TOOLCHAIN SOURCE" >&2
  exit 2
fi
work="$(mktemp -d "${TMPDIR:-/tmp}/go65-cache.XXXXXX")" || exit 1
trap 'rm -rf "$work"' EXIT

# reads WRITER READER: fail unless READER takes what WRITER saved.
reads() {
  cache="$work/$(basename "$(dirname "$1")")-$2"
  "$1" -cache "$cache" -cc "$toolchain" "$source" >"$work/image" || exit 1
  for image in "$cache"/*.img; do
    cmp -s "$image" "$work/image" || { echo "cache: the saved image is not the compiled one" >&2; exit 1; }
    echo mark >"$image"
  done
  got="$("$3" -cache "$cache" -cc "$toolchain" "$source" | tr -d '\0')"
  [ "$got" = mark ] || { echo "cache: $3 does not take what $1 saved" >&2; exit 1; }
}

toolchain="$3" source="$4"
reads "$1" rust "$2"
reads "$2" go "$1"
echo "parity: Go and Rust share a compile cache"
