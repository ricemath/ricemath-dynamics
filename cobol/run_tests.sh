#!/usr/bin/env bash
# Build and run the COBOL tests against the release C library. Run from the repository root.
set -euo pipefail
LIB="${RICEMATH_LIB_DIR:-target/release}"
OUT="${RICEMATH_COBOL_OUT:-target/cobol}"
# cobc includes gmp.h; some hosts keep it in the multiarch include folder that the C compiler does not search.
ma="$(gcc -print-multiarch 2>/dev/null || true)"
if [ -n "$ma" ] && [ -f "/usr/include/$ma/gmp.h" ]; then
  export C_INCLUDE_PATH="/usr/include/$ma${C_INCLUDE_PATH:+:$C_INCLUDE_PATH}"
fi
cobc --version | head -1
mkdir -p "$OUT"
for t in replay_u; do
  cobc -x -static -free -I cobol/copy -o "$OUT/$t" "cobol/tests/$t.cob" \
    -L "$LIB" -lricemath_dynamics_capi -lm
done
cobc -x -static -free -I cobol/copy -o "$OUT/uncertain" cobol/examples/uncertain.cob \
  -L "$LIB" -lricemath_dynamics_capi -lm
export LD_LIBRARY_PATH="$LIB${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
cobc -x -static -free -I cobol/copy -o "$OUT/functions" cobol/examples/functions.cob \
  -L "$LIB" -lricemath_dynamics_capi -lm
"$OUT/functions" | cmp - cobol/examples/functions.out
"$OUT/replay_u" tests/data/uncertain_reference.tsv
"$OUT/uncertain" >/dev/null
for t in replay probe; do
  cobc -x -static -free -I cobol/copy -o "$OUT/$t" "cobol/tests/$t.cob" \
    -L "$LIB" -lricemath_dynamics_capi -lm
done
export LD_LIBRARY_PATH="$LIB${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
"$OUT/replay" tests/fixtures/cases.tsv 64
"$OUT/replay" tests/fixtures/cases_f32.tsv 32
for d in energy ductility spectrum_total elastoplastic damping_matrix modal_frf modal_history newmark_mdof; do
  "$OUT/replay" "tests/data/$d.tsv" 64
done
"$OUT/probe"
