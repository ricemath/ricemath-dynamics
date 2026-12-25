# COBOL
**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

The COBOL files call the C library `ricemath_dynamics_capi`. The copybooks are in `cobol/copy/`.

## A plain call

```cobol
       CALL "rm_dynamics_rayleigh_ratio" USING BY VALUE A0 A1 W
           BY REFERENCE PLAIN RM-DETAIL RETURNING ST
```

`COPY RMDETAIL.` gives the error detail record, `COPY RMSDOF.` the system record and `COPY RMSTATUS.`
the status codes. Plain calls do not change.

## Numbers with an uncertainty (optional)

`COPY RMUNCERT.` in the data division and `COPY RMUNCALL.` at the end of the procedure division
add the entries that end in `-U`. They call the C functions that end in `_propagate`, because COBOL
passes arrays by reference. The table `RM-FUNCTIONS-U` lists each function in scope (see
`docs/uncertainty-scope.md`).

```cobol
       MOVE 2 TO RM-U-FN                 *> row of rayleigh_ratio in RM-FUNCTIONS-U
       MOVE 0.5 TO RM-U-VALUE(1)         MOVE 0.01   TO RM-U-STD(1)
       MOVE 0.002 TO RM-U-VALUE(2)       MOVE 0.0001 TO RM-U-STD(2)
       MOVE 10 TO RM-U-VALUE(3)          MOVE 0      TO RM-U-STD(3)
       PERFORM RM-CALL-U
```

One measured number (value and standard deviation) for each input, in the order of the plain call.
A standard deviation of 0 is an exact input. The value in `RM-U-OUT-VALUE` has the same bits as the
plain result; `RM-U-OUT-STD` is the standard deviation and `RM-U-OUT-GRAD` the gradient (row k, column i
at `(k - 1) * inputs + i`). `zeta_from_decay` also takes `RM-U-CYCLES`.

### How to read the note

Read `RM-U-OUT-NOTE(k)` of every output. The status `RM-U-STATUS` is 0 also when the note is not 0.
Note 0: nothing to report. Otherwise note = kind + 256 * (input position + 1). Kind 1 is `near_limit`
(the result is valid, the named input is within 2 standard deviations of its limit). Kind 2 is
`unavailable` (value and standard deviation are NaN). The call `rm_dynamics_note_text` gives the text.
A negative, infinite or NaN standard deviation gives an error of kind `RM-DYNAMICS-BAD-STD-DEV`.

The example program is `cobol/examples/uncertain.cob`. The test `cobol/tests/replay_u.cob` replays
`tests/data/uncertain_reference.tsv`; `tests/cobol_uncertain.rs` fails when a function in scope has no
entry. Run both with `cobol/run_tests.sh`.
