# Expansion plan after release 0.1 (SVERIF 3)

Inputs read: PLAN.md ("Later (not 0.1)"), PROVENANCE.md, the headers of spec/*.yaml, the `pub use` lines of
src/lib.rs. No function body, test or fixture was read. No reference value is written here.
SKIPPED: upstream sources (mpmath, numpy, scipy, Chopra) not opened or downloaded; no network was tried.
SKIPPED: STRUCT-6 has no upstream module (the source is a book); names come from the spec files and PLAN.md.
Every citation in the drafts is `read: none`, locator `missing`.
Routes: O = mpmath 60 digits, X = scipy/numpy float64, P = property test in the test file.
Size: rows of size m. Each done-bar binding (C, wasm, Go, ctypes, pyo3) adds about 1 row per function.
Licence of the oracle tools: BSD-3-Clause. Books and papers: cite, copy no text.

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `zeta_from_logdec(delta: T) -> Result<T, Error<T>>` | A test report gives the log decrement, not two peaks (textbook topic: free decay) | Chopra (book) | O, P | 1 | none |
| 2 | Convenience | `rayleigh_coefficients_from_periods(t_i, t_j, zeta_i, zeta_j) -> Result<[T;2], Error<T>>` | Engineers state modes by period, the crate takes omega (frequent use) | Chopra (book) | O, X, P | 1 | none |
| 3 | Convenience | `zeta_from_quality(q: T) -> Result<T, Error<T>>` | Resonance tests report Q (textbook topic) | Chopra (book) | O, P | 1 | none |
| 4 | Convenience | `pseudo_spectra(sd, omega, sv, sa) -> Result<(), Error<T>>` | PSV and PSA beside the spectral displacement of `response_spectrum` (textbook topic) | Chopra (book) | O, P | 1 | none |
| 5 | Convenience | `newmark_stability_limit(gamma: T, beta: T) -> Result<T, Error<T>>` (dt / T bound) | Pick a safe step before `newmark` returns Unstable | Newmark (1959), paper | O, P | 1 | none |
| 6 | Convenience | Batch form of `response_spectrum` over a caller period list | Users have a period list, not omega values (frequent use) | Chopra (book) | O, X | 1 to 2 | allocation rule (caller gives output slice) |
| 7 | Convenience | `peak_of(history: &[T]) -> Result<(T, usize), Error<T>>` | Peak and index of any returned history (frequent use) | none (definition) | P | 1 | none |
| 8 | Sibling | General Duhamel quadrature. PLAN.md reason: only closed-form pulses in 0.1. Holds in part: `piecewise_exact` covers piecewise-linear loads | Arbitrary loads (textbook topic) | Chopra (book) | O, X | 2 | owner decision on overlap with `piecewise_exact` |
| 9 | Sibling | Fourier amplitude spectrum of a record. PLAN.md reason: belongs to the spectral shelf. Still holds | Record screening (textbook topic) | Chopra (book) | O, X | 2 | another crate (spectral shelf) |
| 10 | Sibling | Design spectra. PLAN.md reason: STRUCT-8, owner decision D13. Still holds | Code design (frequent use) | Code documents have their own terms | none | 2 or more | owner check of data terms; STRUCT-8 |
| 11 | Sibling | Complex modes for non-classical damping. PLAN.md reason: needs a complex eigensolver. Still holds | Non-classical damping (textbook topic) | Clough and Penzien (book) | O, X | 2 | new route X source row in PROVENANCE.md; complex type |
| 12 | Adjacent | Effective stiffness and damping of a bilinear isolator. Owner: this crate | Isolated buildings (textbook topic) | Chopra (book) | O, P | 1 | research |
| 13 | Adjacent | Tuned mass damper tuning, undamped primary. Owner: this crate | Common retrofit (textbook topic) | A paper, to choose | O, X | 1 | research of source and licence |
| 14 | Adjacent | Beam and frame member stiffness matrices as input to `modes`. Owner: a statics crate, not this one | Users build K by hand (frequent use) | Textbook | O, X | 2 | another crate |
| 15 | Adjacent | Floor response spectra from a floor record. Owner: this crate | Equipment design (textbook topic) | Chopra (book) | O, X | 1 | none: reuses `response_spectrum` |
| 16 | Adjacent | Weighted RMS acceleration for serviceability. Owner: a signal crate | Human comfort (frequent use) | Standards, own terms | P | 1 | owner check of weight data terms |

## Ranked list (best use to size first)

1. `zeta_from_logdec`: docs/sverif/proposed/zeta_from_logdec.yaml. Decide: the result for delta = 0 (error or 0).
2. `rayleigh_coefficients_from_periods`: docs/sverif/proposed/rayleigh_from_periods.yaml. Decide: period or Hz as input.
3. `zeta_from_quality`: docs/sverif/proposed/zeta_from_quality.yaml. Decide: the range of Q (Q > 0.5 only).
4. `pseudo_spectra`: docs/sverif/proposed/pseudo_spectra.yaml. Decide: output slice layout.
5. `newmark_stability_limit`: docs/sverif/proposed/newmark_stability_limit.yaml. Decide: result for unconditionally stable pairs.
6. `peak_of` (#7), no draft. Decide: too small for a public item?
7. Floor response spectra (#15), no draft. Decide: the input form.
8. Batch period list (#6), no draft. Decide: the allocation rule.
9. Isolator properties (#12), no draft. Decide: source.
10. TMD tuning (#13), no draft. Decide: source and licence.
11. General Duhamel (#8), no draft. Decide: overlap with `piecewise_exact`.
12. Fourier amplitude spectrum (#9), no draft. Decide: owner crate.
13. Complex modes (#11), no draft. Decide: new oracle source row.
14. Member stiffness (#14), no draft. Decide: owner crate.
15. Serviceability weighting (#16), no draft. Decide: data terms.
16. Design spectra (#10), no draft. Decide: D13 (owner).
