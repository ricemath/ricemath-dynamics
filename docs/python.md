# Python bindings

## Status

The Python package is `pyrmathdynamics` (folder `python/pyrmathdynamics/`). It is built as
a platform wheel (`cp311-abi3-<platform>`) that holds the C library of `capi/` in
`pyrmathdynamics/_lib/`; it does not compile Rust at import time. The package has no
third-party runtime dependency.

The wheel uses the compiled pyo3 module `pyrmathdynamics._native_pyo3` (abi3, built by
maturin from `python/pyo3/`). `import pyrmathdynamics` uses that module when it is present,
else the ctypes layer; the public names, signatures and exception classes are the same in
both cases, and `pyrmathdynamics.BACKEND` is `"pyo3"` or `"ctypes"`.

## Install

```sh
pip install pyrmathdynamics
```

```python
import pyrmathdynamics
```

The package needs Python 3.11 or later.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (`manylinux_2_28`).
- macOS x86_64 and arm64 (macOS 11.0 or later).
- Windows x86_64 (AMD64).

### Build from source

You need Python 3.11 or later, cargo and maturin 1.9 or later.
Run these commands from the repository root on Linux.

1. Build the C library.
2. Copy the C library into the package.
3. Build the wheel.
4. Install the wheel.

```sh
cargo build --locked --release -p ricemath-dynamics-capi
mkdir -p python/pyrmathdynamics/_lib
cp target/release/libricemath_dynamics_capi.so python/pyrmathdynamics/_lib/
(cd python && maturin build --release -o ../target/wheels)
pip install target/wheels/pyrmathdynamics-*.whl
```

On macOS, copy `libricemath_dynamics_capi.dylib` in step 2.
On Windows, copy `ricemath_dynamics_capi.dll` in step 2.

### Call overhead: ctypes and pyo3

One `srss([3.0, 4.0])` call, best of three runs of 200000 calls
(Linux x86_64, CPython 3, release build): ctypes layer about 23 µs, pyo3 module about
0.8 µs. The arithmetic is the same Rust code; the difference is argument marshalling and
the error detail copy of the ctypes layer. Large arrays reduce the share of this overhead.

## Why ctypes

Python's standard-library `ctypes` calls the same C exports as a C application.
The numerical methods remain in Rust, including f32 arithmetic and `libm`, and the
binding copies each call's error details into a Python exception. There is no
second Python implementation of the numerical methods.

## Setup

From the repository root, build the shared C library and expose the Python package:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-dynamics-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader looks for `libricemath_dynamics_capi.so` on Linux,
`libricemath_dynamics_capi.dylib` on macOS, or `ricemath_dynamics_capi.dll` on
Windows, in this order: the path in `RICEMATH_DYNAMICS_LIB` (when set, it is the
only candidate), then `_lib/` next to `_native.py` (an installed wheel), then
`target/release/` of the checkout. `RICEMATH_DYNAMICS_LIB` does not replace `PYTHONPATH`:

```sh
PYTHONPATH=python RICEMATH_DYNAMICS_LIB=/absolute/path/libricemath_dynamics_capi.so python3 python/examples/example.py
```

Use the matching platform's library. A missing or unloadable library raises
`LibraryNotFoundError` with the requested, wheel and repository paths.

## API

Import with `import pyrmathdynamics as dynamics`. Unsuffixed numerical functions use f64 for Python floats and f32 when all real
inputs are numpy.float32. The batch functions also accept checked integers and Fractions;
see [Number types](../python/README.md#number-types). Each `_f32` function rounds inputs and computes in f32, then returns Python
floats representing the f32 values exactly. The C column below omits the common
`rm_dynamics_` prefix. C functions have the same precision suffix, except the
integer work-length helpers: both Python twins call the unsuffixed C helper.
See [the C API](c-api.md) for native signatures and validation rules, and
[the specs](../spec/) for the mathematical definitions.

Functions accept positional or named arguments with the Rust core parameter names.
Input sequences and caller-owned mutable output/work sequences are flat scalar
arrays. Matrices are row-major; `phi[j*n+i]` is component i of mode j. Time-history
outputs are sample-major. Use one consistent unit system, radians, and omega in
radians per time unit. `p` is force per unit mass; `ag` is ground acceleration.
The counts below use n for matrix order, h for sample count and q for period count.
All functions with explicit output buffers return `None`; scalar functions return
`float`, vector functions return tuples, and work-length functions return `int`.

| Python function (f64 / f32) | C function (f64 / f32) | Result or buffers written |
| --- | --- | --- |
| `free_response`, `free_response_f32` | `free_response`, `free_response_f32` | tuple (u, v, a) |
| `central_difference`, `central_difference_f32` | `central_difference`, `central_difference_f32` | out: 3h (u, v, a) |
| `rayleigh_coefficients`, `rayleigh_coefficients_f32` | `rayleigh_coefficients`, `rayleigh_coefficients_f32` | tuple (a0, a1) |
| `rayleigh_ratio`, `rayleigh_ratio_f32` | `rayleigh_ratio`, `rayleigh_ratio_f32` | float damping ratio |
| `zeta_from_decay`, `zeta_from_decay_f32` | `zeta_from_decay`, `zeta_from_decay_f32` | float damping ratio |
| `zeta_from_half_power`, `zeta_from_half_power_f32` | `zeta_from_half_power`, `zeta_from_half_power_f32` | float damping ratio |
| `rayleigh_damping_matrix`, `rayleigh_damping_matrix_f32` | `rayleigh_damping_matrix`, `rayleigh_damping_matrix_f32` | c: n*n |
| `modal_damping_matrix`, `modal_damping_matrix_f32` | `modal_damping_matrix`, `modal_damping_matrix_f32` | c: n*n; work: n*n |
| `modal_damping_ratios`, `modal_damping_ratios_f32` | `modal_damping_ratios`, `modal_damping_ratios_f32` | zeta: n |
| `harmonic_response`, `harmonic_response_f32` | `harmonic_response`, `harmonic_response_f32` | tuple (rd, phase, rv, ra, tr) |
| `resonance_peak`, `resonance_peak_f32` | `resonance_peak`, `resonance_peak_f32` | tuple (r_peak, rd_peak) |
| `modes_work_len`, `modes_work_len_f32` | `modes_work_len`, `modes_work_len` | int work length (3*n*n) |
| `modes`, `modes_f32` | `modes`, `modes_f32` | omega2: n; phi: n*n; work: 3*n*n |
| `newmark`, `newmark_f32` | `newmark`, `newmark_f32` | out: 3h (u, v, a) |
| `newmark_bilinear`, `newmark_bilinear_f32` | `newmark_bilinear`, `newmark_bilinear_f32` | out: 4h (u, v, a, restoring force) |
| `newmark_mdof_work_len`, `newmark_mdof_work_len_f32` | `newmark_mdof_work_len`, `newmark_mdof_work_len` | int work length |
| `newmark_mdof`, `newmark_mdof_f32` | `newmark_mdof`, `newmark_mdof_f32` | out: 3 scalars per scalar load; work: newmark_mdof_work_len(n) |
| `piecewise_exact`, `piecewise_exact_f32` | `piecewise_exact`, `piecewise_exact_f32` | out: 3h (u, v, a) |
| `piecewise_peak`, `piecewise_peak_f32` | `piecewise_peak`, `piecewise_peak_f32` | float sampled absolute displacement peak |
| `energy_history`, `energy_history_f32` | `energy_history`, `energy_history_f32` | out: 4h (kinetic, damping, strain, input energy) |
| `input_energy_spectrum`, `input_energy_spectrum_f32` | `input_energy_spectrum`, `input_energy_spectrum_f32` | out: 2q (maximum input energy, equivalent velocity sqrt(2*maximum energy)) |
| `participation`, `participation_f32` | `participation`, `participation_f32` | tuple (gamma, effective_mass) |
| `rayleigh_ratio_batch`, `rayleigh_ratio_batch_f32` | `rayleigh_ratio_batch`, `rayleigh_ratio_batch_f32` | Per-lane damping ratios; scalar coefficients may broadcast. |
| `cqc_correlation_batch`, `cqc_correlation_batch_f32` | `cqc_correlation_batch`, `cqc_correlation_batch_f32` | Per-lane CQC correlations. |
| `srss`, `srss_f32` | `srss`, `srss_f32` | float combined peak |
| `cqc_correlation`, `cqc_correlation_f32` | `cqc_correlation`, `cqc_correlation_f32` | float correlation |
| `cqc`, `cqc_f32` | `cqc`, `cqc_f32` | float combined peak |
| `modal_time_history`, `modal_time_history_f32` | `modal_time_history`, `modal_time_history_f32` | out: h displacement at dof; work: 3h |
| `modal_force_frf`, `modal_force_frf_f32` | `modal_force_frf`, `modal_force_frf_f32` | out: 2n interleaved real/imaginary values |
| `modal_ground_frf`, `modal_ground_frf_f32` | `modal_ground_frf`, `modal_ground_frf_f32` | out: 2n interleaved real/imaginary values |
| `step_response`, `step_response_f32` | `step_response`, `step_response_f32` | tuple normalized (u, v) |
| `rectangular_pulse_response`, `rectangular_pulse_response_f32` | `rectangular_pulse_response`, `rectangular_pulse_response_f32` | tuple normalized (u, v) |
| `ramp_step_response`, `ramp_step_response_f32` | `ramp_step_response`, `ramp_step_response_f32` | tuple normalized (u, v) |
| `half_sine_pulse_response`, `half_sine_pulse_response_f32` | `half_sine_pulse_response`, `half_sine_pulse_response_f32` | tuple normalized (u, v) |
| `triangular_pulse_response`, `triangular_pulse_response_f32` | `triangular_pulse_response`, `triangular_pulse_response_f32` | tuple normalized (u, v) |
| `response_spectrum`, `response_spectrum_f32` | `response_spectrum`, `response_spectrum_f32` | out: 3q (SD, PSV, PSA) |
| `response_spectrum_total`, `response_spectrum_total_f32` | `response_spectrum_total`, `response_spectrum_total_f32` | out: 2q (relative velocity SV, absolute acceleration SA); work: 3h |
| `ductility_demand`, `ductility_demand_f32` | `ductility_demand`, `ductility_demand_f32` | float ductility; work: 4h |
| `yield_strength_for_ductility`, `yield_strength_for_ductility_f32` | `yield_strength_for_ductility`, `yield_strength_for_ductility_f32` | float yield strength; work: 4h |
| `constant_ductility_spectrum`, `constant_ductility_spectrum_f32` | `constant_ductility_spectrum`, `constant_ductility_spectrum_f32` | out: 3q (yield strength fy, yield displacement fy/omega², reduction factor f0/fy); work: 4h |

The remaining public names describe data, errors and the library version:

| Python name | C counterpart | Meaning |
| --- | --- | --- |
| `Sdof` | `rm_dynamics_sdof`, `rm_dynamics_sdof_f32` | Frozen data class with `omega`, `zeta`; construction stores values, native calls validate them. |
| `MdofMatrices` | M, C, K input pointers | Frozen data class with `m`, `c`, `k` sequences for `newmark_mdof`. |
| `ModalBasis` | Modal input pointers and n | Frozen data class with `omega2`, `phi`, `n`, `gamma` for `modal_time_history` and `modal_ground_frf`. |
| `__version__` | `rm_dynamics_version` | Native library version string. |
| `BACKEND` | none | `"pyo3"` when `pyrmathdynamics._native_pyo3` is in use, else `"ctypes"`. |
| `ErrorKind` | `rm_dynamics_error_kind` | Integer enum: OK, INVALID_INPUT, UNSTABLE, NOT_POSITIVE_DEFINITE, NOT_CONVERGED, NULL_POINTER, PANIC, UNKNOWN_ERROR (0 through 7). |
| `DynamicsError` | C status and error detail | Base native exception; copied fields described below. |
| `InvalidInputError` | kind 1 | Also a `ValueError`; input validation failed. |
| `UnstableError` | kind 2 | Also an `ArithmeticError`; exclusive stable limit is `expected_value`. |
| `NotPositiveDefiniteError` | kind 3 | Also an `ArithmeticError`; failing column is `index`. |
| `NotConvergedError` | kind 4 | Also an `ArithmeticError`; sweep count is `found`. |
| `NullPointerError` | kind 5 | Also a `ValueError`; required pointer was null. |
| `PanicError` | kind 6 | Also an `ArithmeticError`; native panic captured with std. |
| `UnknownError` | kind 7 or unrecognized kind | Also an `ArithmeticError`; unknown native failure. |
| `BadStdDevError` | kind 8 | Also a `ValueError`; a `std_dev` that is negative, infinite or NaN. `name` is the input. |
| `BadCorrelationError` | kind 9 | Also a `ValueError`; the correlation matrix is not valid. |
| `UnavailableError` | kind 10 | Also an `ArithmeticError`; no output has a correct `std_dev` here. |
| `NearLimitWarning` | note kind 1 | A `UserWarning`; the result is valid and an input is within 2 standard deviations of its limit. |
| `UncertainResult` | `_propagate` result | Result of a call with uncertain inputs; iterates like the plain tuple, and `unavailable` maps a field name to its reason. |
| `LibraryNotFoundError` | Shared-library loader failure | Subclass of `OSError`; raised during import. |

Every native exception has `status` (the complete C code), `kind` (low byte),
`kind_name` (C kind text), `position` (zero-based C argument position or `None`),
`name` (the core field before C argument aliasing), and `reason` (validation text).
The optional fields `expected`, `found`, `index`, `expected_value`, `found_value`
exist only when their presence bits are set in the native detail. Length errors
use expected/found counts. Exceptions retain their copied details after later calls.
Python signature and sequence checks can raise `TypeError`, `ValueError` or
`OverflowError` before a native call. Outputs are copied back only on success;
work buffers are scratch space and should not be used as numerical results.

## Threads

The C library has no state. Each call allocates separate ctypes input/output
arrays and its own error detail struct. `ctypes.CDLL` releases the Python lock
during a native call. Calls can run concurrently; give each call separate mutable
output and work sequences, and do not mutate inputs while a call reads them.
`python/tests/test_threads.py` uses eight workers to run every R-line fixture call
in both precisions four times (identical calls repeated for fixture components
are grouped by their argument bits). It checks serial result bits and exception classes
and copied fields (including `status` and `name`), with a 20-second bound.

## Equal bits

Python marshals arguments into the C library; Rust performs the arithmetic.
`python/tests/test_replay.py` compares every fixture result with direct Rust
results in `RICEMATH_DYNAMICS_RESULTS`, including errors. The f32 results widen
exactly to Python's binary64 floats before bit comparison. This checks the
committed fixture cases; it does not promise mathematical accuracy for arbitrary
inputs beyond the methods' stated domains and bounds.

The gate builds the library and the Rust fixture stream and runs all Python tests:

```sh
nice -n 10 tools/gate.sh
```

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
command above. It uses f64 responses, a caller-owned spectrum and modal buffers,
an f32 response, and two native errors. `python/tests/test_example.py` runs it in a
subprocess, compares stdout with this nonempty block and the C example's block in
[docs/c-api.md](c-api.md), and checks every public export in the API tables.

<!-- expected output of python/examples/example.py -->
```text
sdof: omega=20 zeta=0.05
free: u=-0.00333248986080509 v=-0.164947455892823 a=1.66289085610768
harmonic: rd=10 phase=1.5707963267949
spectrum: T=0.1 SD=0.00012141831690971 PSV=0.00762893784829564 PSA=0.479340301977974
spectrum: T=0.5 SD=0.000329124291036071 PSV=0.00413589781934748 PSA=0.0519732248210404
modes: omega2=0.381966011250105 2.61803398874989
srss: 5
free_f32: u=-0.00333249 v=-0.164947 a=1.66289
error: code=2 kind=2 name=unstable position=none
stable limit: 0.005
error: code=257 kind=1 name=invalid_input position=0
```

## Numbers with an uncertainty

The functions `rayleigh_coefficients`, `rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power`,
`cqc_correlation`, `harmonic_response`, `resonance_peak`, `free_response`, `step_response` and the
four pulse responses (and their `_f32` forms) take, under the same name, any object that has the
attributes `nominal` and `std_dev` (for example `pyrmathuncertain.Uncertain`) in place of a number.
Plain calls do not change. The package does not import an uncertainty package.

```python
import pyrmathdynamics as d

plain = d.resonance_peak(0.05)  # (ratio, amplification)
# With u = pyrmathuncertain.Uncertain: the same call, one measured number per input.
# measured = d.resonance_peak(u(0.05, 0.002))  # fields have .nominal and .std_dev
```

The value of each result field has the bits of the plain result. The result is built with the
operators of your objects, so correlations with other numbers of yours are kept (the same
input in two calls, then subtracted, gives the std_dev of the combined derivative). When two inputs
are correlated and their type has a `covariance(other)` method, the correlation matrix goes to the C
function. A field that is unavailable is `None`, and the result's `unavailable` maps its name to the
reason. Near an input limit, `warnings.warn` is called with `NearLimitWarning` naming the input. A
bad `std_dev` raises `BadStdDevError`. Arrays of the batch functions take no uncertain numbers.
