namespace RiceMath.Dynamics;

using System.Globalization;
using System.Text;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; finite and not negative. 0 is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    private readonly double stdDev = Check(StdDev);

    /// <summary>Gets the standard deviation; finite and not negative. For a temperature it is a difference.</summary>
    public double StdDev
    {
        get => this.stdDev;
        init => this.stdDev = Check(value);
    }

    /// <summary>Makes an exact input (standard deviation 0).</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    private static double Check(double s) =>
        s >= 0 && !double.IsInfinity(s)
            ? s
            : throw new DynamicsException(
                ErrorKind.BadStdDev, "std_dev", -1, "std_dev must be finite and not negative, found " + s.ToString(CultureInfo.InvariantCulture));
}

/// <summary>A one degree of freedom system with measured parameters.</summary>
/// <param name="Omega">The natural angular frequency.</param>
/// <param name="Zeta">The damping ratio.</param>
public readonly record struct MeasuredSdof(Measured Omega, Measured Zeta)
{
    /// <summary>Makes a system whose parameters are exact.</summary>
    /// <param name="sys">The plain system.</param>
    /// <returns>The measured system with standard deviations 0.</returns>
    public static MeasuredSdof Exact(Sdof sys) => new(Measured.Exact(sys.Omega), Measured.Exact(sys.Zeta));
}

/// <summary>
/// One output of an uncertain call: value, standard deviation and gradient (the partial derivatives with
/// respect to each input, in the order of the inputs). The value has the same bits as the plain result.
/// An output can be unavailable: reading Value, StdDev or Gradient then throws the exception of the library.
/// </summary>
public sealed class Uncertain
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string? reason;

    internal Uncertain(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>Gets the texts "near_limit: input" of the warnings; empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that tells if Value, StdDev and Gradient can be read.</summary>
    public bool IsAvailable => this.reason == null;

    /// <summary>Gets the reason when the output is unavailable, otherwise null.</summary>
    public string? UnavailableReason => this.reason;

    /// <summary>Gets the value. It throws when the output is unavailable.</summary>
    public double Value => this.Need(this.value);

    /// <summary>Gets the standard deviation. It throws when the output is unavailable.</summary>
    public double StdDev => this.Need(this.stdDev);

    /// <summary>Gets a copy of the gradient. It throws when the output is unavailable.</summary>
    public double[] Gradient => this.Need(this.gradient)[..];

    /// <summary>Shows "value +/- std_dev" and the warnings, or the reason.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (this.reason != null)
        {
            return "unavailable: " + this.reason;
        }

        var s = new StringBuilder();
        s.Append(this.value.ToString("R", CultureInfo.InvariantCulture)).Append(" +/- ")
            .Append(this.stdDev.ToString("R", CultureInfo.InvariantCulture));
        foreach (string w in this.Warnings)
        {
            s.Append(" (warning: ").Append(w).Append(')');
        }

        return s.ToString();
    }

    private T Need<T>(T x) =>
        this.reason == null ? x : throw new DynamicsException(ErrorKind.Unavailable, string.Empty, -1, this.reason);
}
