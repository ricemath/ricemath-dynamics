# Worker notes: DYN-GATE-LINT-STEP-STOPS-ON-A-LINT-FAULT

- Plan: split the `&&` lint line in tools/gate.sh into two lines, run check_lints.py, fix reported faults without behaviour change, then prove the gate fails with a temporary noqa comment and is GATE GREEN after removal.
- Only touch tools/gate.sh and files check_lints.py names.
- Done: split line 30 of gate.sh. check_lints.py already passes (no faults to fix); self-test ok.
- Noqa proof: temporary `# noqa` in tools/check_fixtures.py made check_lints exit 1 (direct run). Full gate.sh run was refused by the permission check, so not run; comment removed, lint passes again.
- Last line: gate not fully run here; left for the owner's gate run.
