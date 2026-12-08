# Worker notes: DYN-PYPI-NAME-PYRMATH

- Plan: run the owner's rename script as a perl helper (no xargs, no shell loops over computed paths), which does the git mv and the in-place text rewrite.
- Then add the gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step, written with split literals.
- Then run tools/gate.sh and confirm the last line is GATE GREEN and the wheel step is not SKIPPED.
