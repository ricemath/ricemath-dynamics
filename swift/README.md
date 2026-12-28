# dynamics, for Swift (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.

The Swift package is `RiceMathDynamics`. It is for Swift 6 on Linux. It calls the C library of this project. It has no other package. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 on Linux, Rust, and a copy of this repository. The package is not on a package index. Use it as a path dependency.

1. Build the C library: `cargo build --release -p ricemath-dynamics-capi`. This makes `target/release/libricemath_dynamics_capi.so`.
2. In the `Package.swift` of your program, add the folder `swift/` of this repository as a path dependency, and add the product to your target:

```swift
dependencies: [.package(path: "../ricemath-dynamics/swift")],
targets: [.executableTarget(name: "MyProgram", dependencies: [
    .product(name: "RiceMathDynamics", package: "swift")])]
```

3. Build and run with the folder of the C library: `swift run -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release`.

## Quick start

A tank on a tower has a natural period of 0.5 seconds and 5 percent damping. The program below builds the system, asks for its free vibration after 0.25 seconds, and then shows what an error looks like.

<!-- source of the example: swift/Sources/RiceMathDynamicsExample/main.swift -->
```swift
import RiceMathDynamics

do {
    let tank = try sdofFromPeriod(0.5, zeta: 0.05)
    let state = try freeResponse(tank, u0: 1.0, v0: 0.0, t: 0.25)
    print("omega = \(format(tank.omega))")
    print("u = \(format(state[0])), v = \(format(state[1])), a = \(format(state[2]))")
} catch {
    print("unexpected error: \(error)")
}

do {
    _ = try sdofFromPeriod(-1.0, zeta: 0.05)
} catch let error as DynamicsError {
    print("kind = \(error.kind), field = \(error.field)")
}

func format(_ x: Double) -> String {
    let scaled = Double(Int(x * 10000 + (x < 0 ? -0.5 : 0.5)))
    let sign = scaled < 0 ? "-" : ""
    let digits = Int(abs(scaled))
    let fraction = String(digits % 10000)
    return sign + String(digits / 10000) + "." + String(repeating: "0", count: 4 - fraction.count) + fraction
}
```

This is what it prints:

<!-- expected output of swift/Sources/RiceMathDynamicsExample/main.swift -->
```text
omega = 12.5664
u = -0.8545, v = -0.0423, a = 134.9842
kind = invalidInput, field = period
```

## Number types

Each function has a `Double` form and a `Float` form. The `Double` form takes `Double`, `[Double]` and `Sdof`. The `Float` form takes `Float`, `[Float]` and `SdofFloat`. Use one form for the whole calculation.

Where the C library fills a buffer, the Swift function makes the buffer and returns it as an array. A history has 3 values for each sample: `u`, `v` and `a`. Use one unit system for all inputs. Angles are in radians.

Each call keeps nothing after it returns. The functions keep no state, so more than one thread can call them at the same time. The result types are `Sendable`.

## Errors

When the library rejects an input, the function throws `DynamicsError`. It never gives you a status number. It has:
- `kind`: the error kind, an `ErrorKind`: `invalidInput`, `unstable`, `notPositiveDefinite`, `notConverged`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`.
- `field`: the name of the input that is wrong, for example `period`.
- `position`: the zero-based place of the input in the call, or `nil`.
- `reason`: a short text.

The example above prints `kind = invalidInput, field = period`, because a period of -1 is not allowed. The program goes on after an error.

## Numbers with a standard deviation

A function with the name ending in `Uncertain` takes `Measured` values (a `value` and a `stdDev`) and gives `MeasuredOut` values. A `MeasuredOut` has `value`, `stdDev` and `note`. The call does not throw when the note is not 0: the result is there, but read the note. `warning` gives its text, or `nil` when there is nothing to report. A `nearLimit` note means that the result is valid, near a limit of the formula. An `unavailable` note means that the value and the standard deviation are not a number. The `Uncertain` forms have the `Double` precision only.

Not in this package: the `Float` forms of the `Uncertain` functions, and the forms that take arrays of values and standard deviations (names that end in `_propagate` in the C library). The file `swift/not-in-this-package.tsv` lists them with the reason.

## Functions

Each line of the table is one function. The `Float` form and the `Uncertain` form share the line of the function.

<!-- functions:begin -->
| Function | Inputs (unit) | Result | Other forms |
|---|---|---|---|
| `newmark` | `sys` (omega in rad/s, zeta no unit), `gamma` (no unit), `beta` (no unit), `dt` (s), `p` (load per unit mass), `initial` (length, length/s) | Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order | `Double`, `Float` |
| `centralDifference` | `sys` (omega in rad/s, zeta no unit), `dt` (s), `p` (load per unit mass), `initial` (length, length/s) | Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order | `Double`, `Float` |
| `piecewiseExact` | `sys` (omega in rad/s, zeta no unit), `dt` (s), `p` (load per unit mass), `initial` (length, length/s) | Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order | `Double`, `Float` |
| `piecewisePeak` | `sys` (omega in rad/s, zeta no unit), `dt` (s), `p` (load per unit mass) | Peak: p has n samples in time order; out holds one peak displacement | `Double`, `Float` |
| `responseSpectrum` | `ag` (acceleration), `dt` (s), `zeta` (no unit), `periods` (s) | Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows | `Double`, `Float` |
| `modes` | `k` (stiffness), `m` (mass) | Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged` | `Double`, `Float` |
| `participation` | `m` (mass), `phi` (no unit), `iota` (no unit) | Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]` | `Double`, `Float` |
| `srss` | `r` (response unit) | SRSS: r holds n responses in mode order; out holds one combined response | `Double`, `Float` |
| `cqc` | `r` (response unit), `omega` (rad/s), `zeta` (no unit) | CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response | `Double`, `Float` |
| `sdofNew` | `omega` (rad/s), `zeta` (no unit) | the system from angular frequency and damping ratio | `Double`, `Float`, `sdofNewUncertain` (`Measured`) |
| `sdofFromPeriod` | `period` (s), `zeta` (no unit) | the system from period and damping ratio | `Double`, `Float`, `sdofFromPeriodUncertain` (`Measured`) |
| `sdofFromMassStiffness` | `m` (mass), `k` (stiffness), `c` (damping) | the system from mass, stiffness and viscous damping | `Double`, `Float`, `sdofFromMassStiffnessUncertain` (`Measured`) |
| `harmonicResponse` | `zeta` (no unit), `r` (response unit) | harmonic factors [rd, phase, rv, ra, tr] | `Double`, `Float`, `harmonicResponseUncertain` (`Measured`) |
| `resonancePeak` | `zeta` (no unit) | the resonance peak `[r_peak, rd_peak]` | `Double`, `Float`, `resonancePeakUncertain` (`Measured`) |
| `rayleighCoefficients` | `omegaI` (rad/s), `omegaJ` (rad/s), `zetaI` (no unit), `zetaJ` (no unit) | Rayleigh coefficients [a0, a1] | `Double`, `Float`, `rayleighCoefficientsUncertain` (`Measured`) |
| `rayleighRatio` | `a0` (1/s), `a1` (s), `omega` (rad/s) | the Rayleigh damping ratio at omega | `Double`, `Float`, `rayleighRatioUncertain` (`Measured`) |
| `zetaFromDecay` | `uFirst` (length), `uLast` (length), `cycles` (count) | damping ratio from free decay peaks separated by cycles | `Double`, `Float`, `zetaFromDecayUncertain` (`Measured`) |
| `zetaFromHalfPower` | `f1` (Hz), `f2` (Hz) | damping ratio from displacement half-power frequencies | `Double`, `Float`, `zetaFromHalfPowerUncertain` (`Measured`) |
| `cqcCorrelation` | `beta` (no unit), `zeta` (no unit) | the equal-damping CQC correlation coefficient | `Double`, `Float`, `cqcCorrelationUncertain` (`Measured`) |
| `sdofPeriod` | `sys` (omega in rad/s, zeta no unit) | the natural period | `Double`, `Float`, `sdofPeriodUncertain` (`Measured`) |
| `sdofDampedOmega` | `sys` (omega in rad/s, zeta no unit) | damped angular frequency, or zero for critical or overdamping | `Double`, `Float`, `sdofDampedOmegaUncertain` (`Measured`) |
| `freeResponse` | `sys` (omega in rad/s, zeta no unit), `u0` (length), `v0` (length/s), `t` (s) | free vibration [u, v, a] at time t | `Double`, `Float`, `freeResponseUncertain` (`Measured`) |
| `stepResponse` | `sys` (omega in rad/s, zeta no unit), `t` (s) | step response [u, v] per unit static deflection | `Double`, `Float`, `stepResponseUncertain` (`Measured`) |
| `rectangularPulseResponse` | `sys` (omega in rad/s, zeta no unit), `td` (s), `t` (s) | rectangular pulse response [u, v] per unit static deflection | `Double`, `Float`, `rectangularPulseResponseUncertain` (`Measured`) |
| `rampStepResponse` | `sys` (omega in rad/s, zeta no unit), `tr` (s), `t` (s) | ramp step response [u, v] per unit static deflection | `Double`, `Float`, `rampStepResponseUncertain` (`Measured`) |
| `rayleighDampingMatrix` | `a0` (1/s), `a1` (s), `m` (mass), `k` (stiffness) | m,k,c have n n values | `Double`, `Float` |
| `modalDampingMatrix` | `m` (mass), `phi` (no unit), `omega2` (rad^2/s^2), `zeta` (no unit) | m,phi,work,c have n n values; omega2,zeta have n | `Double`, `Float` |
| `modalDampingRatios` | `c` (damping), `phi` (no unit), `omega2` (rad^2/s^2) | c,phi have n n values; omega2,zeta have n | `Double`, `Float` |
| `newmarkBilinear` | `sys` (omega in rad/s, zeta no unit), `yieldForce` (load per unit mass), `hardening` (no unit), `dt` (s), `p` (load per unit mass) | p has samples values; out has samples rows `[u,v,a,plastic displacement]` | `Double`, `Float` |
| `newmarkMdof` | `m` (mass), `c` (damping), `k` (stiffness), `dt` (s), `p` (load per unit mass), `u0` (length), `v0` (length/s) | m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error | `Double`, `Float` |
| `energyHistory` | `sys` (omega in rad/s, zeta no unit), `dt` (s), `ag` (acceleration) | ag has samples values; out has samples rows `[kinetic,strain,damping,input]` | `Double`, `Float` |
| `inputEnergySpectrum` | `ag` (acceleration), `dt` (s), `zeta` (no unit), `periods` (s) | ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error | `Double`, `Float` |
| `modalTimeHistory` | `omega2` (rad^2/s^2), `phi` (no unit), `gamma` (no unit), `zeta` (no unit), `ag` (acceleration), `dt` (s) | omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error | `Double`, `Float` |
| `modalForceFrf` | `omega2` (rad^2/s^2), `phi` (no unit), `zeta` (no unit), `force` (force), `w` (rad/s) | omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs | `Double`, `Float` |
| `modalGroundFrf` | `omega2` (rad^2/s^2), `phi` (no unit), `gamma` (no unit), `zeta` (no unit), `w` (rad/s) | omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs | `Double`, `Float` |
| `responseSpectrumTotal` | `ag` (acceleration), `dt` (s), `zeta` (no unit), `periods` (s) | ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error | `Double`, `Float` |
| `ductilityDemand` | `sys` (omega in rad/s, zeta no unit), `yieldForce` (load per unit mass), `hardening` (no unit), `dt` (s), `ag` (acceleration) | ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error | `Double`, `Float` |
| `yieldStrengthForDuctility` | `sys` (omega in rad/s, zeta no unit), `mu` (no unit), `hardening` (no unit), `dt` (s), `ag` (acceleration) | ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error | `Double`, `Float` |
| `constantDuctilitySpectrum` | `ag` (acceleration), `dt` (s), `zeta` (no unit), `mu` (no unit), `hardening` (no unit), `periods` (s) | ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error | `Double`, `Float` |
| `halfSinePulseResponse` | `sys` (omega in rad/s, zeta no unit), `td` (s), `t` (s) | `half_sine_pulse_response` `[u,v]` | `Double`, `Float`, `halfSinePulseResponseUncertain` (`Measured`) |
| `triangularPulseResponse` | `sys` (omega in rad/s, zeta no unit), `td` (s), `t` (s) | `triangular_pulse_response` `[u,v]` | `Double`, `Float`, `triangularPulseResponseUncertain` (`Measured`) |
| `modesWorkLen` | `n` (count) | work length (count) | `Double`, `Float` |
| `newmarkMdofWorkLen` | `n` (count) | work length (count) | `Double`, `Float` |
<!-- functions:end -->

## Function pages

<!-- sections:begin -->
### newmark

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

- `func newmark(_ sys: Sdof, gamma: Double, beta: Double, dt: Double, p: [Double], initial: [Double]) throws -> [Double]`
- the same call with `Float` values

### centralDifference

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

- `func centralDifference(_ sys: Sdof, dt: Double, p: [Double], initial: [Double]) throws -> [Double]`
- the same call with `Float` values

### piecewiseExact

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

- `func piecewiseExact(_ sys: Sdof, dt: Double, p: [Double], initial: [Double]) throws -> [Double]`
- the same call with `Float` values

### piecewisePeak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

- `func piecewisePeak(_ sys: Sdof, dt: Double, p: [Double]) throws -> Double`
- the same call with `Float` values

### responseSpectrum

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

- `func responseSpectrum(_ ag: [Double], dt: Double, zeta: Double, periods: [Double]) throws -> [Double]`
- the same call with `Float` values

### modes

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

- `func modes(_ k: [Double], m: [Double], n: Int) throws -> Modes`
- the same call with `Float` values

### participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

- `func participation(_ m: [Double], n: Int, phi: [Double], iota: [Double]) throws -> [Double]`
- the same call with `Float` values

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

- `func srss(_ r: [Double]) throws -> Double`
- the same call with `Float` values

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

- `func cqc(_ r: [Double], omega: [Double], zeta: Double) throws -> Double`
- the same call with `Float` values

### sdofNew

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

- `func sdofNew(_ omega: Double, zeta: Double) throws -> Sdof`
- the same call with `Float` values

### sdofFromPeriod

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

- `func sdofFromPeriod(_ period: Double, zeta: Double) throws -> Sdof`
- the same call with `Float` values

### sdofFromMassStiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

- `func sdofFromMassStiffness(_ m: Double, k: Double, c: Double) throws -> Sdof`
- the same call with `Float` values

### harmonicResponse

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

- `func harmonicResponse(_ zeta: Double, r: Double) throws -> [Double]`
- the same call with `Float` values

### resonancePeak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

- `func resonancePeak(_ zeta: Double) throws -> [Double]`
- the same call with `Float` values

### rayleighCoefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

- `func rayleighCoefficients(_ omegaI: Double, omegaJ: Double, zetaI: Double, zetaJ: Double) throws -> [Double]`
- the same call with `Float` values

### rayleighRatio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

- `func rayleighRatio(_ a0: Double, a1: Double, omega: Double) throws -> Double`
- the same call with `Float` values

### zetaFromDecay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

- `func zetaFromDecay(_ uFirst: Double, uLast: Double, cycles: UInt32) throws -> Double`
- the same call with `Float` values

### zetaFromHalfPower

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

- `func zetaFromHalfPower(_ f1: Double, f2: Double) throws -> Double`
- the same call with `Float` values

### cqcCorrelation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

- `func cqcCorrelation(_ beta: Double, zeta: Double) throws -> Double`
- the same call with `Float` values

### sdofPeriod

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

- `func sdofPeriod(_ sys: Sdof) throws -> Double`
- the same call with `Float` values

### sdofDampedOmega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

- `func sdofDampedOmega(_ sys: Sdof) throws -> Double`
- the same call with `Float` values

### freeResponse

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

- `func freeResponse(_ sys: Sdof, u0: Double, v0: Double, t: Double) throws -> [Double]`
- the same call with `Float` values

### stepResponse

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

- `func stepResponse(_ sys: Sdof, t: Double) throws -> [Double]`
- the same call with `Float` values

### rectangularPulseResponse

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

- `func rectangularPulseResponse(_ sys: Sdof, td: Double, t: Double) throws -> [Double]`
- the same call with `Float` values

### rampStepResponse

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

- `func rampStepResponse(_ sys: Sdof, tr: Double, t: Double) throws -> [Double]`
- the same call with `Float` values

### rayleighDampingMatrix

**In plain words:** Damping matrix `C = a0 M + a1 K` of a many-mass system.

- `func rayleighDampingMatrix(_ a0: Double, a1: Double, m: [Double], k: [Double], n: Int) throws -> [Double]`
- the same call with `Float` values

### modalDampingMatrix

**In plain words:** Damping matrix of a many-mass system from a damping ratio for each mode: `C = M Phi diag(2 zeta omega) Phi' M`.

- `func modalDampingMatrix(_ m: [Double], phi: [Double], omega2: [Double], zeta: [Double], n: Int) throws -> [Double]`
- the same call with `Float` values

### modalDampingRatios

**In plain words:** The damping ratio of each mode of a damping matrix (the diagonal of `Phi' C Phi` in modal terms).

- `func modalDampingRatios(_ c: [Double], phi: [Double], omega2: [Double], n: Int) throws -> [Double]`
- the same call with `Float` values

### newmarkBilinear

**In plain words:** Newmark method for a system with a bilinear (elastic, then yielding) spring.

- `func newmarkBilinear(_ sys: Sdof, yieldForce: Double, hardening: Double, dt: Double, p: [Double]) throws -> [Double]`
- the same call with `Float` values

### newmarkMdof

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

- `func newmarkMdof(_ m: [Double], c: [Double], k: [Double], n: Int, dt: Double, p: [Double], u0: [Double], v0: [Double]) throws -> [Double]`
- the same call with `Float` values

### energyHistory

**In plain words:** The energies of a system under a ground acceleration record, at each sample.

- `func energyHistory(_ sys: Sdof, dt: Double, ag: [Double]) throws -> [Double]`
- the same call with `Float` values

### inputEnergySpectrum

**In plain words:** Largest input energy and its equivalent velocity for a list of periods.

- `func inputEnergySpectrum(_ ag: [Double], dt: Double, zeta: Double, periods: [Double]) throws -> [Double]`
- the same call with `Float` values

### modalTimeHistory

**In plain words:** Displacement of one degree of freedom of a many-mass system under a ground acceleration record, by the sum of the modes.

- `func modalTimeHistory(_ omega2: [Double], phi: [Double], n: Int, gamma: [Double], zeta: Double, ag: [Double], dt: Double, dof: Int) throws -> [Double]`
- the same call with `Float` values

### modalForceFrf

**In plain words:** Frequency response of each mode to a force pattern that goes up and down at the frequency `w`.

- `func modalForceFrf(_ omega2: [Double], phi: [Double], n: Int, zeta: Double, force: [Double], w: Double) throws -> [Double]`
- the same call with `Float` values

### modalGroundFrf

**In plain words:** Frequency response of each mode to a ground acceleration at the frequency `w`.

- `func modalGroundFrf(_ omega2: [Double], phi: [Double], n: Int, gamma: [Double], zeta: Double, w: Double) throws -> [Double]`
- the same call with `Float` values

### responseSpectrumTotal

**In plain words:** Largest relative velocity and largest total acceleration for a list of periods.

- `func responseSpectrumTotal(_ ag: [Double], dt: Double, zeta: Double, periods: [Double]) throws -> [Double]`
- the same call with `Float` values

### ductilityDemand

**In plain words:** The largest displacement over the yield displacement for a system with a bilinear spring.

- `func ductilityDemand(_ sys: Sdof, yieldForce: Double, hardening: Double, dt: Double, ag: [Double]) throws -> Double`
- the same call with `Float` values

### yieldStrengthForDuctility

**In plain words:** The yield force at which a system reaches a given ductility.

- `func yieldStrengthForDuctility(_ sys: Sdof, mu: Double, hardening: Double, dt: Double, ag: [Double]) throws -> Double`
- the same call with `Float` values

### constantDuctilitySpectrum

**In plain words:** The yield force and the displacement that give one ductility, for a list of periods.

- `func constantDuctilitySpectrum(_ ag: [Double], dt: Double, zeta: Double, mu: Double, hardening: Double, periods: [Double]) throws -> [Double]`
- the same call with `Float` values

### halfSinePulseResponse

**In plain words:** Response of a system to a load shaped like half a sine wave, then no load.

- `func halfSinePulseResponse(_ sys: Sdof, td: Double, t: Double) throws -> [Double]`
- the same call with `Float` values

### triangularPulseResponse

**In plain words:** Response of a system to a load shaped like a triangle (up to the middle of `td`, then down), then no load.

- `func triangularPulseResponse(_ sys: Sdof, td: Double, t: Double) throws -> [Double]`
- the same call with `Float` values

### modesWorkLen

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

- `func modesWorkLen(_ n: Int) -> Int`
- the same call with `Float` values
<!-- sections:end -->

## Release notes
- The first release has the whole `Double` and `Float` library for Swift 6 on Linux, and the `Uncertain` forms with the `Double` precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
