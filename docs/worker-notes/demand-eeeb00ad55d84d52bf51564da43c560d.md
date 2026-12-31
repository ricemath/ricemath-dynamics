I will inspect the retained C number forms implementation and the wasm/Perl coverage failures.
I will preserve the existing API and fixtures, and change only the coverage integration needed by this task.
I will run focused number forms, fixture, language, generator and lint checks; the factory runs the full gate.
Inspected the retained implementation: wasm already records the new batch names; Perl coverage still treats them as required wrappers. Reproducing the Perl failure before editing.
