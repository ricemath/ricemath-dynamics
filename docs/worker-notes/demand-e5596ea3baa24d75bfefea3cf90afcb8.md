Implement the C slice exports in capi/src/lib.rs within the packet scope.
Read the repository plan and existing boundary helpers before changing code.
Add failing boundary tests first, then implement shared checked-length and export helpers.
Run the focused C crate tests and tools/gate.sh; record findings here.
