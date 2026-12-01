# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the owner-approved oracle
environment `ricemath-oracles`; no other virtual environment). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | Route O (each stated formula or method in mpmath at 60 digits) and route S (an independent mpmath calculation: the matrix exponential of the state matrix, the Duhamel integral by `mpmath.quad`, a 3 by 3 solve of the Newmark equations per step, the rearranged central difference recurrence, the exponential of the augmented state matrix for a linear load, the complex transfer function, `mpmath.findroot` of the peak, decay and half-power relations, `mpmath.eig` of `M^-1 K`, the white-noise integral of the CQC correlation). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the method of the seed code and of each stub module doc. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The input records, the cases, the input error rows, the scales and the tolerance factors; route X (scipy and numpy). Writes `records.tsv`, `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ or when the oracle or the mirror gives no finite value. |

Run from the repository root (about 45 seconds):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
