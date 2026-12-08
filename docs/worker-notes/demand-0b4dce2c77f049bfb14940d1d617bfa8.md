# Worker notes: DYN-PYPI-NAME-PYRMATH (demand-0b4dce2c77f049bfb14940d1d617bfa8)

- Plan: run the owner's rename script (git mv of pyrm* paths, then perl rewrite of tracked files naming the old prefix).
- Add gate step `Python: package name prefix is pyrmath` before the first Python step in tools/gate.sh.
- Fix the post-check lint findings (ruff I001, pyright unknown imports, vulture unused OPTIONAL_FIELDS) without changing behaviour.
- Run tools/gate.sh and confirm GATE GREEN as the last line.
