#!/usr/bin/env bash
# Gate of the PHP package: generated files, php -l, the tests and the example of the page.
# A missing php is the only reason for SKIPPED. Every other fault is an error with exit code 1.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
here=${BASH_SOURCE[0]}
case $here in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP 8.2 or newer is required, found $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded (extension_loaded(\"ffi\") is false)"
echo "PHP $(php -r 'echo PHP_VERSION;')"

echo "PHP: generated files are up to date"
python3 -I tools/gen_php.py --check

echo "PHP: C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-dynamics-capi
case "$(uname -s)" in
  Darwin) lib_name=libricemath_dynamics_capi.dylib ;;
  MINGW* | MSYS* | CYGWIN*) lib_name=ricemath_dynamics_capi.dll ;;
  *) lib_name=libricemath_dynamics_capi.so ;;
esac
lib="$PWD/target/release/$lib_name"
test -f "$lib" || fail "the build did not make $lib"
mkdir -p target/php

echo "PHP: php -l"
find php -name '*.php' | sort | while read -r f; do php -l "$f" >/dev/null || fail "php -l failed: $f"; done

# The replay reads the reference tables that the Java step reads (tests/fixtures); no earlier step writes data.
echo "PHP: tests"
for t in coverage replay errors uncertain wrappers loader page; do
  echo "-- $t"
  RICEMATH_DYNAMICS_LIB="$lib" php -d ffi.enable=1 "php/tests/$t.php"
done

echo "PHP: example of php/README.md, output as in the page"
mkdir -p target/php/vendor
cat > target/php/vendor/autoload.php <<'PHPEOF'
<?php
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Dynamics\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__, 3) . '/php/src/' . substr($class, strlen($prefix)) . '.php';
    }
});
PHPEOF
awk '/^```php$/ {block=1; next} block && /^```$/ {exit} block {print}' php/README.md > target/php/example.php
awk '/^<!-- expected output of the php example of php\/README.md -->$/ {marker=1; next}
     marker && /^```text$/ {block=1; marker=0; next}
     block && /^```$/ {exit}
     block {print}' php/README.md > target/php/example.expected
test -s target/php/example.php
test -s target/php/example.expected
RICEMATH_DYNAMICS_LIB="$lib" php -d ffi.enable=1 target/php/example.php > target/php/example.actual
diff -u target/php/example.expected target/php/example.actual
echo "PHP gate ok"
