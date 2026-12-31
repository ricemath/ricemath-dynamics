#!/usr/bin/env bash
# Builds and runs the Ada tests of the uncertain forms. Needs gprbuild and the capi static library
# (target/release/libricemath_dynamics_capi.a, built by the capi gate step). Offline.
set -euo pipefail
cd "$(dirname "$0")/.."
obj="${RICEMATH_ADA_OBJ:-$PWD/target/ada}"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "MISSING TOOL: gprbuild" >&2
  exit 1
fi
test -f target/release/libricemath_dynamics_capi.a
mkdir -p "$obj/uncertain"
gprbuild -P ada/ricemath_dynamics.gpr -XRICEMATH_ADA_OBJ="$obj" -XRICEMATH_ADA_MODE=uncertain \
  -XRICEMATH_CAPI_LIB="$PWD/target/release/libricemath_dynamics_capi.a" -j2 -q
"$obj/uncertain/uncertain_test" "$PWD/tests/data/uncertain_reference.tsv"
