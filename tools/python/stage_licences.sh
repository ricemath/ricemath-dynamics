#!/usr/bin/env bash
# Copy the repository licence texts into python/ for maturin's wheel metadata.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$name" ]]; then
    printf 'missing required licence file: %s\n' "$name" >&2
    exit 1
  fi
done

cp LICENSE-MIT LICENSE-APACHE NOTICE python/
