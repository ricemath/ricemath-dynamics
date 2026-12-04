Implement the Perl fixture replay and verify exact C ABI statuses, result bits, and error details.
Read the repository plan and existing replay producer/consumers before changing the tests.
Keep changes within the named replay paths plus the producer/status mapping authorized by the owner answer.
Run focused Perl checks and the declared gate; record row counts and timings for the launcher commit.
Existing replay test/helper are already present in the checkout; establish their failure before changing the C ABI mapping.
Built the native producer and C library; the focused replay establishes mismatches from core parameter positions versus C ABI parameter positions.
The status mapper uses Rust argument lists, which omit C slice lengths and expanded basis/matrix fields. Add a failing C-position regression, then replace those lists with C ABI parameter names.
Baseline prove failed with 76 mismatches in 15.75 seconds. The new Rust regression failed with 769 versus C ABI 1281, proving the missing slice-length offset.
Replaced Rust parameter lists with C ABI lists, retaining core error fields and exact full-code comparison.
Producer comparison: exactly 76 of 7,486 R lines changed, status column only; bits and detail fields are unchanged. A diagnostic replay overlapped file regeneration, so rerun sequentially against the completed stream.
The C-position regression passes for f32 and f64; added explicit success/error coverage counts to the Perl report and assertions.
