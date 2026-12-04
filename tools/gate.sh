#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-dynamics-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
if command -v nm >/dev/null 2>&1; then
  sed -n 's/^[a-z0-9_ *]*\(rm_dynamics_[a-z0-9_]*\)(.*);$/\1/p' capi/include/ricemath_dynamics.h | sort > target/capi/header.names
  nm -g --defined-only target/release/libricemath_dynamics_capi.a 2>/dev/null | awk '$2 == "T" && $3 ~ /^rm_dynamics_/ {print $3}' | sort > target/capi/symbols.names
  test -s target/capi/header.names
  diff -u target/capi/header.names target/capi/symbols.names
else
  echo "SKIPPED: nm is not installed; C library symbols"
fi
step "C library: header is valid C99 and C++11"
if command -v cc >/dev/null 2>&1; then
  printf '#include "ricemath_dynamics.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
else
  echo "SKIPPED: cc is not installed; C99 header"
fi
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_dynamics.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: c++ is not installed; C++11 header"
fi
step "C library: no_std static library (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-dynamics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_dynamics_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C library"
fi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }
step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "race tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_dynamics_capi -lm -o target/capi/example-shared
  awk '/^<!-- expected output of capi\/examples\/example.c -->$/ {marker=1; next}
       marker && /^```text$/ {block=1; marker=0; next}
       block && /^```$/ {exit}
       block {print}' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly replay"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly replay"
else
  cargo build --offline --locked $J --release -p ricemath-dynamics-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm target/wasm/
  node wasm/tests/check-types.mjs target/wasm/ricemath_dynamics_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/ricemath_dynamics_wasm.wasm target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_dynamics_wasm.wasm > target/wasm/example.actual
  awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {marker=1; next}
       marker && /^```text$/ {block=1; marker=0; next}
       block && /^```$/ {exit}
       block {print}' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

step "Python package: lint and format"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python package: pytest against the release C library"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so" RICEMATH_DYNAMICS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
else
  echo "SKIPPED: pytest is not installed; Python package tests"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  if [[ "$f" == *.t ]] && ! perl -MTest2::V0 -e1 2>/dev/null; then
    echo "SKIPPED: Test2::V0 is not installed; perl -c $f"
  else
    perl -Iperl/lib -c "$f"
  fi
  case "$f" in
    *.pm)
      if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
        printf '%s\n' "$pod_output"
        if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
      else
        printf '%s\n' "$pod_output"
        exit 1
      fi
      ;;
  esac
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
python3 -I - <<'PERL_CRITIC_CHECK'
from pathlib import Path
import re

exception = re.compile(
    r"##\s*no\s+critic\s+\(\s*[A-Za-z]\w*(?:::\w+)+"
    r"(?:\s*,\s*[A-Za-z]\w*(?:::\w+)+)*\s*\)\s+--\s+\S.*$"
)
for path in sorted(Path("perl").rglob("*")):
    if not path.is_file():
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"##\s*no\s+critic\b", line) and not exception.search(line):
            raise SystemExit(f"{path}:{number}: no critic needs a named policy and -- reason")
PERL_CRITIC_CHECK
if have perlcritic; then perlcritic --profile perl/.perlcriticrc $PERL_FILES; fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $PERL_FILES; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1; then
  echo "SKIPPED: FFI::Platypus 2.00 is not installed; Perl tests"
elif ! perl -MTest2::V0 -e1; then
  echo "SKIPPED: Test2::V0 is not installed; Perl tests"
else
  cargo build --offline --locked $J --release -p ricemath-dynamics-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so" RICEMATH_DYNAMICS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

printf '\nGATE GREEN\n'
