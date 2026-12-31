# dynamics, for Visual Basic (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.

This page is for VB.NET on .NET 10 or newer. Visual Basic has no wrapper of its own: your program calls the assembly `RiceMath.Dynamics` of the page [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md). VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md).

## Install

You need .NET 10 or newer and a Rust toolchain. Install the package with the version of this release:

```
dotnet add package RiceMath.Dynamics --version 0.1.2
```

If the registry does not have this version, build it from the source of this repository:

1. Build the C library: `cargo build --release -p ricemath-dynamics-capi`.
2. In your project file, add a project reference to the assembly:
   `<ProjectReference Include="csharp/src/RiceMath.Dynamics.csproj" />` (use the path from your project to that file).
3. Set the environment variable `RICEMATH_DYNAMICS_LIB` to the full path of the built C library, for example `target/release/libricemath_dynamics_capi.so` on Linux.

The file is `libricemath_dynamics_capi.so` on Linux, `libricemath_dynamics_capi.dylib` on macOS and `ricemath_dynamics_capi.dll` on Windows. When the assembly cannot load the file, the error message names the variable and the file.

## Quick start

A tank on a tower has a natural period of 0.5 seconds and 5 percent damping. The program below builds the system, asks for its free vibration after 0.25 seconds and shows what an error looks like. Then it reads a result with a standard deviation.

```vb
Imports System.Globalization
Imports RiceMath.Dynamics

Module Example
    Function F4(x As Double) As String
        Return x.ToString("F4", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim tank As Sdof = Dynamics.SdofFromPeriod(0.5, 0.05)
        Dim state As Double() = Dynamics.FreeResponse(tank, 1.0, 0.0, 0.25)
        Console.WriteLine("omega = " & F4(tank.Omega))
        Console.WriteLine("u = " & F4(state(0)) & ", v = " & F4(state(1)) & ", a = " & F4(state(2)))
        Try
            Dynamics.SdofFromPeriod(-1.0, 0.05)
        Catch e As DynamicsException
            Console.WriteLine("kind = " & e.Kind.ToString() & ", field = " & e.Field)
        End Try

        Dim plain As Double = Dynamics.RayleighRatio(0.5, 0.002, 10.0)
        Dim reading As Uncertain = Dynamics.RayleighRatio(New Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0))
        Console.WriteLine("plain = " & F4(plain))
        Console.WriteLine("measured = " & F4(reading.Value) & " +/- " & F4(reading.StdDev))
        Dim near As Uncertain = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), New Measured(1.0, 0.6))
        Console.WriteLine("warning = " & near.Warnings(0))
    End Sub
End Module
```

This is what it prints:

```text
omega = 12.5664
u = -0.8545, v = -0.0423, a = 134.9842
kind = InvalidInput, field = period
plain = 0.0350
measured = 0.0350 +/- 0.0005
warning = near_limit: omega
```

Visual Basic is not case sensitive, so a variable name must not be the same as a type name: `measured` and `Measured` are the same name. The project files in the folder `vb/` use `Option Strict On` and `Option Explicit On`.

## Errors

When the library rejects an input, the method throws `DynamicsException`. It never gives you a status number. Catch it with `Catch e As DynamicsException`. It has:
- `Kind`: the error kind, an `ErrorKind`: `InvalidInput`, `Unstable`, `NotPositiveDefinite`, `NotConverged`, `NullPointer`, `Panic` or `UnknownError`. Two more kinds come from the assembly: `InvalidArgument` (a list has the wrong length, so the library was not called) and `LibraryUnavailable` (the library could not be loaded).
- `Field`: the name of the input that is wrong, for example `period`.
- `Position`: the zero-based place of the input in the call, or -1.
- `Reason`: a short text.

The example above prints `kind = InvalidInput, field = period`, because a period of -1 is not allowed. The program goes on after an error.

## Numbers with an uncertainty

You can skip this section. Plain calls do not change. If you measured an input, give each input as `New Measured(value, stdDev)` in the order of the plain method (`Measured.Exact(x)` for an exact input). The method has the same name and returns an `Uncertain` (or an array of them, one for each output) with `Value`, `StdDev` and `Gradient`. The inputs count as independent. `StdDev` has the unit of the input.

A warning `near_limit: omega` is the note of the result. It means that the value plus or minus 2 standard deviations of the input `omega` leaves its range. The result is complete. `Warnings` lists the notes, and `ToString()` shows them. An output that is unavailable (a jump in the formula) has `IsAvailable` false.

## Number types

Each function has two forms. The `Double` form takes `Double`, an array of `Double` and the record `Sdof`. The `Single` form takes `Single`, an array of `Single` and the record `SdofF32`. Use one form for the whole calculation. Where the C library fills a buffer, the method makes the buffer and returns it as an array. A history has 3 values for each sample: `u`, `v` and `a`. Use one unit system for all inputs. Angles are in radians.

## Functions

Each function is a shared method of the class `Dynamics`. The table has one line for each function. The sections below say what each function does.

| Function | Call from Visual Basic |
| --- | --- |
| [Newmark](#newmark) | `Dynamics.Newmark(sys As Sdof, gamma As Double, beta As Double, dt As Double, p As Double(), init As Double()) As Double()`<br>`Dynamics.Newmark(sys As SdofF32, gamma As Single, beta As Single, dt As Single, p As Single(), init As Single()) As Single()` |
| [CentralDifference](#centraldifference) | `Dynamics.CentralDifference(sys As Sdof, dt As Double, p As Double(), init As Double()) As Double()`<br>`Dynamics.CentralDifference(sys As SdofF32, dt As Single, p As Single(), init As Single()) As Single()` |
| [PiecewiseExact](#piecewiseexact) | `Dynamics.PiecewiseExact(sys As Sdof, dt As Double, p As Double(), init As Double()) As Double()`<br>`Dynamics.PiecewiseExact(sys As SdofF32, dt As Single, p As Single(), init As Single()) As Single()` |
| [PiecewisePeak](#piecewisepeak) | `Dynamics.PiecewisePeak(sys As Sdof, dt As Double, p As Double()) As Double`<br>`Dynamics.PiecewisePeak(sys As SdofF32, dt As Single, p As Single()) As Single` |
| [ResponseSpectrum](#responsespectrum) | `Dynamics.ResponseSpectrum(ag As Double(), dt As Double, zeta As Double, periods As Double()) As Double()`<br>`Dynamics.ResponseSpectrum(ag As Single(), dt As Single, zeta As Single, periods As Single()) As Single()` |
| [Modes](#modes) | `Dynamics.Modes(k As Double(), m As Double(), n As Integer) As Modes`<br>`Dynamics.Modes(k As Single(), m As Single(), n As Integer) As ModesF32` |
| [Participation](#participation) | `Dynamics.Participation(m As Double(), n As Integer, phi As Double(), iota As Double()) As Double()`<br>`Dynamics.Participation(m As Single(), n As Integer, phi As Single(), iota As Single()) As Single()` |
| [Srss](#srss) | `Dynamics.Srss(r As Double()) As Double`<br>`Dynamics.Srss(r As Single()) As Single` |
| [Cqc](#cqc) | `Dynamics.Cqc(r As Double(), omega As Double(), zeta As Double) As Double`<br>`Dynamics.Cqc(r As Single(), omega As Single(), zeta As Single) As Single` |
| [SdofNew](#sdofnew) | `Dynamics.SdofNew(omega As Double, zeta As Double) As Sdof`<br>`Dynamics.SdofNew(omega As Single, zeta As Single) As SdofF32` |
| [SdofFromPeriod](#sdoffromperiod) | `Dynamics.SdofFromPeriod(period As Double, zeta As Double) As Sdof`<br>`Dynamics.SdofFromPeriod(period As Single, zeta As Single) As SdofF32` |
| [SdofFromMassStiffness](#sdoffrommassstiffness) | `Dynamics.SdofFromMassStiffness(m As Double, k As Double, c As Double) As Sdof`<br>`Dynamics.SdofFromMassStiffness(m As Single, k As Single, c As Single) As SdofF32` |
| [HarmonicResponse](#harmonicresponse) | `Dynamics.HarmonicResponse(zeta As Double, r As Double) As Double()`<br>`Dynamics.HarmonicResponse(zeta As Single, r As Single) As Single()` |
| [ResonancePeak](#resonancepeak) | `Dynamics.ResonancePeak(zeta As Double) As Double()`<br>`Dynamics.ResonancePeak(zeta As Single) As Single()` |
| [RayleighCoefficients](#rayleighcoefficients) | `Dynamics.RayleighCoefficients(omegaI As Double, omegaJ As Double, zetaI As Double, zetaJ As Double) As Double()`<br>`Dynamics.RayleighCoefficients(omegaI As Single, omegaJ As Single, zetaI As Single, zetaJ As Single) As Single()` |
| [RayleighRatio](#rayleighratio) | `Dynamics.RayleighRatio(a0 As Double, a1 As Double, omega As Double) As Double`<br>`Dynamics.RayleighRatio(a0 As Single, a1 As Single, omega As Single) As Single` |
| [ZetaFromDecay](#zetafromdecay) | `Dynamics.ZetaFromDecay(uFirst As Double, uLast As Double, cycles As UInteger) As Double`<br>`Dynamics.ZetaFromDecay(uFirst As Single, uLast As Single, cycles As UInteger) As Single` |
| [ZetaFromHalfPower](#zetafromhalfpower) | `Dynamics.ZetaFromHalfPower(f1 As Double, f2 As Double) As Double`<br>`Dynamics.ZetaFromHalfPower(f1 As Single, f2 As Single) As Single` |
| [CqcCorrelation](#cqccorrelation) | `Dynamics.CqcCorrelation(beta As Double, zeta As Double) As Double`<br>`Dynamics.CqcCorrelation(beta As Single, zeta As Single) As Single` |
| [SdofPeriod](#sdofperiod) | `Dynamics.SdofPeriod(sys As Sdof) As Double`<br>`Dynamics.SdofPeriod(sys As SdofF32) As Single` |
| [SdofDampedOmega](#sdofdampedomega) | `Dynamics.SdofDampedOmega(sys As Sdof) As Double`<br>`Dynamics.SdofDampedOmega(sys As SdofF32) As Single` |
| [FreeResponse](#freeresponse) | `Dynamics.FreeResponse(sys As Sdof, u0 As Double, v0 As Double, t As Double) As Double()`<br>`Dynamics.FreeResponse(sys As SdofF32, u0 As Single, v0 As Single, t As Single) As Single()` |
| [StepResponse](#stepresponse) | `Dynamics.StepResponse(sys As Sdof, t As Double) As Double()`<br>`Dynamics.StepResponse(sys As SdofF32, t As Single) As Single()` |
| [RectangularPulseResponse](#rectangularpulseresponse) | `Dynamics.RectangularPulseResponse(sys As Sdof, td As Double, t As Double) As Double()`<br>`Dynamics.RectangularPulseResponse(sys As SdofF32, td As Single, t As Single) As Single()` |
| [RampStepResponse](#rampstepresponse) | `Dynamics.RampStepResponse(sys As Sdof, tr As Double, t As Double) As Double()`<br>`Dynamics.RampStepResponse(sys As SdofF32, tr As Single, t As Single) As Single()` |
| [RayleighDampingMatrix](#rayleighdampingmatrix) | `Dynamics.RayleighDampingMatrix(a0 As Double, a1 As Double, m As Double(), k As Double(), n As Integer) As Double()`<br>`Dynamics.RayleighDampingMatrix(a0 As Single, a1 As Single, m As Single(), k As Single(), n As Integer) As Single()` |
| [ModalDampingMatrix](#modaldampingmatrix) | `Dynamics.ModalDampingMatrix(m As Double(), phi As Double(), omega2 As Double(), zeta As Double(), n As Integer) As Double()`<br>`Dynamics.ModalDampingMatrix(m As Single(), phi As Single(), omega2 As Single(), zeta As Single(), n As Integer) As Single()` |
| [ModalDampingRatios](#modaldampingratios) | `Dynamics.ModalDampingRatios(c As Double(), phi As Double(), omega2 As Double(), n As Integer) As Double()`<br>`Dynamics.ModalDampingRatios(c As Single(), phi As Single(), omega2 As Single(), n As Integer) As Single()` |
| [NewmarkBilinear](#newmarkbilinear) | `Dynamics.NewmarkBilinear(sys As Sdof, yieldForce As Double, hardening As Double, dt As Double, p As Double()) As Double()`<br>`Dynamics.NewmarkBilinear(sys As SdofF32, yieldForce As Single, hardening As Single, dt As Single, p As Single()) As Single()` |
| [NewmarkMdof](#newmarkmdof) | `Dynamics.NewmarkMdof(m As Double(), c As Double(), k As Double(), n As Integer, dt As Double, p As Double(), u0 As Double(), v0 As Double()) As Double()`<br>`Dynamics.NewmarkMdof(m As Single(), c As Single(), k As Single(), n As Integer, dt As Single, p As Single(), u0 As Single(), v0 As Single()) As Single()` |
| [EnergyHistory](#energyhistory) | `Dynamics.EnergyHistory(sys As Sdof, dt As Double, ag As Double()) As Double()`<br>`Dynamics.EnergyHistory(sys As SdofF32, dt As Single, ag As Single()) As Single()` |
| [InputEnergySpectrum](#inputenergyspectrum) | `Dynamics.InputEnergySpectrum(ag As Double(), dt As Double, zeta As Double, periods As Double()) As Double()`<br>`Dynamics.InputEnergySpectrum(ag As Single(), dt As Single, zeta As Single, periods As Single()) As Single()` |
| [ModalTimeHistory](#modaltimehistory) | `Dynamics.ModalTimeHistory(omega2 As Double(), phi As Double(), n As Integer, gamma As Double(), zeta As Double, ag As Double(), dt As Double, dof As Integer) As Double()`<br>`Dynamics.ModalTimeHistory(omega2 As Single(), phi As Single(), n As Integer, gamma As Single(), zeta As Single, ag As Single(), dt As Single, dof As Integer) As Single()` |
| [ModalForceFrf](#modalforcefrf) | `Dynamics.ModalForceFrf(omega2 As Double(), phi As Double(), n As Integer, zeta As Double, force As Double(), w As Double) As Double()`<br>`Dynamics.ModalForceFrf(omega2 As Single(), phi As Single(), n As Integer, zeta As Single, force As Single(), w As Single) As Single()` |
| [ModalGroundFrf](#modalgroundfrf) | `Dynamics.ModalGroundFrf(omega2 As Double(), phi As Double(), n As Integer, gamma As Double(), zeta As Double, w As Double) As Double()`<br>`Dynamics.ModalGroundFrf(omega2 As Single(), phi As Single(), n As Integer, gamma As Single(), zeta As Single, w As Single) As Single()` |
| [ResponseSpectrumTotal](#responsespectrumtotal) | `Dynamics.ResponseSpectrumTotal(ag As Double(), dt As Double, zeta As Double, periods As Double()) As Double()`<br>`Dynamics.ResponseSpectrumTotal(ag As Single(), dt As Single, zeta As Single, periods As Single()) As Single()` |
| [DuctilityDemand](#ductilitydemand) | `Dynamics.DuctilityDemand(sys As Sdof, yieldForce As Double, hardening As Double, dt As Double, ag As Double()) As Double`<br>`Dynamics.DuctilityDemand(sys As SdofF32, yieldForce As Single, hardening As Single, dt As Single, ag As Single()) As Single` |
| [YieldStrengthForDuctility](#yieldstrengthforductility) | `Dynamics.YieldStrengthForDuctility(sys As Sdof, mu As Double, hardening As Double, dt As Double, ag As Double()) As Double`<br>`Dynamics.YieldStrengthForDuctility(sys As SdofF32, mu As Single, hardening As Single, dt As Single, ag As Single()) As Single` |
| [ConstantDuctilitySpectrum](#constantductilityspectrum) | `Dynamics.ConstantDuctilitySpectrum(ag As Double(), dt As Double, zeta As Double, mu As Double, hardening As Double, periods As Double()) As Double()`<br>`Dynamics.ConstantDuctilitySpectrum(ag As Single(), dt As Single, zeta As Single, mu As Single, hardening As Single, periods As Single()) As Single()` |
| [HalfSinePulseResponse](#halfsinepulseresponse) | `Dynamics.HalfSinePulseResponse(sys As Sdof, td As Double, t As Double) As Double()`<br>`Dynamics.HalfSinePulseResponse(sys As SdofF32, td As Single, t As Single) As Single()` |
| [TriangularPulseResponse](#triangularpulseresponse) | `Dynamics.TriangularPulseResponse(sys As Sdof, td As Double, t As Double) As Double()`<br>`Dynamics.TriangularPulseResponse(sys As SdofF32, td As Single, t As Single) As Single()` |
| [ModesWorkLen](#modesworklen) | `Dynamics.ModesWorkLen(n As Integer) As Long` |
| [NewmarkMdofWorkLen](#newmarkmdofworklen) | `Dynamics.NewmarkMdofWorkLen(n As Integer) As Long` |
| [Version](#version) | `Dynamics.Version() As String` |

### Newmark

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

In Visual Basic:

- `Dynamics.Newmark(sys As Sdof, gamma As Double, beta As Double, dt As Double, p As Double(), init As Double()) As Double()`
- `Dynamics.Newmark(sys As SdofF32, gamma As Single, beta As Single, dt As Single, p As Single(), init As Single()) As Single()`

### CentralDifference

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

In Visual Basic:

- `Dynamics.CentralDifference(sys As Sdof, dt As Double, p As Double(), init As Double()) As Double()`
- `Dynamics.CentralDifference(sys As SdofF32, dt As Single, p As Single(), init As Single()) As Single()`

### PiecewiseExact

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

In Visual Basic:

- `Dynamics.PiecewiseExact(sys As Sdof, dt As Double, p As Double(), init As Double()) As Double()`
- `Dynamics.PiecewiseExact(sys As SdofF32, dt As Single, p As Single(), init As Single()) As Single()`

### PiecewisePeak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

In Visual Basic:

- `Dynamics.PiecewisePeak(sys As Sdof, dt As Double, p As Double()) As Double`
- `Dynamics.PiecewisePeak(sys As SdofF32, dt As Single, p As Single()) As Single`

### ResponseSpectrum

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

In Visual Basic:

- `Dynamics.ResponseSpectrum(ag As Double(), dt As Double, zeta As Double, periods As Double()) As Double()`
- `Dynamics.ResponseSpectrum(ag As Single(), dt As Single, zeta As Single, periods As Single()) As Single()`

### Modes

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

In Visual Basic:

- `Dynamics.Modes(k As Double(), m As Double(), n As Integer) As Modes`
- `Dynamics.Modes(k As Single(), m As Single(), n As Integer) As ModesF32`

### Participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

In Visual Basic:

- `Dynamics.Participation(m As Double(), n As Integer, phi As Double(), iota As Double()) As Double()`
- `Dynamics.Participation(m As Single(), n As Integer, phi As Single(), iota As Single()) As Single()`

### Srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

In Visual Basic:

- `Dynamics.Srss(r As Double()) As Double`
- `Dynamics.Srss(r As Single()) As Single`

### Cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

In Visual Basic:

- `Dynamics.Cqc(r As Double(), omega As Double(), zeta As Double) As Double`
- `Dynamics.Cqc(r As Single(), omega As Single(), zeta As Single) As Single`

### SdofNew

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

In Visual Basic:

- `Dynamics.SdofNew(omega As Double, zeta As Double) As Sdof`
- `Dynamics.SdofNew(omega As Single, zeta As Single) As SdofF32`

### SdofFromPeriod

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

In Visual Basic:

- `Dynamics.SdofFromPeriod(period As Double, zeta As Double) As Sdof`
- `Dynamics.SdofFromPeriod(period As Single, zeta As Single) As SdofF32`

### SdofFromMassStiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

In Visual Basic:

- `Dynamics.SdofFromMassStiffness(m As Double, k As Double, c As Double) As Sdof`
- `Dynamics.SdofFromMassStiffness(m As Single, k As Single, c As Single) As SdofF32`

### HarmonicResponse

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

In Visual Basic:

- `Dynamics.HarmonicResponse(zeta As Double, r As Double) As Double()`
- `Dynamics.HarmonicResponse(zeta As Single, r As Single) As Single()`

### ResonancePeak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

In Visual Basic:

- `Dynamics.ResonancePeak(zeta As Double) As Double()`
- `Dynamics.ResonancePeak(zeta As Single) As Single()`

### RayleighCoefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

In Visual Basic:

- `Dynamics.RayleighCoefficients(omegaI As Double, omegaJ As Double, zetaI As Double, zetaJ As Double) As Double()`
- `Dynamics.RayleighCoefficients(omegaI As Single, omegaJ As Single, zetaI As Single, zetaJ As Single) As Single()`

### RayleighRatio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

In Visual Basic:

- `Dynamics.RayleighRatio(a0 As Double, a1 As Double, omega As Double) As Double`
- `Dynamics.RayleighRatio(a0 As Single, a1 As Single, omega As Single) As Single`

### ZetaFromDecay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

In Visual Basic:

- `Dynamics.ZetaFromDecay(uFirst As Double, uLast As Double, cycles As UInteger) As Double`
- `Dynamics.ZetaFromDecay(uFirst As Single, uLast As Single, cycles As UInteger) As Single`

### ZetaFromHalfPower

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

In Visual Basic:

- `Dynamics.ZetaFromHalfPower(f1 As Double, f2 As Double) As Double`
- `Dynamics.ZetaFromHalfPower(f1 As Single, f2 As Single) As Single`

### CqcCorrelation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

In Visual Basic:

- `Dynamics.CqcCorrelation(beta As Double, zeta As Double) As Double`
- `Dynamics.CqcCorrelation(beta As Single, zeta As Single) As Single`

### SdofPeriod

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

In Visual Basic:

- `Dynamics.SdofPeriod(sys As Sdof) As Double`
- `Dynamics.SdofPeriod(sys As SdofF32) As Single`

### SdofDampedOmega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

In Visual Basic:

- `Dynamics.SdofDampedOmega(sys As Sdof) As Double`
- `Dynamics.SdofDampedOmega(sys As SdofF32) As Single`

### FreeResponse

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

In Visual Basic:

- `Dynamics.FreeResponse(sys As Sdof, u0 As Double, v0 As Double, t As Double) As Double()`
- `Dynamics.FreeResponse(sys As SdofF32, u0 As Single, v0 As Single, t As Single) As Single()`

### StepResponse

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

In Visual Basic:

- `Dynamics.StepResponse(sys As Sdof, t As Double) As Double()`
- `Dynamics.StepResponse(sys As SdofF32, t As Single) As Single()`

### RectangularPulseResponse

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

In Visual Basic:

- `Dynamics.RectangularPulseResponse(sys As Sdof, td As Double, t As Double) As Double()`
- `Dynamics.RectangularPulseResponse(sys As SdofF32, td As Single, t As Single) As Single()`

### RampStepResponse

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

In Visual Basic:

- `Dynamics.RampStepResponse(sys As Sdof, tr As Double, t As Double) As Double()`
- `Dynamics.RampStepResponse(sys As SdofF32, tr As Single, t As Single) As Single()`

### RayleighDampingMatrix

**In plain words:** m,k,c have n n values.

In Visual Basic:

- `Dynamics.RayleighDampingMatrix(a0 As Double, a1 As Double, m As Double(), k As Double(), n As Integer) As Double()`
- `Dynamics.RayleighDampingMatrix(a0 As Single, a1 As Single, m As Single(), k As Single(), n As Integer) As Single()`

### ModalDampingMatrix

**In plain words:** m,phi,work,c have n n values; omega2,zeta have n.

In Visual Basic:

- `Dynamics.ModalDampingMatrix(m As Double(), phi As Double(), omega2 As Double(), zeta As Double(), n As Integer) As Double()`
- `Dynamics.ModalDampingMatrix(m As Single(), phi As Single(), omega2 As Single(), zeta As Single(), n As Integer) As Single()`

### ModalDampingRatios

**In plain words:** c,phi have n n values; omega2,zeta have n.

In Visual Basic:

- `Dynamics.ModalDampingRatios(c As Double(), phi As Double(), omega2 As Double(), n As Integer) As Double()`
- `Dynamics.ModalDampingRatios(c As Single(), phi As Single(), omega2 As Single(), n As Integer) As Single()`

### NewmarkBilinear

**In plain words:** p has samples values; out has samples rows [u,v,a,plastic displacement].

In Visual Basic:

- `Dynamics.NewmarkBilinear(sys As Sdof, yieldForce As Double, hardening As Double, dt As Double, p As Double()) As Double()`
- `Dynamics.NewmarkBilinear(sys As SdofF32, yieldForce As Single, hardening As Single, dt As Single, p As Single()) As Single()`

### NewmarkMdof

**In plain words:** m,c,k have n n values; u0,v0 have n; p has p_len values (sample-major); out has 3 p_len values; work has newmark_mdof_work_len(n). Work may change on error.

In Visual Basic:

- `Dynamics.NewmarkMdof(m As Double(), c As Double(), k As Double(), n As Integer, dt As Double, p As Double(), u0 As Double(), v0 As Double()) As Double()`
- `Dynamics.NewmarkMdof(m As Single(), c As Single(), k As Single(), n As Integer, dt As Single, p As Single(), u0 As Single(), v0 As Single()) As Single()`

### EnergyHistory

**In plain words:** ag has samples values; out has samples rows [kinetic,strain,damping,input].

In Visual Basic:

- `Dynamics.EnergyHistory(sys As Sdof, dt As Double, ag As Double()) As Double()`
- `Dynamics.EnergyHistory(sys As SdofF32, dt As Single, ag As Single()) As Single()`

### InputEnergySpectrum

**In plain words:** ag has samples values; periods has periods_len values; out has periods_len pairs. Earlier rows may change on error.

In Visual Basic:

- `Dynamics.InputEnergySpectrum(ag As Double(), dt As Double, zeta As Double, periods As Double()) As Double()`
- `Dynamics.InputEnergySpectrum(ag As Single(), dt As Single, zeta As Single, periods As Single()) As Single()`

### ModalTimeHistory

**In plain words:** omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.

In Visual Basic:

- `Dynamics.ModalTimeHistory(omega2 As Double(), phi As Double(), n As Integer, gamma As Double(), zeta As Double, ag As Double(), dt As Double, dof As Integer) As Double()`
- `Dynamics.ModalTimeHistory(omega2 As Single(), phi As Single(), n As Integer, gamma As Single(), zeta As Single, ag As Single(), dt As Single, dof As Integer) As Single()`

### ModalForceFrf

**In plain words:** omega2,force have n values; phi has n n; out has n [real,imaginary] pairs.

In Visual Basic:

- `Dynamics.ModalForceFrf(omega2 As Double(), phi As Double(), n As Integer, zeta As Double, force As Double(), w As Double) As Double()`
- `Dynamics.ModalForceFrf(omega2 As Single(), phi As Single(), n As Integer, zeta As Single, force As Single(), w As Single) As Single()`

### ModalGroundFrf

**In plain words:** omega2,gamma have n values; phi has n n; out has n [real,imaginary] pairs.

In Visual Basic:

- `Dynamics.ModalGroundFrf(omega2 As Double(), phi As Double(), n As Integer, gamma As Double(), zeta As Double, w As Double) As Double()`
- `Dynamics.ModalGroundFrf(omega2 As Single(), phi As Single(), n As Integer, gamma As Single(), zeta As Single, w As Single) As Single()`

### ResponseSpectrumTotal

**In plain words:** ag has samples values; periods has periods_len values; work has samples triples; out has periods_len [SD,total acceleration] pairs. Work and earlier rows may change on error.

In Visual Basic:

- `Dynamics.ResponseSpectrumTotal(ag As Double(), dt As Double, zeta As Double, periods As Double()) As Double()`
- `Dynamics.ResponseSpectrumTotal(ag As Single(), dt As Single, zeta As Single, periods As Single()) As Single()`

### DuctilityDemand

**In plain words:** ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.

In Visual Basic:

- `Dynamics.DuctilityDemand(sys As Sdof, yieldForce As Double, hardening As Double, dt As Double, ag As Double()) As Double`
- `Dynamics.DuctilityDemand(sys As SdofF32, yieldForce As Single, hardening As Single, dt As Single, ag As Single()) As Single`

### YieldStrengthForDuctility

**In plain words:** ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.

In Visual Basic:

- `Dynamics.YieldStrengthForDuctility(sys As Sdof, mu As Double, hardening As Double, dt As Double, ag As Double()) As Double`
- `Dynamics.YieldStrengthForDuctility(sys As SdofF32, mu As Single, hardening As Single, dt As Single, ag As Single()) As Single`

### ConstantDuctilitySpectrum

**In plain words:** ag has samples values; periods has periods_len; work has samples quadruples; out has periods_len [yield force,SD,ductility] triples. Work and earlier rows may change on error.

In Visual Basic:

- `Dynamics.ConstantDuctilitySpectrum(ag As Double(), dt As Double, zeta As Double, mu As Double, hardening As Double, periods As Double()) As Double()`
- `Dynamics.ConstantDuctilitySpectrum(ag As Single(), dt As Single, zeta As Single, mu As Single, hardening As Single, periods As Single()) As Single()`

### HalfSinePulseResponse

**In plain words:** Returns half_sine_pulse_response [u,v].

In Visual Basic:

- `Dynamics.HalfSinePulseResponse(sys As Sdof, td As Double, t As Double) As Double()`
- `Dynamics.HalfSinePulseResponse(sys As SdofF32, td As Single, t As Single) As Single()`

### TriangularPulseResponse

**In plain words:** Returns triangular_pulse_response [u,v].

In Visual Basic:

- `Dynamics.TriangularPulseResponse(sys As Sdof, td As Double, t As Double) As Double()`
- `Dynamics.TriangularPulseResponse(sys As SdofF32, td As Single, t As Single) As Single()`

### ModesWorkLen

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

In Visual Basic:

- `Dynamics.ModesWorkLen(n As Integer) As Long`

### NewmarkMdofWorkLen

**In plain words:** Returns the number of work values that the multi-degree Newmark method needs.

In Visual Basic:

- `Dynamics.NewmarkMdofWorkLen(n As Integer) As Long`

### Version

**In plain words:** Returns the version text of the C library.

In Visual Basic:

- `Dynamics.Version() As String`

## Release notes
No release yet.

## Help
If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

## Technical notes
The tests are a plain program in `vb/tests`. It calls one function of each form from Visual Basic, compares it with the reference tables that the C# tests replay, and checks that each function of this page exists in the assembly. `bash vb/gate.sh` builds the example and the tests, runs the code block of this page and compares its output.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
