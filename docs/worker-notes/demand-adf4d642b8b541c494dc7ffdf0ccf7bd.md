Implement the damping matrix row using the repository mathematics and existing validation patterns.
Start with a failing Rust integration test, then add allocation-free matrix functions.
Generate independent mpmath/numpy reference data and check O, X, and P routes.
Run the focused tests and the declared gate; preserve the authorized file scope.
The first focused test failed on the three missing functions, as required; mode layout and spec checks confirmed.
Focused tests pass in f64 and f32 against generated O/X values; expanding error coverage and checking lint before the gate.
Added Rayleigh projection checks using crate-computed modes and comprehensive nonfinite/short input checks; reducing line count without changing the plan.
O/X/P checks pass for both types and all four orders; first gate reached GATE GREEN. Finishing size and lint checks after coverage refinements.
Complete: focused O/X/P tests and full gate pass (GATE GREEN), spec implemented; 400 added lines including data and notes, no protected files changed.
