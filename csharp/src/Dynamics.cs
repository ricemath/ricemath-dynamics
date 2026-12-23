namespace RiceMath.Dynamics;

using System.Runtime.InteropServices;

public static unsafe partial class Dynamics
{
    private static readonly double[] DummyD = new double[1];
    private static readonly float[] DummyF = new float[1];

    static Dynamics()
    {
        NativeLoader.Install();
    }

    /// <summary>Returns the number of work values that <c>Modes</c> needs: 3 times n times n.</summary>
    /// <param name="n">The number of masses.</param>
    /// <returns>The length of the work list.</returns>
    public static long ModesWorkLen(int n)
    {
        Square(n);
        return unchecked((long)Native.rm_dynamics_modes_work_len((nuint)n));
    }

    /// <summary>Returns the number of work values that <c>NewmarkMdof</c> needs.</summary>
    /// <param name="n">The number of masses.</param>
    /// <returns>The length of the work list.</returns>
    public static long NewmarkMdofWorkLen(int n)
    {
        Square(n);
        return unchecked((long)Native.rm_dynamics_newmark_mdof_work_len((nuint)n));
    }

    /// <summary>Returns the version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version() =>
        Marshal.PtrToStringUTF8((IntPtr)Native.rm_dynamics_version()) ?? string.Empty;

    private static ReadOnlySpan<double> Pin(ReadOnlySpan<double> s) => s.IsEmpty ? DummyD : s;

    private static ReadOnlySpan<float> Pin(ReadOnlySpan<float> s) => s.IsEmpty ? DummyF : s;

    private static long Square(int n)
    {
        if (n < 0)
        {
            throw Argument("n", "n must not be negative");
        }

        return (long)n * n;
    }

    private static void Length(string name, int actual, long expected)
    {
        if (actual != expected)
        {
            throw Argument(name, name + " has " + actual + " values, and " + expected + " are needed");
        }
    }

    private static long WorkMdof(int n) => NewmarkMdofWorkLen(n);

    private static T[] Buffer<T>(long length)
    {
        if (length < 0 || length > Array.MaxLength)
        {
            throw Argument("size", "the size of the result is too large");
        }

        return new T[Math.Max(1L, length)];
    }

    private static T[] Fit<T>(T[] array, long length) => array.Length == length ? array : array[..(int)length];

    private static DynamicsException Argument(string field, string reason) =>
        new(ErrorKind.InvalidArgument, field, -1, reason);
}
