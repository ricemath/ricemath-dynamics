# Owner checklist: release 0.1.0

This is a preparation dry run. Nothing has been published or tagged. The owner does the first publish.
The crate remains a calculation library, not a design tool. Review the limitations below before release.

1. Review package contents and decide whether to include the roughly 0.5 MB of `tests/fixtures/`.
   Remove `publish = false` from `Cargo.toml` when ready to publish the name.
2. Run `tools/gate.sh`; require exit status 0 and the final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the final package file list.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish` for the first publication when satisfied with all checks.
6. Tag the published source revision `v0.1.0`.

## Package contents from this dry run

Command: `cargo package --offline --locked --list --allow-dirty`.
The generated `Cargo.toml` is Cargo's normalized manifest; `Cargo.toml.orig` preserves the original.
The list below records the command output, not a hand-selected package manifest.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-63a1c49b1acd48e0838de11047512bc5.md`
- `rust-toolchain.toml`
- `spec/central.yaml`
- `spec/damping.yaml`
- `spec/free.yaml`
- `spec/harmonic.yaml`
- `spec/modal.yaml`
- `spec/modes.yaml`
- `spec/newmark.yaml`
- `spec/piecewise.yaml`
- `spec/pulse.yaml`
- `spec/spectrum.yaml`
- `spec/system.yaml`
- `src/central.rs`
- `src/damping.rs`
- `src/error.rs`
- `src/float.rs`
- `src/free.rs`
- `src/harmonic.rs`
- `src/lib.rs`
- `src/modal.rs`
- `src/modes.rs`
- `src/newmark.rs`
- `src/piecewise.rs`
- `src/pulse.rs`
- `src/spectrum.rs`
- `src/system.rs`
- `tests/central.rs`
- `tests/common/mod.rs`
- `tests/damping.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/fixtures/records.tsv`
- `tests/free.rs`
- `tests/harmonic.rs`
- `tests/modal.rs`
- `tests/modes.rs`
- `tests/newmark.rs`
- `tests/piecewise.rs`
- `tests/pulse.rs`
- `tests/replay_guard.rs`
- `tests/spectrum.rs`
- `tests/system.rs`
- `tests/validation_report.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

Both `tests/fixtures/` and `tools/` are included. Fixture files total 542,672 bytes
(roughly 0.5 MB). The owner decides whether to keep them in the published package.
The required worker notes are also included in this dry run; review them before publication.

## Open points from PLAN.md

- Rust replay now checks the implemented items against the fixtures, including the committed validation
  report. The seed's lack of Rust implementations is resolved; it is not a release blocker.
- The float mirror uses host C math; the crate uses libm. The fixture factor 4 covers that difference.
- Pulse route S (Duhamel integral) covers f64 only; f32 has routes O and X.
- Newmark and central difference route X is coarse: scipy lsim gives the exact response, not the discrete
  method. Values farther than 0.1 of the scale are omitted (four values per file in the seed).
- No comparison with Chopra's worked examples: the book was not read.
- MSRV 1.85 is declared and checked by clippy's incompatible_msrv lint, but no 1.85 toolchain build
  has been performed. The owner should verify it before publication.
- No CI workflow exists; adding one is an owner step. Speed is not measured.

## Five owner decisions retained from PLAN.md

1. Chopra's book was not read (`read: none`). Methods are written from the mathematics and checked
   by two independent mpmath routes.
2. Duhamel response is covered by step, pulse, ramp and the exact integral for a load linear between
   samples. General numerical Duhamel quadrature is outside 0.1.
3. MDOF support is helpers only: modes, participation and SRSS/CQC peaks. Coupled MDOF time stepping,
   modal time-history superposition and non-classical damping remain later work.
4. Spectra are elastic SD, PSV and PSA only. Inelastic, total acceleration and design spectra are
   outside 0.1. Design code equations belong to ricemath-loads (STRUCT-8, owner decision D13).
5. Systems are linear only; nonlinear elastoplastic and bilinear SDOF are outside 0.1.

## crates.io package

`Cargo.toml` key `include` limits the package to the crate and its release files. The gate step
`crates.io package: file list and size` checks the list and the archive size. Its output line on
this tree (2026-12-07):

    crates.io package: 83 files, archive 560656 bytes

Extra paths of the `include` list (tuple `EXTRA` of the gate step), and the test that reads each:

- `PLAN.md`: `tests/fn_docs.rs`, test `readme_scope_names_the_shipped_extension_api`.
- `docs/validation-report.json`: `tests/validation_report.rs`, test `report_equals_the_committed_file`.
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs` (function `check`, run by `python3 -I`).
- `tools/lint/check_lints.py`: `tests/lint_standard.rs` (loaded by `runpy.run_path`).

Owner steps for trusted publishing, after the first publish by hand:

1. Remove `publish = false` from `Cargo.toml` for the first publish; `cargo publish --dry-run`
   in `.github/workflows/release.yml` refuses a crate that keeps it.
2. crates.io: crate settings, Trusted Publishing: add repository `ricemath/ricemath-dynamics-rust`,
   workflow `release.yml`, environment `crates-io`.
3. GitHub: repository settings, environments: add the environment `crates-io` with required reviewers.
4. A later version: set `version` in `Cargo.toml`, merge, then push the tag `v<version>`. The
   workflow publishes nothing for a version that is on crates.io.

Proof, run once (not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.26s``
- `cargo test --offline` in a copy of `package/ricemath-dynamics-0.1.0/` of the cargo target folder,
  in a temporary folder outside the repository, last line (32 `test result: ok` lines, 249 tests,
  no failure): `all doctests ran in 1.04s; merged doctests compilation took 0.98s`
