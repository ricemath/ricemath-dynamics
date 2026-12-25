#!/usr/bin/env bash
# Build and run the COBOL tests against the release C library. Run from the repository root.
set -euo pipefail
# A conda C compiler in $HOME/.local/rlang/bin links without gmp, xml2 and json-c: keep that folder out of PATH.
PATH="$(printf %s "$PATH" | tr : '\n' | grep -vxF "$HOME/.local/rlang/bin" | paste -sd:)"
export PATH
if [ -z "${COB_CC:-}" ] && [ -x /usr/bin/cc ]; then
  export COB_CC=/usr/bin/cc
fi
LIB="${RICEMATH_LIB_DIR:-target/release}"
OUT="${RICEMATH_COBOL_OUT:-target/cobol}"
# cobc includes gmp.h; some hosts keep it in the multiarch include folder that the C compiler does not search.
ma="$(gcc -print-multiarch 2>/dev/null || true)"
if [ -n "$ma" ] && [ -f "/usr/include/$ma/gmp.h" ]; then
  export C_INCLUDE_PATH="/usr/include/$ma${C_INCLUDE_PATH:+:$C_INCLUDE_PATH}"
fi
# libcob.h sits next to the cobc install (<prefix>/include); a bare C compiler does not search there.
cobc_bin="$(command -v cobc)"
cobc_inc="$(cd "$(dirname "$(readlink -f "$cobc_bin")")/.." && pwd)/include"
if [ -f "$cobc_inc/libcob.h" ]; then
  export C_INCLUDE_PATH="$cobc_inc${C_INCLUDE_PATH:+:$C_INCLUDE_PATH}"
  export LIBRARY_PATH="$(dirname "$cobc_inc")/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
  export LD_LIBRARY_PATH="$(dirname "$cobc_inc")/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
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
