#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package into a new virtual environment (outside the repository),
# with no built C library, and runs the replay test on it. The ctypes layer must load the
# file of the pyo3 module.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)
dist=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || { echo "sdist check: results file $results is missing" >&2; exit 1; }
shopt -s nullglob
archives=("$dist"/*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "sdist check: expected one .tar.gz in $dist" >&2; exit 1; }
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$work"' EXIT
unset RICEMATH_DYNAMICS_LIB PYTHONPATH RICEMATH_DYNAMICS_PYO3
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/bin/python" ]; then py="$work/venv/bin/python"; else py="$work/venv/Scripts/python.exe"; fi
if python3 -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation --quiet "${archives[0]}"
else
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  root=("$work"/src/*/)
  (cd "${root[0]}" && maturin build --release --offline --quiet --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --quiet "$work"/wheels/*.whl
fi
mkdir "$work/run"
cd "$work/run"
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathdynamics/_lib" ]; then
  echo "sdist check: _lib/ exists in the installed package" >&2
  exit 1
fi
"$py" -I -c '
import pathlib, sys
import pyrmathdynamics._native as native
import pyrmathdynamics._native_pyo3 as module
loaded = pathlib.Path(native.LIB._name).resolve()
if loaded != pathlib.Path(module.__file__).resolve():
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file {module.__file__}")
'
RICEMATH_DYNAMICS_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib \
  --rootdir . "$repo/python/tests/test_replay.py"
echo "sdist check: ok"
