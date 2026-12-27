#!/usr/bin/env bash
# Usage: tools/python/build_sdist.sh OUT
# Builds the Python source package into OUT. The licence copies that the wheel build puts into
# python/ are moved aside while maturin runs: the root crate brings the files, so the archive has
# each one time at its root. The copies are moved back on exit.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 OUT" >&2; exit 2; }
repo=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
aside=$(mktemp -d "${TMPDIR:-/tmp}/sdist-aside.XXXXXX")
restore() {
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -e "$aside/$name" ]; then mv -f "$aside/$name" "$repo/python/$name"; fi
  done
  rmdir "$aside" 2>/dev/null || true
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$repo/python/$name" ]; then mv "$repo/python/$name" "$aside/$name"; fi
done
(cd "$repo/python" && "${MATURIN:-maturin}" sdist --out "$out")
