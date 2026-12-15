I will inspect the repository plan and existing Ada ports before changing code.
I will complete damping, harmonic and modes within ada/, preserving Rust checks and operation order.
I will add fixture replay and behavioral tests, then run the focused Ada tests and project gate.
I will keep the task plan and fixture files unchanged.
Inspection found the three Ada packages and a replay test already merged; I am checking compilation and missing Rust test coverage before completing them.
The first focused build failed on an overlong merged test line. Added decay, half-power, harmonic identities and invalid-order regressions before changing implementation; formatting the Ada files next.
