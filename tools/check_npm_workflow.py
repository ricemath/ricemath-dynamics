#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: tag-only publish, manual run is a dry run.

Standard library only. Usage:
  python3 tools/check_npm_workflow.py FILE
  python3 tools/check_npm_workflow.py --self-test
"""
import re
import sys

TAG_CHECK_VAR = "npm-v$"  # the tag check compares the tag with npm-v$version
PIN = re.compile(r"@[0-9a-f]{40} # \S")
USES = re.compile(r"^\s*(-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")


def check(text, name):
    """Return a list of 'name:line: message' strings. Line 0 means the whole file."""
    lines = text.splitlines()
    errors = []

    def err(line, msg):
        errors.append(f"{name}:{line}: {msg}" if line else f"{name}: {msg}")

    # Trigger: the tag pattern must be npm-v* only.
    tag_seen = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s+tags:", line):
            tag_seen = True
            value = line.split(":", 1)[1].strip()
            patterns = re.findall(r"['\"]([^'\"]+)['\"]", value) or [value]
            if patterns != ["npm-v*"]:
                err(number, f"tag pattern is not npm-v*: {value}")
    if not tag_seen:
        err(0, "no tags trigger: the tag pattern must be npm-v*")

    # Split the jobs. A job key sits at two spaces of indent under "jobs:".
    jobs = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if line == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            current = match.group(1)
            jobs[current] = []
        elif current is not None:
            jobs[current].append((number, line))

    for job, body in jobs.items():
        has_env = any(re.match(r"^    environment:\s*npm\s*$", ln) for _, ln in body)
        job_if = ""
        for _, ln in body:
            match = re.match(r"^    if:\s*(.*)$", ln)
            if match:
                job_if = match.group(1)
        for number, line in body:
            if "npm publish" not in line or "--dry-run" in line:
                continue
            if "github.ref_type == 'tag'" not in job_if:
                err(number, f"job {job}: npm publish without --dry-run can run on "
                            "workflow_dispatch (job if does not require a tag)")
            if "startsWith(github.ref_name, 'npm-v')" not in job_if:
                err(number, f"job {job}: npm publish is not limited to tags npm-v*")
            if not has_env:
                err(number, f"job {job}: npm publish has no environment: npm")

    # The tag/version check must compare the tag with npm-v plus package.json version.
    if not any("package.json" in ln for ln in lines):
        err(0, "tag/version check is missing: no read of wasm/js/package.json")
    if not any(TAG_CHECK_VAR in ln for ln in lines):
        err(0, "tag/version check is missing: no comparison of the tag with npm-v$version")

    # npm must be a fixed 11.x version, 11.5.1 or later.
    for number, line in enumerate(lines, 1):
        if "npm install -g npm@" in line:
            match = re.search(r"npm@(\d+)\.(\d+)\.(\d+)", line)
            if not match or tuple(int(x) for x in match.groups()) < (11, 5, 1) \
                    or int(match.group(1)) != 11:
                err(number, "npm version is not a fixed 11.x version of 11.5.1 or later")

    # Every action is pinned by a full commit sha with the version in a comment.
    for number, line in enumerate(lines, 1):
        if USES.match(line) and not PIN.search(line):
            err(number, f"action is not pinned by a 40-character sha: {line.strip()}")

    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm 11.5.1
        run: npm install -g npm@11.5.1
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: check the tag
        working-directory: wasm/js
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then exit 1; fi
      - name: publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test():
    name = "t.yml"
    assert check(GOOD, name) == [], check(GOOD, name)

    def mutate(old, new):
        assert old in GOOD, old
        return GOOD.replace(old, new, 1)

    cases = [
        # A publish without --dry-run can run on workflow_dispatch.
        (mutate("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
                "    if: always()"),
         "can run on workflow_dispatch"),
        # The publish job has no environment: npm.
        (mutate("    environment: npm\n", ""), "has no environment: npm"),
        # The tag pattern is not npm-v*.
        (mutate("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
        # The tag/version check is missing.
        (mutate('if [ "$TAG" != "npm-v$version" ]; then exit 1; fi',
                'exit 0'), "tag/version check is missing"),
        # An action is not pinned by a sha.
        (mutate("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4"), "not pinned by a 40-character sha"),
        # npm is not a fixed version of 11.5.1 or later.
        (mutate("npm install -g npm@11.5.1", "npm install -g npm@11"),
         "npm version is not a fixed 11.x"),
    ]
    for text, expected in cases:
        errors = check(text, name)
        assert any(expected in e for e in errors), (expected, errors)
        assert all(re.match(r"^t\.yml:\d+: ", e) for e in errors if "missing" not in e), errors
    print("check_npm_workflow.py: self-test passed")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check(text, path)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
