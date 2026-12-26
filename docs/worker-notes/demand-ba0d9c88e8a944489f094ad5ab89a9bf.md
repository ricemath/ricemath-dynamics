Plan: make C char reads/writes in capi/wasm build for i8 and u8 (to_ne_bytes / c_char::from_ne_bytes). Start with cargo check aarch64 to find all faults, fix each, rerun. Run focused tests only.
Fixed wasm/src/lib.rs:841; aarch64 cargo check exit 0. Next: x86 tests for wasm + capi, CHANGELOG line.
x86 wasm lib tests 6 pass; workspace tests compile. Committing CHANGELOG; capi test run next.
Last: aarch64 check exit 0; x86 capi + wasm tests pass; committed 009d2d27. Gate not run (time limit).
