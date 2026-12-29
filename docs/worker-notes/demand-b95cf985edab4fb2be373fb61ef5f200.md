I will inspect the requested workflow and changelog files against the task scope.
I will replace only the shared gate image digest and add one changelog line.
I will verify old and new digest occurrences and run focused repository checks.
Found old digest only in ci.yml and gate-prerequisites.mjs; release-ci has no match.
Updated those two pins and added the requested Unreleased changelog line.
Focused Node suite passed all 66 tests; repository scan found no old digest.
Diff check passed; release-ci remains unchanged. Full gate skipped per run budget.
Final state: requested files updated, focused checks passed, factory will run full gate.
