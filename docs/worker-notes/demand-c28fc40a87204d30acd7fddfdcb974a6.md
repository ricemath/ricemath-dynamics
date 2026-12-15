# Worker notes DYN-ADA-2
- Plan: (1) fixture reader and replay compare in ada/tests (test code), with AUnit tests for row counts (1935, 1935, 4 records) and the bad-row line error.
- (2) Port libm 0.2.16 functions (exp, log, hypot, atan2, sin, cos; f32 and f64) into ada/src as far as the time allows; test bits against Rust output.
- Risk: the libm port is large. If not all is done, report PARTIAL with the list.
