# Pure Go dynamics

## Status

The pure Go package ports every public function of the Rust crate. It is not published.

| Go part | Content | Status |
|---|---|---|
| 1 | Module, floating-point types, errors, fixture reader | Done |
| 2 | SDOF system, free vibration, central difference | Done |
| 3 | Harmonic response | Done |
| 4 | Newmark, bilinear and MDOF integration | Done |
| 5 | Piecewise exact integration and energy | Done |
| 6 | Damping, modes, modal combination and response | Done |
| 7 | Pulses and spectra | Done |
| 8 | This document, checked examples, README link | Done |
| 9 | cgo package | Done |

## Use

The module path is `ricemath.com/dynamics`; its package name
is `dynamics`. It requires Go 1.24 or newer and uses the standard library only.
There are no third-party modules, `require` directives, or `go.sum`.

Install from the module proxy:

```sh
go get ricemath.com/dynamics@latest
```

See [go/README.md](../go/README.md) for the user page.

Import it with:

```go
import dynamics "ricemath.com/dynamics"
```

Construct a system with `NewSdof`, `SdofFromPeriod`, or `SdofFromMassStiffness`
and check the returned error before passing the system to a response function.
Keep its exported fields valid: positive finite `Omega`, nonnegative finite `Zeta`.
Callers supply the output and work slices for integration and matrix methods.
See the comments in [go/](../go/) for argument checks, buffer sizes, and aliasing rules.

## API

`Float` has the type set `~float32 | ~float64`, including user-defined types with
those underlying types. Generic functions compute and return the chosen type;
for example, `NewSdof(float32(6), float32(0.05))` creates `*Sdof[float32]`.
Go uses `int` for slice dimensions and indices, and `uint32` for cycle and sweep counts.
Fallible calls return a Go `error` alongside a value, or alone for buffer-writing calls.

| Rust function | Go function | Result or purpose |
|---|---|---|
| `free_response` | `FreeResponse` | Free vibration `[u, v, a]` for every damping ratio. |
| `harmonic_response` | `HarmonicResponse` | `[rd, phase, rv, ra, tr]` amplification and phase. |
| `resonance_peak` | `ResonancePeak` | `[r_peak, rd_peak]`. |
| `step_response` | `StepResponse` | Normalized step `[u, v]`. |
| `rectangular_pulse_response` | `RectangularPulseResponse` | Normalized rectangular pulse `[u, v]`. |
| `ramp_step_response` | `RampStepResponse` | Normalized ramp to constant load `[u, v]`. |
| `half_sine_pulse_response` | `HalfSinePulseResponse` | Normalized half-sine pulse `[u, v]`. |
| `triangular_pulse_response` | `TriangularPulseResponse` | Normalized triangular pulse `[u, v]`. |
| `newmark` | `Newmark` | Newmark-beta history `[u, v, a]`. |
| `newmark_bilinear` | `NewmarkBilinear` | Bilinear kinematic spring history `[u, v, a, fs]` from rest. |
| `newmark_mdof_work_len` | `NewmarkMdofWorkLen` | MDOF scalar workspace size `2*n*n+2*n`. |
| `newmark_mdof` | `NewmarkMdof` | Average-acceleration MDOF history. |
| `central_difference` | `CentralDifference` | Explicit history; requires `Omega*dt < 2`. |
| `piecewise_exact` | `PiecewiseExact` | Exact history for a load linear between samples. |
| `piecewise_peak` | `PiecewisePeak` | Peak sampled absolute displacement from rest. |
| `energy_history` | `EnergyHistory` | `[EK, ED, ES, EI]` per unit mass from rest. |
| `input_energy_spectrum` | `InputEnergySpectrum` | `[max EI, sqrt(2*max EI)]` per period. |
| `response_spectrum` | `ResponseSpectrum` | `[SD, PSV, PSA]` per period. |
| `response_spectrum_total` | `ResponseSpectrumTotal` | Peak relative velocity and total acceleration `[SV, SA]`. |
| `ductility_demand` | `DuctilityDemand` | Peak displacement divided by yield displacement. |
| `yield_strength_for_ductility` | `YieldStrengthForDuctility` | Yield force per mass for a target ductility. |
| `constant_ductility_spectrum` | `ConstantDuctilitySpectrum` | `[Fy, yield displacement, strength reduction factor]`. |
| `rayleigh_coefficients` | `RayleighCoefficients` | `[a0, a1]` for `C = a0*M + a1*K`. |
| `rayleigh_ratio` | `RayleighRatio` | Damping ratio at one circular frequency. |
| `zeta_from_decay` | `ZetaFromDecay` | Damping ratio from positive free-decay peaks. |
| `zeta_from_half_power` | `ZetaFromHalfPower` | Damping ratio from half-power frequencies. |
| `rayleigh_damping_matrix` | `RayleighDampingMatrix` | Writes `C = a0*M + a1*K`. |
| `modal_damping_matrix` | `ModalDampingMatrix` | Writes damping matrix from mass-normalized modes. |
| `modal_damping_ratios` | `ModalDampingRatios` | Writes modal damping ratios. |
| `modes_work_len` | `ModesWorkLen` | Scalar workspace size `3*n*n`; must fit in `int`. |
| `modes` | `Modes` | Sorted squared frequencies and mass-normalized modes. |
| `participation` | `Participation` | `[gamma, effective mass]` for one mode. |
| `srss` | `Srss` | Square root of sum of squares of modal peaks. |
| `cqc_correlation` | `CqcCorrelation` | Complete quadratic combination correlation. |
| `cqc` | `Cqc` | Combined modal peak with common damping. |
| `modal_time_history` | `ModalTimeHistory` | Relative displacement history at one degree of freedom. |
| `modal_force_frf` | `ModalForceFrf` | Displacement frequency response to a force vector. |
| `modal_ground_frf` | `ModalGroundFrf` | Relative displacement response per ground acceleration. |
| `Sdof::new` | `NewSdof` | Checks circular frequency and damping. |
| `Sdof::from_period` | `SdofFromPeriod` | Constructs from natural period and damping. |
| `Sdof::from_mass_stiffness` | `SdofFromMassStiffness` | Constructs from mass, stiffness, viscous damping. |
| `Sdof::period` | `(*Sdof[T]).Period` | Natural period. |
| `Sdof::damped_omega` | `(*Sdof[T]).DampedOmega` | Damped circular frequency; zero for critical/overdamping. |

| Rust type, constant, or error variant | Go name | Fields or meaning |
|---|---|---|
| `Float` | `Float` | Floating-point constraint. |
| `Sdof<T>` | `Sdof[T]` | `Omega`, `Zeta`. Constructors return pointers. |
| `MdofMatrices<'a, T>` | `MdofMatrices[T]` | Slices `M`, `C`, `K`. |
| `ModalBasis<'a, T>` | `ModalBasis[T]` | `Omega2`, `Phi`, `N`, `Gamma`. |
| `VERSION` | `Version` | Library version string. |
| `Error<T>` | `error` | Interface implemented by the four pointer error types below. |
| `Error::InvalidInput` | `InvalidInputError` | `Name`, `Reason`. |
| `Error::Unstable` | `UnstableError[T]` | `Limit`. |
| `Error::NotPositiveDefinite` | `NotPositiveDefiniteError` | `Column` (zero-based). |
| `Error::NotConverged` | `NotConvergedError` | `Sweeps`. |

Use one consistent unit system. With metres, seconds and kilograms, `Omega` is
rad/s, `Zeta` is dimensionless, periods and `dt` are seconds, and `[u, v, a]` uses
m, m/s, m/s². Angles are radians. SDOF loads `p` are force per unit mass (m/s²),
with `p = -ag` for ground acceleration. MDOF loads have force units (N).
Pulse displacement is divided by static deflection; its velocity is per second.
Harmonic factors are dimensionless, except phase in radians. Rayleigh `a0` is s⁻¹
and `a1` is seconds. Energy per mass is m²/s²; equivalent velocity is m/s.
Yield force per mass is m/s², and ductility and reduction factors are dimensionless.

Matrices use row-major storage. `Phi[j*n+i]` is component `i` of mode `j`;
mass-normalized mode shapes have units kg⁻¹ᐟ², `Omega2` has s⁻², participation
`Gamma` has kg¹ᐟ², and effective mass has kg. Damping matrices have kg/s.
MDOF histories store the displacement vector, velocity vector, then acceleration
vector for each sample. Frequency responses store `[real, imag]` for `exp(i*w*t)`;
the ground response per acceleration has units s².
Spectrum peaks and piecewise peaks are at sample times; intersample extrema are not searched.

## Errors

Use `errors.Is` to identify a variant, including through wrapped errors, and
`errors.As` to read its fields. The concrete errors are pointers; declare a pointer
variable and pass its address to `errors.As`, as the checked example below shows.
For a stability error, use the same type parameter as the call, such as
`var detail *dynamics.UnstableError[float32]`.

| Sentinel | Concrete pointer type | Rust `Display` text (also Go `Error()` text) |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `ErrUnstable` | `*UnstableError[T]` | `unstable: dt must be less than {limit}` |
| `ErrNotPositiveDefinite` | `*NotPositiveDefiniteError` | `mass matrix not positive definite at column {column}` |
| `ErrNotConverged` | `*NotConvergedError` | `no convergence after {sweeps} sweeps` |

Braces denote the field values, not literal braces. Invalid inputs include nonfinite
values, domain violations, and insufficient slice lengths. Checks follow each
function's documented order. `Limit` is exclusive; `Column` starts at zero.
`Sweeps` reports the completed iteration count. Check errors before using results.

## Results and bits

The Go functions follow the steps and operation order of the Rust code. Go's
`math` transcendental functions do not use the Rust `libm` algorithms, and Go
computes the `float32` transcendental operations in `float64` before rounding back.
A Go result can therefore differ from Rust in the last bits: results are not
bit-identical to Rust.

The Go tests hold every replayed result within the tolerance of its fixture row,
using the same bounds as the Rust tests: `|y - o| <= k * eps * scale`. Route X
also checks `|y - x| <= k * eps * scale + |x - o|`. These are measured fixture
bounds, not accuracy guarantees for arbitrary inputs.
Products that feed a sum are explicitly rounded as `T(x*y) + z`, preventing an
architecture from fusing the multiplication and addition into an FMA. The same
rounding rule applies to products feeding subtraction and accumulated sums.

## Tests

The tests replay `tests/fixtures/cases.tsv` and `cases_f32.tsv`, with the sample
records in `records.tsv`. They also replay the paired f64/f32 tables in `tests/data/`:
`damping_matrix.tsv`, `damping_matrix_f32.tsv`, `energy.tsv`, `energy_f32.tsv`,
`modal_frf.tsv`, `modal_frf_f32.tsv`, `modal_history.tsv`, `modal_history_f32.tsv`,
`elastoplastic.tsv`, `elastoplastic_f32.tsv`, `newmark_mdof.tsv`,
`newmark_mdof_f32.tsv`, `pulse_shapes.tsv`, `pulse_shapes_f32.tsv`,
`ductility.tsv`, `ductility_f32.tsv`, `spectrum_total.tsv`, and
`spectrum_total_f32.tsv`. The fixture files and generators remain shared with Rust.
Tests cover both precisions, invalid inputs, buffer preservation, and mathematical properties.

From the repository root run `nice -n 10 tools/gate.sh`; a passing run ends with
`GATE GREEN`. Its Go steps use `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`
and check that the module uses only the standard library. The following commands
run from the repository root unless inside the indicated subshell:

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The formatter commands must print nothing. `golangci-lint` reads
[go/.golangci.yml](../go/.golangci.yml). Cross builds include big-endian
linux/s390x. The gate skips unavailable optional tools; without a C compiler it
runs Go tests without the race detector using `CGO_ENABLED=0`.
To run only the examples and document checks:

```sh
(cd go && go test -race -run 'Example|Docs' -v ./...)
```

## Example

The following bodies are copied from the marked examples in
[go/example_test.go](../go/example_test.go). Import `fmt` and the `dynamics` package;
for the second body also import `errors`. Run each body inside its own function.
The arguments are from the first valid `free_response` case and its first invalid
case (`InvalidInput:t`) in `cases.tsv`. Values print to 10 significant digits.

```go
sys, err := dynamics.NewSdof(6.283185307179586, 0.0)
if err != nil {
	panic(err)
}
state, err := dynamics.FreeResponse(sys, 1.0, 0.0, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("u=%.10g v=%.10g a=%.10g\n", state[0], state[1], state[2])
```

```go
sys, err := dynamics.NewSdof(6.283185307179586, 0.05)
if err != nil {
	panic(err)
}
_, err = dynamics.FreeResponse(sys, 1.0, 0.0, -1.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, dynamics.ErrInvalidInput))
var detail *dynamics.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("%s: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("%v\n", err)
```

<!-- expected output of go/example_test.go -->

```text
u=1 v=0 a=-39.4784176
invalid input: true
t: must be finite and not negative
invalid input t: must be finite and not negative
```

## Numbers with an uncertainty

Plain calls do not change: same signature, same result bits, no new argument. This
section is only for a caller who has a standard deviation for an input.

A plain call and an uncertain call side by side. The uncertain function has `U` at the
end of its name and takes one `Measured` (`Value`, `StdDev`) for each input, in the
order of the plain function. `dynamics.Exact(v)` is an input with `StdDev` 0.

```go
plain, err := dynamics.RayleighRatio(0.5, 0.002, 10.0)
```

```go
u, err := dynamics.RayleighRatioU(
	dynamics.Measured[float64]{Value: 0.5, StdDev: 0.01},
	dynamics.Exact(0.002),
	dynamics.Exact(10.0),
)
fmt.Println(u) // value +/- std_dev, and a warning when there is one
```

`u.Value` has the same bits as `plain`. `u.StdDev` follows the variance of the
partial derivatives. A function with several outputs returns a struct of `Uncertain`
values, for example `HarmonicResponseU` gives `Rd`, `Phase`, `Rv`, `Ra` and `Tr`.
For a correlation matrix and the gradients, use the `Propagate` form, which takes
slices: `RayleighRatioPropagate(values, stdDev, corr)` (`corr` is `nil` for none).
It returns `Propagated` with `Outputs` and `Gradients`.

- A `StdDev` that is negative, infinite or NaN gives `*BadStdDevError` (it names the input).
- A wrong correlation matrix gives `*BadCorrelationError`.
- A nominal value outside the range gives the plain `*InvalidInputError`.
- Nominal value +/- 2 standard deviations outside the range, or a corner of the
  function within that distance: `err` is nil and `Warning` names the input
  (`near_limit: zeta`); `String` shows it.
- A jump, or a pole, makes that output unavailable: `Value` and `StdDev` are NaN and
  `Err` (`*UnavailableError`) has the reason. Other outputs are normal. When no output
  is left, the call returns the `*UnavailableError` as `err`.

The functions are `RayleighCoefficientsU`, `RayleighRatioU`, `ZetaFromDecayU`,
`ZetaFromHalfPowerU`, `HarmonicResponseU`, `ResonancePeakU`, `CqcCorrelationU`,
`FreeResponseU`, `StepResponseU`, `RectangularPulseResponseU`, `RampStepResponseU`,
`HalfSinePulseResponseU` and `TriangularPulseResponseU`, each with a `...Propagate`
form. They follow `src/uncertain.rs` of the Rust library. The `Sdof` constructors and
methods have no uncertain form in the Rust library, so they have none here.
Values and gradients are checked against `go/testdata/uncertain_reference.tsv`.

The [guide page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, corners, unavailable outputs and correlated inputs.

## cgo package

Import `ricemath.com/dynamics/cgo` as `dynamicscgo` to
obtain the Rust results through the C library. Build the static library from
the repository root before building Go code that imports this package:

```sh
cargo build --release -p ricemath-dynamics-capi
```

This optional package requires cgo and a C compiler. It shares `dynamics.Sdof`
and the concrete error types with pure Go. Functions use float64; an `F32`
suffix selects float32. `SdofPeriod` and `SdofDampedOmega` expose C's system
queries as functions. See the package comment for the functions available
only in pure Go. Buffers must not overlap. Each call owns its error detail,
so concurrent calls with separate buffers are independent. With
`CGO_ENABLED=0`, only the package documentation is built.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`, on an
11th Gen Intel Core i7-11850H CPU, produced these results:

| Benchmark | ns/op |
|---|---:|
| StepResponseGo | 6548 |
| StepResponseCgo | 10446 |
| FreeResponseGo | 1695 |
| FreeResponseCgo | 2812 |

These single-iteration timings include cold-call effects and are not stable
performance estimates. The benchmarks use the first successful fixture row
for each function. Choose pure Go by default for portability and simple
builds. Choose cgo when the Rust numerical results are required and the C
build dependency is acceptable. Agreement tests cover both fixture precisions,
including error types and fields, and report how many value rows have equal bits.
