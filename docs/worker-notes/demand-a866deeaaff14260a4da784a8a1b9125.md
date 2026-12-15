Implement the Ada Newmark port within the existing library design.
Read the plan, Rust behavior, Go port, and Ada replay support before changes.
Add failing tests first, then implement missing behavior within the row size limit.
Run focused Ada checks and the declared project gate; record results and limits here.

Existing linear Newmark port found; checking expanded Rust API and the 400-line continuation boundary before extending it.
Added failing support tests first; implementing Rust-order MDOF checks, factor/solve, and saturating workspace length. Full bilinear and MDOF integration need a continuation under the 400-line limit.
- 2026-12-15T09:35:47Z launcher: no commit for 62 s; 244 s elapsed. Files changed so far: README.md, ada/obj/tests/b__test_main.adb, ada/obj/tests/b__test_main.ads, ada/obj/tests/b__test_main.ali, ada/obj/tests/b__test_main.o, ada/obj/tests/dynamics_tests.ali, ada/obj/tests/fixture_reader.ali, ada/obj/tests/fixture_replay.ali, ada/obj/tests/modal_tests.adb.stderr, ada/obj/tests/modal_tests.adb.stdout, ada/obj/tests/modal_tests.ali, ada/obj/tests/modal_tests.o.
- 2026-12-15T09:36:47Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: README.md, ada/obj/tests/b__test_main.adb, ada/obj/tests/b__test_main.ads, ada/obj/tests/b__test_main.ali, ada/obj/tests/b__test_main.o, ada/obj/tests/dynamics_tests.ali, ada/obj/tests/fixture_reader.ali, ada/obj/tests/fixture_replay.ali, ada/obj/tests/modal_tests.adb.stderr, ada/obj/tests/modal_tests.adb.stdout, ada/obj/tests/modal_tests.ali, ada/obj/tests/modal_tests.o.
