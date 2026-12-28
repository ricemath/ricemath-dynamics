#!/usr/bin/env bash
# Visual Basic: builds the example and the test program over the C# assembly and the release C library,
# with no package source, then runs the code block of vb/README.md and the tests. Run by tools/gate.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-dynamics-capi
lib="$PWD/target/release/libricemath_dynamics_capi.so"
[ -f "$lib" ] || { echo "vb/gate.sh: $lib was not made" >&2; exit 1; }

# The replay data are the committed files of tests/fixtures and tests/data: the C# step reads the same files.
rm -rf target/vb
mkdir -p target/vb/nosrc target/vb/page

# The example is the first vb block of the page.
python3 -I - vb/README.md target/vb/page/Program.vb <<'PY'
import re, sys
m = re.search(r"```vb\n(.*?)```", open(sys.argv[1], encoding="utf-8").read(), re.DOTALL)
if not m:
    sys.exit("vb/gate.sh: vb/README.md has no vb block")
open(sys.argv[2], "w", encoding="utf-8").write(m.group(1))
PY

src="$PWD/target/vb/nosrc"
dotnet build vb/example/Example.vbproj -c Release -warnaserror -p:RestoreSources="$src" -p:ExampleSource="$PWD/target/vb/page/Program.vb" --nologo -v q
dotnet build vb/tests/RiceMath.Dynamics.Vb.Tests.vbproj -c Release -warnaserror -p:RestoreSources="$src" --nologo -v q

RICEMATH_DYNAMICS_LIB="$lib" dotnet target/vb/bin/Example/Example.dll > target/vb/example.out
cat target/vb/example.out
RICEMATH_DYNAMICS_LIB="$lib" dotnet target/vb/bin/RiceMath.Dynamics.Vb.Tests/RiceMath.Dynamics.Vb.Tests.dll
echo "Visual Basic: tests and example passed"
