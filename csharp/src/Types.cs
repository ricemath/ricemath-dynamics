namespace RiceMath.Dynamics;

using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

/// <summary>A one degree of freedom system, in double precision.</summary>
/// <param name="Omega">The natural angular frequency, in radians per time unit.</param>
/// <param name="Zeta">The damping ratio, no unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Sdof(double Omega, double Zeta);

/// <summary>A one degree of freedom system, in single precision.</summary>
/// <param name="Omega">The natural angular frequency, in radians per time unit.</param>
/// <param name="Zeta">The damping ratio, no unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SdofF32(float Omega, float Zeta);

/// <summary>The result of <c>Modes</c>, in double precision.</summary>
/// <param name="Omega2">The squared angular frequencies, rising.</param>
/// <param name="Phi">The mode shapes, n by n values, mode-major.</param>
public readonly record struct Modes(double[] Omega2, double[] Phi);

/// <summary>The result of <c>Modes</c>, in single precision.</summary>
/// <param name="Omega2">The squared angular frequencies, rising.</param>
/// <param name="Phi">The mode shapes, n by n values, mode-major.</param>
public readonly record struct ModesF32(float[] Omega2, float[] Phi);

/// <summary>The kind of an error.</summary>
public enum ErrorKind
{
    /// <summary>An input is not allowed.</summary>
    InvalidInput = 1,

    /// <summary>The method is not stable for these inputs.</summary>
    Unstable = 2,

    /// <summary>A matrix is not positive definite.</summary>
    NotPositiveDefinite = 3,

    /// <summary>An iteration did not converge.</summary>
    NotConverged = 4,

    /// <summary>The library got a null pointer.</summary>
    NullPointer = 5,

    /// <summary>The library stopped inside a call.</summary>
    Panic = 6,

    /// <summary>The library gave an error that this binding does not know.</summary>
    UnknownError = 7,

    /// <summary>An argument of the C# call has the wrong size, so the library was not called.</summary>
    InvalidArgument = 8,

    /// <summary>The library could not be loaded.</summary>
    LibraryUnavailable = 9,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 10,

    /// <summary>A correlation matrix is not symmetric, or has a value outside [-1, 1], or has a diagonal that is not 1.</summary>
    BadCorrelation = 11,

    /// <summary>An output of an uncertain call is unavailable: read it only after IsAvailable.</summary>
    Unavailable = 12,
}

[InlineArray(32)]
internal struct Field32
{
    private byte first;
}

[InlineArray(128)]
internal struct Reason128
{
    private byte first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Field32 Field;
    public Reason128 Reason;
}
