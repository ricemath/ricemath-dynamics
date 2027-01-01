# Exact numbers in the Rust sources

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number that a
standard defines, or a mathematical constant. It is rounded to the float type one time only.

## Rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts`, or it is one constant with 17 significant digits and its
  exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is written as the source prints it, with the mark `cited`.

## Marks

A mark is a `//` comment that starts with the mark and has text after the colon.

- `// cited: <source>` on the line, or `// cited-begin: <source>` to `// cited-end` (rule g).
- `// exact-ok: <reason>`: only a tolerance or a limit of an algorithm, never a number of a formula.
- `// exact-ok-begin: <reason>` to `// exact-ok-end`: only a table of constants of rule e.

## Scope

`tools/exact_scope.txt` has 18 files. Four hand-written files are not in it; each has refused literals
(for a later task):

| File | Refused literals |
| --- | --- |
| src/dual.rs | 2 |
| src/harmonic.rs | 2 |
| src/uncertain.rs | 2 |
| src/pulse.rs | 1 |
