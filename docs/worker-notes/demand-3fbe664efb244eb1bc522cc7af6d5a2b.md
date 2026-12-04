Will inspect the fixture replay and Python wrapper against repository rules.
Will keep changes within the authorized replay test and wrapper, plus this required note.
Will retain C ABI error codes and compare normalized argument positions where required.
Will run focused Python checks and tools/gate.sh, recording replay counts and timings.
Existing replay covers all 38 operations; merged Rust producer now uses C argument positions. Building the release C library and native replay stream to establish current failures before edits.
Ruff check and format passed. Confirmed the inherited harmonic scalar fix and producer C ABI positions; focused Python suite is replaying the generated stream before deciding whether further fixes are needed.
Native fixture generation completed with END 7486. Existing code appears complete after the merged producer correction; awaiting focused replay timing before running the full gate.
