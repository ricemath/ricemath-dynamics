Implement the Ada Newmark port within the existing library design.
Read the plan, Rust behavior, Go port, and Ada replay support before changes.
Add failing tests first, then implement missing behavior within the row size limit.
Run focused Ada checks and the declared project gate; record results and limits here.

Existing linear Newmark port found; checking expanded Rust API and the 400-line continuation boundary before extending it.
Added failing support tests first; implementing Rust-order MDOF checks, factor/solve, and saturating workspace length. Full bilinear and MDOF integration need a continuation under the 400-line limit.
