I will inspect the plan, provenance, and existing WebAssembly wrapper against the work packet.
I will complete the named JavaScript, declaration, and documentation files within the authorized scope.
I will build the module, run focused Node checks, and run the declared gate to verify the result.
The launcher manages commits; no git writes or publication commands will be used.
The module builds; a focused Node check failed because Functions omits call. Fixed that mismatch and made unknown names throw without calling any export. Missing C exports require the explicitly authorized extension.
Added the missing C entry points through the existing export macros and generator. First clippy run caught private adapter argument counts and rustdoc formatting; adjusting adapters to tuple arguments preserves the lint standard.
Clippy now passes. Added C smoke coverage of all new calls in both precisions plus null precedence, size overflow, and detail-field/output preservation. Initial gate reached Go lint but its default cache is read-only; rerun will use a writable temporary cache.
