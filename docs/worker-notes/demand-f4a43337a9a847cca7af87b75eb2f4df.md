Plan: edit Cargo.toml include, gate.sh package-test step, release-ci.yml, test for yml, char->u8, changelog.
gate step + Cargo include exclusions written; iterating on package test
- 2026-12-26T15:30:13Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-f4a43337a9a847cca7af87b75eb2f4df.md, tools/gate.sh.
package test step passes (372 tests). next: release-ci.yml x2, yml test, u8 chars, changelog, ci-template.md
release-ci.yml x2 + cross.toml written; next: yml test, gate relative patch check, docs, changelog
all written and tested (package step 372 tests, release_ci_package 4 tests, aarch64 check ok); committing
