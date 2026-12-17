#!/usr/bin/env bash
# Build the R package of r/ against the release C library, install it under target/r/lib and run
# its testthat tests. Needs target/release/libricemath_dynamics_capi.a (cargo build --release -p
# ricemath-dynamics-capi). Used by tools/gate.sh.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "${BASH_SOURCE[0]%/*}/.."
root="$PWD"
mkdir -p target/r/lib target/r/build
rm -rf target/r/build
mkdir -p target/r/build
cp -R r/. target/r/build/
rm -f target/r/build/src/*.o target/r/build/src/*.so
export RM_INCLUDE="$root/capi/include"
export RM_LIBS="$root/target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm"
R CMD INSTALL --library=target/r/lib target/r/build
export R_LIBS="$root/target/r/lib"
export RICEMATH_FIXTURES="$root/tests/fixtures"
Rscript -e 'library(testthat); library(ricemathdynamics); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
