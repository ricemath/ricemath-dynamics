# Source register

Every public function shows where its method comes from and how it works inside. The gap stays visible
until it is closed. `python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) keeps this true;
`--write` makes the generated files. Sources follow the owner decision of 2026-12-25 in `AGENTS.md`
section 1.

## Files

- `works.toml`: one table per work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data
  were checked and the date, or "no".
- `functions.toml`: one table per public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` =
  list of `{work, locator, read, via, role}`, `note`. `read` is `direct`, `via` (then `via` is the key of the
  work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind`: published, textbook, derived (derived in this repository), definition, algorithm, constants or
  same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation, the steps of the code, the range and errors, and the derivation or the source. A `definition`
  section contains the word `Definition:`; a `derived` section contains `Derivation:` and the full steps.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.

## When a function is complete

It is `definition` or `derived` with its definition or full derivation in its section; or another kind
with a ref that has a locator and `read` direct or via; or same-as a complete function. Fitted
coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`.

## Generated files

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the **Sources** line of
each function in `docs/pages/functions.md` and the Sources line of `README.md`. Do not edit them by hand.
A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.
