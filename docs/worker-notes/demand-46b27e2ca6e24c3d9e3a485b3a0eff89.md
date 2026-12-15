Resolve the README merge conflict while retaining both branches' documentation intent.
Read the repository plan and provenance before changing the conflicted text.
Run focused documentation checks and the project gate; investigate the reported socket-path failure.
Leave Git metadata untouched so the launcher can commit the resolved tree.
README already retains Perl installation guidance and the Excel XLL link with no conflict markers; investigating the gate runtime paths before validation.
Started the full gate. The Wine step uses checkout-length runtime and temporary paths; preparing a Linux procfs alias that still points inside this workspace.
Regression tests first reproduced the overlong socket path in both checkout cases. Added a procfs cwd alias for Wine runtime paths and wired the test into the gate.
Both socket regression cases now pass in under one second total. The running full gate has passed initial lint checks and Rust tests; next verify Wine and final gate output.
POD and Perl documentation tests passed (180 assertions). Full gate stopped at staticcheck writing its default cache outside the writable workspace; rerun with workspace-local cache directories.
Direct Wine validation now gets past the long socket path but cannot create its server lock under read-only /run/user/1000. The full gate is rerunning with workspace-local Go caches.
Reviewed the final runtime change: no checks removed, files remain under target/xll, and the new tests bind a real Unix socket using the gate-provided path.
Full gate continues through Rust build variants and documentation examples with no new failures; Wine server-lock access remains the known sandbox limitation.
Rust default/no_std suites, doctests, microcontroller builds, and C smoke checks passed. Gate is rebuilding Go checks with writable local caches.
Go build/vet and formatting checks passed with local caches. Awaiting static analysis and the remaining binding checks; no source or fixture failures found.
The README resolution is verified and the socket-path fix has passing regression coverage. Remaining validation depends on the full gate and on Wine server access unavailable in this sandbox.
Final review: both README additions retained; no unmerged entries or whitespace errors. Socket tests and 180 Perl documentation assertions passed; full gate has not reached GATE GREEN and Wine requires writable server-lock access on the validation host.
