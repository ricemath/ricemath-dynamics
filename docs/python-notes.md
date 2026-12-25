# pyrmathdynamics: notes for Python users

The [Python document](python.md) gives the arguments, results and buffer sizes of each function.

## Number types

Give a Python `float` or `int` for a real number.
Counts, for example `cycles`, must be `int` values.
A `float` count raises `ValueError`.

```python
import pyrmathdynamics as dynamics

print(dynamics.srss([3, 4]))
```

## The f32 forms

Each calculation function has a form with the suffix `_f32`, for example `srss_f32`.
The f32 form rounds the inputs to f32 and calculates in f32.
It returns a Python `float` that holds the f32 value exactly.

```python
import pyrmathdynamics as dynamics

print(dynamics.srss([0.1]))
print(dynamics.srss_f32([0.1]))
```

## Input sequences

Give arrays as flat sequences, for example a `list`, a `tuple`, an `array.array` or a `memoryview`.
Matrices are flat and row-major.
A generator is not a sequence and raises `TypeError`.

```python
import array

import pyrmathdynamics as dynamics

print(dynamics.srss((3.0, 4.0)))
print(dynamics.srss(array.array("d", [3.0, 4.0])))
```

## Output and work buffers

Some functions write into buffers that you give, and they return `None`.
Use a `list` for each output buffer.
A `tuple`, an `array.array` or a `memoryview` as an output raises `TypeError`.
A buffer that is too short raises `ValueError`.

```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
out = [0.0] * 6  # u, v, a for each of two samples
dynamics.newmark(system, 0.5, 0.25, 0.01, [0.0, 1.0], [0.0, 0.0], out)
print(out)
```

## NaN and infinity

The calculation checks its inputs.
For example, NaN or infinity in `srss` or `free_response` raises `InvalidInputError`.
A value that is too large for f32 becomes infinity in an `_f32` form.

```python
import math

import pyrmathdynamics as dynamics

try:
    dynamics.srss([math.nan])
except dynamics.InvalidInputError as error:
    print(error.name, error.reason)
```

## Exceptions

`DynamicsError` is the base class of the calculation errors.
The attribute `kind` holds the low byte of the C status code.

| Exception | C status kind | Rust error | Also a |
| --- | --- | --- | --- |
| `InvalidInputError` | 1 | `Error::InvalidInput` | `ValueError` |
| `UnstableError` | 2 | `Error::Unstable` | `ArithmeticError` |
| `NotPositiveDefiniteError` | 3 | `Error::NotPositiveDefinite` | `ArithmeticError` |
| `NotConvergedError` | 4 | `Error::NotConverged` | `ArithmeticError` |
| `NullPointerError` | 5 | none | `ValueError` |
| `PanicError` | 6 | none | `ArithmeticError` |
| `UnknownError` | 7 | none | `ArithmeticError` |

Each exception has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
Argument checks can also raise `TypeError`, `ValueError` or `OverflowError`.
`LibraryNotFoundError` is a subclass of `OSError` and occurs at import.

```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
try:
    dynamics.central_difference(system, 1.0, [0.0, 0.0], [0.0, 0.0], [0.0] * 6)
except dynamics.UnstableError as error:
    print(error.kind, error.expected_value)  # the stable limit of the time step
```

## Keyword arguments and defaults

You can give each argument of a calculation function by position or by name.
The names are the parameter names of the Rust crate.
No argument has a default value.

```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
print(dynamics.free_response(sys=system, u0=0.01, v0=0.0, t=0.1))
```

## Threads and the GIL

The pyo3 functions release the GIL while they calculate.
The ctypes functions also release it during a call of the C library.
You can call the functions from many threads.
Give each call its own output and work buffers.
Do not change an input while a call reads it.

## pyo3 module and ctypes layer

A wheel has the compiled pyo3 module.
This module serves some of the functions, for example `srss` and `free_response`.
The ctypes layer serves the other functions through the C library.
Without the pyo3 module, the ctypes layer serves all functions.
Names, signatures and exception classes are the same, but some `TypeError` messages differ.
`BACKEND` is `"pyo3"` or `"ctypes"`.

```python
import pyrmathdynamics as dynamics

print(dynamics.BACKEND, dynamics.__version__)
```

## Differences from the Rust API

- A Rust `Result` error becomes a Python exception.
- A function with several result values returns a `tuple`.
- You do not give the length of a history or of a period list. The package finds it.
- `Sdof`, `MdofMatrices` and `ModalBasis` are frozen data classes.
- `Sdof` does not check its values. The first calculation that uses them checks them.
- The f32 functions have the suffix `_f32`.

The package has no unit conversion.
Use one consistent unit system, with angles in radians.

```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=-1.0, zeta=0.05)  # no error here
try:
    dynamics.free_response(system, 0.0, 0.0, 0.1)
except dynamics.InvalidInputError as error:
    print(error.name)
```

## Equal results

The Rust code does all the numerical calculations.
The tests compare the fixture results of the package with the Rust results, bit for bit.

## Source package and free-threaded Python

The source package is made by `maturin sdist`; it holds the Rust sources of the library, of `capi/` and of `python/pyo3/`, and no built C library.
The pyo3 module links the `capi/` crate and keeps every exported C function (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer loads the module file as its last place.
The free-threaded wheel for Python 3.14t is built with `--no-default-features --features free-threaded`, which turns off `abi3` and declares the module as safe without the GIL.
