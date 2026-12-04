#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN". A missing tool or Rust target is an error, never a skipped step.
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH"
cd "${BASH_SOURCE[0]%/*}/.."
export CARGO_NET_OFFLINE=true
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

step "prerequisites: tools, Rust targets, modules"
for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint nm node perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
pin_re='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-f]{40} # [^[:space:]].*$'
for wf in .github/workflows/*.yml; do
  [ -e "$wf" ] || continue
  while IFS= read -r line; do
    printf '%s\n' "$line" | grep -Eq "$pin_re" || fail "$wf: action is not pinned by full commit hash: $line"
  done < <(grep -E '^[[:space:]]*(-[[:space:]]+)?uses:' "$wf" || true)
done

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

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-dynamics-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
sed -n 's/^[a-z0-9_ *]*\(rm_dynamics_[a-z0-9_]*\)(.*);$/\1/p' capi/include/ricemath_dynamics.h | sort > target/capi/header.names
nm -g --defined-only target/release/libricemath_dynamics_capi.a 2>/dev/null | awk '$2 == "T" && $3 ~ /^rm_dynamics_/ {print $3}' | sort > target/capi/symbols.names
test -s target/capi/header.names
diff -u target/capi/header.names target/capi/symbols.names
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_dynamics.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_dynamics.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
step "C library: no_std static library (thumbv7em-none-eabihf)"
cargo rustc --offline --locked $J --release -p ricemath-dynamics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_dynamics_capi.a

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-dynamics-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_dynamics_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_dynamics_wasm.wasm target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_dynamics_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {marker=1; next}
     marker && /^```text$/ {block=1; marker=0; next}
     block && /^```$/ {exit}
     block {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python package: lint and format"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python package: pytest against the release C library"
<<<<<<< HEAD
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so" RICEMATH_DYNAMICS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
else
  echo "SKIPPED: pytest is not installed; Python package tests"
fi
=======
PYTHONPATH=python python3 -m pytest -q python/tests
>>>>>>> origin/dev-001

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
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
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
perl -MFFI::Platypus=2.00 -e1
cargo build --offline --locked $J --release -p ricemath-dynamics-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so" RICEMATH_DYNAMICS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

printf '\nGATE GREEN\n'
