# ricemath-dynamics

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

## Number types

Each function `name` takes `f64`; `name_f32` takes `f32` and rounds the result one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. For example, `rayleigh_ratio(0.0, 0.0, 1.0)` gives `0.0`, `rayleigh_ratio_f32(0.0_f32, 0.0, 1.0)` gives `0.0_f32`, and the measured form gives `0.0 ± 0.0`. A ratio result is exact when its listed formula uses exact arithmetic and the result fits; otherwise it is rounded once. A 64-bit integer that `f64` cannot hold is an error, not a rounded input. The full list is `docs/number-forms.tsv`.

## In plain words

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake. The field is called [structural dynamics](https://en.wikipedia.org/wiki/Structural_dynamics).

![A block of mass m on a spring and a damper, pushed by a load p(t); the arrow u shows how far the block moves.](../images/sdof-model.svg)

You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.

**What you can do with it:**
- Describe a one-mass system with its frequency and damping, its period, or its mass, stiffness and damper: [Sdof::new](#sdofnew), [Sdof::from_period](#sdoffrom_period), [Sdof::from_mass_stiffness](#sdoffrom_mass_stiffness).
- In Rust, `Measured` is the shared type of `ricemath-core` (the same type in each ricemath library); `Measured::new` gives its error, which turns into `UncertainError` of this library with `?`.
- In JavaScript, Excel (Office.js), Perl and Excel XLL, the functions `Sdof::from_period`, `Sdof::from_mass_stiffness`, `Sdof::period` and `Sdof::damped_omega` are `sdof_from_period`, `sdof_from_mass_stiffness`, `sdof_period` and `sdof_damped_omega`, each with a form with an uncertainty. `Sdof::new` has no function there: the other functions take `omega` and `zeta` as the system.
- Find how it moves after you pull it away and let go: [free_response](#free_response).
- Find how it moves when a load starts at once, acts for a short time or grows slowly: [step_response](#step_response), [rectangular_pulse_response](#rectangular_pulse_response), [ramp_step_response](#ramp_step_response).
- Find how much a steady up and down push is made larger, and at which frequency the shaking is worst: [harmonic_response](#harmonic_response), [resonance_peak](#resonance_peak).
- Find the motion under a load that you measured, given as a list of numbers: [piecewise_exact](#piecewise_exact), [piecewise_peak](#piecewise_peak), [newmark](#newmark), [central_difference](#central_difference).
- Find the largest movement that an earthquake record causes in systems of many periods: [response_spectrum](#response_spectrum).
- Get a damping number from a test, or make damping for two chosen frequencies: [zeta_from_decay](#zeta_from_decay), [zeta_from_half_power](#zeta_from_half_power), [rayleigh_coefficients](#rayleigh_coefficients).
- Find the natural frequencies and shake patterns of a system with many masses, and add up the modes: [modes](#modes), [participation](#participation), [srss](#srss), [cqc](#cqc).

**Who uses it:**
- Structural engineers check a building or a tank tower for an earthquake. They read the largest sideways movement from a response spectrum.
- Mechanical engineers check if a machine on a floor will shake the floor. They look at the amplification and the transmissibility of a steady push.
- Test engineers hit a structure and record how the shaking dies out. They get the damping ratio from two peaks.
- Students of vibration theory check hand calculations against exact results.

**Main topics:**
- [Structural dynamics](https://en.wikipedia.org/wiki/Structural_dynamics): how a structure moves when the load changes with time. This is the topic of the whole library.
- [Mass-spring-damper model](https://en.wikipedia.org/wiki/Mass-spring-damper_model): one mass on a spring and a damper. It is the system of the first functions. It has one <abbr title="SDOF: single degree of freedom, one mass that moves in one direction">SDOF</abbr>.
- [Damping ratio](https://en.wikipedia.org/wiki/Damping_ratio): how fast the shaking dies out. Two functions find it from a test: [logarithmic decrement](https://en.wikipedia.org/wiki/Logarithmic_decrement) and [half-power points](https://en.wikipedia.org/wiki/Half-power_point).
- [Resonance](https://en.wikipedia.org/wiki/Resonance): a big shake when the push has nearly the natural frequency.
- [Response spectrum](https://en.wikipedia.org/wiki/Response_spectrum): the largest movement of many systems under one ground record. [Earthquake engineering](https://en.wikipedia.org/wiki/Earthquake_engineering) uses it.
- [Newmark-beta method](https://en.wikipedia.org/wiki/Newmark-beta_method): a step-by-step way to find the motion in time.
- [Modal analysis](https://en.wikipedia.org/wiki/Modal_analysis): the [normal modes](https://en.wikipedia.org/wiki/Normal_mode) of a system with many masses (<abbr title="MDOF: multi degree of freedom, many masses or many directions">MDOF</abbr>), and the ways to add the modes (<abbr title="SRSS: square root of the sum of the squares of the peaks">SRSS</abbr> and <abbr title="CQC: complete quadratic combination, a way to add peaks that also works for close frequencies">CQC</abbr>).

**A small example.** A mass of 2 kg sits on a spring of 800 N/m with a damper of 4 N s/m. The library finds the [natural frequency](https://en.wikipedia.org/wiki/Natural_frequency) 20 radians per second and the damping ratio 0.05. With no damping, a load that starts at once makes the system move to twice its still deflection after half a period.

```rust
use ricemath_dynamics::{Sdof, step_response};
let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
assert!((sys.omega - 20.0).abs() < 1e-12); // natural frequency, rad/s
assert!((sys.zeta - 0.05).abs() < 1e-15);  // damping ratio
let free = Sdof::new(2.0_f64, 0.0)?;       // no damping
let [u, _v] = step_response(&free, core::f64::consts::PI / 2.0)?;
assert!((u - 2.0).abs() < 1e-14);          // twice the static deflection
```

The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.

## Words to know

- **System**: the thing that shakes. This library has a one-mass system (one weight on one spring) and, for modes, a system with many masses.
- **SDOF**: "single degree of freedom". A system with one mass that moves in one direction. See [degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_(mechanics)).
- **MDOF**: "multi degree of freedom". A system with many masses or many directions.
- **[Natural frequency](https://en.wikipedia.org/wiki/Natural_frequency) (`omega`)**: how fast the system shakes by itself, in [radians](https://en.wikipedia.org/wiki/Radian) per second. Multiply [hertz](https://en.wikipedia.org/wiki/Hertz) by 2 pi to get radians per second. See also [angular frequency](https://en.wikipedia.org/wiki/Angular_frequency).
- **Natural period**: the time of one full shake by itself. It is 2 pi divided by `omega`. It is the inverse of the [frequency](https://en.wikipedia.org/wiki/Frequency) in hertz.
- **[Damping ratio](https://en.wikipedia.org/wiki/Damping_ratio) (`zeta`)**: how fast the shaking dies out. It is a plain number: 0 means it never dies out, and 1 means "critical", the least damping that stops all swinging. 5 percent is 0.05. See [critical damping](https://en.wikipedia.org/wiki/Critical_damping).
- **[Free vibration](https://en.wikipedia.org/wiki/Vibration)**: shaking with no push, after a start movement or a start speed.
- **Step load**: a load that starts at once and then stays. The mathematical name is the [Heaviside step function](https://en.wikipedia.org/wiki/Heaviside_step_function).
- **Pulse**: a load that acts for a short time and then stops. The simple shape here is a [rectangular function](https://en.wikipedia.org/wiki/Rectangular_function).
- **Ramp**: a load that grows in a straight line and then stays. See [ramp function](https://en.wikipedia.org/wiki/Ramp_function).
- **Harmonic load**: a load that goes up and down like a [sine wave](https://en.wikipedia.org/wiki/Sine_wave), again and again. The motion that stays after the first start effects die out is the [steady state](https://en.wikipedia.org/wiki/Steady_state).
- **[Resonance](https://en.wikipedia.org/wiki/Resonance)**: a big shake that happens when the push has nearly the same frequency as the natural frequency.
- **Amplification factor**: how many times larger the shaking is than the movement from the same load held still.
- **[Transmissibility](https://en.wikipedia.org/wiki/Transmissibility_(vibration))**: the part of the push that goes through the system to its support.
- **[Response spectrum](https://en.wikipedia.org/wiki/Response_spectrum)**: the largest movement of many systems with different periods, all under the same ground record.
- **Ground acceleration record (`ag`)**: a list of ground accelerations, one for each time step.
- **Time step (`dt`)**: the time between two numbers of a record.
- **Load per unit mass**: the force divided by the mass. A ground record gives it as `-ag`.
- **[Mode](https://en.wikipedia.org/wiki/Normal_mode)**: one pattern in which a many-mass system can shake by itself. Each mode has its own frequency. See [modal analysis](https://en.wikipedia.org/wiki/Modal_analysis).
- **Mass-normalized**: scaled so that the mode shape, squared and weighted by the masses, equals 1.
- **<abbr title="How strongly a mode takes part when the whole system moves with the ground.">Participation factor</abbr>**: how strongly a mode takes part in a ground movement.
- **<abbr title="The part of the total mass that one mode moves.">Effective modal mass</abbr>**: the part of the total mass that a mode moves.
- **<abbr title="Square root of the sum of the squares of the modal peaks. It suits modes whose frequencies are far apart.">SRSS</abbr> and <abbr title="Complete quadratic combination: it adds the modal peaks with a weight for each pair of modes, so it also works when the frequencies are close.">CQC</abbr>**: two ways to add the largest values of the modes. SRSS suits modes with far apart frequencies. CQC also works when the frequencies are close.
- **<abbr title="Damping made from a part of the mass matrix and a part of the stiffness matrix: c = a0 m + a1 k.">Rayleigh damping</abbr>**: damping that is made from a part of the mass and a part of the stiffness.
- **[Logarithmic decrement](https://en.wikipedia.org/wiki/Logarithmic_decrement)**: the natural logarithm of the ratio of two peaks of a free shake, per cycle.
- **[Half-power frequencies](https://en.wikipedia.org/wiki/Half-power_point)**: the two frequencies, one below and one above the peak, where the shaking is the peak divided by the square root of 2.
- **[Newmark method](https://en.wikipedia.org/wiki/Newmark-beta_method) and central difference method**: step-by-step ways to calculate a response in time. Central difference is an [explicit method](https://en.wikipedia.org/wiki/Explicit_and_implicit_methods) built on [finite differences](https://en.wikipedia.org/wiki/Finite_difference). It becomes wrong if the step is too large (see [numerical stability](https://en.wikipedia.org/wiki/Numerical_stability)).
- **<abbr title="Positive definite: the product x^T M x is above 0 for every vector x that is not zero. A real mass matrix has this property.">Positive definite</abbr>**: a property of a real mass matrix. See [positive-definite matrix](https://en.wikipedia.org/wiki/Positive-definite_matrix).

## How the parts fit together

![Map of the functions in three lanes: one mass, many masses and damping, with arrows for the usual order of calls.](../images/call-map.svg)

- **One mass.** First make a system with [Sdof::new](#sdofnew), [Sdof::from_period](#sdoffrom_period) or [Sdof::from_mass_stiffness](#sdoffrom_mass_stiffness). Then pass it to a time function.
  - For no load or a simple load (step, pulse, ramp), use the closed forms: [free_response](#free_response), [step_response](#step_response), [rectangular_pulse_response](#rectangular_pulse_response), [ramp_step_response](#ramp_step_response). They are exact for any time.
  - For a load that you give as a list, use [piecewise_exact](#piecewise_exact) (exact for a load that is a straight line between two samples). Use [newmark](#newmark) or [central_difference](#central_difference) when you want those step-by-step methods. [piecewise_peak](#piecewise_peak) keeps only the largest movement.
  - For a steady up and down push you need no system, only `zeta` and the frequency ratio: [harmonic_response](#harmonic_response), then [resonance_peak](#resonance_peak) for the worst case.
  - For an earthquake record, call [response_spectrum](#response_spectrum). It builds one system for each period and calls [piecewise_peak](#piecewise_peak).
- **Many masses.** Call [modes_work_len](#modes_work_len) to size the work list, then [modes](#modes). Call [participation](#participation) for each mode. Add the peak values of the modes with [srss](#srss), or with [cqc](#cqc) when frequencies are close ([cqc_correlation](#cqc_correlation) is the weight for one pair).
- **Damping.** Read `zeta` from a test with [zeta_from_decay](#zeta_from_decay) or [zeta_from_half_power](#zeta_from_half_power), and give it to [Sdof::new](#sdofnew). For a many-mass system, [rayleigh_coefficients](#rayleigh_coefficients) makes the two Rayleigh numbers for two frequencies (for example two roots of `omega2` from [modes](#modes)), and [rayleigh_ratio](#rayleigh_ratio) checks the damping at any frequency.

## The system

All the time functions need a system. You make it with one of these functions. Each one checks its inputs.

### Sdof::new

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**More detail:** `omega` is the [natural frequency](https://en.wikipedia.org/wiki/Natural_frequency): how fast the system swings when nothing pushes it, in radians per unit time. `zeta` is the [damping ratio](https://en.wikipedia.org/wiki/Damping_ratio): the damping divided by the critical damping. The two numbers fix the equation of motion per unit mass, `u'' + 2 zeta omega u' + omega^2 u = p(t)`. Here `u` is the displacement and `p` is the load per unit mass. The library does not know units: you give every value in one unit system.

**How it fits:** Call it first: the time functions take the system that it returns. If you know the period or the mass and stiffness, use [Sdof::from_period](#sdof::from_period) or [Sdof::from_mass_stiffness](#sdof::from_mass_stiffness) instead. Then go on to [free_response](#free_response), [step_response](#step_response) or [piecewise_exact](#piecewise_exact).

**Inputs:**
- `omega`: natural frequency, in radians per unit time. It must be finite, normal and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system.

**It fails when:** `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`).

**Method:** It checks the two numbers and keeps them.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`, `zeta`); in Rust the name ends in `_u`. Warning `near_limit` when `omega` is within 2 `std_dev` of 0, or `zeta` is within 2 `std_dev` of 0. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** defined or derived in its method section (complete). Method: docs/methods/system.md#sdofnew. [Bibliography](bibliography.md).

### Sdof::from_period

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**More detail:** The natural period is the time of one full swing with no damping. The function turns it into the [angular frequency](https://en.wikipedia.org/wiki/Angular_frequency) with `omega = 2 pi / period`. A period of 0.5 gives `omega` equal to 4 pi, about 12.57 radians per unit time. A frequency `f` in hertz has the period `1 / f`.

**How it fits:** It gives the same system as [Sdof::new](#sdof::new) with `omega = 2 pi / period`. [Sdof::period](#sdof::period) gives the period back. Then go on to [free_response](#free_response) or [step_response](#step_response).

**Inputs:**
- `period`: natural period, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system with `omega` equal to 2 pi divided by `period`.

**It fails when:** `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`).

**Method:** It divides 2 pi by the period and then checks the result as `Sdof::new` does.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`period`, `zeta`); in Rust the name ends in `_u`. Warning `near_limit` when `period` or `zeta` is within 2 `std_dev` of its limit (0). No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** defined or derived in its method section (complete). Method: docs/methods/system.md#sdoffrom_period. [Bibliography](bibliography.md).

### Sdof::from_mass_stiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**More detail:** This is a [mass-spring-damper model](https://en.wikipedia.org/wiki/Mass-spring-damper_model). The stiffness is the force for one unit of stretch of the spring. The function sets `omega` to the square root of `k / m` and `zeta` to `c / (2 sqrt(k m))`. For example, a mass of 2 kg, a stiffness of 800 N/m and a damping coefficient of 4 N s/m give `omega` equal to 20 radians per second and `zeta` equal to 0.05. A weight is a force, not a mass.

**How it fits:** Use it when you have real parts. Use [Sdof::new](#sdof::new) when you have `omega` and `zeta`, or [Sdof::from_period](#sdof::from_period) when you have the period. Then go on to the time functions, for example [step_response](#step_response).

**Inputs:**
- `m`: mass, for example in kg. It must be finite and greater than 0.
- `k`: stiffness, force per length, for example in N/m. It must be finite and greater than 0.
- `c`: damping coefficient, force per speed, for example in N s/m. It must be finite and 0 or more.
- All three must use one unit system.

**Result:** An `Sdof` system.

**It fails when:** `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite.

**Method:** It sets `omega` to the square root of `k` over `m`, and `zeta` to `c` over twice the square root of `k` times `m`.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`m`, `k`, `c`); in Rust the name ends in `_u`. Warning `near_limit` when `m`, `k` or `c` is within 2 `std_dev` of its limit (0). No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** defined or derived in its method section (complete). Method: docs/methods/system.md#sdoffrom_mass_stiffness. [Bibliography](bibliography.md).

### Sdof::period

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**More detail:** The period is the time of one full swing with no damping: `2 pi / omega`. A system with `omega` equal to 20 radians per second has a period of about 0.314 time units. A stiff or light system has a short period. The function does not use the damping.

**How it fits:** It is the inverse of [Sdof::from_period](#sdof::from_period). With damping, the swing that you see is slower: use [Sdof::damped_omega](#sdof::damped_omega). The periods that you give to [response_spectrum](#response_spectrum) are periods of this kind.

**Inputs:** the system only.

**Result:** The natural period, in the time unit of `omega`. It is greater than 0.

**It fails when:** it never fails.

**Method:** It divides 2 pi by `omega`.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`); in Rust the name ends in `_u`. Warning `near_limit` when `omega` is within 2 `std_dev` of 0. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** defined or derived in its method section (complete). Method: docs/methods/system.md#sdofperiod. [Bibliography](bibliography.md).

### Sdof::damped_omega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**More detail:** Damping makes the swing slower. The damped frequency is `omega sqrt(1 - zeta^2)`, as in the [damping ratio](https://en.wikipedia.org/wiki/Damping_ratio) article. For `zeta` equal to 0.05 it is only a little less than `omega`. For `zeta` of 1 or more the answer is 0, because the system does not swing.

**How it fits:** Use it to compare with the swing that you measure on a free shake or compute with [free_response](#free_response). The undamped values are in [Sdof::new](#sdof::new) and [Sdof::period](#sdof::period).

**Inputs:** the system only.

**Result:** The damped frequency, in radians per unit time. It is between 0 and `omega`.

**It fails when:** it never fails.

**Method:** It multiplies `omega` by the square root of 1 minus `zeta` squared, or gives 0 if `zeta` is 1 or more.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`, `zeta`); in Rust the name ends in `_u`. Warning `near_limit` when `omega` is within 2 `std_dev` of 0, or `zeta` is within 2 `std_dev` of 0. Corner at `zeta` = 1: you get the result with a `near_limit` warning when `zeta` is within 2 `std_dev` of 1. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** defined or derived in its method section (complete). Method: docs/methods/system.md#sdofdamped_omega. [Bibliography](bibliography.md).

## Free shaking and simple loads

These functions give the exact answer in closed form. They work for a load that is a step, a rectangular pulse or a ramp, or for no load at all.

### free_response

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**More detail:** Free vibration is shaking with no outside load: only the start state drives it. The motion is a wave that dies out, `exp(-zeta omega t)` times a cosine and a sine. For `zeta` of 1 or more there is no wave, only a decay. One formula covers all damping ratios, and the code uses a form that stays exact near critical damping. The acceleration follows from the equation of motion: `a = -2 zeta omega v - omega^2 u`. This is the closed-form solution of the [damped harmonic oscillator](https://en.wikipedia.org/wiki/Harmonic_oscillator). Example: with no damping, one full period brings back the start state.

**How it fits:** Give it a system from [Sdof::new](#sdof::new). For a load that starts from rest use [step_response](#step_response), and for a load given as a list use [piecewise_exact](#piecewise_exact). If you measure the peaks of such a shake, [zeta_from_decay](#zeta_from_decay) gives the damping ratio.

**Inputs:**
- `sys`: the system.
- `u0`: start displacement, in length units. It must be finite.
- `v0`: start speed, in length per time. It must be finite.
- `t`: time after the start, in time units. It must be finite and 0 or more.

**Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`.

**It fails when:** `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type.

**Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`, `zeta`, `u0`, `v0`, `t`); in Rust the name ends in `_u`. Warning `near_limit` when `t` or `zeta` is within 2 `std_dev` of 0. Corner where the formula changes its series (`zeta` below 1): you get the result with a `near_limit` warning. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/free.md#free_response. [Bibliography](bibliography.md).

### step_response

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**More detail:** A step load starts at once at time 0 and then stays, like a weight put on a spring ([Heaviside step function](https://en.wikipedia.org/wiki/Heaviside_step_function)). The static deflection is the load divided by the stiffness, the movement that the load gives when it is held still. The result is in units of that deflection. With no damping the system swings around 1 and reaches 2 after half a period. The code adds 1 to the free response that starts at minus 1.

**How it fits:** Give it a system from [Sdof::new](#sdof::new). If the load stops after a time, use [rectangular_pulse_response](#rectangular_pulse_response). If it grows slowly, use [ramp_step_response](#ramp_step_response). For a measured load use [piecewise_exact](#piecewise_exact).

**Inputs:**
- `sys`: the system.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values.

**It fails when:** `t` is not finite or is less than 0, or the answer is too large for the number type.

**Method:** It adds 1 to the free response that starts at minus 1.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`, `zeta`, `t`); in Rust the name ends in `_u`. Warning `near_limit` when `t` or `zeta` is within 2 `std_dev` of 0. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/pulse.md#step_response. [Bibliography](bibliography.md).

### rectangular_pulse_response

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**More detail:** The load is constant for the time `td` and then zero. It is a [rectangular function](https://en.wikipedia.org/wiki/Rectangular_function) in time. While the load acts, the result is the step response. After `td` the system shakes freely from the state that it had at `td`. For example, an undamped system with `omega` equal to 2 and a pulse of one natural period (pi) is at rest again after the pulse.

**How it fits:** Before `td` it equals [step_response](#step_response). After `td` it uses [free_response](#free_response). For a load that grows slowly use [ramp_step_response](#ramp_step_response). For any shape use [piecewise_exact](#piecewise_exact).

**Inputs:**
- `sys`: the system.
- `td`: how long the load acts, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

**Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`, `zeta`, `td`, `t`); in Rust the name ends in `_u`. Warning `near_limit` when `td` or `t` is within 2 `std_dev` of 0. Corner at `t` = `td`: you get the result with a `near_limit` warning. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/pulse.md#rectangular_pulse_response. [Bibliography](bibliography.md).

### ramp_step_response

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**More detail:** The load grows in a straight line from 0 to its final value in the rise time `tr`, and then stays ([ramp function](https://en.wikipedia.org/wiki/Ramp_function)). During the rise the code adds the straight-line load to a free response. After `tr` it uses a free response from the state at `tr`. For example, an undamped system with `omega` equal to 2 and a rise time of one natural period (pi) ends at the static deflection, at rest.

**How it fits:** Use [step_response](#step_response) when the load arrives at once and [rectangular_pulse_response](#rectangular_pulse_response) when it stops again. The free response that the code uses is [free_response](#free_response). For a load of any shape use [piecewise_exact](#piecewise_exact).

**Inputs:**
- `sys`: the system.
- `tr`: the rise time, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

**Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega`, `zeta`, `tr`, `t`); in Rust the name ends in `_u`. Warning `near_limit` when `tr` or `t` is within 2 `std_dev` of 0. Corner at `t` = `tr`: you get the result with a `near_limit` warning. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/pulse.md#ramp_step_response. [Bibliography](bibliography.md).

## Loads that go up and down

The picture shows how much a steady push makes the displacement larger (`rd`) when the push frequency changes. The curves come from the formula of [harmonic_response](#harmonic_response).

![Three curves of displacement amplification against frequency ratio r for damping ratios 0.05, 0.2 and 0.5; the lightest damping has a tall peak of about 10 just below r = 1.](../images/resonance-curve.svg)

### harmonic_response

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**More detail:** A harmonic push goes up and down like a sine wave. After the first start effects die out, the system moves at the push frequency: this is the [steady state](https://en.wikipedia.org/wiki/Steady_state). `rd` tells how many times larger the displacement is than for the same force held still. The formula is `rd = 1 / sqrt((1 - r^2)^2 + (2 zeta r)^2)`. The phase is the lag of the motion behind the push ([phase](https://en.wikipedia.org/wiki/Phase_(waves))). The code gives `rv = r rd` and `ra = r^2 rd`. `tr` is the [transmissibility](https://en.wikipedia.org/wiki/Transmissibility_(vibration)). At `r` equal to 0 the answer is `rd` = 1, phase 0 and `tr` = 1.

**How it fits:** It needs no system, only `zeta` and `r`. [resonance_peak](#resonance_peak) finds the worst `r` for you. For the whole motion in time under a push, make a load list and use [piecewise_exact](#piecewise_exact).

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `r`: the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

**Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility.

**It fails when:** `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type.

**Method:** It uses the closed-form steady-state formulas for a one-mass system.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`zeta`, `r`); in Rust the name ends in `_u`. Warning `near_limit` when `zeta` or `r` is within 2 `std_dev` of 0. No corner. The point `zeta` = 0 with `r` = 1 is an input error. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/harmonic.md#harmonic_response. [Bibliography](bibliography.md).

### resonance_peak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**More detail:** [Resonance](https://en.wikipedia.org/wiki/Resonance) is the big shake when the push frequency is near the natural frequency. For `x = 1 - 2 zeta^2` above 0, the peak is at `r = sqrt(x)` and its height is `1 / (2 zeta sqrt(1 - zeta^2))`. For light damping the peak is just below `r` = 1 and the height is about `1 / (2 zeta)`. For example, `zeta` = 0.05 gives a height of about 10. For more damping (`x` of 0 or less) there is no peak above `r` = 0, and the answer is `[0, 1]`.

**How it fits:** It finds the maximum of the curve that [harmonic_response](#harmonic_response) computes for each `r`. The picture above shows the curve for three damping ratios. A measured resonance curve gives the damping with [zeta_from_half_power](#zeta_from_half_power).

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and greater than 0.

**Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1.

**It fails when:** `zeta` is not finite or not greater than 0.

**Method:** It uses the closed-form place of the maximum of the displacement factor.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`zeta`); in Rust the name ends in `_u`. Warning `near_limit` when `zeta` is within 2 `std_dev` of 0. Corner at `zeta` = 1/sqrt(2): you get the result with a `near_limit` warning. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/harmonic.md#resonance_peak. [Bibliography](bibliography.md).

## Loads from a list of numbers

Use these functions when the load is a list of values at equal time steps.

### piecewise_exact

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

**More detail:** You give the load per unit mass at equal time steps. The method treats the load as a straight line between two samples ([piecewise linear function](https://en.wikipedia.org/wiki/Piecewise_linear_function)) and then solves each step exactly. So the only approximation is the shape of the load between the samples, and the step can be large. Row 0 of `out` is the start state, and row `i` is the state at `i` times `dt`. For a ground record, give `p` as `-ag`. Example: a constant load from rest on an undamped system gives `u = (p / omega^2)(1 - cos(omega t))`.

**How it fits:** Make the system with [Sdof::new](#sdof::new) first. [piecewise_peak](#piecewise_peak) gives only the largest displacement. [newmark](#newmark) and [central_difference](#central_difference) are other step-by-step methods. [response_spectrum](#response_spectrum) repeats the peak for many periods.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

**Method:** It solves each step exactly, for a load that is a straight line between two samples.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Calculation of response spectra from strong-motion earthquake records (complete). Method: docs/methods/piecewise.md#piecewise_exact. [Bibliography](bibliography.md).

### piecewise_peak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**More detail:** The result is the largest absolute displacement, `max |u|`, at the sample times, for a system that starts at rest. A peak that falls between two samples is not seen. The function runs the same steps as [piecewise_exact](#piecewise_exact) and needs no output list. For example, a constant load of 4 on an undamped system with `omega` equal to 2 gives a peak of `1 - cos(0.4)` at the third sample, because the displacement still rises.

**How it fits:** Use it instead of [piecewise_exact](#piecewise_exact) when you do not need the history. [response_spectrum](#response_spectrum) calls it once for each period.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

**Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more.

**It fails when:** `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite.

**Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Calculation of response spectra from strong-motion earthquake records (complete). Method: docs/methods/piecewise.md#piecewise_peak. [Bibliography](bibliography.md).

### newmark

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

**More detail:** The [Newmark-beta method](https://en.wikipedia.org/wiki/Newmark-beta_method) is an implicit step-by-step method. The two settings `gamma` and `beta` say how the acceleration changes inside a step. The pair 1/2 and 1/4 is the average acceleration method, and 1/2 and 1/6 is the linear acceleration method. At each sample the code balances the forces and finds the new displacement, speed and acceleration. Row 0 of `out` holds the start state, and its acceleration comes from the equation of motion. Example: a system with `omega` equal to 2 and `zeta` equal to 0.05, start displacement 1 and no load, starts with the row `[1, 0, -4]`.

**How it fits:** Make the system with [Sdof::new](#sdof::new) first. [piecewise_exact](#piecewise_exact) is exact when the load is a straight line between samples. [central_difference](#central_difference) is the explicit choice for small steps. [piecewise_peak](#piecewise_peak) gives only the peak.

**Inputs:**
- `sys`: the system.
- `gamma`, `beta`: the two settings of the method, no unit. Both must be finite and greater than 0. The pair 1/2 and 1/4 is the average acceleration method. The pair 1/2 and 1/6 is the linear acceleration method.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

**Method:** It uses the Newmark-beta update with the balance of forces at each sample.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** A Method of Computation for Structural Dynamics (complete). Method: docs/methods/newmark.md#newmark. [Bibliography](bibliography.md).

### central_difference

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

**More detail:** This is an [explicit method](https://en.wikipedia.org/wiki/Explicit_and_implicit_methods) based on [central differences](https://en.wikipedia.org/wiki/Finite_difference): the next displacement comes from the two before it. It is cheap, but it is stable only for `omega dt` below 2 ([numerical stability](https://en.wikipedia.org/wiki/Numerical_stability)), so the function returns the error "unstable" for a larger step. Row 0 of `out` is the start state. Example: with `omega` = 1, `dt` = 0.5, start displacement 1 and no load, the second row has `u` = 0.875.

**How it fits:** Make the system with [Sdof::new](#sdof::new) first. If the step is too large for it, use [newmark](#newmark) or [piecewise_exact](#piecewise_exact), which have no such limit.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable").

**Method:** It uses the explicit central difference formulas.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Dynamics of Structures (complete). Method: docs/methods/central.md#central_difference. [Bibliography](bibliography.md).

## Earthquake response spectrum

### response_spectrum

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

**More detail:** For each period the function builds a system with `Sdof::from_period` and the damping `zeta`. It finds the largest displacement `SD` under the record with [piecewise_peak](#piecewise_peak). Then it gives `PSV = omega SD` and `PSA = omega^2 SD`. Together this is the elastic [response spectrum](https://en.wikipedia.org/wiki/Response_spectrum) that [earthquake engineering](https://en.wikipedia.org/wiki/Earthquake_engineering) reads. Example: a constant 1 m/s² for 1 s on an undamped system with a period of 1 s gives `PSA` = 2 m/s², twice the static value.

**How it fits:** It needs no system: it makes one for each period. Its engine is [piecewise_peak](#piecewise_peak). To see the whole history of one system, use [piecewise_exact](#piecewise_exact) with `-ag`.

**Inputs:**
- `ag`: the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite.
- `dt`: time step of the record, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `periods`: the natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0.
- `out`: a list of rows to fill. It needs at least one row for each period.

**Result:** In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s².

**It fails when:** `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type.

**Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Calculation of response spectra from strong-motion earthquake records (complete). Method: docs/methods/spectrum.md#response_spectrum. [Bibliography](bibliography.md).

## Damping

One way to find the damping ratio is to let the system shake freely and compare two peaks. The picture shows the idea of [zeta_from_decay](#zeta_from_decay).

![A decaying wave with two marked peaks one cycle apart; the second peak is half as high as the first.](../images/free-decay.svg)

### rayleigh_coefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**More detail:** [Damping](https://en.wikipedia.org/wiki/Damping) of many masses is often made as `c = a0 m + a1 k`: a part of the mass matrix and a part of the stiffness matrix. This is Rayleigh damping. At the frequency `omega` the damping ratio is then `a0 / (2 omega) + a1 omega / 2`. The function solves two such equations, so that the two chosen frequencies get the two chosen ratios. The two numbers can be negative. Example: `omega` 2 and 6 with ratios 0.05 and 0.03.

**How it fits:** Take the frequencies from [modes](#modes) (the square roots of `omega2`) and the ratios from tests, for example [zeta_from_decay](#zeta_from_decay). [rayleigh_ratio](#rayleigh_ratio) checks the result at any frequency.

**Inputs:**
- `omega_i`, `omega_j`: two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

**Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative.

**It fails when:** a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0.

**Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`omega_i`, `omega_j`, `zeta_i`, `zeta_j`); in Rust the name ends in `_u`. Warning `near_limit` when a frequency is within 2 `std_dev` of 0 or of the other frequency, or a damping ratio is within 2 `std_dev` of 0. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#rayleigh_coefficients. [Bibliography](bibliography.md).

### rayleigh_ratio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**More detail:** For Rayleigh damping `c = a0 m + a1 k` the damping ratio at the frequency `omega` is `a0 / (2 omega) + a1 omega / 2`. The first part falls with frequency and the second part rises with it. Example: `a0` = 0.2, `a1` = 0.01 and `omega` = 2 give 0.06.

**How it fits:** It is the check for [rayleigh_coefficients](#rayleigh_coefficients): the ratio at one of the two chosen frequencies equals the wanted ratio. Pass the result as `zeta` to [Sdof::new](#sdof::new) for a one-mass system at that frequency.

**Inputs:**
- `a0`: the part of the mass, in 1/time. It must be finite.
- `a1`: the part of the stiffness, in time. It must be finite.
- `omega`: the frequency, in radians per unit time. It must be finite and greater than 0.

**Result:** The damping ratio, no unit.

**It fails when:** `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0.

**Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`a0`, `a1`, `omega`); in Rust the name ends in `_u`. Warning `near_limit` when `omega` is within 2 `std_dev` of 0. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#rayleigh_ratio. [Bibliography](bibliography.md).

### zeta_from_decay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**More detail:** After a hit, a lightly damped system shakes with peaks that fall by the same ratio in each cycle. The [logarithmic decrement](https://en.wikipedia.org/wiki/Logarithmic_decrement) is `delta = ln(u_first / u_last) / cycles`, where `ln` is the [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm). The code converts it to the exact damping ratio `delta / sqrt((2 pi)^2 + delta^2)` for viscous damping. Example: a peak that is half as high after one cycle gives `zeta` of about 0.1097.

**How it fits:** Use the peaks of a record, or of a shake from [free_response](#free_response). Give the result to [Sdof::new](#sdof::new) or [rayleigh_coefficients](#rayleigh_coefficients). If you have a resonance curve and not a free shake, use [zeta_from_half_power](#zeta_from_half_power).

**Inputs:**
- `u_first`: a peak at the start, in any unit. It must be finite and greater than 0.
- `u_last`: a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more.

**Result:** The damping ratio, no unit.

**It fails when:** a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0.

**Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`u_first`, `u_last`; `cycles` stays an exact whole number); in Rust the name ends in `_u`. Warning `near_limit` when a peak is within 2 `std_dev` of 0 or of the other peak. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#zeta_from_decay. [Bibliography](bibliography.md).

### zeta_from_half_power

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**More detail:** A resonance curve has a peak. The [half-power points](https://en.wikipedia.org/wiki/Half-power_point) are the two frequencies where the response is the peak divided by the square root of 2. The wider the gap between them, the more damping. The code uses the exact relation between the two frequencies and `zeta`, with no small-damping shortcut. Example: 0.9 and 1.1 give `zeta` of about 0.0976. Any frequency unit works if both values use it.

**How it fits:** It is the other way to measure damping, next to [zeta_from_decay](#zeta_from_decay). The curve that you read is the kind that [harmonic_response](#harmonic_response) computes. Give the result to [Sdof::new](#sdof::new).

**Inputs:**
- `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

**Result:** The damping ratio, no unit.

**It fails when:** a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`.

**Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`f1`, `f2`); in Rust the name ends in `_u`. Warning `near_limit` when `f1` or `f2` is within 2 `std_dev` of 0 or of the other frequency. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#zeta_from_half_power. [Bibliography](bibliography.md).

## Modes of a many-mass system

### modes_work_len

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**More detail:** The function modes needs memory for three `n` by `n` tables during its work. This function gives their length, 3 times `n` times `n`. It is a constant function, so you can use it to size an array: for `n` = 3 the length is 27 and for `n` = 2 it is 12.

**How it fits:** Call it before [modes](#modes) and make the work list with this length.

**Inputs:**
- `n`: the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

**Result:** The needed length of the work list: 3 times `n` times `n`.

**It fails when:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

**Method:** It multiplies 3 by `n` by `n`.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** defined or derived in its method section (complete). Method: docs/methods/modes.md#modes_work_len. [Bibliography](bibliography.md).

### modes

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

**More detail:** A [normal mode](https://en.wikipedia.org/wiki/Normal_mode) is a pattern in which all masses move together at one frequency. The modes are the solutions of the generalized [eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) problem `K phi = omega^2 M phi`. The code splits `M` with the [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition) and then uses the cyclic [Jacobi eigenvalue algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm), with at most 30 sweeps. The result has the smallest frequency first. Each shape `phi` is mass-normalized, and its first large part is made positive. Example: one mass with `k` = 8 and `m` = 2 gives `omega2` = 4, so `omega` = 2.

**How it fits:** Call [modes_work_len](#modes_work_len) first for the work list. Then call [participation](#participation) for each mode, and add the peaks with [srss](#srss) or [cqc](#cqc). The square roots of `omega2` are the frequencies for [rayleigh_coefficients](#rayleigh_coefficients).

**Inputs:**
- `k`: the stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite.
- `m`: the mass matrix, `n` by `n`, row by row, in mass units. It must be symmetric, finite and positive definite (a real physical mass matrix is).
- `n`: the number of masses. It must be 1 or more.
- `omega2`: a list of `n` places for the squares of the natural frequencies, in (radians per unit time) squared.
- `phi`: a list of `n` times `n` places for the mode shapes. Entry `j` times `n` plus `i` is the part `i` of mode `j`.
- `work`: a list with at least `modes_work_len(n)` places.

**Result:** The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`.

**It fails when:** `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps.

**Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Matrix Computations (complete). Method: docs/methods/modes.md#modes. [Bibliography](bibliography.md).

### participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**More detail:** A mode only takes part in a ground movement as far as its shape fits the movement. The participation factor is `gamma = phi^T M iota / phi^T M phi`, and the effective modal mass is `m_eff = gamma phi^T M iota`. The [mass matrix](https://en.wikipedia.org/wiki/Mass_matrix) is `M`. The influence vector `iota` says which masses move with the ground. The effective modal masses of all modes add up to the total mass. Example: one mass of 2 gives `gamma` = 1 and `m_eff` = 2.

**How it fits:** Take one mode shape from [modes](#modes): part `j` of `phi` has the values from `j * n` to `j * n + n`. Then add the modal peaks with [srss](#srss) or [cqc](#cqc).

**Inputs:**
- `m`: the mass matrix, `n` by `n`, in mass units. All entries must be finite.
- `n`: the number of masses. It must be 1 or more.
- `phi`: one mode shape of `n` finite values.
- `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground).

**Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass.

**It fails when:** `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0.

**Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Dynamics of Structures (complete). Method: docs/methods/modal.md#participation. [Bibliography](bibliography.md).

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**More detail:** SRSS means the square root of the sum of the squares. The result is `sqrt(r1^2 + r2^2 + ...)`. This treats the peaks of the modes as if they did not happen at the same time. The code scales by the largest value first, so large and small values do not overflow. Example: peaks 3 and 4 give 5.

**How it fits:** Use it when the mode frequencies are far apart. If some are close, use [cqc](#cqc). The modes come from [modes](#modes) and their weights from [participation](#participation).

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite.

**Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** Dynamics of Structures (complete). Method: docs/methods/modal.md#srss. [Bibliography](bibliography.md).

### cqc_correlation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**More detail:** Two modes with close frequencies do not peak independently. The correlation `rho` tells how much they act together, from 0 to 1. It depends on the ratio `beta` of the two frequencies and on the damping ratio, which is equal for both. It is exactly 1 when `beta` is 1.

**How it fits:** [cqc](#cqc) calls this for every pair of modes. For far apart modes `rho` is small, and [srss](#srss) is close to [cqc](#cqc).

**Inputs:**
- `beta`: the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta`: the damping ratio of both modes, no unit. It must be finite and greater than 0.

**Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1.

**It fails when:** `beta` or `zeta` is not finite or not greater than 0.

**Method:** It uses the closed-form CQC formula for equal damping.

**Uncertain form:** Same name, one measured number (value, `std_dev`) for each input in the order of the plain call (`beta`, `zeta`); in Rust the name ends in `_u`. Warning `near_limit` when `beta` or `zeta` is within 2 `std_dev` of 0. No corner. no output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Sources:** A response spectrum method for random vibration analysis of MDF systems (complete). Method: docs/methods/modal.md#cqc_correlation. [Bibliography](bibliography.md).

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**More detail:** CQC means complete quadratic combination. It sums `r_i rho_ij r_j` over all pairs of modes and takes the square root, where `rho` is the correlation from [cqc_correlation](#cqc_correlation). When the modes are far apart, the result is close to SRSS. For one mode it gives the peak itself: 3 gives 3.

**How it fits:** It is the alternative to [srss](#srss) for close frequencies. Give it the frequencies from [modes](#modes), as `omega` and not as `omega2`.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega`: the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta`: one damping ratio for all modes, no unit. It must be finite and greater than 0.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0.

**Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

**Uncertain form:** Not in scope: this function takes plain numbers only.

**Sources:** A response spectrum method for random vibration analysis of MDF systems (complete). Method: docs/methods/modal.md#cqc. [Bibliography](bibliography.md).

## Functions of the R package added later

These functions of the C library are in the R package. A matrix is given in the order of the library, as for `modes`. An error of the library is an R error of class `ricemath_dynamics_error`. Examples use `sys <- sdof_new(3, 0.05); ag <- sin(0.07 * (0:99)); ph <- diag(2); o2 <- c(4, 9)`. Every example output below was printed by the package.

The R package has these functions; the other languages list them on their own pages. `half_sine_pulse_response` and `triangular_pulse_response` also take numbers with an uncertainty in R. No function of this list is left out in R.

### half_sine_pulse_response

**In plain words:** Response of a system to a load shaped like half a sine wave, then no load.

**Inputs:** `sys`; `td`: duration of the half sine, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

**Example:**
```r
half_sine_pulse_response(sys, 0.2, 0.1)
```
Output:
```
         u          v 
0.02055956 0.56195074
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/pulse.md#half_sine_pulse_response. [Bibliography](bibliography.md).

### triangular_pulse_response

**In plain words:** Response of a system to a load shaped like a triangle (up to the middle of `td`, then down), then no load.

**Inputs:** `sys`; `td`: duration, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

**Example:**
```r
triangular_pulse_response(sys, 0.2, 0.1)
```
Output:
```
         u          v 
0.01482149 0.44220873
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/pulse.md#triangular_pulse_response. [Bibliography](bibliography.md).

### rayleigh_damping_matrix

**In plain words:** Damping matrix `C = a0 M + a1 K` of a many-mass system.

**Inputs:** `a0` (1/time) and `a1` (time): finite coefficients, for example from `rayleigh_coefficients`; `m` and `k`: n by n mass and stiffness matrices; `n`: size, default `nrow(m)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, or a matrix does not have n by n values.

**Example:**
```r
rayleigh_damping_matrix(0.1, 0.01, diag(2), diag(c(4, 9)))
```
Output:
```
     [,1] [,2]
[1,] 0.14 0.00
[2,] 0.00 0.19
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#rayleigh_damping_matrix. [Bibliography](bibliography.md).

### modal_damping_matrix

**In plain words:** Damping matrix of a many-mass system from a damping ratio for each mode: `C = M Phi diag(2 zeta omega) Phi' M`.

**Inputs:** `m`: n by n mass matrix; `phi`: n by n mode shapes (from `modes`, same order); `omega2`: squared natural frequencies, n values, each greater than 0; `zeta`: damping ratio of each mode, n values, no unit, finite and 0 or more; `n`: size, default `length(omega2)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, `zeta` is negative, or a length does not match.

**Example:**
```r
modal_damping_matrix(diag(2), ph, o2, c(0.02, 0.05))
```
Output:
```
     [,1] [,2]
[1,] 0.08  0.0
[2,] 0.00  0.3
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#modal_damping_matrix. [Bibliography](bibliography.md).

### modal_damping_ratios

**In plain words:** The damping ratio of each mode of a damping matrix (the diagonal of `Phi' C Phi` in modal terms).

**Inputs:** `c`: n by n damping matrix; `phi`: n by n mode shapes; `omega2`: squared natural frequencies, n values; `n`: size, default `length(omega2)`.

**Result:** vector of n damping ratios, no unit.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, or a length does not match.

**Example:**
```r
modal_damping_ratios(modal_damping_matrix(diag(2), ph, o2, c(0.02, 0.05)), ph, o2)
```
Output:
```
[1] 0.02 0.05
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/damping.md#modal_damping_ratios. [Bibliography](bibliography.md).

### modal_force_frf

**In plain words:** Frequency response of each mode to a force pattern that goes up and down at the frequency `w`.

**Inputs:** `omega2`: squared natural frequencies, n values; `phi`: n by n mode shapes; `zeta`: one damping ratio for all modes, no unit, finite and 0 or more; `force`: force pattern, n values; `w`: frequency of the push, in rad per time unit, finite and 0 or more; `n`: default `length(omega2)`.

**Result:** complex vector of n values (displacement per unit of force).

**It fails when:** a value is not finite, `omega2` is not greater than 0, `zeta` or `w` is negative, a length does not match, or the response has no end (`zeta` is 0 and `w` is a natural frequency).

**Example:**
```r
modal_force_frf(o2, ph, 0.02, c(1, 0), 1)
```
Output:
```
[1] 0.3330965-0.008882572i 0.0000000+0.000000000i
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/modal.md#modal_force_frf. [Bibliography](bibliography.md).

### modal_ground_frf

**In plain words:** Frequency response of each mode to a ground acceleration at the frequency `w`.

**Inputs:** `omega2`, `phi`, `zeta`, `w`, `n` as in `modal_force_frf`; `gamma`: participation factor of each mode, n values.

**Result:** complex vector of n values (relative displacement per unit of ground acceleration).

**It fails when:** the same cases as `modal_force_frf`, or a length of `gamma` that does not match.

**Example:**
```r
modal_ground_frf(o2, ph, c(1, 0), 0.02, 1)
```
Output:
```
[1] -0.3330965+0.008882572i  0.0000000+0.000000000i
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/modal.md#modal_ground_frf. [Bibliography](bibliography.md).

### modal_time_history

**In plain words:** Displacement of one degree of freedom of a many-mass system under a ground acceleration record, by the sum of the modes.

**Inputs:** `omega2`, `phi`, `gamma`: as above (n values, n by n, n values); `zeta`: one damping ratio, no unit; `ag`: ground acceleration at equal steps, not empty; `dt`: step, in time units, greater than 0; `dof`: the degree of freedom, counted from 0, less than n.

**Result:** vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared.

**It fails when:** a value or `ag` is not finite, `dt` is 0 or less, `omega2` is not greater than 0, `dof` is n or more, or a length does not match.

**Example:**
```r
head(modal_time_history(o2, ph, c(1, 0.5), 0.02, ag, 0.01, 0), 3)
```
Output:
```
[1]  0.000000e+00 -1.165458e-06 -9.315530e-06
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/modal.md#modal_time_history. [Bibliography](bibliography.md).

### newmark_mdof

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

**Inputs:** `m`, `c`, `k`: n by n matrices; `dt`: step, greater than 0; `p`: load, sample by sample (n values for each sample); `u0`, `v0`: start state, n values each; `n`: default `length(u0)`.

**Result:** list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom.

**It fails when:** `n` is 0, `dt` is 0 or less, a value is not finite, `m` is not positive definite, or a length does not match.

**Example:**
```r
h <- newmark_mdof(diag(2), 0.02 * diag(2), diag(c(4, 9)), 0.01, rep(c(1, 0), 5), c(0, 0), c(0, 0)); h$u[5, ]
```
Output:
```
[1] 0.0007993004 0.0000000000
```

**Sources:** A Method of Computation for Structural Dynamics (complete). Method: docs/methods/newmark.md#newmark_mdof. [Bibliography](bibliography.md).

### newmark_bilinear

**In plain words:** Newmark method for a system with a bilinear (elastic, then yielding) spring.

**Inputs:** `sys`; `yield_force`: force at yield, in the unit of the load, greater than 0; `hardening`: slope after yield as a share of the elastic slope, in [0, 1]; `dt`: step, greater than 0; `p`: load for each sample.

**Result:** matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], or `dt` is 0 or less.

**In Ada:** `Newmark.Newmark_Bilinear` (rows `[u, v, a, fs]`); see [the Ada page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md).

**Example:**
```r
newmark_bilinear(sys, 0.5, 0.1, 0.01, rep(1, 4))
```
Output:
```
                u          v         a      plastic
[1,] 0.0000000000 0.00000000 1.0000000 0.0000000000
[2,] 0.0000499139 0.00998278 0.9965559 0.0004492251
[3,] 0.0001994613 0.01992669 0.9922268 0.0017951514
[4,] 0.0004482094 0.02982292 0.9870192 0.0040338842
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/newmark.md#newmark_bilinear. [Bibliography](bibliography.md).

### energy_history

**In plain words:** The energies of a system under a ground acceleration record, at each sample.

**Inputs:** `sys`; `dt`: step, greater than 0; `ag`: ground acceleration, not empty.

**Result:** matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`.

**It fails when:** `dt` is 0 or less, `ag` is empty or a value is not finite.

**In Ada:** `Piecewise.Energy_History`; see [the Ada page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md).

**Example:**
```r
energy_history(sys, 0.01, ag[1:3])
```
Output:
```
          kinetic      damping       strain        input
[1,] 0.000000e+00 0.000000e+00 0.000000e+00 0.000000e+00
[2,] 6.101872e-08 6.105289e-12 1.830562e-10 1.221687e-07
[3,] 9.715257e-07 3.895701e-10 3.280689e-09 1.216907e-06
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/piecewise.md#energy_history. [Bibliography](bibliography.md).

### input_energy_spectrum

**In plain words:** Largest input energy and its equivalent velocity for a list of periods.

**Inputs:** `ag`; `dt`; `zeta`: damping ratio, no unit, finite and 0 or more; `periods`: in time units, each greater than 0.

**Result:** matrix with one row for each period and the columns `max_input`, `equivalent_velocity`.

**It fails when:** `ag` is empty, a value is not finite, `dt` is 0 or less, `zeta` is negative, or a period is 0 or less.

**In Ada:** `Piecewise.Input_Energy_Spectrum`; see [the Ada page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md).

**Example:**
```r
input_energy_spectrum(ag, 0.01, 0.05, c(0.5, 1))
```
Output:
```
      max_input equivalent_velocity
[1,] 0.01483392           0.1722435
[2,] 0.09958296           0.4462801
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/piecewise.md#input_energy_spectrum. [Bibliography](bibliography.md).

### response_spectrum_total

**In plain words:** Largest relative velocity and largest total acceleration for a list of periods.

**Inputs:** `ag`; `dt`; `zeta`; `periods`: as for `input_energy_spectrum`.

**Result:** matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`).

**It fails when:** the same cases as `input_energy_spectrum`.

**Example:**
```r
response_spectrum_total(ag, 0.01, 0.05, c(0.5, 1))
```
Output:
```
            sv sa_total
[1,] 0.1085630 1.939209
[2,] 0.3334673 2.517102
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/spectrum.md#response_spectrum_total. [Bibliography](bibliography.md).

### ductility_demand

**In plain words:** The largest displacement over the yield displacement for a system with a bilinear spring.

**Inputs:** `sys`; `yield_force`: greater than 0; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the ductility (no unit).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], `dt` is 0 or less, or `ag` is empty.

**In Ada:** `Spectrum.Ductility_Demand`; see [the Ada page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md).

**Example:**
```r
ductility_demand(sys, 0.5, 0.1, 0.01, ag)
```
Output:
```
[1] 1.356236
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/spectrum.md#ductility_demand. [Bibliography](bibliography.md).

### yield_strength_for_ductility

**In plain words:** The yield force at which a system reaches a given ductility.

**Inputs:** `sys`; `mu`: wanted ductility, 1 or more; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the yield force, in the unit of the load.

**It fails when:** a value is not finite, `mu` is less than 1, `hardening` is outside [0, 1], or the search does not converge (`not_converged`).

**In Ada:** `Spectrum.Yield_Strength_For_Ductility`; see [the Ada page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md).

**Example:**
```r
yield_strength_for_ductility(sys, 2, 0.1, 0.01, ag)
```
Output:
```
[1] 0.353907
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/spectrum.md#yield_strength_for_ductility. [Bibliography](bibliography.md).

### constant_ductility_spectrum

**In plain words:** The yield force and the displacement that give one ductility, for a list of periods.

**Inputs:** `ag`; `dt`; `zeta`; `mu`: wanted ductility; `hardening`; `periods`: each greater than 0.

**Result:** matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`.

**It fails when:** the cases of `yield_strength_for_ductility`, or a period that is 0 or less.

**In Ada:** `Spectrum.Constant_Ductility_Spectrum`; see [the Ada page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md).

**Example:**
```r
constant_ductility_spectrum(ag, 0.01, 0.05, 2, 0.1, c(0.5, 1))
```
Output:
```
     yield_force          sd ductility
[1,]    1.181992 0.007485052  1.639563
[2,]    1.404138 0.035567219  1.782729
```

**Sources:** Dynamics of Structures (complete). Method: docs/methods/spectrum.md#constant_ductility_spectrum. [Bibliography](bibliography.md).

## More functions with an uncertain form

`half_sine_pulse_response` and `triangular_pulse_response` (module `pulse`) also take measured numbers. Each takes the system, the pulse duration `td` and the time `t`. Both give a `near_limit` warning when `td` or `t` is within 2 `std_dev` of 0. `half_sine_pulse_response` has a corner at `t` = `td`. `triangular_pulse_response` has corners at `t` = `td` / 2 and `t` = `td`. At a corner you get the result with a `near_limit` warning. No output becomes unavailable. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
