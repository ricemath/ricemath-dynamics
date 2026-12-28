#!/usr/bin/env bash
# Gate of the Swift package: generator check, build with warnings as errors, tests, example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

echo "Swift: generated files are current"
python3 -I tools/gen_swift.py --check

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-dynamics-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_dynamics_capi.so" ] || { echo "Swift: the C library is missing in $lib_dir" >&2; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out"
flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
  -Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

echo "Swift: tests"
swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
grep -Eq "Executed [1-9][0-9]* tests?, with 0 failures" "$out/test.log" \
  || { echo "Swift: no executed test, or a failed test" >&2; exit 1; }
if grep -Eq "^Test Case .* skipped|XCTSkip" "$out/test.log"; then echo "Swift: a test was skipped" >&2; exit 1; fi

echo "Swift: example of the page"
swift run "${flags[@]}" RiceMathDynamicsExample > "$out/example.actual"
awk '/^<!-- expected output of swift\/Sources\/RiceMathDynamicsExample\/main.swift -->$/ {marker=1; next}
     marker && /^```text$/ {block=1; marker=0; next}
     block && /^```$/ {exit}
     block {print}' swift/README.md > "$out/example.expected"
test -s "$out/example.expected"
diff -u "$out/example.expected" "$out/example.actual"

echo "Swift: the source of the example is on the page"
awk '/^<!-- source of the example: swift\/Sources\/RiceMathDynamicsExample\/main.swift -->$/ {marker=1; next}
     marker && /^```swift$/ {block=1; marker=0; next}
     block && /^```$/ {exit}
     block {print}' swift/README.md > "$out/source.expected"
diff -u "$out/source.expected" swift/Sources/RiceMathDynamicsExample/main.swift
echo "Swift: ok"
