I will inspect the plan, provenance, and existing WebAssembly wrapper against the work packet.
I will complete the named JavaScript, declaration, and documentation files within the authorized scope.
I will build the module, run focused Node checks, and run the declared gate to verify the result.
The launcher manages commits; no git writes or publication commands will be used.
The module builds; a focused Node check failed because Functions omits call. Fixed that mismatch and made unknown names throw without calling any export. Missing C exports require the explicitly authorized extension.
Added the missing C entry points through the existing export macros and generator. First clippy run caught private adapter argument counts and rustdoc formatting; adjusting adapters to tuple arguments preserves the lint standard.
Clippy now passes. Added C smoke coverage of all new calls in both precisions plus null precedence, size overflow, and detail-field/output preservation. Initial gate reached Go lint but its default cache is read-only; rerun will use a writable temporary cache.
Focused C smoke passes 707 checks. The documented Node script prints { u: 1, v: 0, a: -4 } 5 and errors and declarations: OK. Raw call now handles array-like inputs consistently with its declarations, and result views are constructed after fetching pointers.
Extended Node checks exposed that Node rejects DataView directly despite ArrayBufferView in the declarations. Normalized views to a Uint8Array preserving offset and length. The gate also found one new Python line over its length limit; fixed without changing lint settings.
Node edge checks now pass for compiled modules, buffers, offset views, DataView, array-like arguments, copied results after memory growth, and bad argument counts. Preserved the generator’s original rejection of unsupported top-level export grammar.
The gate passes Rust tests and no_std tests, then caught unquoted array labels in new C rustdoc. Quoted those labels and regenerated the header. Corrected CQC argument labels to match the module’s response/frequency order; call behavior is unchanged.
All 38 named JavaScript members now agree with raw calls in both f64 and f32 on valid sample inputs, with finite outputs. The documented reproducible Node checks also pass after the final wrapper edits; the final gate is running.
The final gate has passed formatting, lint, Rust workspace and no_std tests, rustdoc, microcontroller builds, generated-header/symbol checks, and all 707 C smoke checks. It is finishing the Go checks with the temporary cache.
Go staticcheck and golangci-lint report 0 issues. Waiting for the gate’s remaining race tests, benchmarks, cross builds, and C documentation example comparison; no implementation changes remain.
Go race tests pass for the main package and cgo package. The gate continues through its benchmark and cross-build steps; the wrapper and C additions remain unchanged.
Go benchmarks complete successfully. Cross builds are running for the gate’s five target pairs; the last remaining check afterward is the C documentation example output.
