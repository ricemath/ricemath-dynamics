# Worker notes: DYN-SVERIF-FIX-R3-1-CORE-FRESH-POINTS

Plan: read tests/sverif.rs and tools/sverif/fresh_points.py, check what fresh points and
independent scans (D4.3, D4.4, D4.9) already exist, fill gaps (ten points per core function,
f32 and f64), regenerate the TSV with the generator, run the focused test and tools/gate.sh.
Why: the task asks for fresh independent oracle points and independent scans; tests only.

- start: surveying existing files.
- generator: ten points per function (free: ten per zeta incl. 1e4; added rect pulse and ramp),
  plus scan_peak/scan_step/scan_half_power rows (golden section, grid, bisection; no closed form).
- tests/sverif.rs: replay 170 rows f32/f64, count check, independent_scans_f32/f64. 55 tests pass.
- next: report.md update, then tools/gate.sh.
