Implement DYN-LINT-STANDARD-V1 without changing numerical behavior or dependencies.
Read the plan and repository rules, then inspect existing lint configuration and gate.
Add or repair lint verification and self-tests, preserving the existing task plan.
Run focused lint checks and the declared project gate; record findings and baseline total.
Existing lint standard configuration and three self-tests pass; gate started. Found unchecked cfg_attr expect attributes and Ruff execution failures that can be mistaken for a clean result; add Rust regression coverage before fixing these checker gaps.
Added two Rust regression tests for conditional exceptions and failed Ruff commands; waiting for the initial gate build lock before observing their expected failures. Baseline currently totals one exception, in src/float.rs.
