# ricemath-dynamics for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.
Example: a tank on a tower has a natural period of 0.5 seconds and 5 percent damping. You give it a record of an earthquake. The library gives you the largest sideways movement of the tank.
The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.

A single degree of freedom (SDOF) is one mass that moves in one direction.
Natural frequency `omega` is the speed of its free shake, in radians per second.
The damping ratio `zeta` describes how fast that shake dies out; 5 percent is 0.05.
A mode is one shake pattern of a system with many masses.
Mass-normalized modes have unit mass when weighted by the mass matrix.

## Install

The C library version is 0.1.1. Use a C99 compiler.
The same header also compiles as C++11.
A source build needs Rust 1.85 or later and Cargo.
The archive targets and system requirements are below.
Include the public header in your program:

```c
#include <ricemath_dynamics.h>
```

### Prebuilt archives

The C archive workflow builds libraries for these targets. The normal archive is first in each row and is the recommended one: it runs on every processor of its target.

| System | Rust target | Archive (normal, recommended) | Archives for a fixed processor level |
|---|---|---|---|
| Linux x86-64 | `x86_64-unknown-linux-gnu` | `.tar.gz` | `-x86-64-v3`, `-x86-64-v4` |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `.tar.gz` | none |
| macOS x86-64 | `x86_64-apple-darwin` | `.tar.gz` | none |
| macOS ARM64 | `aarch64-apple-darwin` | `.tar.gz` | none |
| Windows x86-64 MSVC | `x86_64-pc-windows-msvc` | `.zip` | `-x86-64-v3`, `-x86-64-v4` |
| Windows ARM64 MSVC | `aarch64-pc-windows-msvc` | `.zip` | none |

A level archive is named `ricemath-dynamics-capi-<version>-<target>-<level>`, with `<level>` `x86-64-v3` or `x86-64-v4`.
It is built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
A program stops on a processor below the level of its archive. Use the normal archive if you are not sure.
On Linux, see the level of a processor with `/lib64/ld-linux-x86-64.so.2 --help`: the list at the end shows `x86-64-v3 (supported, searched)` for each level that the processor has.
A level archive that the release runner could not run is marked `built and not run` in the release text.

When a release is available, get archives from [GitHub Releases](https://github.com/ricemath/ricemath-dynamics/releases).

The archive name is `ricemath-dynamics-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-dynamics-capi-<version>-<target>.zip`.
Each archive has a directory with the same base name.
It contains `include/ricemath_dynamics.h`, the libraries in `lib/`, and the license files.
Linux and macOS include shared and static libraries.
Windows includes the DLL and its `.dll.lib` import library.
It also includes the static `.lib` file when the build produces it.
Use MSVC to link the Windows libraries.

Download the archives and `SHA256SUMS.txt` from the same release.
Keep them in one directory.
Verify the files before extraction:

```sh
sha256sum -c SHA256SUMS.txt
```

Each line must report `OK`.
For one archive, use `sha256sum --ignore-missing -c SHA256SUMS.txt`.
Extract the archive for your target.
Use its `include/` and `lib/` paths in the build commands below.
Linux archives are built on Ubuntu 24.04 with glibc.
macOS archives target macOS 11.0 or later.

### Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-dynamics-capi
```

On Linux, compile a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_dynamics_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself `libricemath_dynamics_capi.so` (Linux) or `@rpath/libricemath_dynamics_capi.dylib` (macOS), not the build folder. A program finds it through the search path of the system, or through `LD_LIBRARY_PATH` or an rpath set at link time, as above.

For a microcontroller, install the Rust target, then build a `no_std` static library
with this command:

```sh
cargo rustc --release -p ricemath-dynamics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

Link `target/thumbv7em-none-eabihf/release/libricemath_dynamics_capi.a` with the
firmware and its target-specific linker script. The C library supplies a panic
handler for targets with `target_os = "none"`; it spins if reached. Link only one
Rust static library into the firmware, so that panic handlers and runtimes do not
conflict. Without `std`, panics are not captured as C errors.

## Quick start

Save this complete program as `prog.c`. Build and run it with the commands in Install.

```c
#include <stdio.h>
#include <ricemath_dynamics.h>

int main(void) {
    rm_dynamics_sdof sys;
    double out[3];
    rm_dynamics_error_detail detail;
    /* A 1000 kg machine mount: 400000 N/m stiffness, 2000 kg/s damping. */
    if (rm_dynamics_sdof_from_mass_stiffness(1000.0, 400000.0, 2000.0, &sys, &detail)) return 1;
    if (rm_dynamics_free_response(&sys, 0.01, 0.0, 0.1, out, &detail)) return 1;
    printf("u=%.6g m v=%.6g m/s a=%.6g m/s2\n", out[0], out[1], out[2]);
    return 0;
}
```
Prints:
```text
u=-0.00333249 m v=-0.164947 m/s a=1.66289 m/s2
```

To catch an input error, check the status before you read an output.

```c
#include <stdio.h>
#include <ricemath_dynamics.h>

int main(void) {
    rm_dynamics_sdof sys;
    rm_dynamics_error_detail detail;
    int32_t code = rm_dynamics_sdof_new(0.0, 0.05, &sys, &detail);
    if (code != RM_DYNAMICS_OK) {
        printf("%s: %s\n", rm_dynamics_error_kind_name(code), detail.field);
    }
    return 0;
}
```
Prints:
```text
invalid_input: omega
```

## Functions

All examples below are C99 statements for the body of `main` in the quick start.
Keep its two include lines and its final `return 0;`.
Each example declares its own data. Use one example at a time.
The ground-motion examples use four illustrative samples, spaced 0.02 s apart.
Supply the complete measured record for your calculation.
Values use SI units: metre (m), second (s), kilogram (kg), and newton (N).
You can use another consistent unit system.
A load per unit mass has acceleration units. Use `p = -ag` for ground motion.
All numerical inputs must be finite unless the section says otherwise.

All buffers belong to the caller. No function allocates or frees memory.
Read-only inputs use `const` pointers. Output and work pointers need writable memory.
Every pointer must be aligned and valid for the full stated count.
All buffers, the system, and the optional detail must be disjoint.
A required pointer cannot be NULL, even when its count is zero.
A short C allocation cannot be detected. It is a caller error.
Counts are scalar elements, not bytes. Check all products before allocation.

Fallible calls return `int32_t`: 0 means success.
They put results in the output arguments and accept an optional final `detail` pointer.
Use `rm_dynamics_error_kind(code)` to decode the error kind before comparison.
The Errors section defines all kinds, code positions, and detail fields.

| Function | Use |
| --- | --- |
| [`rm_dynamics_newmark`](#rm_dynamics_newmark) | Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. |
| [`rm_dynamics_newmark_f32`](#rm_dynamics_newmark_f32) | Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. |
| [`rm_dynamics_central_difference`](#rm_dynamics_central_difference) | Tells you the movement of a system at every time step, with a fast step-by-step method. |
| [`rm_dynamics_central_difference_f32`](#rm_dynamics_central_difference_f32) | Tells you the movement of a system at every time step, with a fast step-by-step method. |
| [`rm_dynamics_piecewise_exact`](#rm_dynamics_piecewise_exact) | Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. |
| [`rm_dynamics_piecewise_exact_f32`](#rm_dynamics_piecewise_exact_f32) | Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. |
| [`rm_dynamics_piecewise_peak`](#rm_dynamics_piecewise_peak) | Tells you the largest movement of a system that starts at rest, under a load that you give as a list. |
| [`rm_dynamics_piecewise_peak_f32`](#rm_dynamics_piecewise_peak_f32) | Tells you the largest movement of a system that starts at rest, under a load that you give as a list. |
| [`rm_dynamics_response_spectrum`](#rm_dynamics_response_spectrum) | Tells you how large a movement a ground record causes in systems of many different periods. |
| [`rm_dynamics_response_spectrum_f32`](#rm_dynamics_response_spectrum_f32) | Tells you how large a movement a ground record causes in systems of many different periods. |
| [`rm_dynamics_modes`](#rm_dynamics_modes) | Tells you the natural frequencies and the shake patterns of a system with many masses. |
| [`rm_dynamics_modes_f32`](#rm_dynamics_modes_f32) | Tells you the natural frequencies and the shake patterns of a system with many masses. |
| [`rm_dynamics_participation`](#rm_dynamics_participation) | Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. |
| [`rm_dynamics_participation_f32`](#rm_dynamics_participation_f32) | Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. |
| [`rm_dynamics_srss`](#rm_dynamics_srss) | Adds the largest values of several modes into one value, when the mode frequencies are far from each other. |
| [`rm_dynamics_srss_f32`](#rm_dynamics_srss_f32) | Adds the largest values of several modes into one value, when the mode frequencies are far from each other. |
| [`rm_dynamics_cqc`](#rm_dynamics_cqc) | Adds the largest values of several modes into one value, also when some mode frequencies are close. |
| [`rm_dynamics_cqc_f32`](#rm_dynamics_cqc_f32) | Adds the largest values of several modes into one value, also when some mode frequencies are close. |
| [`rm_dynamics_sdof_new`](#rm_dynamics_sdof_new) | Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. |
| [`rm_dynamics_sdof_new_f32`](#rm_dynamics_sdof_new_f32) | Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. |
| [`rm_dynamics_sdof_from_period`](#rm_dynamics_sdof_from_period) | Makes a one-mass system when you know the time of one full shake. |
| [`rm_dynamics_sdof_from_period_f32`](#rm_dynamics_sdof_from_period_f32) | Makes a one-mass system when you know the time of one full shake. |
| [`rm_dynamics_sdof_from_mass_stiffness`](#rm_dynamics_sdof_from_mass_stiffness) | Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. |
| [`rm_dynamics_sdof_from_mass_stiffness_f32`](#rm_dynamics_sdof_from_mass_stiffness_f32) | Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. |
| [`rm_dynamics_harmonic_response`](#rm_dynamics_harmonic_response) | Tells you how strongly a system shakes when a push goes up and down at a steady rate. |
| [`rm_dynamics_harmonic_response_f32`](#rm_dynamics_harmonic_response_f32) | Tells you how strongly a system shakes when a push goes up and down at a steady rate. |
| [`rm_dynamics_resonance_peak`](#rm_dynamics_resonance_peak) | Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. |
| [`rm_dynamics_resonance_peak_f32`](#rm_dynamics_resonance_peak_f32) | Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. |
| [`rm_dynamics_rayleigh_coefficients`](#rm_dynamics_rayleigh_coefficients) | Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. |
| [`rm_dynamics_rayleigh_coefficients_f32`](#rm_dynamics_rayleigh_coefficients_f32) | Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. |
| [`rm_dynamics_rayleigh_ratio`](#rm_dynamics_rayleigh_ratio) | Tells you the damping ratio that Rayleigh damping gives at one frequency. |
| [`rm_dynamics_rayleigh_ratio_f32`](#rm_dynamics_rayleigh_ratio_f32) | Tells you the damping ratio that Rayleigh damping gives at one frequency. |
| [`rm_dynamics_zeta_from_decay`](#rm_dynamics_zeta_from_decay) | Tells you the damping ratio of a system from a measurement of its free shake. |
| [`rm_dynamics_zeta_from_decay_f32`](#rm_dynamics_zeta_from_decay_f32) | Tells you the damping ratio of a system from a measurement of its free shake. |
| [`rm_dynamics_zeta_from_half_power`](#rm_dynamics_zeta_from_half_power) | Tells you the damping ratio of a system from a measured resonance curve. |
| [`rm_dynamics_zeta_from_half_power_f32`](#rm_dynamics_zeta_from_half_power_f32) | Tells you the damping ratio of a system from a measured resonance curve. |
| [`rm_dynamics_cqc_correlation`](#rm_dynamics_cqc_correlation) | Tells you how strongly two modes work together. |
| [`rm_dynamics_cqc_correlation_f32`](#rm_dynamics_cqc_correlation_f32) | Tells you how strongly two modes work together. |
| [`rm_dynamics_sdof_period`](#rm_dynamics_sdof_period) | Tells you the time of one full shake of the system with no damping. |
| [`rm_dynamics_sdof_period_f32`](#rm_dynamics_sdof_period_f32) | Tells you the time of one full shake of the system with no damping. |
| [`rm_dynamics_sdof_damped_omega`](#rm_dynamics_sdof_damped_omega) | Tells you how fast the system really shakes when it has damping. |
| [`rm_dynamics_sdof_damped_omega_f32`](#rm_dynamics_sdof_damped_omega_f32) | Tells you how fast the system really shakes when it has damping. |
| [`rm_dynamics_free_response`](#rm_dynamics_free_response) | Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. |
| [`rm_dynamics_free_response_f32`](#rm_dynamics_free_response_f32) | Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. |
| [`rm_dynamics_step_response`](#rm_dynamics_step_response) | Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. |
| [`rm_dynamics_step_response_f32`](#rm_dynamics_step_response_f32) | Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. |
| [`rm_dynamics_rectangular_pulse_response`](#rm_dynamics_rectangular_pulse_response) | Tells you how a system moves when a constant load acts for a short time and then stops. |
| [`rm_dynamics_rectangular_pulse_response_f32`](#rm_dynamics_rectangular_pulse_response_f32) | Tells you how a system moves when a constant load acts for a short time and then stops. |
| [`rm_dynamics_ramp_step_response`](#rm_dynamics_ramp_step_response) | Tells you how a system moves when a load grows in a straight line for a time and then stays. |
| [`rm_dynamics_ramp_step_response_f32`](#rm_dynamics_ramp_step_response_f32) | Tells you how a system moves when a load grows in a straight line for a time and then stays. |
| [`rm_dynamics_rayleigh_damping_matrix`](#rm_dynamics_rayleigh_damping_matrix) | Makes a damping matrix from the mass and stiffness matrices. |
| [`rm_dynamics_rayleigh_damping_matrix_f32`](#rm_dynamics_rayleigh_damping_matrix_f32) | Makes a damping matrix from the mass and stiffness matrices. |
| [`rm_dynamics_modal_damping_matrix`](#rm_dynamics_modal_damping_matrix) | Makes a damping matrix from the damping of each mode. |
| [`rm_dynamics_modal_damping_matrix_f32`](#rm_dynamics_modal_damping_matrix_f32) | Makes a damping matrix from the damping of each mode. |
| [`rm_dynamics_modal_damping_ratios`](#rm_dynamics_modal_damping_ratios) | Finds the damping ratio of each mode from a damping matrix. |
| [`rm_dynamics_modal_damping_ratios_f32`](#rm_dynamics_modal_damping_ratios_f32) | Finds the damping ratio of each mode from a damping matrix. |
| [`rm_dynamics_newmark_bilinear`](#rm_dynamics_newmark_bilinear) | Finds the movement of a spring that can yield. |
| [`rm_dynamics_newmark_bilinear_f32`](#rm_dynamics_newmark_bilinear_f32) | Finds the movement of a spring that can yield. |
| [`rm_dynamics_newmark_mdof`](#rm_dynamics_newmark_mdof) | Finds the movement of a system with many masses at each load sample. |
| [`rm_dynamics_newmark_mdof_f32`](#rm_dynamics_newmark_mdof_f32) | Finds the movement of a system with many masses at each load sample. |
| [`rm_dynamics_energy_history`](#rm_dynamics_energy_history) | Finds the energy per unit mass at each sample of a ground record. |
| [`rm_dynamics_energy_history_f32`](#rm_dynamics_energy_history_f32) | Finds the energy per unit mass at each sample of a ground record. |
| [`rm_dynamics_input_energy_spectrum`](#rm_dynamics_input_energy_spectrum) | Finds the largest input energy for each natural period under one ground record. |
| [`rm_dynamics_input_energy_spectrum_f32`](#rm_dynamics_input_energy_spectrum_f32) | Finds the largest input energy for each natural period under one ground record. |
| [`rm_dynamics_modal_time_history`](#rm_dynamics_modal_time_history) | Finds the movement at one direction of a many-mass system under ground motion. |
| [`rm_dynamics_modal_time_history_f32`](#rm_dynamics_modal_time_history_f32) | Finds the movement at one direction of a many-mass system under ground motion. |
| [`rm_dynamics_modal_force_frf`](#rm_dynamics_modal_force_frf) | Finds the steady movement from a force that repeats at one frequency. |
| [`rm_dynamics_modal_force_frf_f32`](#rm_dynamics_modal_force_frf_f32) | Finds the steady movement from a force that repeats at one frequency. |
| [`rm_dynamics_modal_ground_frf`](#rm_dynamics_modal_ground_frf) | Finds the steady relative movement from ground motion at one frequency. |
| [`rm_dynamics_modal_ground_frf_f32`](#rm_dynamics_modal_ground_frf_f32) | Finds the steady relative movement from ground motion at one frequency. |
| [`rm_dynamics_response_spectrum_total`](#rm_dynamics_response_spectrum_total) | Finds the largest relative speed and total acceleration for each period under a ground record. |
| [`rm_dynamics_response_spectrum_total_f32`](#rm_dynamics_response_spectrum_total_f32) | Finds the largest relative speed and total acceleration for each period under a ground record. |
| [`rm_dynamics_ductility_demand`](#rm_dynamics_ductility_demand) | Finds how far a yielding spring moves compared with its movement at first yield. |
| [`rm_dynamics_ductility_demand_f32`](#rm_dynamics_ductility_demand_f32) | Finds how far a yielding spring moves compared with its movement at first yield. |
| [`rm_dynamics_yield_strength_for_ductility`](#rm_dynamics_yield_strength_for_ductility) | Finds the yield force per unit mass that gives a chosen ductility. |
| [`rm_dynamics_yield_strength_for_ductility_f32`](#rm_dynamics_yield_strength_for_ductility_f32) | Finds the yield force per unit mass that gives a chosen ductility. |
| [`rm_dynamics_constant_ductility_spectrum`](#rm_dynamics_constant_ductility_spectrum) | Finds a yield strength for each period at a chosen ductility. |
| [`rm_dynamics_constant_ductility_spectrum_f32`](#rm_dynamics_constant_ductility_spectrum_f32) | Finds a yield strength for each period at a chosen ductility. |
| [`rm_dynamics_half_sine_pulse_response`](#rm_dynamics_half_sine_pulse_response) | Finds the movement from rest under one half of a sine wave. |
| [`rm_dynamics_half_sine_pulse_response_f32`](#rm_dynamics_half_sine_pulse_response_f32) | Finds the movement from rest under one half of a sine wave. |
| [`rm_dynamics_triangular_pulse_response`](#rm_dynamics_triangular_pulse_response) | Finds the movement from rest under a load that rises and falls in straight lines. |
| [`rm_dynamics_triangular_pulse_response_f32`](#rm_dynamics_triangular_pulse_response_f32) | Finds the movement from rest under a load that rises and falls in straight lines. |
| [`rm_dynamics_modes_work_len`](#rm_dynamics_modes_work_len) | Tells you how much work memory `modes` needs. |
| [`rm_dynamics_newmark_mdof_work_len`](#rm_dynamics_newmark_mdof_work_len) | Tells you how many work values the many-mass Newmark method needs. |
| [`rm_dynamics_error_kind`](#rm_dynamics_error_kind) | Reads the error kind from a full status code. |
| [`rm_dynamics_error_kind_name`](#rm_dynamics_error_kind_name) | Gives a short name for the error kind in a status code. |
| [`rm_dynamics_version`](#rm_dynamics_version) | Gives the version of the loaded C library. |

| [`rm_dynamics_rayleigh_ratio_batch`](#rm_dynamics_rayleigh_ratio_batch) | Evaluates independent lanes with f64 inputs. |
| [`rm_dynamics_rayleigh_ratio_batch_f32`](#rm_dynamics_rayleigh_ratio_batch_f32) | Evaluates independent lanes with f32 inputs. |
| [`rm_dynamics_rayleigh_ratio_batch_ratio`](#rm_dynamics_rayleigh_ratio_batch_ratio) | Evaluates independent lanes with ratio inputs. |
| [`rm_dynamics_rayleigh_ratio_batch_i64`](#rm_dynamics_rayleigh_ratio_batch_i64) | Evaluates independent lanes with integer inputs. |
| [`rm_dynamics_cqc_correlation_batch`](#rm_dynamics_cqc_correlation_batch) | Evaluates independent lanes with f64 inputs. |
| [`rm_dynamics_cqc_correlation_batch_f32`](#rm_dynamics_cqc_correlation_batch_f32) | Evaluates independent lanes with f32 inputs. |
| [`rm_dynamics_cqc_correlation_batch_ratio`](#rm_dynamics_cqc_correlation_batch_ratio) | Evaluates independent lanes with ratio inputs. |
| [`rm_dynamics_cqc_correlation_batch_i64`](#rm_dynamics_cqc_correlation_batch_i64) | Evaluates independent lanes with integer inputs. |

### `rm_dynamics_newmark`

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

**Call:**

```c
int32_t rm_dynamics_newmark(const rm_dynamics_sdof *sys, double gamma, double beta, double dt, const double *p, size_t n, const double init[2], double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `gamma` | `double` | 1 | Newmark velocity parameter | Finite and > 0; usual value 0.5 |
| `beta` | `double` | 1 | Newmark acceleration parameter | Finite and > 0; usual value 0.25 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `p` | `const double *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `init` | `const double *` | m, m/s | Read-only [u0,v0] | Non-null; 2 finite values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*n values [u,v,a] per sample, in m, m/s and m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double p[4] = {0.0, 0.8, -0.4, 0.0};
double init[2] = {0.0, 0.0};
double out[12];

if (rm_dynamics_newmark(&sys, 0.5, 0.25, 0.02, p, 4, init, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11]);
```
Prints:
```text
0 0 0 7.54717e-05 0.00754717 0.754717 0.000249911 0.00989676 -0.519758 0.000380045 0.00311667 -0.158251
```

**Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `rm_dynamics_newmark_f32`

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

**Call:**

```c
int32_t rm_dynamics_newmark_f32(const rm_dynamics_sdof_f32 *sys, float gamma, float beta, float dt, const float *p, size_t n, const float init[2], float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `gamma` | `float` | 1 | Newmark velocity parameter | Finite and > 0; usual value 0.5 |
| `beta` | `float` | 1 | Newmark acceleration parameter | Finite and > 0; usual value 0.25 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `p` | `const float *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `init` | `const float *` | m, m/s | Read-only [u0,v0] | Non-null; 2 finite values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*n values [u,v,a] per sample, in m, m/s and m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float p[4] = {0.0, 0.8, -0.4, 0.0};
float init[2] = {0.0, 0.0};
float out[12];

if (rm_dynamics_newmark_f32(&sys, 0.5, 0.25, 0.02, p, 4, init, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11]);
```
Prints:
```text
0 0 0 7.54717e-05 0.00754717 0.754717 0.000249911 0.00989676 -0.519758 0.000380045 0.00311666 -0.158252
```

**Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `rm_dynamics_central_difference`

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

**Call:**

```c
int32_t rm_dynamics_central_difference(const rm_dynamics_sdof *sys, double dt, const double *p, size_t n, const double init[2], double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `p` | `const double *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `init` | `const double *` | m, m/s | Read-only [u0,v0] | Non-null; 2 finite values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*n values [u,v,a] per sample, in m, m/s and m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable"). Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 2 (`unstable`) when dt >= 2/omega; reduce dt below `detail.expected_value`. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double p[4] = {0.0, 0.8, -0.4, 0.0};
double init[2] = {0.0, 0.0};
double out[12];

if (rm_dynamics_central_difference(&sys, 0.02, p, 4, init, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11]);
```
Prints:
```text
0 0 0 0 0.00784314 0.784314 0.000313725 0.0102268 -0.545944 0.000409073 0.00306971 -0.169769
```

**Method:** It uses the explicit central difference formulas.

### `rm_dynamics_central_difference_f32`

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

**Call:**

```c
int32_t rm_dynamics_central_difference_f32(const rm_dynamics_sdof_f32 *sys, float dt, const float *p, size_t n, const float init[2], float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `p` | `const float *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `init` | `const float *` | m, m/s | Read-only [u0,v0] | Non-null; 2 finite values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*n values [u,v,a] per sample, in m, m/s and m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable"). Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 2 (`unstable`) when dt >= 2/omega; reduce dt below `detail.expected_value`. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float p[4] = {0.0, 0.8, -0.4, 0.0};
float init[2] = {0.0, 0.0};
float out[12];

if (rm_dynamics_central_difference_f32(&sys, 0.02, p, 4, init, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11]);
```
Prints:
```text
0 0 0 0 0.00784314 0.784314 0.000313725 0.0102268 -0.545944 0.000409073 0.00306971 -0.169769
```

**Method:** It uses the explicit central difference formulas.

### `rm_dynamics_piecewise_exact`

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

**Call:**

```c
int32_t rm_dynamics_piecewise_exact(const rm_dynamics_sdof *sys, double dt, const double *p, size_t n, const double init[2], double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `p` | `const double *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `init` | `const double *` | m, m/s | Read-only [u0,v0] | Non-null; 2 finite values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*n values [u,v,a] per sample, in m, m/s and m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double p[4] = {0.0, 0.8, -0.4, 0.0};
double init[2] = {0.0, 0.0};
double out[12];

if (rm_dynamics_piecewise_exact(&sys, 0.02, p, 4, init, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11]);
```
Prints:
```text
0 0 0 5.23848e-05 0.00778997 0.763466 0.000274211 0.0100702 -0.529825 0.000393349 0.00306813 -0.163476
```

**Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `rm_dynamics_piecewise_exact_f32`

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

**Call:**

```c
int32_t rm_dynamics_piecewise_exact_f32(const rm_dynamics_sdof_f32 *sys, float dt, const float *p, size_t n, const float init[2], float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `p` | `const float *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `init` | `const float *` | m, m/s | Read-only [u0,v0] | Non-null; 2 finite values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*n values [u,v,a] per sample, in m, m/s and m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float p[4] = {0.0, 0.8, -0.4, 0.0};
float init[2] = {0.0, 0.0};
float out[12];

if (rm_dynamics_piecewise_exact_f32(&sys, 0.02, p, 4, init, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11]);
```
Prints:
```text
0 0 0 5.23848e-05 0.00778997 0.763466 0.000274211 0.0100702 -0.529825 0.000393349 0.00306813 -0.163476
```

**Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `rm_dynamics_piecewise_peak`

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Call:**

```c
int32_t rm_dynamics_piecewise_peak(const rm_dynamics_sdof *sys, double dt, const double *p, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `p` | `const double *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One maximum sampled absolute displacement in m.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double p[4] = {0.0, 0.8, -0.4, 0.0};
double out;
if (rm_dynamics_piecewise_peak(&sys, 0.02, p, 4, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.000393349
```

**Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `rm_dynamics_piecewise_peak_f32`

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Call:**

```c
int32_t rm_dynamics_piecewise_peak_f32(const rm_dynamics_sdof_f32 *sys, float dt, const float *p, size_t n, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `p` | `const float *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; n finite values |
| `n` | `size_t` | count | Number of time samples | > 0; all buffer products must fit the address space |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One maximum sampled absolute displacement in m.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float p[4] = {0.0, 0.8, -0.4, 0.0};
float out;
if (rm_dynamics_piecewise_peak_f32(&sys, 0.02, p, 4, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.000393349
```

**Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `rm_dynamics_response_spectrum`

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

**Call:**

```c
int32_t rm_dynamics_response_spectrum(const double *ag, size_t ag_len, double dt, double zeta, const double *periods, size_t periods_len, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `ag_len` | `size_t` | count | Number of ground samples | > 0 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `periods` | `const double *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*periods_len values [SD,PSV,PSA] per period: displacement in m, pseudo-velocity omega*SD in m/s, and pseudo-acceleration omega²*SD in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double periods[2] = {0.3, 0.5};
double out[6];
if (rm_dynamics_response_spectrum(ag, 4, 0.02, 0.05, periods, 2, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5]);
```
Prints:
```text
0.000386553 0.00809596 0.169561 0.000439319 0.00552065 0.0693745
```

**Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `rm_dynamics_response_spectrum_f32`

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

**Call:**

```c
int32_t rm_dynamics_response_spectrum_f32(const float *ag, size_t ag_len, float dt, float zeta, const float *periods, size_t periods_len, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `ag_len` | `size_t` | count | Number of ground samples | > 0 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `periods` | `const float *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*periods_len values [SD,PSV,PSA] per period: displacement in m, pseudo-velocity omega*SD in m/s, and pseudo-acceleration omega²*SD in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float periods[2] = {0.3, 0.5};
float out[6];
if (rm_dynamics_response_spectrum_f32(ag, 4, 0.02, 0.05, periods, 2, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5]);
```
Prints:
```text
0.000386553 0.00809595 0.169561 0.00043932 0.00552066 0.0693747
```

**Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `rm_dynamics_modes`

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

**Call:**

```c
int32_t rm_dynamics_modes(const double *k, const double *m, size_t n, double *omega2, double *phi, double *work, rm_dynamics_error_detail *detail);
```

Matrices use row-major order. Mode shapes use mode-major order. Work needs `rm_dynamics_modes_work_len(n)` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `const double *` | N/m | Stiffness matrix, row-major | Non-null; n*n finite values; symmetric |
| `m` | `const double *` | kg | Mass matrix, row-major | Non-null; n*n finite values; symmetric; positive definite |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `omega2` | `double *` | 1/s² | Caller-owned squared frequencies | Non-null; n writable values |
| `phi` | `double *` | 1/sqrt(kg) | Caller-owned mode shapes, mode-major | Non-null; n*n writable values |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; 3*n*n writable scalar values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: omega2 has n ascending squared frequencies in 1/s². phi has n*n mass-normalized components in 1/sqrt(kg), with component i of mode j at phi[j*n+i]. work has 3*n*n scratch values.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps. Correct the named input and retry. Kind 3 (`not_positive_definite`) for a nonpositive Cholesky pivot; correct the mass matrix. Kind 4 (`not_converged`) after 30 sweeps; check matrix scaling and conditioning. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double m[4] = {1000.0, 0.0, 0.0, 1000.0};
double k[4] = {800000.0, -400000.0, -400000.0, 400000.0};
double omega2[2], phi[4], work[12];
if (rm_dynamics_modes(k, m, 2, omega2, phi, work, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g\n", (double)omega2[0], (double)omega2[1], (double)phi[0], (double)phi[1], (double)phi[2], (double)phi[3]);
```
Prints:
```text
152.786 1047.21 0.0166251 0.0268999 0.0268999 -0.0166251
```

**Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `rm_dynamics_modes_f32`

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

**Call:**

```c
int32_t rm_dynamics_modes_f32(const float *k, const float *m, size_t n, float *omega2, float *phi, float *work, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Matrices use row-major order. Mode shapes use mode-major order. Work needs `rm_dynamics_modes_work_len(n)` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `const float *` | N/m | Stiffness matrix, row-major | Non-null; n*n finite values; symmetric |
| `m` | `const float *` | kg | Mass matrix, row-major | Non-null; n*n finite values; symmetric; positive definite |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `omega2` | `float *` | 1/s² | Caller-owned squared frequencies | Non-null; n writable values |
| `phi` | `float *` | 1/sqrt(kg) | Caller-owned mode shapes, mode-major | Non-null; n*n writable values |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; 3*n*n writable scalar values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: omega2 has n ascending squared frequencies in 1/s². phi has n*n mass-normalized components in 1/sqrt(kg), with component i of mode j at phi[j*n+i]. work has 3*n*n scratch values.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps. Correct the named input and retry. Kind 3 (`not_positive_definite`) for a nonpositive Cholesky pivot; correct the mass matrix. Kind 4 (`not_converged`) after 30 sweeps; check matrix scaling and conditioning. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float m[4] = {1000.0, 0.0, 0.0, 1000.0};
float k[4] = {800000.0, -400000.0, -400000.0, 400000.0};
float omega2[2], phi[4], work[12];
if (rm_dynamics_modes_f32(k, m, 2, omega2, phi, work, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g\n", (double)omega2[0], (double)omega2[1], (double)phi[0], (double)phi[1], (double)phi[2], (double)phi[3]);
```
Prints:
```text
152.786 1047.21 0.0166251 0.0268999 0.0268999 -0.0166251
```

**Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `rm_dynamics_participation`

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**Call:**

```c
int32_t rm_dynamics_participation(const double *m, size_t n, const double *phi, const double *iota, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `const double *` | kg | Mass matrix, row-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `phi` | `const double *` | 1/sqrt(kg) | Read-only single mode vector | Non-null; n finite components; modal mass > 0 |
| `iota` | `const double *` | 1 | Read-only ground direction vector | Non-null; n finite values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [gamma,effective_mass], in sqrt(kg) and kg for mass-normalized phi; otherwise gamma follows the scaling of phi.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double m[4] = {1000.0, 0.0, 0.0, 1000.0};
double phi[2] = {0.0223606797749979, 0.0223606797749979};
double iota[2] = {1.0, 1.0};
double out[2];
if (rm_dynamics_participation(m, 2, phi, iota, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
44.7214 2000
```

**Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

### `rm_dynamics_participation_f32`

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**Call:**

```c
int32_t rm_dynamics_participation_f32(const float *m, size_t n, const float *phi, const float *iota, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `const float *` | kg | Mass matrix, row-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `phi` | `const float *` | 1/sqrt(kg) | Read-only single mode vector | Non-null; n finite components; modal mass > 0 |
| `iota` | `const float *` | 1 | Read-only ground direction vector | Non-null; n finite values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [gamma,effective_mass], in sqrt(kg) and kg for mass-normalized phi; otherwise gamma follows the scaling of phi.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float m[4] = {1000.0, 0.0, 0.0, 1000.0};
float phi[2] = {0.0223606797749979, 0.0223606797749979};
float iota[2] = {1.0, 1.0};
float out[2];
if (rm_dynamics_participation_f32(m, 2, phi, iota, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
44.7214 2000
```

**Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

### `rm_dynamics_srss`

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Call:**

```c
int32_t rm_dynamics_srss(const double *r, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `const double *` | response unit | Read-only peak modal responses | Non-null; n finite values |
| `n` | `size_t` | count | Number of modal responses | > 0; all buffer products must fit the address space |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One combined response, in the unit of r.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `r` is empty or has a value that is not finite. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double r[2] = {0.003, 0.004};
double out;
if (rm_dynamics_srss(r, 2, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.005
```

**Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `rm_dynamics_srss_f32`

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Call:**

```c
int32_t rm_dynamics_srss_f32(const float *r, size_t n, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `const float *` | response unit | Read-only peak modal responses | Non-null; n finite values |
| `n` | `size_t` | count | Number of modal responses | > 0; all buffer products must fit the address space |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One combined response, in the unit of r.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `r` is empty or has a value that is not finite. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float r[2] = {0.003, 0.004};
float out;
if (rm_dynamics_srss_f32(r, 2, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.005
```

**Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `rm_dynamics_cqc`

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Call:**

```c
int32_t rm_dynamics_cqc(const double *r, size_t r_len, const double *omega, size_t omega_len, double zeta, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `const double *` | response unit | Read-only peak modal responses | Non-null; r_len finite values |
| `r_len` | `size_t` | count | Number of responses | > 0 |
| `omega` | `const double *` | rad/s | Read-only modal frequencies in response order | Non-null; omega_len finite values > 0 |
| `omega_len` | `size_t` | count | Number of frequencies | Equal to r_len |
| `zeta` | `double` | 1 | Damping ratio | Finite and > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One combined response, in the unit of r.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double r[2] = {0.003, 0.004};
double omega[2] = {20.0, 21.0};
double out;
if (rm_dynamics_cqc(r, 2, omega, 2, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.00666175
```

**Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

### `rm_dynamics_cqc_f32`

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Call:**

```c
int32_t rm_dynamics_cqc_f32(const float *r, size_t r_len, const float *omega, size_t omega_len, float zeta, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `const float *` | response unit | Read-only peak modal responses | Non-null; r_len finite values |
| `r_len` | `size_t` | count | Number of responses | > 0 |
| `omega` | `const float *` | rad/s | Read-only modal frequencies in response order | Non-null; omega_len finite values > 0 |
| `omega_len` | `size_t` | count | Number of frequencies | Equal to r_len |
| `zeta` | `float` | 1 | Damping ratio | Finite and > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One combined response, in the unit of r.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float r[2] = {0.003, 0.004};
float omega[2] = {20.0, 21.0};
float out;
if (rm_dynamics_cqc_f32(r, 2, omega, 2, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.00666175
```

**Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

### `rm_dynamics_sdof_new`

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**Call:**

```c
int32_t rm_dynamics_sdof_new(double omega, double zeta, rm_dynamics_sdof *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | `double` | rad/s | Natural angular frequency | Finite, normal and > 0 |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `out` | `rm_dynamics_sdof *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: System fields omega (rad/s) and zeta (no unit).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`). Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof out;
if (rm_dynamics_sdof_new(20.0, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out.omega, (double)out.zeta);
```
Prints:
```text
20 0.05
```

**Method:** It checks the two numbers and keeps them.

### `rm_dynamics_sdof_new_f32`

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**Call:**

```c
int32_t rm_dynamics_sdof_new_f32(float omega, float zeta, rm_dynamics_sdof_f32 *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | `float` | rad/s | Natural angular frequency | Finite, normal and > 0 |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `out` | `rm_dynamics_sdof_f32 *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: System fields omega (rad/s) and zeta (no unit).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`). Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 out;
if (rm_dynamics_sdof_new_f32(20.0, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out.omega, (double)out.zeta);
```
Prints:
```text
20 0.05
```

**Method:** It checks the two numbers and keeps them.

### `rm_dynamics_sdof_from_period`

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**Call:**

```c
int32_t rm_dynamics_sdof_from_period(double period, double zeta, rm_dynamics_sdof *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `double` | s | Natural period | Finite and > 0; derived omega must be normal and finite |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `out` | `rm_dynamics_sdof *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: System fields omega = 2*pi/period (rad/s) and zeta (no unit).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`). Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof out;
if (rm_dynamics_sdof_from_period(0.5, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out.omega, (double)out.zeta);
```
Prints:
```text
12.5664 0.05
```

**Method:** It divides 2 pi by the period and then checks the result as `Sdof::new` does.

### `rm_dynamics_sdof_from_period_f32`

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**Call:**

```c
int32_t rm_dynamics_sdof_from_period_f32(float period, float zeta, rm_dynamics_sdof_f32 *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | s | Natural period | Finite and > 0; derived omega must be normal and finite |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `out` | `rm_dynamics_sdof_f32 *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: System fields omega = 2*pi/period (rad/s) and zeta (no unit).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`). Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 out;
if (rm_dynamics_sdof_from_period_f32(0.5, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out.omega, (double)out.zeta);
```
Prints:
```text
12.5664 0.05
```

**Method:** It divides 2 pi by the period and then checks the result as `Sdof::new` does.

### `rm_dynamics_sdof_from_mass_stiffness`

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**Call:**

```c
int32_t rm_dynamics_sdof_from_mass_stiffness(double m, double k, double c, rm_dynamics_sdof *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `double` | kg | Mass | Finite and > 0 |
| `k` | `double` | N/m | Stiffness | Finite and > 0 |
| `c` | `double` | kg/s | Viscous damping | Finite and >= 0 |
| `out` | `rm_dynamics_sdof *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: System fields omega = sqrt(k/m) (rad/s) and zeta = c/(2*sqrt(k*m)) (no unit).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof out;
if (rm_dynamics_sdof_from_mass_stiffness(1000.0, 400000.0, 2000.0, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out.omega, (double)out.zeta);
```
Prints:
```text
20 0.05
```

**Method:** It sets `omega` to the square root of `k` over `m`, and `zeta` to `c` over twice the square root of `k` times `m`.

### `rm_dynamics_sdof_from_mass_stiffness_f32`

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**Call:**

```c
int32_t rm_dynamics_sdof_from_mass_stiffness_f32(float m, float k, float c, rm_dynamics_sdof_f32 *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `float` | kg | Mass | Finite and > 0 |
| `k` | `float` | N/m | Stiffness | Finite and > 0 |
| `c` | `float` | kg/s | Viscous damping | Finite and >= 0 |
| `out` | `rm_dynamics_sdof_f32 *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: System fields omega = sqrt(k/m) (rad/s) and zeta = c/(2*sqrt(k*m)) (no unit).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 out;
if (rm_dynamics_sdof_from_mass_stiffness_f32(1000.0, 400000.0, 2000.0, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out.omega, (double)out.zeta);
```
Prints:
```text
20 0.05
```

**Method:** It sets `omega` to the square root of `k` over `m`, and `zeta` to `c` over twice the square root of `k` times `m`.

### `rm_dynamics_harmonic_response`

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Call:**

```c
int32_t rm_dynamics_harmonic_response(double zeta, double r, double out[5], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `r` | `double` | 1 | Forcing frequency / natural frequency | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 5 values [rd,phase,rv,ra,tr]: displacement factor, phase lag in radians, velocity factor, acceleration factor, and force transmissibility. All factors have no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out[5];
if (rm_dynamics_harmonic_response(0.05, 1.0, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4]);
```
Prints:
```text
10 1.5708 10 10 10.0499
```

**Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `rm_dynamics_harmonic_response_f32`

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Call:**

```c
int32_t rm_dynamics_harmonic_response_f32(float zeta, float r, float out[5], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `r` | `float` | 1 | Forcing frequency / natural frequency | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 5 values [rd,phase,rv,ra,tr]: displacement factor, phase lag in radians, velocity factor, acceleration factor, and force transmissibility. All factors have no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out[5];
if (rm_dynamics_harmonic_response_f32(0.05, 1.0, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4]);
```
Prints:
```text
10 1.5708 10 10 10.0499
```

**Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `rm_dynamics_resonance_peak`

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Call:**

```c
int32_t rm_dynamics_resonance_peak(double zeta, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zeta` | `double` | 1 | Damping ratio | Finite and > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [r_peak,rd_peak]: forcing-to-natural frequency ratio at the peak and peak displacement factor. Both have no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `zeta` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out[2];
if (rm_dynamics_resonance_peak(0.05, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.997497 10.0125
```

**Method:** It uses the closed-form place of the maximum of the displacement factor.

### `rm_dynamics_resonance_peak_f32`

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Call:**

```c
int32_t rm_dynamics_resonance_peak_f32(float zeta, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zeta` | `float` | 1 | Damping ratio | Finite and > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [r_peak,rd_peak]: forcing-to-natural frequency ratio at the peak and peak displacement factor. Both have no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `zeta` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out[2];
if (rm_dynamics_resonance_peak_f32(0.05, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.997497 10.0125
```

**Method:** It uses the closed-form place of the maximum of the displacement factor.

### `rm_dynamics_rayleigh_coefficients`

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Call:**

```c
int32_t rm_dynamics_rayleigh_coefficients(double omega_i, double omega_j, double zeta_i, double zeta_j, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega_i` | `double` | rad/s | First target frequency | Finite and > 0 |
| `omega_j` | `double` | rad/s | Second target frequency | Finite, > 0 and different from omega_i |
| `zeta_i` | `double` | 1 | First target damping ratio | Finite and >= 0 |
| `zeta_j` | `double` | 1 | Second target damping ratio | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [a0,a1], in 1/s and s.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out[2];
if (rm_dynamics_rayleigh_coefficients(10.0, 30.0, 0.05, 0.05, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.75 0.0025
```

**Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `rm_dynamics_rayleigh_coefficients_f32`

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Call:**

```c
int32_t rm_dynamics_rayleigh_coefficients_f32(float omega_i, float omega_j, float zeta_i, float zeta_j, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega_i` | `float` | rad/s | First target frequency | Finite and > 0 |
| `omega_j` | `float` | rad/s | Second target frequency | Finite, > 0 and different from omega_i |
| `zeta_i` | `float` | 1 | First target damping ratio | Finite and >= 0 |
| `zeta_j` | `float` | 1 | Second target damping ratio | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [a0,a1], in 1/s and s.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out[2];
if (rm_dynamics_rayleigh_coefficients_f32(10.0, 30.0, 0.05, 0.05, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.75 0.0025
```

**Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `rm_dynamics_rayleigh_ratio`

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Call:**

```c
int32_t rm_dynamics_rayleigh_ratio(double a0, double a1, double omega, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `double` | 1/s | Mass damping coefficient | Finite |
| `a1` | `double` | s | Stiffness damping coefficient | Finite |
| `omega` | `double` | rad/s | Natural angular frequency | Finite and > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damping ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out;
if (rm_dynamics_rayleigh_ratio(0.75, 0.0025, 20.0, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.04375
```

**Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `rm_dynamics_rayleigh_ratio_f32`

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Call:**

```c
int32_t rm_dynamics_rayleigh_ratio_f32(float a0, float a1, float omega, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `float` | 1/s | Mass damping coefficient | Finite |
| `a1` | `float` | s | Stiffness damping coefficient | Finite |
| `omega` | `float` | rad/s | Natural angular frequency | Finite and > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damping ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out;
if (rm_dynamics_rayleigh_ratio_f32(0.75, 0.0025, 20.0, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.04375
```

**Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `rm_dynamics_zeta_from_decay`

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Call:**

```c
int32_t rm_dynamics_zeta_from_decay(double u_first, double u_last, uint32_t cycles, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u_first` | `double` | m | First positive decay peak | Finite and > 0 |
| `u_last` | `double` | m | Last positive decay peak | Finite, > 0 and <= u_first |
| `cycles` | `uint32_t` | cycles | Number of full cycles between peaks | > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damping ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out;
if (rm_dynamics_zeta_from_decay(0.01, 0.005, 3, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.0367478
```

**Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `rm_dynamics_zeta_from_decay_f32`

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Call:**

```c
int32_t rm_dynamics_zeta_from_decay_f32(float u_first, float u_last, uint32_t cycles, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u_first` | `float` | m | First positive decay peak | Finite and > 0 |
| `u_last` | `float` | m | Last positive decay peak | Finite, > 0 and <= u_first |
| `cycles` | `uint32_t` | cycles | Number of full cycles between peaks | > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damping ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out;
if (rm_dynamics_zeta_from_decay_f32(0.01, 0.005, 3, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.0367478
```

**Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `rm_dynamics_zeta_from_half_power`

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Call:**

```c
int32_t rm_dynamics_zeta_from_half_power(double f1, double f2, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f1` | `double` | Hz | Lower half-power frequency | Finite and > 0 |
| `f2` | `double` | Hz | Upper half-power frequency | Finite and > f1 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damping ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out;
if (rm_dynamics_zeta_from_half_power(2.8, 3.2, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.065938
```

**Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `rm_dynamics_zeta_from_half_power_f32`

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Call:**

```c
int32_t rm_dynamics_zeta_from_half_power_f32(float f1, float f2, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f1` | `float` | Hz | Lower half-power frequency | Finite and > 0 |
| `f2` | `float` | Hz | Upper half-power frequency | Finite and > f1 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damping ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out;
if (rm_dynamics_zeta_from_half_power_f32(2.8, 3.2, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.065938
```

**Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `rm_dynamics_cqc_correlation`

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Call:**

```c
int32_t rm_dynamics_cqc_correlation(double beta, double zeta, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `double` | 1 | Ratio of two natural frequencies | Finite and > 0 |
| `zeta` | `double` | 1 | Damping ratio | Finite and > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One correlation coefficient, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `beta` or `zeta` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double out;
if (rm_dynamics_cqc_correlation(1.05, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.807452
```

**Method:** It uses the closed-form CQC formula for equal damping.

### `rm_dynamics_cqc_correlation_f32`

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Call:**

```c
int32_t rm_dynamics_cqc_correlation_f32(float beta, float zeta, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `float` | 1 | Ratio of two natural frequencies | Finite and > 0 |
| `zeta` | `float` | 1 | Damping ratio | Finite and > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One correlation coefficient, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `beta` or `zeta` is not finite or not greater than 0. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float out;
if (rm_dynamics_cqc_correlation_f32(1.05, 0.05, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.807452
```

**Method:** It uses the closed-form CQC formula for equal damping.

### `rm_dynamics_sdof_period`

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**Call:**

```c
int32_t rm_dynamics_sdof_period(const rm_dynamics_sdof *sys, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One natural period in s.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. The C call validates sys. Use finite, normal, positive omega and finite nonnegative zeta. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out;
if (rm_dynamics_sdof_period(&sys, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.314159
```

**Method:** It divides 2 pi by `omega`.

### `rm_dynamics_sdof_period_f32`

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**Call:**

```c
int32_t rm_dynamics_sdof_period_f32(const rm_dynamics_sdof_f32 *sys, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One natural period in s.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. The C call validates sys. Use finite, normal, positive omega and finite nonnegative zeta. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out;
if (rm_dynamics_sdof_period_f32(&sys, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.314159
```

**Method:** It divides 2 pi by `omega`.

### `rm_dynamics_sdof_damped_omega`

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**Call:**

```c
int32_t rm_dynamics_sdof_damped_omega(const rm_dynamics_sdof *sys, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damped frequency in rad/s; zero when zeta is at least 1.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. The C call validates sys. Use finite, normal, positive omega and finite nonnegative zeta. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out;
if (rm_dynamics_sdof_damped_omega(&sys, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
19.975
```

**Method:** It multiplies `omega` by the square root of 1 minus `zeta` squared, or gives 0 if `zeta` is 1 or more.

### `rm_dynamics_sdof_damped_omega_f32`

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**Call:**

```c
int32_t rm_dynamics_sdof_damped_omega_f32(const rm_dynamics_sdof_f32 *sys, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One damped frequency in rad/s; zero when zeta is at least 1.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. The C call validates sys. Use finite, normal, positive omega and finite nonnegative zeta. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out;
if (rm_dynamics_sdof_damped_omega_f32(&sys, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
19.975
```

**Method:** It multiplies `omega` by the square root of 1 minus `zeta` squared, or gives 0 if `zeta` is 1 or more.

### `rm_dynamics_free_response`

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Call:**

```c
int32_t rm_dynamics_free_response(const rm_dynamics_sdof *sys, double u0, double v0, double t, double out[3], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `u0` | `double` | m | Start displacement | Finite |
| `v0` | `double` | m/s | Start velocity | Finite |
| `t` | `double` | s | Time after start | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3 values [u,v,a]: displacement in m, velocity in m/s, acceleration in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out[3];
if (rm_dynamics_free_response(&sys, 0.01, 0.0, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2]);
```
Prints:
```text
-0.00333249 -0.164947 1.66289
```

**Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `rm_dynamics_free_response_f32`

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Call:**

```c
int32_t rm_dynamics_free_response_f32(const rm_dynamics_sdof_f32 *sys, float u0, float v0, float t, float out[3], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `u0` | `float` | m | Start displacement | Finite |
| `v0` | `float` | m/s | Start velocity | Finite |
| `t` | `float` | s | Time after start | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3 values [u,v,a]: displacement in m, velocity in m/s, acceleration in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out[3];
if (rm_dynamics_free_response_f32(&sys, 0.01, 0.0, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2]);
```
Prints:
```text
-0.00333249 -0.164947 1.66289
```

**Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `rm_dynamics_step_response`

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Call:**

```c
int32_t rm_dynamics_step_response(const rm_dynamics_sdof *sys, double t, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `t` | `double` | s | Time after start | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [u/ust,v/ust], with units 1 and 1/s. Multiply by static deflection ust in m to get movement and speed.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out[2];
if (rm_dynamics_step_response(&sys, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
1.33325 16.4947
```

**Method:** It adds 1 to the free response that starts at minus 1.

### `rm_dynamics_step_response_f32`

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Call:**

```c
int32_t rm_dynamics_step_response_f32(const rm_dynamics_sdof_f32 *sys, float t, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `t` | `float` | s | Time after start | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [u/ust,v/ust], with units 1 and 1/s. Multiply by static deflection ust in m to get movement and speed.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out[2];
if (rm_dynamics_step_response_f32(&sys, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
1.33325 16.4947
```

**Method:** It adds 1 to the free response that starts at minus 1.

### `rm_dynamics_rectangular_pulse_response`

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Call:**

```c
int32_t rm_dynamics_rectangular_pulse_response(const rm_dynamics_sdof *sys, double td, double t, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | `double` | s | Pulse duration | Finite and > 0 |
| `t` | `double` | s | Time after start | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [u/ust,v/ust], with units 1 and 1/s. Multiply by static deflection ust in m to get movement and speed.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out[2];
if (rm_dynamics_rectangular_pulse_response(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.888241 0.478943
```

**Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `rm_dynamics_rectangular_pulse_response_f32`

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Call:**

```c
int32_t rm_dynamics_rectangular_pulse_response_f32(const rm_dynamics_sdof_f32 *sys, float td, float t, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | `float` | s | Pulse duration | Finite and > 0 |
| `t` | `float` | s | Time after start | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [u/ust,v/ust], with units 1 and 1/s. Multiply by static deflection ust in m to get movement and speed.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out[2];
if (rm_dynamics_rectangular_pulse_response_f32(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.888241 0.478944
```

**Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `rm_dynamics_ramp_step_response`

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Call:**

```c
int32_t rm_dynamics_ramp_step_response(const rm_dynamics_sdof *sys, double tr, double t, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `tr` | `double` | s | Rise time | Finite and > 0 |
| `t` | `double` | s | Time after start | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [u/ust,v/ust], with units 1 and 1/s. Multiply by static deflection ust in m to get movement and speed.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out[2];
if (rm_dynamics_ramp_step_response(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.887229 17.7648
```

**Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `rm_dynamics_ramp_step_response_f32`

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Call:**

```c
int32_t rm_dynamics_ramp_step_response_f32(const rm_dynamics_sdof_f32 *sys, float tr, float t, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `tr` | `float` | s | Rise time | Finite and > 0 |
| `t` | `float` | s | Time after start | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2 values [u/ust,v/ust], with units 1 and 1/s. Multiply by static deflection ust in m to get movement and speed.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out[2];
if (rm_dynamics_ramp_step_response_f32(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.887229 17.7648
```

**Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `rm_dynamics_rayleigh_damping_matrix`

**In plain words:** Makes a damping matrix from the mass and stiffness matrices. Use it when two Rayleigh coefficients describe the damping.

**Call:**

```c
int32_t rm_dynamics_rayleigh_damping_matrix(double a0, double a1, const double *m, const double *k, size_t n, double *c, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `double` | 1/s | Mass damping coefficient | Finite |
| `a1` | `double` | s | Stiffness damping coefficient | Finite |
| `m` | `const double *` | kg | Mass matrix, row-major | Non-null; n*n finite values |
| `k` | `const double *` | N/m | Stiffness matrix, row-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `c` | `double *` | kg/s | Caller-owned damping matrix | Non-null; n*n writable values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: C in kg/s, n*n row-major entries.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive matrix order and finite matrix entries and coefficients. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double m[4] = {1000.0, 0.0, 0.0, 1000.0};
double k[4] = {800000.0, -400000.0, -400000.0, 400000.0};
double c[4];
if (rm_dynamics_rayleigh_damping_matrix(0.75, 0.0025, m, k, 2, c, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)c[0], (double)c[1], (double)c[2], (double)c[3]);
```
Prints:
```text
2750 -1000 -1000 1750
```

**Method:** It computes C = a0 M + a1 K.

### `rm_dynamics_rayleigh_damping_matrix_f32`

**In plain words:** Makes a damping matrix from the mass and stiffness matrices. Use it when two Rayleigh coefficients describe the damping.

**Call:**

```c
int32_t rm_dynamics_rayleigh_damping_matrix_f32(float a0, float a1, const float *m, const float *k, size_t n, float *c, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `float` | 1/s | Mass damping coefficient | Finite |
| `a1` | `float` | s | Stiffness damping coefficient | Finite |
| `m` | `const float *` | kg | Mass matrix, row-major | Non-null; n*n finite values |
| `k` | `const float *` | N/m | Stiffness matrix, row-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `c` | `float *` | kg/s | Caller-owned damping matrix | Non-null; n*n writable values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: C in kg/s, n*n row-major entries.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive matrix order and finite matrix entries and coefficients. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float m[4] = {1000.0, 0.0, 0.0, 1000.0};
float k[4] = {800000.0, -400000.0, -400000.0, 400000.0};
float c[4];
if (rm_dynamics_rayleigh_damping_matrix_f32(0.75, 0.0025, m, k, 2, c, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)c[0], (double)c[1], (double)c[2], (double)c[3]);
```
Prints:
```text
2750 -1000 -1000 1750
```

**Method:** It computes C = a0 M + a1 K.

### `rm_dynamics_modal_damping_matrix`

**In plain words:** Makes a damping matrix from the damping of each mode. Use mass-normalized mode shapes.

**Call:**

```c
int32_t rm_dynamics_modal_damping_matrix(const double *m, const double *phi, const double *omega2, const double *zeta, size_t n, double *work, double *c, rm_dynamics_error_detail *detail);
```

Work needs `n*n` values. Use mass-normalized modes.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `const double *` | kg | Mass matrix, row-major | Non-null; n*n finite values |
| `phi` | `const double *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `omega2` | `const double *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `zeta` | `const double *` | 1 | Modal damping ratios | Non-null; n finite values >= 0 |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; n*n writable scalar values |
| `c` | `double *` | kg/s | Caller-owned damping matrix | Non-null; n*n writable values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: C in kg/s, n*n row-major entries.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive order, finite mass and mode entries, positive squared frequencies, and nonnegative modal damping. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double m[4] = {1000.0, 0.0, 0.0, 1000.0};
double omega2[2] = {400.0, 900.0};
double phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
double zeta[2] = {0.05, 0.04};
double work[4], c[4];
if (rm_dynamics_modal_damping_matrix(m, phi, omega2, zeta, 2, work, c, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)c[0], (double)c[1], (double)c[2], (double)c[3]);
```
Prints:
```text
2000 0 0 2400
```

**Method:** It forms C = M Phi diag(2 zeta omega) Phi^T M.

### `rm_dynamics_modal_damping_matrix_f32`

**In plain words:** Makes a damping matrix from the damping of each mode. Use mass-normalized mode shapes.

**Call:**

```c
int32_t rm_dynamics_modal_damping_matrix_f32(const float *m, const float *phi, const float *omega2, const float *zeta, size_t n, float *work, float *c, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Work needs `n*n` values. Use mass-normalized modes.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `const float *` | kg | Mass matrix, row-major | Non-null; n*n finite values |
| `phi` | `const float *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `omega2` | `const float *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `zeta` | `const float *` | 1 | Modal damping ratios | Non-null; n finite values >= 0 |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; n*n writable scalar values |
| `c` | `float *` | kg/s | Caller-owned damping matrix | Non-null; n*n writable values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: C in kg/s, n*n row-major entries.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive order, finite mass and mode entries, positive squared frequencies, and nonnegative modal damping. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float m[4] = {1000.0, 0.0, 0.0, 1000.0};
float omega2[2] = {400.0, 900.0};
float phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
float zeta[2] = {0.05, 0.04};
float work[4], c[4];
if (rm_dynamics_modal_damping_matrix_f32(m, phi, omega2, zeta, 2, work, c, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)c[0], (double)c[1], (double)c[2], (double)c[3]);
```
Prints:
```text
2000 0 0 2400
```

**Method:** It forms C = M Phi diag(2 zeta omega) Phi^T M.

### `rm_dynamics_modal_damping_ratios`

**In plain words:** Finds the damping ratio of each mode from a damping matrix. Use mass-normalized mode shapes.

**Call:**

```c
int32_t rm_dynamics_modal_damping_ratios(const double *c, const double *phi, const double *omega2, size_t n, double *zeta, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `const double *` | kg/s | Viscous damping matrix, row-major | Non-null; n*n finite values |
| `phi` | `const double *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `omega2` | `const double *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `zeta` | `double *` | 1 | Caller-owned modal damping ratios | Non-null; n writable values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: n damping ratios, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive order, finite damping and mode entries, and positive squared frequencies. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double c[4] = {2000.0, 0.0, 0.0, 2400.0};
double omega2[2] = {400.0, 900.0};
double phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
double zeta[2];
if (rm_dynamics_modal_damping_ratios(c, phi, omega2, 2, zeta, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)zeta[0], (double)zeta[1]);
```
Prints:
```text
0.05 0.04
```

**Method:** It computes phi^T C phi divided by twice the modal frequency for each mode.

### `rm_dynamics_modal_damping_ratios_f32`

**In plain words:** Finds the damping ratio of each mode from a damping matrix. Use mass-normalized mode shapes.

**Call:**

```c
int32_t rm_dynamics_modal_damping_ratios_f32(const float *c, const float *phi, const float *omega2, size_t n, float *zeta, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `const float *` | kg/s | Viscous damping matrix, row-major | Non-null; n*n finite values |
| `phi` | `const float *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `omega2` | `const float *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `zeta` | `float *` | 1 | Caller-owned modal damping ratios | Non-null; n writable values |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: n damping ratios, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive order, finite damping and mode entries, and positive squared frequencies. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float c[4] = {2000.0, 0.0, 0.0, 2400.0};
float omega2[2] = {400.0, 900.0};
float phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
float zeta[2];
if (rm_dynamics_modal_damping_ratios_f32(c, phi, omega2, 2, zeta, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)zeta[0], (double)zeta[1]);
```
Prints:
```text
0.05 0.04
```

**Method:** It computes phi^T C phi divided by twice the modal frequency for each mode.

### `rm_dynamics_newmark_bilinear`

**In plain words:** Finds the movement of a spring that can yield. The spring starts from rest. After yield, its stiffness is a fraction of its first stiffness.

**Call:**

```c
int32_t rm_dynamics_newmark_bilinear(const rm_dynamics_sdof *sys, double yield_force, double hardening, double dt, const double *p, size_t samples, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `yield_force` | `double` | m/s² | Yield force per unit mass | Finite and > 0 |
| `hardening` | `double` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `p` | `const double *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 4*samples values [u,v,a,fs] per sample: m, m/s, m/s², m/s²; fs is restoring force per unit mass.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive yield_force and dt, hardening from 0 to 1, and a nonempty finite load. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double p[4] = {0.0, 0.8, -0.4, 0.0};
double out[16];
if (rm_dynamics_newmark_bilinear(&sys, 0.05, 0.02, 0.02, p, 4, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11], (double)out[12], (double)out[13], (double)out[14], (double)out[15]);
```
Prints:
```text
0 0 0 0 7.54717e-05 0.00754717 0.754717 0.0301887 0.000254708 0.0103764 -0.471791 0.0510377 0.000408823 0.00503512 -0.0623408 0.0522706
```

**Method:** It uses average-acceleration Newmark with exact elastic and yield branch solves.

### `rm_dynamics_newmark_bilinear_f32`

**In plain words:** Finds the movement of a spring that can yield. The spring starts from rest. After yield, its stiffness is a fraction of its first stiffness.

**Call:**

```c
int32_t rm_dynamics_newmark_bilinear_f32(const rm_dynamics_sdof_f32 *sys, float yield_force, float hardening, float dt, const float *p, size_t samples, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `yield_force` | `float` | m/s² | Yield force per unit mass | Finite and > 0 |
| `hardening` | `float` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `p` | `const float *` | m/s² | Read-only load per unit mass; use -ag for ground motion | Non-null; samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 4*samples values [u,v,a,fs] per sample: m, m/s, m/s², m/s²; fs is restoring force per unit mass.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive yield_force and dt, hardening from 0 to 1, and a nonempty finite load. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float p[4] = {0.0, 0.8, -0.4, 0.0};
float out[16];
if (rm_dynamics_newmark_bilinear_f32(&sys, 0.05, 0.02, 0.02, p, 4, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11], (double)out[12], (double)out[13], (double)out[14], (double)out[15]);
```
Prints:
```text
0 0 0 0 7.54717e-05 0.00754717 0.754717 0.0301887 0.000254708 0.0103764 -0.471791 0.0510377 0.000408823 0.00503512 -0.0623407 0.0522706
```

**Method:** It uses average-acceleration Newmark with exact elastic and yield branch solves.

### `rm_dynamics_newmark_mdof`

**In plain words:** Finds the movement of a system with many masses at each load sample. Use it for coupled mass, damping and stiffness matrices.

**Call:**

```c
int32_t rm_dynamics_newmark_mdof(const double *m, const double *c, const double *k, size_t n, double dt, const double *p, size_t p_len, const double *u0, const double *v0, double *work, double *out, rm_dynamics_error_detail *detail);
```

Use sample-major loads. Each output sample has the complete displacement block, then velocity, then acceleration. Work needs `rm_dynamics_newmark_mdof_work_len(n)` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `const double *` | kg | Mass matrix, row-major | Non-null; n*n finite values; symmetric; positive definite |
| `c` | `const double *` | kg/s | Viscous damping matrix, row-major | Non-null; n*n finite values; symmetric |
| `k` | `const double *` | N/m | Stiffness matrix, row-major | Non-null; n*n finite values; symmetric |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `p` | `const double *` | N | Read-only load in sample-major rows of n forces | Non-null; p_len finite values |
| `p_len` | `size_t` | count | Total load scalar count | Positive multiple of n |
| `u0` | `const double *` | m | Start displacement vector | Non-null; n finite values |
| `v0` | `const double *` | m/s | Start velocity vector | Non-null; n finite values |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; rm_dynamics_newmark_mdof_work_len(n) writable scalar values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*p_len values: for each sample, n displacements in m, n velocities in m/s, then n accelerations in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive order, finite symmetric matrices, positive dt, complete nonempty load rows, and finite start states. Correct the named input and retry. Kind 3 (`not_positive_definite`) for a nonpositive Cholesky pivot; correct the mass matrix or the effective stiffness matrix. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double m[4] = {1000.0, 0.0, 0.0, 1000.0};
double k[4] = {800000.0, -400000.0, -400000.0, 400000.0};
double c[4] = {2000.0, 0.0, 0.0, 2000.0};
double p[8] = {0.0, 0.0, 100.0, 50.0, -50.0, 20.0, 0.0, 0.0};
double u0[2] = {0.0, 0.0}, v0[2] = {0.0, 0.0};
double work[12], out[24];
if (rm_dynamics_newmark_mdof(m, c, k, 2, 0.02, p, 8, u0, v0, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11], (double)out[12], (double)out[13], (double)out[14], (double)out[15], (double)out[16], (double)out[17], (double)out[18], (double)out[19], (double)out[20], (double)out[21], (double)out[22], (double)out[23]);
```
Prints:
```text
0 0 0 0 0 0 9.27516e-06 5.06699e-06 0.000927516 0.000506699 0.0927516 0.0506699 3.03322e-05 2.23433e-05 0.00117818 0.00122093 -0.0676848 0.0207537 4.53701e-05 4.8437e-05 0.000325612 0.00138843 -0.0175725 -0.00400362
```

**Method:** It uses average-acceleration Newmark and Cholesky solves.

### `rm_dynamics_newmark_mdof_f32`

**In plain words:** Finds the movement of a system with many masses at each load sample. Use it for coupled mass, damping and stiffness matrices.

**Call:**

```c
int32_t rm_dynamics_newmark_mdof_f32(const float *m, const float *c, const float *k, size_t n, float dt, const float *p, size_t p_len, const float *u0, const float *v0, float *work, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Use sample-major loads. Each output sample has the complete displacement block, then velocity, then acceleration. Work needs `rm_dynamics_newmark_mdof_work_len(n)` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `const float *` | kg | Mass matrix, row-major | Non-null; n*n finite values; symmetric; positive definite |
| `c` | `const float *` | kg/s | Viscous damping matrix, row-major | Non-null; n*n finite values; symmetric |
| `k` | `const float *` | N/m | Stiffness matrix, row-major | Non-null; n*n finite values; symmetric |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `p` | `const float *` | N | Read-only load in sample-major rows of n forces | Non-null; p_len finite values |
| `p_len` | `size_t` | count | Total load scalar count | Positive multiple of n |
| `u0` | `const float *` | m | Start displacement vector | Non-null; n finite values |
| `v0` | `const float *` | m/s | Start velocity vector | Non-null; n finite values |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; rm_dynamics_newmark_mdof_work_len(n) writable scalar values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*p_len values: for each sample, n displacements in m, n velocities in m/s, then n accelerations in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a positive order, finite symmetric matrices, positive dt, complete nonempty load rows, and finite start states. Correct the named input and retry. Kind 3 (`not_positive_definite`) for a nonpositive Cholesky pivot; correct the mass matrix or the effective stiffness matrix. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float m[4] = {1000.0, 0.0, 0.0, 1000.0};
float k[4] = {800000.0, -400000.0, -400000.0, 400000.0};
float c[4] = {2000.0, 0.0, 0.0, 2000.0};
float p[8] = {0.0, 0.0, 100.0, 50.0, -50.0, 20.0, 0.0, 0.0};
float u0[2] = {0.0, 0.0}, v0[2] = {0.0, 0.0};
float work[12], out[24];
if (rm_dynamics_newmark_mdof_f32(m, c, k, 2, 0.02, p, 8, u0, v0, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11], (double)out[12], (double)out[13], (double)out[14], (double)out[15], (double)out[16], (double)out[17], (double)out[18], (double)out[19], (double)out[20], (double)out[21], (double)out[22], (double)out[23]);
```
Prints:
```text
0 0 0 0 0 0 9.27516e-06 5.06699e-06 0.000927516 0.000506699 0.0927516 0.0506699 3.03322e-05 2.23433e-05 0.00117818 0.00122093 -0.0676848 0.0207537 4.53701e-05 4.8437e-05 0.000325611 0.00138844 -0.0175726 -0.0040036
```

**Method:** It uses average-acceleration Newmark and Cholesky solves.

### `rm_dynamics_energy_history`

**In plain words:** Finds the energy per unit mass at each sample of a ground record. Use it to compare motion, spring energy, damping loss and input energy.

**Call:**

```c
int32_t rm_dynamics_energy_history(const rm_dynamics_sdof *sys, double dt, const double *ag, size_t samples, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 4*samples values [kinetic,strain,damping,input], each in m²/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive dt and a nonempty finite ground record. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double out[16];
if (rm_dynamics_energy_history(&sys, 0.02, ag, 4, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11], (double)out[12], (double)out[13], (double)out[14], (double)out[15]);
```
Prints:
```text
0 0 0 0 3.03418e-05 1.21367e-06 5.48834e-07 6.23198e-05 5.07044e-05 4.45552e-06 1.50383e-05 8.43588e-05 4.70672e-06 6.67196e-06 3.09446e-05 4.4078e-05
```

**Method:** It uses exact linear-load steps and trapezoidal work sums.

### `rm_dynamics_energy_history_f32`

**In plain words:** Finds the energy per unit mass at each sample of a ground record. Use it to compare motion, spring energy, damping loss and input energy.

**Call:**

```c
int32_t rm_dynamics_energy_history_f32(const rm_dynamics_sdof_f32 *sys, float dt, const float *ag, size_t samples, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 4*samples values [kinetic,strain,damping,input], each in m²/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive dt and a nonempty finite ground record. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float out[16];
if (rm_dynamics_energy_history_f32(&sys, 0.02, ag, 4, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5], (double)out[6], (double)out[7], (double)out[8], (double)out[9], (double)out[10], (double)out[11], (double)out[12], (double)out[13], (double)out[14], (double)out[15]);
```
Prints:
```text
0 0 0 0 3.03418e-05 1.21367e-06 5.48833e-07 6.23198e-05 5.07044e-05 4.45552e-06 1.50383e-05 8.43588e-05 4.70671e-06 6.67196e-06 3.09446e-05 4.4078e-05
```

**Method:** It uses exact linear-load steps and trapezoidal work sums.

### `rm_dynamics_input_energy_spectrum`

**In plain words:** Finds the largest input energy for each natural period under one ground record. It also gives the speed with the same energy.

**Call:**

```c
int32_t rm_dynamics_input_energy_spectrum(const double *ag, size_t samples, double dt, double zeta, const double *periods, size_t periods_len, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `periods` | `const double *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*periods_len values [peak input energy,equivalent speed], in m²/s² and m/s.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a nonempty finite ground record, positive dt and periods, and nonnegative damping. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double periods[2] = {0.3, 0.5};
double out[4];
if (rm_dynamics_input_energy_spectrum(ag, 4, 0.02, 0.05, periods, 2, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
8.4727e-05 0.0130174 8.19241e-05 0.0128003
```

**Method:** It takes the peak input energy from exact linear-load histories and computes sqrt(2 energy).

### `rm_dynamics_input_energy_spectrum_f32`

**In plain words:** Finds the largest input energy for each natural period under one ground record. It also gives the speed with the same energy.

**Call:**

```c
int32_t rm_dynamics_input_energy_spectrum_f32(const float *ag, size_t samples, float dt, float zeta, const float *periods, size_t periods_len, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `periods` | `const float *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*periods_len values [peak input energy,equivalent speed], in m²/s² and m/s.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use a nonempty finite ground record, positive dt and periods, and nonnegative damping. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float periods[2] = {0.3, 0.5};
float out[4];
if (rm_dynamics_input_energy_spectrum_f32(ag, 4, 0.02, 0.05, periods, 2, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
8.47268e-05 0.0130174 8.19242e-05 0.0128003
```

**Method:** It takes the peak input energy from exact linear-load histories and computes sqrt(2 energy).

### `rm_dynamics_modal_time_history`

**In plain words:** Finds the movement at one direction of a many-mass system under ground motion. It adds the response of each mode.

**Call:**

```c
int32_t rm_dynamics_modal_time_history(const double *omega2, const double *phi, size_t n, const double *gamma, double zeta, const double *ag, size_t samples, double dt, size_t dof, double *work, double *out, rm_dynamics_error_detail *detail);
```

Work needs `3*samples` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | `const double *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `phi` | `const double *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `gamma` | `const double *` | sqrt(kg) | Read-only participation factors for the supplied mass-normalized modes | Non-null; n finite values |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `dof` | `size_t` | index | Selected direction of movement | 0 <= dof < n |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; 3*samples writable scalar values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: samples relative displacements in m at the selected direction.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive n and omega2, finite phi and gamma, nonempty finite ag, nonnegative zeta, positive dt, and dof less than n. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double omega2[2] = {400.0, 900.0};
double phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
double gamma[2] = {31.62277660168379, 31.62277660168379};
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double work[12], out[4];
if (rm_dynamics_modal_time_history(omega2, phi, 2, gamma, 0.05, ag, 4, 0.02, 0, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
0 -5.23848e-05 -0.000274211 -0.000393349
```

**Method:** It sums exact linear-load modal histories weighted by mode shape and participation.

### `rm_dynamics_modal_time_history_f32`

**In plain words:** Finds the movement at one direction of a many-mass system under ground motion. It adds the response of each mode.

**Call:**

```c
int32_t rm_dynamics_modal_time_history_f32(const float *omega2, const float *phi, size_t n, const float *gamma, float zeta, const float *ag, size_t samples, float dt, size_t dof, float *work, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Work needs `3*samples` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | `const float *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `phi` | `const float *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `gamma` | `const float *` | sqrt(kg) | Read-only participation factors for the supplied mass-normalized modes | Non-null; n finite values |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `dof` | `size_t` | index | Selected direction of movement | 0 <= dof < n |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; 3*samples writable scalar values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: samples relative displacements in m at the selected direction.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive n and omega2, finite phi and gamma, nonempty finite ag, nonnegative zeta, positive dt, and dof less than n. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float omega2[2] = {400.0, 900.0};
float phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
float gamma[2] = {31.62277660168379, 31.62277660168379};
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float work[12], out[4];
if (rm_dynamics_modal_time_history_f32(omega2, phi, 2, gamma, 0.05, ag, 4, 0.02, 0, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
0 -5.23848e-05 -0.000274211 -0.000393349
```

**Method:** It sums exact linear-load modal histories weighted by mode shape and participation.

### `rm_dynamics_modal_force_frf`

**In plain words:** Finds the steady movement from a force that repeats at one frequency. It gives a real and an imaginary part for each direction.

**Call:**

```c
int32_t rm_dynamics_modal_force_frf(const double *omega2, const double *phi, size_t n, double zeta, const double *force, double w, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | `const double *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `phi` | `const double *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `force` | `const double *` | N | Read-only applied force vector | Non-null; n finite values |
| `w` | `double` | rad/s | Excitation angular frequency | Finite and >= 0; no undamped resonance |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*n values [real,imaginary] per direction, in m, for a force proportional to exp(i w t).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive n and omega2, finite phi and force, and nonnegative zeta and w. Avoid undamped resonance. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double omega2[2] = {400.0, 900.0};
double phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
double force[2] = {100.0, 50.0};
double out[4];
if (rm_dynamics_modal_force_frf(omega2, phi, 2, 0.05, force, 15.0, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
0.000555115 -9.51626e-05 7.37463e-05 -4.91642e-06
```

**Method:** It sums the complex modal transfer functions under the force vector.

### `rm_dynamics_modal_force_frf_f32`

**In plain words:** Finds the steady movement from a force that repeats at one frequency. It gives a real and an imaginary part for each direction.

**Call:**

```c
int32_t rm_dynamics_modal_force_frf_f32(const float *omega2, const float *phi, size_t n, float zeta, const float *force, float w, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | `const float *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `phi` | `const float *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `force` | `const float *` | N | Read-only applied force vector | Non-null; n finite values |
| `w` | `float` | rad/s | Excitation angular frequency | Finite and >= 0; no undamped resonance |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*n values [real,imaginary] per direction, in m, for a force proportional to exp(i w t).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive n and omega2, finite phi and force, and nonnegative zeta and w. Avoid undamped resonance. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float omega2[2] = {400.0, 900.0};
float phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
float force[2] = {100.0, 50.0};
float out[4];
if (rm_dynamics_modal_force_frf_f32(omega2, phi, 2, 0.05, force, 15.0, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
0.000555115 -9.51626e-05 7.37463e-05 -4.91642e-06
```

**Method:** It sums the complex modal transfer functions under the force vector.

### `rm_dynamics_modal_ground_frf`

**In plain words:** Finds the steady relative movement from ground motion at one frequency. It gives movement per unit ground acceleration.

**Call:**

```c
int32_t rm_dynamics_modal_ground_frf(const double *omega2, const double *phi, size_t n, const double *gamma, double zeta, double w, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | `const double *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `phi` | `const double *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `gamma` | `const double *` | sqrt(kg) | Read-only participation factors for the supplied mass-normalized modes | Non-null; n finite values |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `w` | `double` | rad/s | Excitation angular frequency | Finite and >= 0; no undamped resonance |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*n values [real,imaginary] per direction, in s², for ground acceleration proportional to exp(i w t).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive n and omega2, finite phi and gamma, and nonnegative zeta and w. Avoid undamped resonance. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double omega2[2] = {400.0, 900.0};
double phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
double gamma[2] = {31.62277660168379, 31.62277660168379};
double out[4];
if (rm_dynamics_modal_ground_frf(omega2, phi, 2, gamma, 0.05, 15.0, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
-0.00555115 0.000951626 -0.00147493 9.83284e-05
```

**Method:** It sums complex modal transfer functions with load minus the participation factor.

### `rm_dynamics_modal_ground_frf_f32`

**In plain words:** Finds the steady relative movement from ground motion at one frequency. It gives movement per unit ground acceleration.

**Call:**

```c
int32_t rm_dynamics_modal_ground_frf_f32(const float *omega2, const float *phi, size_t n, const float *gamma, float zeta, float w, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | `const float *` | 1/s² | Squared modal frequencies | Non-null; n finite values > 0 |
| `phi` | `const float *` | 1/sqrt(kg) | Read-only mass-normalized mode shapes, mode-major | Non-null; n*n finite values |
| `n` | `size_t` | count | Matrix order / number of directions | > 0; all buffer products must fit the address space |
| `gamma` | `const float *` | sqrt(kg) | Read-only participation factors for the supplied mass-normalized modes | Non-null; n finite values |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `w` | `float` | rad/s | Excitation angular frequency | Finite and >= 0; no undamped resonance |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*n values [real,imaginary] per direction, in s², for ground acceleration proportional to exp(i w t).

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive n and omega2, finite phi and gamma, and nonnegative zeta and w. Avoid undamped resonance. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float omega2[2] = {400.0, 900.0};
float phi[4] = {0.03162277660168379, 0.0, 0.0, 0.03162277660168379};
float gamma[2] = {31.62277660168379, 31.62277660168379};
float out[4];
if (rm_dynamics_modal_ground_frf_f32(omega2, phi, 2, gamma, 0.05, 15.0, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
-0.00555115 0.000951626 -0.00147493 9.83284e-05
```

**Method:** It sums complex modal transfer functions with load minus the participation factor.

### `rm_dynamics_response_spectrum_total`

**In plain words:** Finds the largest relative speed and total acceleration for each period under a ground record. Total acceleration includes the ground motion.

**Call:**

```c
int32_t rm_dynamics_response_spectrum_total(const double *ag, size_t samples, double dt, double zeta, const double *periods, size_t periods_len, double *work, double out[2], rm_dynamics_error_detail *detail);
```

Work needs `3*samples` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `periods` | `const double *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; 3*samples writable scalar values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*periods_len values [SV,SA], in m/s and m/s². These are speed and total acceleration, not pseudo quantities.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use nonempty finite ag, positive dt and periods, and nonnegative zeta. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double periods[2] = {0.3, 0.5};
double work[12], out[4];
if (rm_dynamics_response_spectrum_total(ag, 4, 0.02, 0.05, periods, 2, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
0.00991863 0.175179 0.0110862 0.0765631
```

**Method:** It takes sampled maxima of relative velocity and relative acceleration plus ground acceleration from exact linear-load steps.

### `rm_dynamics_response_spectrum_total_f32`

**In plain words:** Finds the largest relative speed and total acceleration for each period under a ground record. Total acceleration includes the ground motion.

**Call:**

```c
int32_t rm_dynamics_response_spectrum_total_f32(const float *ag, size_t samples, float dt, float zeta, const float *periods, size_t periods_len, float *work, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Work needs `3*samples` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `periods` | `const float *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; 3*samples writable scalar values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 2*periods_len values [SV,SA], in m/s and m/s². These are speed and total acceleration, not pseudo quantities.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use nonempty finite ag, positive dt and periods, and nonnegative zeta. Correct the named input and retry. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float periods[2] = {0.3, 0.5};
float work[12], out[4];
if (rm_dynamics_response_spectrum_total_f32(ag, 4, 0.02, 0.05, periods, 2, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3]);
```
Prints:
```text
0.00991863 0.175179 0.0110862 0.0765633
```

**Method:** It takes sampled maxima of relative velocity and relative acceleration plus ground acceleration from exact linear-load steps.

### `rm_dynamics_ductility_demand`

**In plain words:** Finds how far a yielding spring moves compared with its movement at first yield. This ratio is called ductility.

**Call:**

```c
int32_t rm_dynamics_ductility_demand(const rm_dynamics_sdof *sys, double yield_force, double hardening, double dt, const double *ag, size_t samples, double *work, double *out, rm_dynamics_error_detail *detail);
```

Work needs `4*samples` values. Peaks are measured at sample times.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `yield_force` | `double` | m/s² | Yield force per unit mass | Finite and > 0 |
| `hardening` | `double` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; 4*samples writable scalar values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One ductility ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive yield_force and dt, hardening from 0 to 1, and nonempty finite ag. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double work[16], out;
if (rm_dynamics_ductility_demand(&sys, 0.05, 0.02, 0.02, ag, 4, work, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
3.27059
```

**Method:** It divides peak bilinear displacement by yield_force/omega².

### `rm_dynamics_ductility_demand_f32`

**In plain words:** Finds how far a yielding spring moves compared with its movement at first yield. This ratio is called ductility.

**Call:**

```c
int32_t rm_dynamics_ductility_demand_f32(const rm_dynamics_sdof_f32 *sys, float yield_force, float hardening, float dt, const float *ag, size_t samples, float *work, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Work needs `4*samples` values. Peaks are measured at sample times.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `yield_force` | `float` | m/s² | Yield force per unit mass | Finite and > 0 |
| `hardening` | `float` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; 4*samples writable scalar values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One ductility ratio, with no unit.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive yield_force and dt, hardening from 0 to 1, and nonempty finite ag. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float work[16], out;
if (rm_dynamics_ductility_demand_f32(&sys, 0.05, 0.02, 0.02, ag, 4, work, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
3.27059
```

**Method:** It divides peak bilinear displacement by yield_force/omega².

### `rm_dynamics_yield_strength_for_ductility`

**In plain words:** Finds the yield force per unit mass that gives a chosen ductility. Use it to size a yielding spring for a ground record.

**Call:**

```c
int32_t rm_dynamics_yield_strength_for_ductility(const rm_dynamics_sdof *sys, double mu, double hardening, double dt, const double *ag, size_t samples, double *work, double *out, rm_dynamics_error_detail *detail);
```

Work needs `4*samples` values. Peaks are measured at sample times.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `mu` | `double` | 1 | Target ductility | Finite and >= 1 |
| `hardening` | `double` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; 4*samples writable scalar values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One yield force per unit mass, in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use finite mu at least 1, hardening from 0 to 1, positive dt, and nonempty finite ag. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 4 (`not_converged`) for zero response or no grid crossing; use a record with nonzero response and a reachable target. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double work[16], out;
if (rm_dynamics_yield_strength_for_ductility(&sys, 2.0, 0.02, 0.02, ag, 4, work, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.0790038
```

**Method:** It scans 199 yield levels and bisects the first ductility crossing.

### `rm_dynamics_yield_strength_for_ductility_f32`

**In plain words:** Finds the yield force per unit mass that gives a chosen ductility. Use it to size a yielding spring for a ground record.

**Call:**

```c
int32_t rm_dynamics_yield_strength_for_ductility_f32(const rm_dynamics_sdof_f32 *sys, float mu, float hardening, float dt, const float *ag, size_t samples, float *work, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Work needs `4*samples` values. Peaks are measured at sample times.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `mu` | `float` | 1 | Target ductility | Finite and >= 1 |
| `hardening` | `float` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; 4*samples writable scalar values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: One yield force per unit mass, in m/s².

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use finite mu at least 1, hardening from 0 to 1, positive dt, and nonempty finite ag. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 4 (`not_converged`) for zero response or no grid crossing; use a record with nonzero response and a reachable target. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float work[16], out;
if (rm_dynamics_yield_strength_for_ductility_f32(&sys, 2.0, 0.02, 0.02, ag, 4, work, &out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g\n", (double)out);
```
Prints:
```text
0.0790038
```

**Method:** It scans 199 yield levels and bisects the first ductility crossing.

### `rm_dynamics_constant_ductility_spectrum`

**In plain words:** Finds a yield strength for each period at a chosen ductility. It uses the same ground record for all periods.

**Call:**

```c
int32_t rm_dynamics_constant_ductility_spectrum(const double *ag, size_t samples, double dt, double zeta, double mu, double hardening, const double *periods, size_t periods_len, double *work, double *out, rm_dynamics_error_detail *detail);
```

Work needs `4*samples` values. Peaks are measured at sample times.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const double *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `double` | s | Time between samples | Finite and > 0 |
| `zeta` | `double` | 1 | Damping ratio | Finite and >= 0 |
| `mu` | `double` | 1 | Target ductility | Finite and >= 1 |
| `hardening` | `double` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `periods` | `const double *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `work` | `double *` | mixed | Caller-owned scratch memory | Non-null; 4*samples writable scalar values |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*periods_len values [fy,fy/omega²,f0/fy]: yield force per mass in m/s², yield displacement in m, and strength reduction factor with no unit; f0 is the elastic force per mass.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use nonempty finite ag, positive dt and periods, nonnegative zeta, mu at least 1, and hardening from 0 to 1. Correct the named input and retry. Kind 4 (`not_converged`) for zero response or no grid crossing; use a record with nonzero response and a reachable target. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
double ag[4] = {0.0, 0.8, -0.4, 0.0};
double periods[2] = {0.3, 0.5};
double work[16], out[6];
if (rm_dynamics_constant_ductility_spectrum(ag, 4, 0.02, 0.05, 2.0, 0.02, periods, 2, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5]);
```
Prints:
```text
0.0852884 0.000194434 1.91594 0.0346281 0.000219285 1.97232
```

**Method:** It runs the yield-strength search for each period.

### `rm_dynamics_constant_ductility_spectrum_f32`

**In plain words:** Finds a yield strength for each period at a chosen ductility. It uses the same ground record for all periods.

**Call:**

```c
int32_t rm_dynamics_constant_ductility_spectrum_f32(const float *ag, size_t samples, float dt, float zeta, float mu, float hardening, const float *periods, size_t periods_len, float *work, float *out, rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

Work needs `4*samples` values. Peaks are measured at sample times.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | `const float *` | m/s² | Read-only ground acceleration | Non-null; ag_len or samples finite values |
| `samples` | `size_t` | count | Number of time samples | > 0; products must fit the address space |
| `dt` | `float` | s | Time between samples | Finite and > 0 |
| `zeta` | `float` | 1 | Damping ratio | Finite and >= 0 |
| `mu` | `float` | 1 | Target ductility | Finite and >= 1 |
| `hardening` | `float` | 1 | Post-yield / initial stiffness | Finite, from 0 to 1 |
| `periods` | `const float *` | s | Read-only natural periods | Non-null; periods_len finite values > 0 |
| `periods_len` | `size_t` | count | Number of periods | > 0 |
| `work` | `float *` | mixed | Caller-owned scratch memory | Non-null; 4*samples writable scalar values |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: 3*periods_len values [fy,fy/omega²,f0/fy]: yield force per mass in m/s², yield displacement in m, and strength reduction factor with no unit; f0 is the elastic force per mass.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use nonempty finite ag, positive dt and periods, nonnegative zeta, mu at least 1, and hardening from 0 to 1. Correct the named input and retry. Kind 4 (`not_converged`) for zero response or no grid crossing; use a record with nonzero response and a reachable target. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
float ag[4] = {0.0, 0.8, -0.4, 0.0};
float periods[2] = {0.3, 0.5};
float work[16], out[6];
if (rm_dynamics_constant_ductility_spectrum_f32(ag, 4, 0.02, 0.05, 2.0, 0.02, periods, 2, work, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g %.6g %.6g %.6g %.6g\n", (double)out[0], (double)out[1], (double)out[2], (double)out[3], (double)out[4], (double)out[5]);
```
Prints:
```text
0.0852883 0.000194434 1.91595 0.0346281 0.000219285 1.97232
```

**Method:** It runs the yield-strength search for each period.

### `rm_dynamics_half_sine_pulse_response`

**In plain words:** Finds the movement from rest under one half of a sine wave. Use it for a smooth pulse with a known duration.

**Call:**

```c
int32_t rm_dynamics_half_sine_pulse_response(const rm_dynamics_sdof *sys, double td, double t, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | `double` | s | Pulse duration | Finite and > 0 |
| `t` | `double` | s | Time after start | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: [u/ust,v/ust], with units 1 and 1/s; ust is the peak static deflection.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive td and nonnegative t; keep computed states within the number range. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out[2];
if (rm_dynamics_half_sine_pulse_response(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.575921 0.289109
```

**Method:** It uses the forced sine solution during the pulse and free vibration after it.

### `rm_dynamics_half_sine_pulse_response_f32`

**In plain words:** Finds the movement from rest under one half of a sine wave. Use it for a smooth pulse with a known duration.

**Call:**

```c
int32_t rm_dynamics_half_sine_pulse_response_f32(const rm_dynamics_sdof_f32 *sys, float td, float t, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | `float` | s | Pulse duration | Finite and > 0 |
| `t` | `float` | s | Time after start | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: [u/ust,v/ust], with units 1 and 1/s; ust is the peak static deflection.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive td and nonnegative t; keep computed states within the number range. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out[2];
if (rm_dynamics_half_sine_pulse_response_f32(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.575921 0.289109
```

**Method:** It uses the forced sine solution during the pulse and free vibration after it.

### `rm_dynamics_triangular_pulse_response`

**In plain words:** Finds the movement from rest under a load that rises and falls in straight lines. Use it for a triangular pulse with a known duration.

**Call:**

```c
int32_t rm_dynamics_triangular_pulse_response(const rm_dynamics_sdof *sys, double td, double t, double out[2], rm_dynamics_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | `double` | s | Pulse duration | Finite and > 0 |
| `t` | `double` | s | Time after start | Finite and >= 0 |
| `out` | `double *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: [u/ust,v/ust], with units 1 and 1/s; ust is the peak static deflection.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive td and nonnegative t; keep computed states within the number range. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof sys = {20.0, 0.05};
double out[2];
if (rm_dynamics_triangular_pulse_response(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.453634 0.225073
```

**Method:** It combines shifted ramp responses.

### `rm_dynamics_triangular_pulse_response_f32`

**In plain words:** Finds the movement from rest under a load that rises and falls in straight lines. Use it for a triangular pulse with a known duration.

**Call:**

```c
int32_t rm_dynamics_triangular_pulse_response_f32(const rm_dynamics_sdof_f32 *sys, float td, float t, float out[2], rm_dynamics_error_detail *detail);
```

This form uses `float` storage and `rm_dynamics_sdof_f32` for a system.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | `const rm_dynamics_sdof_f32 *` | rad/s, 1 | Read-only system fields omega and zeta | Non-null; omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | `float` | s | Pulse duration | Finite and > 0 |
| `t` | `float` | s | Time after start | Finite and >= 0 |
| `out` | `float *` | mixed | Caller-owned result storage | Non-null; capacity and units stated in Result |
| `detail` | `rm_dynamics_error_detail *` | 1 | Optional caller-owned error detail | NULL or one writable, disjoint struct |

**Result:** `int32_t` status. On success, the output contains: [u/ust,v/ust], with units 1 and 1/s; ust is the peak static deflection.

**Errors:** Kind 1 (`invalid_input`) for the input checks below. Use positive td and nonnegative t; keep computed states within the number range. Correct the named input and retry. The C call also rejects an invalid system: use normal positive finite omega and nonnegative finite zeta. Kind 5 (`null_pointer`) for any required NULL pointer; supply valid storage. With the standard runtime, kind 6 (`panic`) means an internal failure; report it. Kind 7 (`unknown_error`) means an unrecognized core error; check library and header versions. See Errors for status encoding and detail fields.

**Example:**

```c
rm_dynamics_sdof_f32 sys = {20.0, 0.05};
float out[2];
if (rm_dynamics_triangular_pulse_response_f32(&sys, 0.05, 0.1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.6g %.6g\n", (double)out[0], (double)out[1]);
```
Prints:
```text
0.453634 0.225074
```

**Method:** It combines shifted ramp responses.

### `rm_dynamics_modes_work_len`

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**Call:**

```c
size_t rm_dynamics_modes_work_len(size_t n);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | Matrix order / number of directions | Any size_t; reject a SIZE_MAX result |

**Result:** size_t work count, 3*n*n, with no unit; SIZE_MAX on overflow. Reject SIZE_MAX before allocation.

**Errors:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

**Example:**

```c
printf("%zu\n", rm_dynamics_modes_work_len(2));
```
Prints:
```text
12
```

**Method:** It multiplies 3 by `n` by `n`.

### `rm_dynamics_newmark_mdof_work_len`

**In plain words:** Tells you how many work values the many-mass Newmark method needs. Use it before you allocate work memory.

**Call:**

```c
size_t rm_dynamics_newmark_mdof_work_len(size_t n);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | Matrix order / number of directions | Any size_t; reject a SIZE_MAX result |

**Result:** size_t scalar count; reject SIZE_MAX before allocation.

**Errors:** None. SIZE_MAX means that the count overflowed.

**Example:**

```c
printf("%zu\n", rm_dynamics_newmark_mdof_work_len(2));
```
Prints:
```text
12
```

**Method:** It computes 2*n*(n+1), with a limit of SIZE_MAX.

### `rm_dynamics_error_kind`

**In plain words:** Reads the error kind from a full status code. Use it before you choose how to handle a failure.

**Call:**

```c
int32_t rm_dynamics_error_kind(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | 1 | Full C status code | Any int32_t |

**Result:** int32_t error kind, with no unit.

**Errors:** None.

**Example:**

```c
printf("%d\n", (int)rm_dynamics_error_kind(257));
```
Prints:
```text
1
```

**Method:** It extracts the low eight bits of the code.

### `rm_dynamics_error_kind_name`

**In plain words:** Gives a short name for the error kind in a status code. Use it in an error message.

**Call:**

```c
const char *rm_dynamics_error_kind_name(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | 1 | Full C status code | Any int32_t |

**Result:** const char * to static text; never free or change it.

**Errors:** None. Unknown kinds give "unknown".

**Example:**

```c
printf("%s\n", rm_dynamics_error_kind_name(257));
```
Prints:
```text
invalid_input
```

**Method:** It maps the low eight bits to a static name.

### `rm_dynamics_version`

**In plain words:** Gives the version of the loaded C library. Use it when you report a problem.

**Call:**

```c
const char *rm_dynamics_version(void);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| — | `void` | — | No input | — |

**Result:** const char * to static version text; never free or change it.

**Errors:** None.

**Example:**

```c
printf("%s\n", rm_dynamics_version());
```
Prints:
```text
0.1.2
```

**Method:** It returns the compiled package version.

### `rm_dynamics_rayleigh_ratio_batch`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_rayleigh_ratio_batch(const double *a0, const double *a1, const double *omega, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `const double *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `a1` | `const double *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `omega` | `const double *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `double *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one double per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
double a0[] = {1};
double a1[] = {1};
double omega[] = {1};
double out[1];
if (rm_dynamics_rayleigh_ratio_batch(a0, a1, omega, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `damping::rayleigh_ratio` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_rayleigh_ratio_batch_f32`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_rayleigh_ratio_batch_f32(const float *a0, const float *a1, const float *omega, size_t n, float *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `const float *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `a1` | `const float *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `omega` | `const float *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `float *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one float per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
float a0[] = {1};
float a1[] = {1};
float omega[] = {1};
float out[1];
if (rm_dynamics_rayleigh_ratio_batch_f32(a0, a1, omega, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `damping::rayleigh_ratio` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_rayleigh_ratio_batch_ratio`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_rayleigh_ratio_batch_ratio(const rm_ratio *a0, const rm_ratio *a1, const rm_ratio *omega, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `const rm_ratio *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `a1` | `const rm_ratio *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `omega` | `const rm_ratio *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `double *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one double per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
rm_ratio a0[] = {(rm_ratio){1, 1}};
rm_ratio a1[] = {(rm_ratio){1, 1}};
rm_ratio omega[] = {(rm_ratio){1, 1}};
double out[1];
if (rm_dynamics_rayleigh_ratio_batch_ratio(a0, a1, omega, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `damping::rayleigh_ratio` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_rayleigh_ratio_batch_i64`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_rayleigh_ratio_batch_i64(const int64_t *a0, const int64_t *a1, const int64_t *omega, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | `const int64_t *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `a1` | `const int64_t *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `omega` | `const int64_t *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `double *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one double per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
int64_t a0[] = {1};
int64_t a1[] = {1};
int64_t omega[] = {1};
double out[1];
if (rm_dynamics_rayleigh_ratio_batch_i64(a0, a1, omega, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `damping::rayleigh_ratio` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_cqc_correlation_batch`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_cqc_correlation_batch(const double *beta, const double *zeta, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `const double *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `zeta` | `const double *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `double *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one double per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
double beta[] = {1};
double zeta[] = {1};
double out[1];
if (rm_dynamics_cqc_correlation_batch(beta, zeta, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `modal::cqc_correlation` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_cqc_correlation_batch_f32`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_cqc_correlation_batch_f32(const float *beta, const float *zeta, size_t n, float *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `const float *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `zeta` | `const float *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `float *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one float per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
float beta[] = {1};
float zeta[] = {1};
float out[1];
if (rm_dynamics_cqc_correlation_batch_f32(beta, zeta, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `modal::cqc_correlation` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_cqc_correlation_batch_ratio`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_cqc_correlation_batch_ratio(const rm_ratio *beta, const rm_ratio *zeta, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `const rm_ratio *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `zeta` | `const rm_ratio *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `double *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one double per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
rm_ratio beta[] = {(rm_ratio){1, 1}};
rm_ratio zeta[] = {(rm_ratio){1, 1}};
double out[1];
if (rm_dynamics_cqc_correlation_batch_ratio(beta, zeta, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `modal::cqc_correlation` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

### `rm_dynamics_cqc_correlation_batch_i64`

**In plain words:** Evaluates the scalar calculation for each independent lane.

**Call:**
```c
int32_t rm_dynamics_cqc_correlation_batch_i64(const int64_t *beta, const int64_t *zeta, size_t n, double *out, rm_dynamics_error_detail *detail);
```

**Inputs:** Give `n` values in each input array. Buffers must not overlap.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | `const int64_t *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `zeta` | `const int64_t *` | as the scalar call | input lanes | `n` readable values; scalar limits apply |
| `n` | `size_t` | count | number of lanes | buffer sizes must fit in `isize` |
| `out` | `double *` | as the scalar call | output lanes | `n` writable values |
| `detail` | `rm_dynamics_error_detail *` | none | error details | NULL is allowed |

**Result:** Writes one double per lane. Status 0 means success. Every lane is checked before any output is written.

**Errors:** As the scalar call; null pointers, oversized buffers, zero denominators and integers that lose precision in a rounded form are errors. Outputs are unchanged on error. The error identifies the input array.

**Example:**
```c
int64_t beta[] = {1};
int64_t zeta[] = {1};
double out[1];
if (rm_dynamics_cqc_correlation_batch_i64(beta, zeta, 1, out, NULL) != RM_DYNAMICS_OK) return 1;
printf("%.9g\n", (double)out[0]);
```
Prints:
```text
1
```

**Method:** Uses `modal::cqc_correlation` independently for each lane, with the same precision as its plain form. Ratios round once to double; integer values must be exactly representable.

## Errors

Success is `RM_DYNAMICS_OK` (0). A failure code is `kind + 256 * (position + 1)`
for a zero-based C parameter position, or just `kind` when no position applies.
`rm_dynamics_error_kind(code)` extracts the kind; `rm_dynamics_error_kind_name(code)`
accepts the full code and returns its static name. Unknown kinds give `"unknown"`.
`rm_dynamics_version()` returns a static version string. Do not free these texts.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success |
| 1 | `invalid_input` | Core input validation failure |
| 2 | `unstable` | Central-difference stability limit reached or exceeded |
| 3 | `not_positive_definite` | Mass-matrix Cholesky pivot is not positive |
| 4 | `not_converged` | Iteration limit reached |
| 5 | `null_pointer` | Required pointer is null |
| 6 | `panic` | Panic captured with `std` |
| 7 | `unknown_error` | Unrecognized core error variant |

For `invalid_input`, first look for a C parameter with the core field's exact name.
Otherwise use this alias table; an alias applies only if that parameter exists:

| Core field | C parameter |
|---|---|
| `omega`, `zeta` | `sys` |
| `u0`, `v0` | `init` |

A computed `omega` or `zeta` without `sys` has no position. `unstable`,
`not_positive_definite` and `not_converged` also have no position.
For example, `free_response` with `sys.omega = 0` gives `1 + 256 * (0 + 1) = 257`:
kind 1, position 0 (`sys`), while the detail field is `omega`.
An unstable `central_difference` gives 2: kind 2, no position. Only compute
`code / 256 - 1` when `code / 256` is nonzero.

Every fallible export ends in `rm_dynamics_error_detail *detail`; `NULL` is allowed.
`modes_work_len`, `error_kind`, `error_kind_name` and `version` omit this argument.
The same detail layout serves both precisions: size 208 bytes, with these offsets:

| Offset | Type and member |
|---|---|
| 0 | `int32_t code` (full return code) |
| 4 | `uint32_t set` (numeric presence bits) |
| 8 | `uint64_t expected` |
| 16 | `uint64_t found` |
| 24 | `uint64_t index` |
| 32 | `double expected_value` |
| 40 | `double found_value` |
| 48 | `char field[32]` |
| 80 | `char reason[128]` |

The `RM_DYNAMICS_DETAIL_*` bits are `EXPECTED` (1), `FOUND` (2), `INDEX` (4),
`EXPECTED_VALUE` (8), and `FOUND_VALUE` (16). Read a numeric member only when its
bit is set. Currently `Unstable.limit` is in `expected_value` (the exclusive
central-difference limit `2 / omega`), `NotPositiveDefinite.column` is in `index`
(zero-based), and `NotConverged.sweeps` is in `found`. Other numeric members are
zero with their bits clear. `field` retains the core name before aliasing; `reason`
contains the core validation reason. Text arrays are zero-terminated UTF-8, copied
into the caller's struct, and may be truncated at a character boundary.
On success the entire detail is zero. Use one struct for each call in progress;
it must not overlap any other argument. No error state is stored between calls.

### Output and thread rules

Most calls leave result outputs unchanged on error. Work memory can change.
Spectrum calls can leave earlier period rows written before a later failure.
Check the status before you use results.
The detail is always written when supplied, after panic capture and result handling.
Each required null pointer is an error even at length zero. Null checks precede
all other checks, and the first null pointer in parameter order determines the code.
The optional `detail` pointer is exempt. Non-null pointers must satisfy the storage
and non-overlap rules above; panic capture does not make invalid C memory safe.
With `std`, a captured Rust panic returns kind `panic` (6).

The library is stateless and thread safe with separate caller-owned buffers and
details. A .NET async call or a Java virtual thread can change OS threads without
losing an error: both the code and details belong to the call, with no thread-local
error storage. The static lookup texts remain valid across calls.


## Number types

Names without a suffix use `double`. Names ending in `_f32` take and give `float`,
including their system structs and buffers. The calculation runs in that precision.
Work counts, errors and version helpers have no number suffix.

The batch names ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }`
for each real input. The denominator must be nonzero. These are rounded forms:
they round a fraction once to `double` and give `double` outputs. An integer value,
also a fraction that reduces to an integer, must fit in `double` exactly.
A value such as 9007199254740993 is an error and leaves the outputs unchanged.
The shared [number forms index](number-forms.tsv) enables no exact-result C form
at present; no calculation returns an `rm_ratio` in this version.

Use `_i64` for integer inputs to those batch calls. It gives the same result type
as `_ratio` and checks each integer before conversion. This form is needed because
C converts an `int64_t` to `double` without a message, also above 2^53.
An `int32_t` fits in `_i64` with no loss. Non-integer fractions cannot be passed to
`_i64`; use `_ratio` for them.

These examples each print `1`:

```c
float beta_f[] = {1}, zeta_f[] = {1}, out_f[1];
rm_dynamics_cqc_correlation_batch_f32(beta_f, zeta_f, 1, out_f, NULL);
printf("%.9g\n", (double)out_f[0]);
```
Prints:
```text
1
```

```c
rm_ratio beta_r[] = {{1, 1}}, zeta_r[] = {{1, 20}};
double out_r[1];
rm_dynamics_cqc_correlation_batch_ratio(beta_r, zeta_r, 1, out_r, NULL);
printf("%.9g\n", out_r[0]);
```
Prints:
```text
1
```

```c
int64_t beta_i[] = {1}, zeta_i[] = {1};
double out_i[1];
rm_dynamics_cqc_correlation_batch_i64(beta_i, zeta_i, 1, out_i, NULL);
printf("%.9g\n", out_i[0]);
```
Prints:
```text
1
```

Only `rayleigh_ratio_batch` and `cqc_correlation_batch` have ratio and integer forms:
the shared index marks those forms `-` for every other function. Each existing real
C call has its indexed `float` form. The batch calls take one common length for all
arrays, require caller-owned input and output buffers, and allocate no memory.
They validate every lane before writing outputs; unlike the Rust batch calls,
they preserve all outputs if any lane fails. Error details identify the array.
No measured batch form exists: the index excludes measured batch slices.

## Accuracy

The C functions use the Rust calculation in the chosen precision.
They give the same result bits as the Rust function with the same inputs.
All transcendental calculations use `libm`.
Rounding depends on the number type and the calculation.
Large or small inputs can exceed the useful range of that type.
Use `double` when `float` has too little range or precision.

An exact history is exact for a load that is linear between samples.
It still has floating-point rounding error.
Sampled peaks omit peaks between samples and after the record ends.
Newmark and central difference also have time-step error.
Check the result again with a smaller time step when that error matters.
Pseudo-velocity and pseudo-acceleration are frequency times displacement peaks.
They differ from true peak speed and total acceleration.
The calculations supply no design-code limits or safety factors.

## Numbers with an uncertainty

Include `ricemath_dynamics_uncertain.h` to use measured inputs.
It includes the plain header, and the plain calls do not change.
Each input is one `rm_measured` with a value and a `std_dev`, in the order of the plain function.
A `std_dev` of 0 is an exact input.

```c
double plain;
rm_measured_out result;
rm_dynamics_rayleigh_ratio(0.5, 0.002, 10.0, &plain, NULL);
rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0.01}, (rm_measured){0.002, 0},
                             (rm_measured){10.0, 0}, &result, NULL);
```

The `value` of the result has the same bits as `plain`.
`std_dev` has the unit of the result.
A function with more outputs writes a struct with one `rm_measured_out` for each output.
A function that takes a system takes `rm_dynamics_sdof_u` with measured `omega` and `zeta`.
The system functions `rm_dynamics_sdof_period_u` and `rm_dynamics_sdof_damped_omega_u` give one `rm_measured_out`.
The constructors `rm_dynamics_sdof_new_u`, `rm_dynamics_sdof_from_period_u` and `rm_dynamics_sdof_from_mass_stiffness_u` give `rm_dynamics_sdof_u_out` with the `omega` and the `zeta` of the new system.
Near `zeta` = 1 the result of `rm_dynamics_sdof_damped_omega_u` has the note `near_limit`; when its slope has no finite value the status is `unavailable` (10).
The suffix `_f32_u` is the single-precision form.

Read `note` of each output.
The status is 0 also when `note` is not 0.
A `note` of 0 means nothing to report.
Otherwise `note` is kind + 256 * (input position + 1).
Kind 1 is `near_limit`: the result is valid, but the nominal value plus or minus 2 standard deviations of that input leaves its range.
Kind 2 is `unavailable`: `value` and `std_dev` are NaN.
`rm_dynamics_note_text(note)` gives a static text.
A bad `std_dev` (negative, infinite or NaN) gives error kind 8, `bad_std_dev`, and the position of the input.
An error writes nothing to the outputs.

The lower-level form `rm_dynamics_<name>_propagate` is for linked inputs and other languages.
It takes arrays `value` and `std_dev`, and a row-major correlation matrix `corr` (NULL for independent inputs).
It writes `out_value`, `out_std_dev`, `out_note` and, when not NULL, `out_grad` (outputs by inputs, row-major).
`out_grad` holds the partial derivative for every input, also an exact one.
Kind 9, `bad_correlation`, is the error for a matrix that is not valid.

## Release notes

Version 0.1.1 provides matrix damping, coupled histories, yielding springs,
energy results, extra pulse shapes, and modal frequency responses to the C API.
Use a header and library from the same version.
See [CHANGELOG.md](../CHANGELOG.md) for the release history.

## Help

Use [GitHub issues](https://github.com/ricemath/ricemath-dynamics/issues) to report a problem.
Give the version, function name, input units, input values, and full error detail.
Include a small C program that shows the problem.
For the meaning of the calculations, see [the function guide](pages/functions.md).

## Technical notes

The library keeps no state between calls.
A source build with `--no-default-features` supports targets without the standard runtime.
On a bare-metal target, its panic handler spins instead of returning a C error.
Use one Rust static library in that firmware to avoid duplicate runtimes.

The complete [C example](../capi/examples/example.c) covers more calculations.
It prints this output with both the static and shared libraries:

<!-- expected output of capi/examples/example.c -->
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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
