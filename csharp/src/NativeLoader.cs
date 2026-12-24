namespace RiceMath.Dynamics;

using System.Reflection;
using System.Runtime.InteropServices;

/// <summary>Finds the C library: the file of the environment variable, then the package, then the system.</summary>
public static class NativeLoader
{
    /// <summary>The name of the environment variable that gives the path of the C library.</summary>
    public const string EnvironmentVariable = "RICEMATH_DYNAMICS_LIB";

    private static readonly object Gate = new();
    private static bool installed;

    internal static IntPtr Handle { get; private set; }

    /// <summary>Gets the file name that the C library has on this system.</summary>
    public static string ExpectedFileName =>
        OperatingSystem.IsWindows() ? "ricemath_dynamics_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_dynamics_capi.dylib"
        : "libricemath_dynamics_capi.so";

    /// <summary>Gets the text of the error when no library can be loaded.</summary>
    /// <returns>A message that names the variable and the expected file.</returns>
    public static string UnavailableMessage() =>
        "The C library of ricemath-dynamics could not be loaded. Set the environment variable "
        + EnvironmentVariable + " to the full path of the file " + ExpectedFileName
        + ", or put that file in the runtimes folder of the package or in the library search path.";

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
            installed = true;
        }
    }

    private static string PortableRid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(file) && NativeLibrary.TryLoad(file, out IntPtr handle))
        {
            Handle = handle;
            return handle;
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string[] places =
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", PortableRid(), "native", ExpectedFileName),
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", ExpectedFileName),
            Path.Combine(AppContext.BaseDirectory, ExpectedFileName),
        };
        foreach (string place in places)
        {
            if (File.Exists(place) && NativeLibrary.TryLoad(place, out handle))
            {
                Handle = handle;
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(name, assembly, path, out handle))
        {
            Handle = handle;
            return handle;
        }

        throw new DynamicsException(ErrorKind.LibraryUnavailable, string.Empty, -1, UnavailableMessage());
    }
}
