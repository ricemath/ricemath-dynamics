# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors); route X values (complex transfer function, `numpy.linalg.solve`, float64 relations) |
| scipy (`linalg.expm`, `linalg.eigh`, `signal.lsim`, `integrate.solve_ivp`, `optimize.minimize_scalar`) | 1.18.1 | BSD-3-Clause | documentation | route X values; called only, source not read |
| Chopra, Dynamics of Structures; Clough and Penzien, Dynamics of Structures; Newmark (1959); Nigam and Jennings (1969); Der Kiureghian (1981); Golub and Van Loan, Matrix Computations | as published | books and papers (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |
<!-- parts -->

The Rust code is written new from the mathematics: the equation of motion of a linear SDOF system and
its closed-form free vibration (one formula for every damping ratio, with stable forms derived in the
seed), the particular solutions of a constant and a linear load, the Newmark-beta and central difference
recurrences as the defining equations state them, the Cholesky factor and the cyclic Jacobi rotation,
and the stated relations of the damping helpers. Two relations were checked by an independent route
before they were written in a stub: the CQC correlation coefficient (against the white-noise integral of
the two transfer functions, mpmath.quad) and the exact half-power relation `zeta = sin(theta)`,
`sin(2 theta) = 2 zeta sqrt(1 - zeta^2)` (against a root search of the half-power condition).

The oracle Python environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) is the owner-approved oracle
environment of 2026-11-30. Its packages were called for values only; their source was not read to write
the Rust code. The other packages of that environment (fluids, ht, gsw, acoustics, miepython) were not
used.

OpenSees and OpenSeesPy (custom licence) and other structural dynamics programs: no code of them was read
or copied for this repository.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of OpenSees while writing this repository. Nothing was downloaded.

| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | interface facts only, owner-approved 2026-12-04 | no text read (`read: none`; locator: missing) | used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

Owner decision of 2026-12-25: read only public academic papers, government publications and open source works whose licence fits MIT OR Apache-2.0; no paid standard (ISO, IEC, ASTM and others), no draft or copy of one. The register of the works and what was read is `docs/bibliography/works.toml`. No function of this crate has a paid standard as its only source.
