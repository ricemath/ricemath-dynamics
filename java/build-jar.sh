#!/usr/bin/env bash
# Usage: java/build-jar.sh OUTPUT.jar CLASSES_DIR PLATFORM=LIBRARY_FILE...
# Packs the classes and the C libraries (native/<os>-<arch>/<file>) in one jar. Needs the jar tool only.
set -euo pipefail
out=$1
classes=$2
shift 2
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp -R "$classes"/. "$stage"/
for pair in "$@"; do
  platform=${pair%%=*}
  file=${pair#*=}
  mkdir -p "$stage/native/$platform"
  cp "$file" "$stage/native/$platform/$(basename "$file")"
done
mkdir -p "$(dirname "$out")"
jar --create --file "$out" --date 2020-01-01T00:00:00Z -C "$stage" .
