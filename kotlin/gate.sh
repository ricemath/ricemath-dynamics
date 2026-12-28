#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile with -Werror, tests, example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
kotlinc_real=$(readlink -f "$(command -v kotlinc)")
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib" >&2; exit 1; }

echo "Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-dynamics-capi
lib="$PWD/target/release/libricemath_dynamics_capi.so"
[ -f "$lib" ] || { echo "Kotlin: $lib is missing" >&2; exit 1; }

out=target/kotlin
mkdir -p "$out"
for old in java classes; do
  [ -d "$out/$old" ] && find "$out/$old" -type f -delete
done
mkdir -p "$out/java" "$out/classes"
echo "Kotlin: compile the Java classes"
javac --release 22 -Xlint:all -Werror -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
echo "Kotlin: compile the Kotlin files"
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  $(find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)

cp_run="$out/java:$out/classes:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.dynamics.lib="$lib" -cp "$cp_run" "$@"
}
for t in coverage replay errors page; do
  echo "Kotlin: test $t"
  run com.ricemath.dynamics.kotlin.TestMainKt "$t"
done

echo "Kotlin: example of the page"
run com.ricemath.dynamics.kotlin.example.ReadmeExampleKt > "$out/example.actual"
awk '/^<!-- expected output of kotlin\/src\/test\/kotlin\/ReadmeExample.kt -->$/ {marker=1; next}
     marker && /^```text$/ {block=1; marker=0; next}
     block && /^```$/ {exit}
     block {print}' kotlin/README.md > "$out/example.expected"
test -s "$out/example.expected"
diff -u "$out/example.expected" "$out/example.actual"
echo "Kotlin: ok"
