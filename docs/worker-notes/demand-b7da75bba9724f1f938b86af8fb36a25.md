I will inspect PLAN.md and the merged XLL documentation and harness against this packet.
I will preserve the authorized scope and generated fixtures, and add only necessary fixes.
I will verify the example mismatch diagnostic and run tools/gate.sh, recording results here.
The merged document and harness exist; the harness does not print its example, and the document lacks declaration licence and lint exception syntax and misstates malformed-range errors. The full gate is running; I will fix those gaps and exercise mismatch diagnostics.
I added example printing, complete-document read checks and Windows CRLF fence support; clarified documented error mapping, declaration licence and lint exceptions. The focused cross-build and Wine harness are running alongside the gate.
The first focused link failed because my manual command used an outdated native-library fallback; I reran it with the gate's Rust-reported link libraries. I also replaced generic table units with per-function units and documented output layouts; no production-source change was needed.
The focused XLL build now passes with the gate link libraries. Wine cannot create its socket under the sandbox's read-only /run/user/1000; I am checking test-only runtime options. The full gate has passed Rust, no_std and C checks and reached Go.
