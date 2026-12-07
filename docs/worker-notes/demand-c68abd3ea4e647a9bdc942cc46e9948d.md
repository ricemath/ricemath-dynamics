# Worker notes: DYN-SVERIF-FIX-R3-1-CORE-FRESH-POINTS

Plan: read tests/sverif.rs and tools/sverif/fresh_points.py, check what fresh points and
independent scans (D4.3, D4.4, D4.9) already exist, fill gaps (ten points per core function,
f32 and f64), regenerate the TSV with the generator, run the focused test and tools/gate.sh.
Why: the task asks for fresh independent oracle points and independent scans; tests only.

- start: surveying existing files.
