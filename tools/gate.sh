#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN". Missing required tools or Rust targets are errors. ARM64 checks are optional.
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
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
for tool in c++ cargo cc clang-tidy cppcheck dotnet g++ gcc cobc gfortran go gofumpt goimports golangci-lint java javac javadoc nm node perl perlcritic perltidy podchecker prove python3 R ruff Rscript rustup staticcheck tsc; do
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

step "vendored shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "NOTICE: current licence texts of the compiled crates; npm and C archive carry it"
python3 -I tools/third_party_notices.py || fail "NOTICE is old (python3 -I tools/third_party_notices.py --write)"
python3 -I tools/check_notice_copies.py || fail "NOTICE is not copied with the npm package or the C archive"

step "workflow actions are pinned by full commit hash"
pin_re='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-f]{40} # [^[:space:]].*$'
for wf in .github/workflows/*.yml; do
  [ -e "$wf" ] || continue
  while IFS= read -r line; do
    printf '%s\n' "$line" | grep -Eq "$pin_re" || fail "$wf: action is not pinned by full commit hash: $line"
  done < <(grep -E '^[[:space:]]*(-[[:space:]]+)?uses:' "$wf" || true)
done

step "Python source package workflows use the licence-safe builder"
python3 -I tools/check_sdist_workflows.py || fail "a workflow runs maturin sdist directly"

step "wheels.yml: py-v* trigger, publish job with trusted publishing"
python3 -I - <<'PY' || fail "wheels.yml: publish job check"
# Plain text parse of .github/workflows/wheels.yml. Standard library only.
import re
import sys
from pathlib import Path

WF = Path(".github/workflows/wheels.yml")
text = WF.read_text(encoding="utf-8")
lines = text.splitlines()
problems = []

# Trigger: tags py-v* only, plus workflow_dispatch; no v* tag trigger.
tags = [re.match(r'^\s+tags:\s*(.*)$', ln).group(1) for ln in lines if re.match(r'^\s+tags:', ln)]
if tags != ['["py-v*"]']:
    problems.append(f"trigger tags are not [\"py-v*\"]: {tags}")
if not re.search(r'^  workflow_dispatch:\s*$', text, re.M):
    problems.append("workflow_dispatch trigger is missing")

# Split the jobs: a job key sits at two spaces of indent under "jobs:".
jobs = {}
current = None
in_jobs = False
for ln in lines:
    if ln == "jobs:":
        in_jobs = True
        continue
    if not in_jobs:
        continue
    m = re.match(r'^  ([A-Za-z0-9_-]+):\s*$', ln)
    if m:
        current = m.group(1)
        jobs[current] = []
    elif current is not None:
        jobs[current].append(ln)
# A job whose uploaded artifacts are all named extra-* is not published: publish need not wait for it.
def only_extra(body):
    uploads = []
    for i, ln in enumerate(body):
        if "actions/upload-artifact@" in ln:
            for nxt in body[i + 1:i + 6]:
                m = re.match(r'^\s+name:\s*(.+?)\s*$', nxt)
                if m:
                    uploads.append(m.group(1))
                    break
    return bool(uploads) and all(u.startswith("extra-") for u in uploads)

for required in ("sdist", "freethreaded"):
    if required not in jobs:
        problems.append(f"job {required} is missing")
    elif not only_extra(jobs[required]):
        problems.append(f"job {required} must upload only artifacts named extra-*")
build_jobs = [name for name in jobs if name != "publish" and not only_extra(jobs[name])]
if "publish" not in jobs:
    problems.append("job publish is missing")
else:
    pub = "\n".join(jobs["publish"])
    needs = re.search(r'^    needs:\s*(.*)$', pub, re.M)
    if not needs or not needs.group(1).strip():
        problems.append("job publish has no needs")
    else:
        needed = [n.strip() for n in re.sub(r'[\[\]]', '', needs.group(1)).split(",")]
        for name in build_jobs:
            if name not in needed:
                problems.append(f"job publish does not need build job {name}")
    if "startsWith(github.ref, 'refs/tags/py-v')" not in pub:
        problems.append("job publish is not limited to refs/tags/py-v")
    if not re.search(r'^      name: pypi\s*$', pub, re.M):
        problems.append("job publish environment is not pypi")
    if not re.search(r'^      url: https://pypi\.org/p/pyrmathdynamics\s*$', pub, re.M):
        problems.append("job publish environment url is not https://pypi.org/p/pyrmathdynamics")
    if "pypa/gh-action-pypi-publish@" not in pub or "packages-dir: dist" not in pub:
        problems.append("job publish does not publish dist with pypa/gh-action-pypi-publish")
    if "pyproject.toml" not in pub or "GITHUB_REF_NAME" not in pub:
        problems.append("job publish has no version check against the tag")
    if "wheels-*" not in pub:
        problems.append("job publish does not download the wheels-* artifacts")

# id-token: write only in the publish job.
for name, body in jobs.items():
    has = any("id-token: write" in ln for ln in body)
    if has and name != "publish":
        problems.append(f"job {name} has id-token: write")
    if name == "publish" and not has:
        problems.append("job publish has no id-token: write")

# Every uses line is pinned to 40 hex characters.
for ln in lines:
    if re.match(r'^\s*(-\s+)?uses:', ln) and not re.search(r'@[0-9a-f]{40} # \S', ln):
        problems.append(f"unpinned action: {ln.strip()}")

if problems:
    print("\n".join(problems), file=sys.stderr)
    sys.exit(1)
PY

step "workflows: no retired macOS runner (macos-13, macos-14)"
python3 -I - <<'PY' || fail "workflows: retired macOS runner"
import re
import sys
from pathlib import Path

# GitHub retired these runners. Use macos-15-intel (x86_64) and macos-15 (arm64).
RETIRED = re.compile(r"\bmacos-1[34]\b")


def retired_lines(name, text):
    return [f"{name}:{n}: retired macOS runner (use macos-15-intel or macos-15)"
            for n, line in enumerate(text.splitlines(), 1) if RETIRED.search(line)]


# Self-test: the check fails on a retired runner and accepts the current ones.
assert len(retired_lines("t.yml", "    runs-on: macos-13\n")) == 1
assert len(retired_lines("t.yml", "    os: macos-14\n")) == 1
assert retired_lines("t.yml", "os: macos-15-intel\nos: macos-15\nos: macos-latest\n") == []

errors = []
for path in sorted(Path(".github/workflows").glob("*.y*ml")):
    errors += retired_lines(str(path), path.read_text(encoding="utf-8"))
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
PY

step "workflows: action pins are real commit shas"
python3 -I tools/check_action_pins.py || fail "workflows: action pins"

step "release workflow: copy and append targets have no wildcard directory component"
python3 -I tools/check_release_core_copy.py --self-test || fail "release workflow: check self-test"
python3 -I tools/check_release_core_copy.py .github/workflows/release-ci.yml || fail "release workflow: wildcard target"

step "npm workflow: tag-only publish, manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test || fail "npm workflow: self-test"
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml || fail "npm workflow: .github/workflows/npm.yml"

step "user text: no plan row, no task name, no task prefix on user pages and spec citations"
python3 -I tools/check_user_text.py --self-test || fail "user text: self-test"
python3 -I tools/check_user_text.py || fail "user text: work-planning words in user text"

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY' || fail "release files: CITATION.cff and .zenodo.json"
# Release metadata: owner fields stay empty. Standard library only.
import json
import sys
from pathlib import Path

OWNER_FIELDS = ("orcid", "doi", "date-released")


def die(msg):
    print(msg, file=sys.stderr)
    sys.exit(1)


def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


def citation_problems(text):
    problems = []
    top = {}
    for lineno, raw in enumerate(text.splitlines(), 1):
        if raw.strip() == "" or raw.lstrip().startswith("#"):
            continue
        body = raw.strip()
        if body.startswith("- "):
            body = body[2:].strip()
        if ":" not in body:
            continue
        key, _, value = body.partition(":")
        key = key.strip()
        if not key.replace("-", "").replace("_", "").isalnum():
            continue
        value = unquote(value)
        if raw[:1] not in " \t-":
            top[key] = value
        if key in OWNER_FIELDS and value != "":
            problems.append(f"CITATION.cff:{lineno}: {key} is not empty")
    if top.get("cff-version") != "1.2.0":
        problems.append("CITATION.cff cff-version is not 1.2.0")
    if top.get("title", "") == "":
        problems.append("CITATION.cff title is missing")
    if top.get("license") != "MIT OR Apache-2.0":
        problems.append('CITATION.cff license is not "MIT OR Apache-2.0"')
    return top, problems


citation_path = Path("CITATION.cff")
zenodo_path = Path(".zenodo.json")
if not citation_path.is_file():
    die("CITATION.cff is missing")
if not zenodo_path.is_file():
    die(".zenodo.json is missing")
top, problems = citation_problems(citation_path.read_text(encoding="utf-8"))
try:
    zenodo = json.loads(zenodo_path.read_text(encoding="utf-8"))
except json.JSONDecodeError as exc:
    die(f".zenodo.json is not JSON: {exc}")
if not isinstance(zenodo, dict):
    problems.append(".zenodo.json is not a JSON object")
else:
    title = top.get("title", "")
    if title == "" or zenodo.get("title") != title:
        problems.append(".zenodo.json title does not equal the title of CITATION.cff")
    if zenodo.get("license") != "MIT OR Apache-2.0":
        problems.append('.zenodo.json license is not "MIT OR Apache-2.0"')
    if zenodo.get("doi") != "":
        problems.append(".zenodo.json doi must be an empty string")
    if zenodo.get("publication_date") != "":
        problems.append(".zenodo.json publication_date must be an empty string")
    creators = zenodo.get("creators")
    if not isinstance(creators, list):
        problems.append(".zenodo.json creators is not a list")
    else:
        for index, creator in enumerate(creators):
            orcid = creator.get("orcid") if isinstance(creator, dict) else None
            if orcid != "":
                problems.append(
                    f".zenodo.json creators[{index}] orcid must be an empty string"
                )
if problems:
    die("\n".join(problems))
PY

step "crates.io package: file list and size"
python3 -I - <<'PY' || fail "crates.io package: file list and size"
# The crates.io package holds the crate and its release files only. Standard library only.
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
ALLOWED_DIRS = ("src/", "tests/", "examples/")
# Files outside the list above that a test reads (Cargo.toml, key include).
EXTRA = (
    "PLAN.md", "docs/validation-report.json", "tools/lint/check_fn_docs.py",
    "tools/lint/check_lints.py",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def die(msg):
    print(msg, file=sys.stderr)
    sys.exit(1)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    die(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and p not in EXTRA and not p.startswith(ALLOWED_DIRS)]
if bad:
    die("crates.io package has a path that is not allowed: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    die("crates.io package lacks a required file: " + ", ".join(missing))
fd, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(fd)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            if os.path.isfile(p):
                tar.add(p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    die(f"crates.io package archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack it and run its tests as a user gets them"
python3 -I - <<'PY' || fail "crates.io package: tests of the unpacked package"
# Packs the crate, unpacks it outside the repository and runs cargo test there with a PATH that
# has no python3, node or git. Standard library only.
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
target = os.path.join(repo, "target", "package-test")
patch = "patch.crates-io.ricemath-core.path=" + '"' + os.path.join(repo, "vendor", "generated", "num-core") + '"'
# A test binary of an earlier unpack holds the folder name of that unpack (CARGO_MANIFEST_DIR) and the
# files of a package have old times, so cargo would keep it. Start from an empty target folder.
shutil.rmtree(target, ignore_errors=True)
for old in glob.glob(os.path.join(repo, "target", "package", "ricemath-dynamics-*.crate")):
    os.remove(old)
run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", patch],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    print(run.stdout + run.stderr, file=sys.stderr)
    sys.exit("cargo package failed")
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-dynamics-*.crate"))
if len(crates) != 1:
    sys.exit(f"expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    dirs = glob.glob(os.path.join(work, "ricemath-dynamics-*"))
    if len(dirs) != 1:
        sys.exit("the package has no single top folder")
    thin = os.path.join(work, "thin-bin")
    os.mkdir(thin)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(thin, name))
    for name in ("python3", "node", "git"):
        path = os.path.join(thin, name)
        with open(path, "w") as handle:
            handle.write(f'#!/bin/sh\necho "{name}: not available in the package test" >&2\nexit 127\n')
        os.chmod(path, 0o755)
    shutil.copytree(os.path.join(repo, "vendor", "generated", "num-core"), os.path.join(dirs[0], "num-core-vendor"))
    unpacked_patch = 'patch.crates-io.ricemath-core.path="num-core-vendor"'
    env = dict(os.environ, PATH=thin, CARGO_TARGET_DIR=target)
    env.setdefault("HOME", os.path.expanduser("~"))
    env["RUSTUP_HOME"] = os.environ.get("RUSTUP_HOME", os.path.join(os.path.expanduser("~"), ".rustup"))
    env["CARGO_HOME"] = os.environ.get("CARGO_HOME", os.path.join(os.path.expanduser("~"), ".cargo"))
    test = subprocess.run(
        ["cargo", "test", "--offline", "--config", unpacked_patch],
        cwd=dirs[0], env=env, capture_output=True, text=True, check=False,
    )
    out = test.stdout + test.stderr
    if test.returncode != 0:
        print(out, file=sys.stderr)
        sys.exit(f"cargo test in the unpacked package failed (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", out))
    print(f"unpacked package: {total} tests passed")
    if total == 0:
        sys.exit("the unpacked package ran no test")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "source register: every public function has its sources and method (standard-library check)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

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

export RICEMATH_REPO_TESTS=1
step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "cargo test --features simd (SIMD kernels equal the scalar kernels)"
cargo test --offline --locked $J --features simd
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings

step "ARM64 gate regression tests"
node --test tests/gate-neon.mjs

step "cargo clippy for aarch64-unknown-linux-gnu with the feature simd (NEON kernels)"
if rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
  step "batch tests under qemu-aarch64 (NEON kernels equal the scalar kernels)"
  if command -v qemu-aarch64 >/dev/null && command -v aarch64-linux-gnu-gcc >/dev/null; then
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
      cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --test batch
  else echo "SKIPPED: qemu-aarch64 or aarch64-linux-gnu-gcc is missing"; fi
else echo "SKIPPED: ARM64 checks need the aarch64-unknown-linux-gnu target"; fi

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
sed -n 's/^[a-z0-9_ *]*\(rm_dynamics_[a-z0-9_]*\)(.*);$/\1/p' capi/include/ricemath_dynamics.h capi/include/ricemath_dynamics_uncertain.h | sort > target/capi/header.names
nm -g --defined-only target/release/libricemath_dynamics_capi.a 2>/dev/null | awk '$2 == "T" && $3 ~ /^rm_dynamics_/ {print $3}' | sort > target/capi/symbols.names
test -s target/capi/header.names
diff -u target/capi/header.names target/capi/symbols.names
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_dynamics_uncertain.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_dynamics_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
printf '#include "ricemath_dynamics.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_dynamics.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
step "C library: no_std static library (thumbv7em-none-eabihf)"
cargo rustc --offline --locked $J --release -p ricemath-dynamics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_dynamics_capi.a

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -D_POSIX_C_SOURCE=200809L -I capi/include capi/tests/uncertain.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "Fortran: fpm test of fortran/ against the release C library"
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v fpm >/dev/null 2>&1 || fail "required tool fpm is missing"
(
  cd fortran
  export LIBRARY_PATH="$OLDPWD/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
  export LD_LIBRARY_PATH="$OLDPWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  export RICEMATH_FIXTURES="$OLDPWD/tests/fixtures"
  fpm test --profile release
)

step "COBOL: build and run the tests of cobol/ against the release C library"
cobc --version | head -1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || fail "required tool cobc must be GnuCOBOL 3 or later"
bash cobol/run_tests.sh

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
done
(cd go && go build -tags ricemath_capi ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/dynamics
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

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
node wasm/tests/uncertain.mjs target/wasm/ricemath_dynamics_wasm.wasm
node wasm/tests/coverage.mjs target/wasm/ricemath_dynamics_wasm.wasm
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
node --test wasm/tests/readme.mjs

step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so that this file does not name it.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Java: javac -Xlint:all -Werror, tests under java/src/test/java over the release C library, javadoc -Xdoclint:all"
# Java 22 or newer is required (final Foreign Function and Memory API); no tool is installed or downloaded here.
java_major=$(java -version 2>&1 | sed -n 's/^[a-z]* version "\([0-9]*\).*/\1/p' | head -n 1)
[ "${java_major:-0}" -ge 22 ] || fail "required Java 22 or newer (java, javac, javadoc) is not installed"
mkdir -p target/java/main target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/main $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/main -d target/java/test $(find java/src/test/java -name '*.java' | sort)
for jtest in CoverageTest ReplayTest ErrorTest ThreadTest PlatformTest UncertainTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.dynamics.lib="$PWD/target/release/libricemath_dynamics_capi.so" -cp target/java/main:target/java/test "com.ricemath.dynamics.$jtest"
done
java --enable-native-access=ALL-UNNAMED -Dricemath.dynamics.lib="$PWD/target/release/libricemath_dynamics_capi.so" -cp target/java/main:target/java/test com.ricemath.dynamics.ReadmeExample > target/java/example.actual
awk '/^<!-- expected output of java\/src\/test\/java\/com\/ricemath\/dynamics\/ReadmeExample.java -->$/ {marker=1; next}
     marker && /^```text$/ {block=1; marker=0; next}
     block && /^```$/ {exit}
     block {print}' java/README.md > target/java/example.expected
test -s target/java/example.expected
diff -u target/java/example.expected target/java/example.actual
# Jar for this platform, built with the jar tool; the replay runs from it with no property and no library path.
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) java_platform=linux-x86_64 ;;
  Linux-aarch64) java_platform=linux-aarch64 ;;
  Darwin-x86_64) java_platform=macos-x86_64 ;;
  Darwin-arm64) java_platform=macos-aarch64 ;;
  *) fail "Java jar: unknown platform $(uname -s)-$(uname -m)" ;;
esac
java_lib=""
for candidate in target/release/libricemath_dynamics_capi.so target/release/libricemath_dynamics_capi.dylib; do
  if [ -f "$candidate" ]; then java_lib=$candidate; break; fi
done
test -n "$java_lib"
bash java/build-jar.sh target/java/ricemath-dynamics.jar target/java/main "$java_platform=$java_lib"
jar --list --file target/java/ricemath-dynamics.jar | grep -q "^native/$java_platform/$(basename "$java_lib")$" || fail "Java jar: library missing"
mkdir -p target/java/jartest
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-dynamics.jar -d target/java/jartest $(find java/src/test/java -name '*.java' | sort)
# ErrorTest expects a missing library, so the jar run leaves it out.
for jtest in CoverageTest ReplayTest ThreadTest PlatformTest; do
  env -u RICEMATH_DYNAMICS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-dynamics.jar:target/java/jartest "com.ricemath.dynamics.$jtest"
done
python3 -I - <<'PY' || fail "java/pom.xml or .github/workflows/maven.yml check"
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
text = Path("Cargo.toml").read_text(encoding="utf-8")
cargo = re.search(r'^version = "([^"]+)"', text, re.M).group(1)
for tag in ("groupId", "artifactId", "version", "name", "description", "url"):
    if not (root.findtext(f"m:{tag}", namespaces=ns) or "").strip():
        sys.exit(f"pom.xml: missing {tag}")
if root.findtext("m:version", namespaces=ns) != cargo:
    sys.exit("pom.xml: version differs from Cargo.toml")
if root.findtext("m:groupId", namespaces=ns) != "com.ricemath" or root.findtext("m:artifactId", namespaces=ns) != "ricemath-dynamics":
    sys.exit("pom.xml: coordinates")
if len(root.findall("m:licenses/m:license", ns)) != 2 or not root.findall("m:developers/m:developer", ns) or root.find("m:scm/m:url", ns) is None:
    sys.exit("pom.xml: licenses, developers or scm")
if root.find("m:dependencies", ns) is not None:
    sys.exit("pom.xml: no dependency allowed")
wf = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
if "tags: ['v*']" not in wf or "environment: maven-central" not in wf or "uses: ricemath/" in wf:
    sys.exit("maven.yml: trigger, environment or uses")
for line in wf.splitlines():
    if "uses:" in line and not re.search(r"@[0-9a-f]{40} # ", line):
        sys.exit(f"maven.yml: unpinned: {line}")
PY
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/doc $(find java/src/main/java -name '*.java' | sort) > target/java/javadoc.log 2>&1 || { cat target/java/javadoc.log; fail "javadoc failed"; }
if grep -qi 'warning' target/java/javadoc.log; then cat target/java/javadoc.log; fail "javadoc has a warning"; fi

step "C#: dotnet build with no package source, dotnet format, console tests over the release C library"
command -v dotnet >/dev/null 2>&1 || fail "required tool dotnet is not installed (install the .NET 10 SDK; the gate does not install it)"
mkdir -p target/csharp
dotnet build csharp/src/RiceMath.Dynamics.csproj -c Release -o target/csharp/main --nologo -v q -p:RestoreSources=
dotnet build csharp/tests/RiceMath.Dynamics.Tests.csproj -c Release -o target/csharp/test --nologo -v q -p:RestoreSources=
dotnet format csharp/src/RiceMath.Dynamics.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Dynamics.Tests.csproj --verify-no-changes --no-restore
RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so" dotnet target/csharp/test/RiceMath.Dynamics.Tests.dll

step "nuget.yml: v* tag only publishes, pinned actions, no foreign workflow, environment nuget"
python3 -I - <<'PY' || fail "nuget.yml check"
import re
import sys
from pathlib import Path

text = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
lines = text.splitlines()
if "tags: ['v*']" not in text or re.search(r"^\s+branches:", text, re.M) or "pull_request" in text:
    sys.exit("nuget.yml: trigger must be the v* tag and workflow_dispatch only")
uses = [line for line in lines if re.match(r"\s*(-\s+)?uses:", line)]
if not uses:
    sys.exit("nuget.yml: no uses lines")
for line in uses:
    if not re.search(r"uses:\s+[\w.-]+/[\w.-]+(/[\w./-]+)?@[0-9a-f]{40} # \S", line):
        sys.exit("nuget.yml: unpinned: " + line)
    if re.search(r"uses:\s+ricemath/", line) or ".github/workflows/" in line:
        sys.exit("nuget.yml: uses a workflow of another repository: " + line)
pub = text[text.index("\n  publish:"):]
if "environment: nuget" not in pub or "startsWith(github.ref, 'refs/tags/v')" not in pub:
    sys.exit("nuget.yml: publish job needs the environment nuget and the v* tag condition")
if text.count("nuget push") != 1 or "nuget push" not in pub:
    sys.exit("nuget.yml: only the publish job may push")
PY

step "C#: dotnet pack with the C library of this platform, replay against the local package only"
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) cs_rid=linux-x64 ;;
  Linux-aarch64 | Linux-arm64) cs_rid=linux-arm64 ;;
  Darwin-x86_64) cs_rid=osx-x64 ;;
  Darwin-arm64) cs_rid=osx-arm64 ;;
  *) fail "C# package: no runtime identifier for this platform" ;;
esac
rm -rf target/nupkg target/nuget-stage target/csharp-pkg
mkdir -p "target/nuget-stage/$cs_rid/native" target/nupkg
cp target/release/libricemath_dynamics_capi.so "target/nuget-stage/$cs_rid/native/" 2>/dev/null \
  || cp target/release/libricemath_dynamics_capi.dylib "target/nuget-stage/$cs_rid/native/" \
  || fail "C# package: the release C library is missing"
dotnet pack csharp/src/RiceMath.Dynamics.csproj -c Release -o target/nupkg --nologo -v q -p:RestoreSources= \
  -p:NativeRuntimesDir="$PWD/target/nuget-stage"
test -f "target/nupkg/RiceMath.Dynamics.$cs_version.nupkg" || fail "C# package: version is not the version of Cargo.toml ($cs_version)"
python3 -I - "target/nupkg/RiceMath.Dynamics.$cs_version.nupkg" "$cs_version" "$cs_rid" <<'PY' || fail "C# package metadata"
import re
import sys
import zipfile

path, version, rid = sys.argv[1:4]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    nuspec = z.read("RiceMath.Dynamics.nuspec").decode("utf-8")
need = [
    r"<id>RiceMath\.Dynamics</id>",
    "<version>" + re.escape(version) + "</version>",
    r"<license type=\"expression\">MIT OR Apache-2\.0</license>",
    r"<readme>README\.md</readme>",
    r"<repository [^>]*url=\"https://github\.com/ricemath/ricemath-dynamics\"",
    r"<projectUrl>https://ricemath\.com/?</projectUrl>",
]
for pattern in need:
    if not re.search(pattern, nuspec):
        sys.exit("nuspec lacks " + pattern)
if "<dependency " in nuspec:
    sys.exit("nuspec has a package dependency")
if "README.md" not in names or not any(n.startswith("runtimes/" + rid + "/native/") for n in names):
    sys.exit("package lacks the readme or the C library of " + rid)
if not any(n.endswith("RiceMath.Dynamics.xml") for n in names):
    sys.exit("package lacks the XML documentation")
PY
dotnet build csharp/tests/RiceMath.Dynamics.Tests.csproj -c Release -o target/csharp-pkg --nologo -v q \
  -p:PackageVersionUnderTest="$cs_version" -p:RestoreSources="$PWD/target/nupkg" -p:RestorePackagesPath="$PWD/target/nuget-cache"
env -u RICEMATH_DYNAMICS_LIB dotnet target/csharp-pkg/RiceMath.Dynamics.Tests.dll

step "Python package: lint and format"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python pyo3 package: format, clippy with the copied lints, build of pyrmathdynamics._native_pyo3"
# Own workspace (excluded by the root [workspace]); never skipped: cargo is a required tool.
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --all-targets --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
test -f target/pyo3/release/lib_native_pyo3.so || fail "pyo3: target/pyo3/release/lib_native_pyo3.so was not built"
export RICEMATH_DYNAMICS_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so"
step "Python package: pytest against the release C library"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_DYNAMICS_BACKEND=ctypes PYTHONPATH=python RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so" RICEMATH_DYNAMICS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
step "Python package: pyright --verifytypes reports 100 percent (the public types are complete)"
# Never skipped: pyright is required for this step. The check runs after the generated files exist.
command -v pyright >/dev/null 2>&1 || fail "pyright is not installed: verifytypes cannot run (install pyright)"
PYTHONPATH=python pyright --verifytypes pyrmathdynamics --ignoreexternal \
  | tee target/python-verifytypes.txt >/dev/null || fail "pyright --verifytypes: a public name lacks a complete type (see target/python-verifytypes.txt)"
grep -q 'Type completeness score: 100%' target/python-verifytypes.txt || fail "pyright --verifytypes: completeness is below 100 percent"

step "Python: maturin wheel build, install and replay through pyrmathdynamics._native_pyo3"
# Never skipped: maturin is required. The wheel holds the pyo3 module and the ctypes layer with
# the C library (pyrmathdynamics/_lib/, copied here and removed after the build).
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathdynamics/_lib
mkdir -p python/pyrmathdynamics/_lib
cp target/release/libricemath_dynamics_capi.so python/pyrmathdynamics/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --quiet --release --offline --locked --compatibility linux --target-dir ../target/pyo3 -o ../target/wheels)
rm -rf python/pyrmathdynamics/_lib
shopt -s nullglob
wheels=(target/wheels/*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || fail "wheel: expected exactly one wheel, found ${#wheels[@]}"
wheel_file=${wheels[0]}
case "${wheel_file##*/}" in
  pyrmathdynamics-0.1.2-cp311-abi3-linux_*.whl) ;;
  *) fail "wheel: unexpected name $wheel_file" ;;
esac
wheel_list=$(python3 -I -m zipfile -l "$wheel_file")
grep -q 'pyrmathdynamics/_native_pyo3[^ ]*\.so' <<<"$wheel_list" || fail "wheel: $wheel_file holds no pyo3 module"
grep -q 'pyrmathdynamics/_lib/[^ ]*ricemath_dynamics_capi' <<<"$wheel_list" \
  || fail "wheel: $wheel_file holds no pyrmathdynamics/_lib/ C library"
grep -q 'pyrmathdynamics/_native\.py' <<<"$wheel_list" || fail "wheel: $wheel_file holds no ctypes layer"
cmp -s LICENSE-MIT python/LICENSE-MIT || fail "python/LICENSE-MIT differs from LICENSE-MIT"
cmp -s LICENSE-APACHE python/LICENSE-APACHE || fail "python/LICENSE-APACHE differs from LICENSE-APACHE"
cmp -s NOTICE python/NOTICE || fail "python/NOTICE differs from NOTICE"
python3 -I - "$wheel_file" <<'PY' || fail "wheel: licence files differ from the root files"
# The wheel holds LICENSE-MIT, LICENSE-APACHE and NOTICE equal to the root files. Standard library only.
import sys
import zipfile
from pathlib import Path

wheel = zipfile.ZipFile(sys.argv[1])
problems = []
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    members = [m for m in wheel.namelist() if m.endswith(f".dist-info/licenses/{name}")]
    if len(members) != 1:
        problems.append(f"{name}: {len(members)} copies in the wheel")
    elif wheel.read(members[0]) != Path(name).read_bytes():
        problems.append(f"{name} in the wheel differs from {name}")
if problems:
    raise SystemExit("; ".join(problems))
PY
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --no-deps --no-index --quiet "$wheel_file"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  venv_python="$OLDPWD/target/wheel-venv/bin/python"
  env -u RICEMATH_DYNAMICS_LIB -u PYTHONPATH "$venv_python" -c \
    'import pathlib, sys, pyrmathdynamics as d, pyrmathdynamics._native_pyo3 as n; p = pathlib.Path(n.__file__).resolve(); sys.exit(0 if d.BACKEND == "pyo3" and pathlib.Path(sys.prefix).resolve() in p.parents else f"pyrmathdynamics uses {d.BACKEND}, {p}")'
  env -u RICEMATH_DYNAMICS_LIB -u PYTHONPATH -u RICEMATH_DYNAMICS_PYO3 RICEMATH_DYNAMICS_BACKEND=pyo3 \
    RICEMATH_DYNAMICS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$venv_python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir . \
    "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py::test_backend"
)

step "Python source package: contents, install without a built C library, replay, free-threaded check"
# The source package holds no built library: the ctypes layer loads the pyo3 module file.
python3 tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is out of date (run tools/gen_keep.py)"
rm -rf target/sdist-out
mkdir -p target/sdist-out
bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'PY' || fail "source package contents"
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
root = names[0].split("/")[0]
problems = []
for needed in ("src/lib.rs", "capi/src/lib.rs", "capi/Cargo.toml", "python/pyo3/src/lib.rs",
               "python/pyo3/src/keep.rs", "python/pyo3/Cargo.toml", "Cargo.toml", "Cargo.lock",
               "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if f"{root}/{needed}" not in names:
        problems.append(f"missing {needed}")
for needed in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    copies = [name for name in names if name == f"{root}/{needed}"]
    if len(copies) != 1:
        problems.append(f"{needed}: expected one root copy, found {len(copies)}")
problems += [f"built file {n}" for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if problems:
    sys.exit("; ".join(problems))
PY
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp -s "$name" "python/$name" || fail "sdist builder did not restore python/$name"
done
RICEMATH_DYNAMICS_RESULTS="$PWD/target/python/fixture_results.tsv" bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded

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

step "Perl: standalone tarball smoke test"
PERL_LIB="$PWD/target/release/libricemath_dynamics_capi.so"
PERL_BUILD=$(mktemp -d)
PERL_UNPACK=$(mktemp -d)
cp -R "$PWD/perl/." "$PERL_BUILD/"
(cd "$PERL_BUILD" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_BUILD/Math-RiceMath-Dynamics-v0.1.2.tar.gz" -C "$PERL_UNPACK"
(cd "$PERL_UNPACK/Math-RiceMath-Dynamics-v0.1.2" && perl Makefile.PL && RICEMATH_DYNAMICS_LIB="$PERL_LIB" make test)

step "R package: build against the release C library, install and run testthat (r/)"
Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-dynamics-capi
rm -rf target/r
mkdir -p target/r/lib target/r/build
cp -R r/. target/r/build/
rm -f target/r/build/src/*.o target/r/build/src/*.so
RM_INCLUDE="$PWD/capi/include" RM_LIBS="$PWD/target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm" R CMD INSTALL --no-test-load --library=target/r/lib target/r/build
R_LIBS="$PWD/target/r/lib" RICEMATH_FIXTURES="$PWD/tests/fixtures" Rscript -e 'library(testthat); library(ricemathdynamics); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then node excel/tools/addin.mjs functions-json --check; else echo "SKIPPED: excel/tools/addin.mjs or node missing"; fi

step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --moduleResolution NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --allowJs --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
  fi
else fail "tsc missing (RICEMATH_JS_TOOLS)"; fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@A-Za-z0-9/_-]+ -- [^ ]'; then
  fail "eslint-disable needs a rule and ' -- <reason>'"
fi
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else fail "eslint or typescript-eslint missing (RICEMATH_JS_TOOLS)"; fi
if command -v prettier >/dev/null 2>&1; then prettier --config excel/package.json --check excel; else fail "prettier missing (RICEMATH_JS_TOOLS)"; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs check-manifest; else echo "SKIPPED: excel/manifest.xml missing"; fi

step "Excel: custom functions under Node over the wasm module"
if command -v node >/dev/null 2>&1 && [ -f target/wasm/ricemath_dynamics_wasm.wasm ]; then
  RICEMATH_DYNAMICS_WASM="$PWD/target/wasm/ricemath_dynamics_wasm.wasm" RICEMATH_DYNAMICS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else fail "node or target/wasm missing"; fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && command -v tsc >/dev/null 2>&1; then node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: excel/tools/addin.mjs or tsc missing"; fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric; do require_tool "$tool"; done
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -v 'mh:ignore_style -- .\+'; then fail "mh:ignore_style without a reason"; fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([a-z_]+, "[a-z_]+", "[^"]+"\)'; then fail "pragma Justify without a reason"; fi

step "MATLAB: MEX gateway C lint"
require_tool mkoctfile
MEX_INC=$(mkoctfile -p OCTINCLUDEDIR)
MEX_FLAGS="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -O1 -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MEX_FLAGS -isystem "$MEX_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -O1 -std=c99 $MEX_FLAGS -isystem "$MEX_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MEX_FLAGS -I "$MEX_INC" --suppress=missingIncludeSystem matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
require_tool octave
require_tool mkoctfile
MATLAB_START=$SECONDS
cargo build --offline --locked $J --release -p ricemath-dynamics-capi
mkdir -p target/matlab
CFLAGS="-O2 -std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_dynamics_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/matlab/fixture_results.tsv 2> /dev/null
RICEMATH_DYNAMICS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB steps: build and tests took %s s\n' "$((SECONDS - MATLAB_START))"

step "Ada: missing-tool gate regression tests"
node --input-type=module <<'ADA_GATE_TESTS'
// Given no gprbuild, all Ada checks must skip without invoking other tools.
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('export RICEMATH_ADA_OBJ=', gate.indexOf("ADA_GATE_TESTS\n"));
const end = gate.indexOf('step "XLL:', start);
assert.ok(start >= 0 && end > start, "Ada gate section exists");
const section = gate.slice(start, end);
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprbuild or AUnit"];

for (const otherToolsPresent of [false, true]) {
  test(`no gprbuild, other Ada tools present: ${otherToolsPresent}`, () => {
    mkdirSync("target/ada/gate-tests", { recursive: true });
    const bin = mkdtempSync(resolve("target/ada/gate-tests/bin-"));
    const stub = (name, body) => {
      const file = resolve(bin, name);
      writeFileSync(file, `#!/bin/bash\n${body}\n`);
      chmodSync(file, 0o755);
    };
    stub("mkdir", "exit 0");
    if (otherToolsPresent) {
      for (const tool of ["gnatformat", "gnatcheck", "gnatprove"]) {
        stub(tool, "echo unexpected Ada tool invocation >&2; exit 73");
      }
    }
    const result = spawnSync("/bin/bash", ["-c",
      'set -euo pipefail\nJ="-j 2"\nstep() { :; }\n' + section +
      'printf "GATE GREEN\\n"\n'],
    { env: { PATH: bin }, encoding: "utf8" });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.deepEqual(result.stdout.trim().split("\n"),
      [...tools.map((tool) => `SKIPPED: ${tool}`), "GATE GREEN"]);
  });
}
const runWithStubs = (stubs) => {
  mkdirSync("target/ada/gate-tests", { recursive: true });
  const bin = mkdtempSync(resolve("target/ada/gate-tests/bin-"));
  for (const [name, body] of [["mkdir", "exit 0"], ...stubs]) {
    const file = resolve(bin, name);
    writeFileSync(file, `#!/bin/bash\n${body}\n`);
    chmodSync(file, 0o755);
  }
  return spawnSync("/bin/bash", ["-c",
    'set -euo pipefail\nstep() { :; }\n' + section],
  { env: { PATH: bin }, encoding: "utf8" });
};
test("AUnit compilation failure fails the gate", () => {
  const result = runWithStubs([
    ["gprls", "exit 0"],
    ["gprbuild", 'case "$*" in *RICEMATH_ADA_MODE=tests*) exit 73;; esac'],
  ]);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.ok(!result.stdout.includes("SKIPPED: gprbuild or AUnit"));
});
test("gprbuild present and gprls fails: exit 1 and the message names AUnit", () => {
  const result = runWithStubs([
    ["gprls", "exit 1"],
    ["gprbuild", "exit 0"],
  ]);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes("AUnit"), result.stderr);
  assert.ok(!result.stdout.includes("SKIPPED: gprbuild or AUnit"));
});
test("gprbuild present, AUnit present, test build fails: its exit code is kept", () => {
  const result = runWithStubs([
    ["gprls", "exit 0"],
    ["gprbuild", 'case "$*" in *RICEMATH_ADA_MODE=tests*) echo "compiler message" >&2; exit 5;; esac'],
  ]);
  assert.equal(result.status, 5, result.stdout + result.stderr);
  assert.ok(result.stderr.includes("compiler message"), result.stderr);
});
ADA_GATE_TESTS
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi

export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export RICEMATH_ADA_OBJ="$PWD/target/ada"
mkdir -p "$RICEMATH_ADA_OBJ/lib" "$RICEMATH_ADA_OBJ/libdir" "$RICEMATH_ADA_OBJ/tests"
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then (cd ada && gprbuild -P ricemath_dynamics.gpr -j2 -q); else echo "SKIPPED: gprbuild"; fi

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then (cd ada && gnatformat --check -P ricemath_dynamics.gpr && gnatformat --check -P ricemath_dynamics.gpr -XRICEMATH_ADA_MODE=tests); else echo "SKIPPED: gnatformat"; fi

step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then
  gc_rc=0
  (cd ada && gnatcheck -P ricemath_dynamics.gpr -rules -from=gnatcheck.rules >"$RICEMATH_ADA_OBJ/gnatcheck.console" 2>&1) || gc_rc=$?
  if [ "$gc_rc" -ne 0 ]; then
    echo "gnatcheck failed with exit $gc_rc"
    if [ -s "$RICEMATH_ADA_OBJ/lib/gnatcheck.out" ]; then cat "$RICEMATH_ADA_OBJ/lib/gnatcheck.out"; else cat "$RICEMATH_ADA_OBJ/gnatcheck.console"; fi
    exit "$gc_rc"
  fi
else echo "SKIPPED: gnatcheck"; fi

step "Ada: gnatprove level 2, silver"
if command -v gnatprove >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then (cd ada && gnatprove -P ricemath_dynamics.gpr -j2 --level=2 --mode=silver --warnings=error); else echo "SKIPPED: gnatprove"; fi

step "Ada: AUnit tests"
if command -v gprbuild >/dev/null 2>&1; then
  # Ask only for the test library: a fault of the project itself must fail below, not hide as a missing tool.
  if ! gprls -P aunit >/dev/null 2>&1; then
    printf 'gate: ERROR: AUnit is missing or its project aunit.gpr is not found (gprls -P aunit failed)\n' >&2
    exit 1
  fi
  (cd ada && gprbuild -P ricemath_dynamics.gpr -XRICEMATH_ADA_MODE=tests --implicit-with=aunit -j2 -q && "$RICEMATH_ADA_OBJ/tests/test_main")
else echo "SKIPPED: gprbuild or AUnit"; fi

step "XLL: capi static library (windows-gnu)"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_require() { require_tool "$XLL_CC"; require_target "$XLL_TARGET"; }
xll_require
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-dynamics-capi

step "XLL: cross build with -Werror"
xll_require
mkdir -p target/xll
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-dynamics-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_dynamics_capi.a"
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_dynamics.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c excel-xll/tests/uncertain.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe

step "Ada: uncertain forms (replay of tests/data/uncertain_reference.tsv)"
"$BASH" tools/ada_uncertain_check.sh

step "XLL: clang-tidy and cppcheck"
xll_require
require_tool clang-tidy
require_tool cppcheck
XLL_INCLUDE="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
for file in excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c excel-xll/tests/uncertain.c; do
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet "$file" -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
  cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src "$file"
done

step "XLL: UDF harness under wine"
xll_require
require_tool wine
node --test excel-xll/tests/runtime.mjs
node --test excel-xll/tests/coverage.mjs
cargo run --offline --locked $J --quiet -p ricemath-dynamics-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime target/xll/tmp
chmod 700 target/xll/runtime
# Linux procfs keeps socket paths short while all files stay in this checkout.
# Use the gate shell's cwd: the alias remains valid for Wine's child processes.
XLL_RUNTIME_ROOT="$PWD"
if [ "/proc/$$/cwd" -ef "$PWD" ]; then
  XLL_RUNTIME_ROOT="/proc/$$/cwd"
fi
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" XDG_RUNTIME_DIR="$XLL_RUNTIME_ROOT/target/xll/runtime" TMPDIR="$XLL_RUNTIME_ROOT/target/xll/tmp" wine target/xll/harness.exe target/xll/ricemath_dynamics.xll target/xll/fixture_results.tsv tests/fixtures

printf '\nGATE GREEN\n'
