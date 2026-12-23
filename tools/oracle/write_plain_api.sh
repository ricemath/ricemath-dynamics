#!/usr/bin/env bash
# Writes tests/data/plain_api.txt again from the current head. Run from anywhere.
# The test tests/plain_api_unchanged.rs never writes this file.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
cargo test --offline --locked -q --test plain_api_unchanged print_pins -- --ignored --nocapture \
  | grep '^pin ' | sed 's/^pin //' > tests/data/plain_api.txt
