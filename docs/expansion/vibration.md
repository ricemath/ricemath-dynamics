# Vibration isolation: function list

Task: DYN-FUNCTION-LIST-OF-THE-VIBRATION-GROUP. Plan file 104, section 6.1. This file is a list only; no code
of a new function is written in this task. The later tasks that write the functions are filed from this list.
The test `tests/expansion_vibration_list.rs` checks the form of this file.

Notation. `r` is the frequency ratio (excitation frequency divided by natural frequency, no unit). `zeta` is
the damping ratio (no unit). `k` is a stiffness in N/m, `m` a mass in kg, `c` a damping coefficient in
N*s/m, `f` a frequency in Hz, `omega` an angular frequency in rad/s. Each worked value was computed two
times: with `mpmath` at 40 digits, and with exact fractions or plain double arithmetic; both agree to 12
significant digits. A result of 12 digits is rounded; a short result is exact.

## Already here

These public items of `src/` cover part of the subject. They are not listed again below.

- `Sdof::from_mass_stiffness`, `Sdof::new`, `Sdof::period`, `Sdof::damped_omega` (src/system.rs): the
  natural angular frequency `omega = sqrt(k/m)`, the period and the damped frequency of a one-mass system.
- `harmonic_response` and `resonance_peak` (src/harmonic.rs): the dynamic magnification of a mass under a
  steady force, and its peak. This is the relative-motion magnification, not the transmissibility.
- `zeta_from_decay`, `zeta_from_half_power` (src/damping.rs): the damping ratio from a test.

## Part 1: Isolation and transmissibility of a mass on a spring and a damper

### natural_frequency_hz
Input: stiffness (N/m), range: finite and > 0
Input: mass (kg), range: finite and > 0
Result: natural frequency in Hz
Formula: f = sqrt(k / m) / (2 * pi)
Error: stiffness or mass not finite or <= 0 gives an input error
Worked: k=16, m=1 -> 0.636619772368 (= 2/pi)
Worked: k=9, m=4 -> 0.238732414638 (= 3/(4*pi))
Worked: k=100000, m=100 -> 5.03292121045
Definition: the natural angular frequency sqrt(k/m) of the free undamped system divided by 2*pi.

### critical_damping_coefficient
Input: stiffness (N/m), range: finite and > 0
Input: mass (kg), range: finite and > 0
Result: critical damping coefficient in N*s/m
Formula: c_cr = 2 * sqrt(k * m)
Error: stiffness or mass not finite or <= 0 gives an input error
Worked: k=16, m=1 -> 8
Worked: k=9, m=4 -> 12
Worked: k=100000, m=100 -> 6324.55532034
Definition: the value of c where the free motion m*u'' + c*u' + k*u = 0 has a double root, c^2 = 4*k*m.

### damping_ratio_from_damping_coefficient
Input: damping coefficient (N*s/m), range: finite and >= 0
Input: stiffness (N/m), range: finite and > 0
Input: mass (kg), range: finite and > 0
Result: damping ratio (no unit)
Formula: zeta = c / (2 * sqrt(k * m))
Error: damping coefficient < 0, or stiffness or mass <= 0 or not finite, gives an input error
Worked: c=8, k=16, m=1 -> 1
Worked: c=3, k=9, m=4 -> 1/4
Worked: c=1000, k=100000, m=100 -> 0.158113883008
Definition: zeta is c divided by the critical damping coefficient.

### force_transmissibility
Input: frequency ratio r (no unit), range: finite and >= 0
Input: damping ratio zeta (no unit), range: finite and >= 0
Result: ratio of the peak transmitted force to the peak applied force (no unit); the same number is the ratio of the absolute motion of the mass to the motion of the base
Formula: T = sqrt((1 + (2*zeta*r)^2) / ((1 - r^2)^2 + (2*zeta*r)^2))
Error: r or zeta negative or not finite gives an input error; zeta = 0 and r = 1 gives a resonance error (infinite result)
Worked: r=2, zeta=0 -> 1/3
Worked: r=3, zeta=1/10 -> 0.145365530138
Worked: r=1/2, zeta=1/5 -> 1.31382688313
Derivation: a force F*exp(i*w*t) on the mass gives the motion x = (F/k) / (1 - r^2 + 2i*zeta*r); the force through spring and damper is k*x + c*x', so F_T / F = (1 + 2i*zeta*r) / (1 - r^2 + 2i*zeta*r), and T is its modulus. A base motion gives the same expression for the absolute motion.

### transmissibility_phase_angle
Input: frequency ratio r (no unit), range: finite and >= 0
Input: damping ratio zeta (no unit), range: finite and >= 0
Result: phase of the transmitted force behind the applied force, in rad, in the range -pi to 0
Formula: phi = atan2(2*zeta*r, 1) - atan2(2*zeta*r, 1 - r^2)
Error: r or zeta negative or not finite gives an input error
Worked: r=2, zeta=1/10 -> -2.62853474418
Worked: r=1/2, zeta=1/5 -> -0.0632068318975
Worked: r=3, zeta=1/10 -> -2.52631330561
Derivation: the argument of the complex ratio F_T / F of force_transmissibility is arg(1 + 2i*zeta*r) - arg(1 - r^2 + 2i*zeta*r); atan2 keeps the quadrant when r > 1.

### isolation_efficiency
Input: transmissibility T (no unit), range: finite and >= 0
Result: fraction of the force that the isolator stops (no unit); negative when the isolator makes the force larger
Formula: E = 1 - T
Error: T negative or not finite gives an input error
Worked: T=1/4 -> 3/4
Worked: T=3/10 -> 7/10
Worked: T=3/2 -> -1/2
Definition: efficiency is one minus the transmissibility; multiply by 100 for a percent.

### undamped_isolation_efficiency
Input: frequency ratio r (no unit), range: finite, >= 0 and not equal to 1
Result: isolation efficiency of a system with no damping (no unit)
Formula: E = 1 - 1 / |r^2 - 1|
Error: r negative or not finite gives an input error; r = 1 gives a resonance error
Worked: r=2 -> 2/3
Worked: r=3 -> 7/8
Worked: r=5/2 -> 17/21
Derivation: force_transmissibility with zeta = 0 is 1/|1 - r^2|; E = 1 - T. The system isolates (E > 0) only for r > sqrt(2).

### static_deflection_for_natural_frequency
Input: natural frequency (Hz), range: finite and > 0
Input: gravity (m/s^2), range: finite and > 0; the caller gives it
Result: static deflection of the spring under the weight, in m
Formula: delta = g / (2 * pi * f)^2
Error: frequency or gravity <= 0 or not finite gives an input error
Worked: f=5, g=9.81 -> 0.00993960811531
Worked: f=2, g=9.81 -> 0.0621225507207
Worked: f=1/2, g=9.8 -> 0.992947599695
Derivation: the spring holds the weight, k*delta = m*g, so k/m = g/delta; put this in f = sqrt(k/m)/(2*pi) of natural_frequency_hz.

### natural_frequency_from_static_deflection
Input: static deflection (m), range: finite and > 0
Input: gravity (m/s^2), range: finite and > 0; the caller gives it
Result: natural frequency in Hz
Formula: f = sqrt(g / delta) / (2 * pi)
Error: deflection or gravity <= 0 or not finite gives an input error
Worked: delta=1/100, g=9.81 -> 4.98487916486
Worked: delta=1/4, g=9.81 -> 0.996975832973
Worked: delta=1/100, g=1 -> 1.59154943092
Derivation: the inverse of static_deflection_for_natural_frequency, from k/m = g/delta.

### natural_frequency_for_isolation_efficiency
Input: excitation frequency (Hz), range: finite and > 0
Input: wanted efficiency E (no unit), range: finite, > 0 and < 1
Result: the highest natural frequency (Hz) of an undamped isolator that gives at least the efficiency E
Formula: f_n = f / sqrt(1 + 1 / (1 - E))
Error: frequency <= 0 or not finite gives an input error; E outside the range gives an input error
Worked: f=10, E=9/10 -> 3.01511344578
Worked: f=30, E=3/4 -> 13.416407865
Worked: f=50, E=1/2 -> 28.8675134595
Derivation: with r > 1, undamped_isolation_efficiency gives T = 1 - E = 1/(r^2 - 1), so r^2 = 1 + 1/(1 - E) and f_n = f / r.

## Part 2: Tuned absorber and vibration levels

### absorber_mass_ratio
Input: absorber mass (kg), range: finite and > 0
Input: main mass (kg), range: finite and > 0
Result: mass ratio mu (no unit)
Formula: mu = m_a / m
Error: a mass <= 0 or not finite gives an input error
Worked: m_a=5, m=100 -> 1/20
Worked: m_a=50, m=500 -> 1/10
Worked: m_a=1, m=1 -> 1
Definition: the absorber mass divided by the mass of the main system.

### absorber_stiffness_for_frequency
Input: absorber mass (kg), range: finite and > 0
Input: wanted absorber natural frequency (Hz), range: finite and > 0
Result: absorber spring stiffness in N/m
Formula: k_a = m_a * (2 * pi * f_a)^2
Error: mass or frequency <= 0 or not finite gives an input error
Worked: m_a=2, f_a=5 -> 1973.92088022
Worked: m_a=1/2, f_a=10 -> 1973.92088022
Worked: m_a=50, f_a=1/4 -> 123.370055014
Derivation: the inverse of natural_frequency_hz for the stiffness: k = m * (2*pi*f)^2.

### coupled_natural_frequency_ratios
Input: tuning ratio alpha = absorber natural frequency / main natural frequency (no unit), range: finite and > 0
Input: mass ratio mu (no unit), range: finite and > 0
Result: the two natural frequencies of the main mass with the undamped absorber, each divided by the main natural frequency (no unit): [lower, upper]
Formula: s = 1 + (1 + mu) * alpha^2; ratio = sqrt((s -/+ sqrt(s^2 - 4*alpha^2)) / 2)
Error: alpha or mu <= 0 or not finite gives an input error
Worked: alpha=1, mu=1/2 -> [0.707106781187, 1.41421356237]
Worked: alpha=1, mu=1/20 -> [0.894427191, 1.11803398875]
Worked: alpha=9/10, mu=1/10 -> [0.80976774031, 1.11142980289]
Derivation: the equations m*x'' + (k + k_a)*x - k_a*y = 0 and m_a*y'' + k_a*(y - x) = 0 with x, y proportional to exp(i*w*t) have a solution when (w_n^2 + mu*w_a^2 - w^2) * (w_a^2 - w^2) - mu*w_a^4 = 0; this is w^4 - s' * w^2 + w_n^2 * w_a^2 = 0 with s' = w_n^2 + (1 + mu) * w_a^2; divide by w_n^4 for the ratios.

### main_mass_amplification_with_absorber
Input: frequency ratio r = excitation / main natural frequency (no unit), range: finite and >= 0
Input: tuning ratio alpha (no unit), range: finite and > 0
Input: mass ratio mu (no unit), range: finite and > 0
Input: absorber damping ratio zeta_a (no unit), range: finite and >= 0
Result: motion of the main mass divided by the static motion F/k, for a steady force on the main mass (no unit)
Formula: g = r / alpha; H = 1 / | 1 - r^2 - mu * r^2 * (1 + 2i*zeta_a*g) / (1 - g^2 + 2i*zeta_a*g) |
Error: an input outside its range or not finite gives an input error; a zero denominator gives a resonance error
Worked: r=1, alpha=1, mu=1/20, zeta_a=1/10 -> 3.92232270276
Worked: r=9/10, alpha=19/20, mu=1/20, zeta_a=1/10 -> 6.10643673621
Worked: r=2, alpha=1, mu=1/5, zeta_a=0 -> 0.365853658537 (= 15/41)
Derivation: the absorber force on the main mass is Z*(X - Y) with Z = k_a + i*c_a*w; the absorber mass gives Y = Z*X / (Z - m_a*w^2); put this in the main equation (k - m*w^2)*X + Z*(X - Y) = F, divide by k, and use k_a/k = mu*alpha^2 and c_a*w/k_a = 2*zeta_a*g.

### absorber_motion_ratio
Input: absorber frequency ratio g = excitation / absorber natural frequency (no unit), range: finite and >= 0
Input: absorber damping ratio zeta_a (no unit), range: finite and >= 0
Result: |absorber motion / main mass motion| (no unit)
Formula: |Y / X| = sqrt((1 + (2*zeta_a*g)^2) / ((1 - g^2)^2 + (2*zeta_a*g)^2))
Error: input negative or not finite gives an input error; zeta_a = 0 and g = 1 gives a resonance error
Worked: g=1, zeta_a=1/10 -> 5.09901951359 (= sqrt(26))
Worked: g=2, zeta_a=1/5 -> 0.412461490721
Worked: g=1/2, zeta_a=0 -> 4/3
Derivation: from Y = Z*X / (Z - m_a*w^2) in main_mass_amplification_with_absorber, divided by k_a: |Y/X| = |1 + 2i*zeta_a*g| / |1 - g^2 + 2i*zeta_a*g|. The form equals force_transmissibility with g in place of r.

### sine_velocity_amplitude
Input: displacement amplitude (m), range: finite and >= 0
Input: angular frequency (rad/s), range: finite and >= 0
Result: peak velocity of a sine motion in m/s
Formula: v = omega * A
Error: an input negative or not finite gives an input error
Worked: A=1/1000, omega=250 -> 1/4
Worked: A=3/100, omega=20 -> 3/5
Worked: A=1/8, omega=16 -> 2
Derivation: u = A*sin(omega*t) has u' = omega*A*cos(omega*t), peak omega*A.

### sine_acceleration_amplitude
Input: displacement amplitude (m), range: finite and >= 0
Input: angular frequency (rad/s), range: finite and >= 0
Result: peak acceleration of a sine motion in m/s^2
Formula: a = omega^2 * A
Error: an input negative or not finite gives an input error
Worked: A=1/1000, omega=100 -> 10
Worked: A=1/50, omega=30 -> 18
Worked: A=1/4, omega=1/2 -> 1/16
Derivation: u'' = -omega^2 * A * sin(omega*t), peak omega^2 * A.

### sine_displacement_from_acceleration
Input: acceleration amplitude (m/s^2), range: finite and >= 0
Input: angular frequency (rad/s), range: finite and > 0
Result: displacement amplitude of a sine motion in m
Formula: A = a / omega^2
Error: acceleration negative or not finite gives an input error; omega <= 0 or not finite gives an input error
Worked: a=10, omega=100 -> 1/1000
Worked: a=9.81, omega=20 -> 0.024525
Worked: a=2, omega=2 -> 1/2
Derivation: the inverse of sine_acceleration_amplitude.

### sine_rms_from_peak
Input: peak value of a sine (any unit), range: finite and >= 0
Result: the RMS value, in the same unit
Formula: rms = peak / sqrt(2)
Error: peak negative or not finite gives an input error
Worked: peak=2 -> 1.41421356237
Worked: peak=10 -> 7.07106781187
Worked: peak=3 -> 2.12132034356
Derivation: the mean of sin^2 over one period is 1/2, so the RMS of P*sin(w*t) is P / sqrt(2).

### vibration_level_decibel
Input: value (displacement, velocity or acceleration, one unit), range: finite and > 0
Input: reference value (the same unit), range: finite and > 0; the caller gives it
Result: level in dB
Formula: L = 20 * log10(value / reference)
Error: value or reference <= 0 or not finite gives an input error
Worked: value=2, reference=1 -> 6.02059991328
Worked: value=1/2, reference=1 -> -6.02059991328
Worked: value=7, reference=2 -> 10.881360887
Definition: the level of an amplitude quantity in decibel is 20 times the common logarithm of the ratio to the reference.

### amplitude_from_vibration_level
Input: level (dB), range: finite
Input: reference value (any unit), range: finite and > 0; the caller gives it
Result: the value in the unit of the reference
Formula: value = reference * 10^(L / 20)
Error: level or reference not finite, or reference <= 0, gives an input error; a result that is not finite gives an overflow error
Worked: L=3, reference=1 -> 1.41253754462
Worked: L=-6, reference=2 -> 1.00237446725
Worked: L=26, reference=1/10 -> 1.99526231497
Definition: the inverse of vibration_level_decibel.

### combined_level_decibel
Input: levels (dB, list), range: 1 or more finite values; the sources have no fixed phase relation
Result: level of the sum of the sources in dB
Formula: L = 10 * log10(sum of 10^(L_i / 10))
Error: an empty list or a level not finite gives an input error
Worked: levels=[60, 60] -> 63.0102999566
Worked: levels=[70, 70, 70, 70] -> 76.0205999133
Worked: levels=[90, 80] -> 90.4139268516
Derivation: for sources with no fixed phase the mean squares add; a level is 10*log10 of a mean square over a reference, so the mean squares are 10^(L_i/10) times the reference and their sum gives the formula.

## Needs a source

- optimum_absorber_tuning_ratio and optimum_absorber_damping_ratio (the best alpha and zeta_a for a tuned absorber on an undamped main system): the closed forms are in the literature of the trade, but this run read no free document that gives them, and the fixed-point derivation is not done in this file. Not invented. A later task needs a free paper or its own derivation, checked with `main_mass_amplification_with_absorber`.
- Frequency-weighted vibration levels (a weighting curve for the human body or a building): the weighting needs a table or fitted constants from a standard; no free copy was read.
- Vibration dose and exposure limits: a limit value is a rule from a document that this run cannot read.
- Isolators with a loss factor (hysteretic damping) and mounts with a rubber stiffness that changes with frequency: the model constants come from a table of a document not read.

## What a later task changes for each new function

Read from the repository as it is (the model function `zeta_from_half_power` in src/damping.rs is the pattern):

- The module in `src/`: a new file (for example `src/isolation.rs`) with the function, its doc and its entry in `src/lib.rs`. A second form of a function (`_u`, `_propagate`, `_f32`) follows the pattern of the module `src/damping.rs`.
- The spec in `spec/`: a file `spec/<module>.yaml` with `items` and `signatures` (checked by `tools/check_specs.py`).
- The oracle: a definition in `tools/oracle/formulas.py` and `tools/oracle/mirror.py`, the input records in `tests/fixtures/records.tsv`, and the fixture made by `tools/oracle/gen_fixtures.py` (a new `tools/oracle/gen_<module>.py` for a function with a special shape). No fixture value is typed by hand.
- The tests: `tests/<module>.rs`, and the pins `tests/api_names.rs` and `tests/edge_inputs.rs`; a name that has no pin needs a row in `docs/validation-gaps.tsv`.
- The generator of the C header: `tools/gen_capi.py` makes `capi/include/ricemath_dynamics.h` and `capi/src/lib.rs`; the uncertain forms are in `capi/include/ricemath_dynamics_uncertain.h` and `capi/src/uncertain.rs`.
- Each language folder with a list of its functions: `ada/`, `cobol/`, `csharp/`, `excel/`, `excel-xll/`, `fortran/`, `go/`, `java/`, `kotlin/`, `matlab/`, `perl/`, `php/`, `python/`, `r/`, `swift/`, `vb/`, `wasm/`. The folders `ada`, `cobol`, `csharp`, `excel`, `excel-xll`, `fortran`, `go`, `java`, `matlab`, `perl`, `r` and `wasm` also have a file `tools/language_gaps/<language>.txt` for the functions that are not there yet; a generated file changes through its generator (`tools/gen_kotlin.py`, `tools/gen_php.py`, `tools/gen_swift.py`, `tools/gen_number_forms.py`).
- The number forms: `docs/number-forms.tsv` and `docs/number-forms/<module>.tsv`.
- The function page: `docs/pages/functions.md`, and the method note `docs/methods/<module>.md`; the guide `docs/guide/` and the files `docs/assistant/functions.json` and `docs/assistant/questions.tsv`.
- The register of sources: `PROVENANCE.md` and `PROVENANCE.d/`, `docs/bibliography/functions.d/`, and `docs/validation-report.json`.
- A changelog file in `CHANGELOG.d/`.
