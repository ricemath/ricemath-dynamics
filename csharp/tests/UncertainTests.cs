using System.Globalization;
using RiceMath.Dynamics;

namespace RiceMath.Dynamics.Tests;

internal static class UncertainTests
{
    public static void All()
    {
        PlainCalls();
        Reference();
        Errors();
        WarningsAndCorrelation();
        ReadmeExample();
    }

    private static void That(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void ReadmeExample()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "csharp", "README.md")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        string readme = File.ReadAllText(Path.Combine(dir ?? throw new InvalidOperationException("repository root not found"), "csharp", "README.md"));
        System.Text.RegularExpressions.Match m = System.Text.RegularExpressions.Regex.Match(
            readme, "This is what the uncertain call prints:\\n\\n```text\\n(.*?)```", System.Text.RegularExpressions.RegexOptions.Singleline);
        That(m.Success, "README has no output block for the uncertain call");
        That(m.Groups[1].Value == UncertainExample.Run(), "README output differs: " + UncertainExample.Run());
    }

    private static bool Same(double a, double b) => BitConverter.DoubleToInt64Bits(a) == BitConverter.DoubleToInt64Bits(b);

    private static bool Close(double a, double b) =>
        Math.Abs(a - b) <= 1e-9 * Math.Max(Math.Max(Math.Abs(a), Math.Abs(b)), 1e-12);

    private static void PlainCalls()
    {
        // Plain calls with double and with float arguments compile without a cast: no overload is ambiguous.
        Sdof s = Dynamics.SdofNew(6.0, 0.05);
        SdofF32 f = Dynamics.SdofNew(6.0f, 0.05f);
        That(s.Omega == 6.0 && f.Omega == 6.0f, "plain SdofNew");
        double r = Dynamics.RayleighRatio(0.5, 0.002, 10.0);
        float rf = Dynamics.RayleighRatio(0.5f, 0.002f, 10.0f);
        That(rf > 0, "plain float RayleighRatio");
        Uncertain u = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), Measured.Exact(10.0));
        That(Same(u.Value, r), "value bits");
        That(u.StdDev == 0.0 && u.IsAvailable && u.Warnings.Count == 0, "exact gives 0: " + u);
        double[] h = Dynamics.HarmonicResponse(0.05, 0.5);
        Uncertain[] hu = Dynamics.HarmonicResponse(Measured.Exact(0.05), Measured.Exact(0.5));
        for (int i = 0; i < 5; i++)
        {
            That(Same(hu[i].Value, h[i]), "harmonic bits " + i);
        }

        double[] st = Dynamics.StepResponse(s, 0.3);
        Uncertain[] su = Dynamics.StepResponse(MeasuredSdof.Exact(s), Measured.Exact(0.3));
        That(Same(su[1].Value, st[1]), "step bits");
        That(Dynamics.StepResponse(f, 0.3f).Length == 2, "plain float step");
        That(Dynamics.ZetaFromDecay(1.0, 0.5, 3u) > 0 && Dynamics.ZetaFromDecay(1.0f, 0.5f, 3u) > 0, "plain decay");
    }

    private static double[] Nums(string s) => s.Split(',').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    private static Uncertain[] Propagate(string name, double[] x)
    {
        var z = new double[x.Length];
        return name switch
        {
            "rayleigh_coefficients" => Dynamics.RayleighCoefficientsPropagate(x, z, default),
            "rayleigh_ratio" => Dynamics.RayleighRatioPropagate(x, z, default),
            "zeta_from_decay_3" => Dynamics.ZetaFromDecayPropagate(x, z, default, 3),
            "zeta_from_half_power" => Dynamics.ZetaFromHalfPowerPropagate(x, z, default),
            "harmonic_response" => Dynamics.HarmonicResponsePropagate(x, z, default),
            "resonance_peak" => Dynamics.ResonancePeakPropagate(x, z, default),
            "cqc_correlation" => Dynamics.CqcCorrelationPropagate(x, z, default),
            "sdof_new" => Dynamics.SdofNewPropagate(x, z, default),
            "sdof_from_period" => Dynamics.SdofFromPeriodPropagate(x, z, default),
            "sdof_from_mass_stiffness" => Dynamics.SdofFromMassStiffnessPropagate(x, z, default),
            "sdof_period" => Dynamics.SdofPeriodPropagate(x, z, default),
            "sdof_damped_omega" => Dynamics.SdofDampedOmegaPropagate(x, z, default),
            _ => throw new InvalidOperationException("unknown function " + name),
        };
    }

    private static string FindTable()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "tests", "data", "uncertain_reference.tsv")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return Path.Combine(dir ?? throw new InvalidOperationException("repository root not found"), "tests", "data", "uncertain_reference.tsv");
    }

    private static void Reference()
    {
        int rows = 0;
        foreach (string line in File.ReadLines(FindTable()))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] c = line.Split('\t');
            double value = double.Parse(c[3], CultureInfo.InvariantCulture);
            double[] grad = Nums(c[4]);
            Uncertain u = Propagate(c[0], Nums(c[2]))[int.Parse(c[1], CultureInfo.InvariantCulture)];
            That(Close(u.Value, value), line + ": value " + u.Value);
            double[] g = u.Gradient;
            for (int i = 0; i < g.Length; i++)
            {
                bool tiny = Math.Abs(g[i]) < 1e-13 && Math.Abs(grad[i]) < 1e-13;
                That(Close(g[i], grad[i]) || tiny, line + ": gradient " + i + " " + g[i]);
            }

            rows++;
        }

        That(rows > 40, "rows " + rows);
    }

    private static DynamicsException Expect(Action call)
    {
        try
        {
            call();
        }
        catch (DynamicsException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Errors()
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            DynamicsException e = Expect(() => _ = new Measured(1.0, bad));
            That(e.Kind == ErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "std_dev: " + e);
        }

        double[] v = { 0.5, 0.002, 10 };
        DynamicsException a = Expect(() => Dynamics.RayleighRatioPropagate(v, new double[] { 0, -1, 0 }, default));
        That(a.Kind == ErrorKind.BadStdDev, "array std_dev: " + a);
        double[] asym = { 1, 0.5, 0, 0.4, 1, 0, 0, 0, 1 };
        a = Expect(() => Dynamics.RayleighRatioPropagate(v, new double[] { 0.1, 0.1, 0.1 }, asym));
        That(a.Kind == ErrorKind.BadCorrelation, "correlation: " + a);
        a = Expect(() => Dynamics.RayleighRatioPropagate(v, new double[] { 0.1, 0.1 }, default));
        That(a.Kind == ErrorKind.InvalidArgument && a.Field == "std_dev", "length: " + a);
        a = Expect(() => Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), Measured.Exact(-1.0)));
        That(a.Kind == ErrorKind.InvalidInput && a.Field == "omega", "plain error names the input: " + a);
    }

    private static void WarningsAndCorrelation()
    {
        Uncertain near = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), new Measured(1.0, 0.6));
        That(near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: omega", "near_limit: " + near);
        That(near.ToString().Contains("near_limit: omega", StringComparison.Ordinal) && near.IsAvailable, "ToString: " + near);
        Uncertain far = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), new Measured(1.0, 0.4));
        That(far.Warnings.Count == 0, "no warning: " + far);
        double[] v = { 0.5, 0.002, 10 };
        double[] s = { 0.01, 0.0001, 0.2 };
        double[] g = Dynamics.RayleighRatioPropagate(v, new double[3], default)[0].Gradient;
        double sum = 0;
        for (int i = 0; i < 3; i++)
        {
            sum += g[i] * s[i] * g[i] * s[i];
        }

        double indep = Dynamics.RayleighRatioPropagate(v, s, default)[0].StdDev;
        That(Close(indep, Math.Sqrt(sum)), "independent " + indep);
        double[] r = { 1, 0.6, 0, 0.6, 1, 0, 0, 0, 1 };
        double linked = Dynamics.RayleighRatioPropagate(v, s, r)[0].StdDev;
        That(Close(linked, Math.Sqrt(sum + (2 * 0.6 * g[0] * g[1] * s[0] * s[1]))), "linked " + linked);
    }
}

internal static class UncertainExample
{
    public static string Run()
    {
        var o = new System.Text.StringBuilder();
        double plain = Dynamics.RayleighRatio(0.5, 0.002, 10.0);
        Uncertain measured = Dynamics.RayleighRatio(new Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0));
        o.Append(CultureInfo.InvariantCulture, $"plain = {plain:F4}\n");
        o.Append(CultureInfo.InvariantCulture, $"measured = {measured.Value:F4} +/- {measured.StdDev:F4}\n");
        Uncertain near = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), new Measured(1.0, 0.6));
        o.Append(CultureInfo.InvariantCulture, $"warning = {near.Warnings[0]}\n");
        return o.ToString();
    }
}
