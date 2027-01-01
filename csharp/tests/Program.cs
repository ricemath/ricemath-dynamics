using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Dynamics;

namespace RiceMath.Dynamics.Tests;

internal static class Program
{
    private static readonly string[] NoMethod = { "rm_dynamics_error_kind", "rm_dynamics_error_kind_name",
        "rm_dynamics_rayleigh_ratio_batch",
        "rm_dynamics_rayleigh_ratio_batch_f32",
        "rm_dynamics_rayleigh_ratio_batch_ratio",
        "rm_dynamics_rayleigh_ratio_batch_i64",
        "rm_dynamics_cqc_correlation_batch",
        "rm_dynamics_cqc_correlation_batch_f32",
        "rm_dynamics_cqc_correlation_batch_ratio",
        "rm_dynamics_cqc_correlation_batch_i64",
        "rm_dynamics_error_detail" };

    private static int failures;

    private static int Main()
    {
        Run("coverage", Coverage);
        Run("replay", Replay);
        Run("errors", Errors);
        Run("uncertain", UncertainTests.All);
        Run("threads", Threads);
        Run("loader", Loader);
        Run("readme example", ReadmeExample);
        Console.WriteLine(failures == 0 ? "ALL OK" : failures + " test(s) failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok " + name);
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine("FAIL " + name + ": " + e);
        }
    }

    private static void That(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Root()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_dynamics.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage()
    {
        string root = Root();
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_dynamics.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"(?m)^[a-z0-9_ *]*?\b(rm_dynamics_[a-z0-9_]+)\(.*\);$")
            .Select(m => m.Groups[1].Value).Distinct().ToList();
        That(names.Count > 80, "header functions found: " + names.Count);
        MethodInfo[] methods = typeof(Dynamics).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly);
        foreach (string name in names)
        {
            if (NoMethod.Contains(name))
            {
                That(readme.Contains(name, StringComparison.Ordinal), name + " has no method and no reason in csharp/README.md");
                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string cs = Pascal(name["rm_dynamics_".Length..^(f32 ? 4 : 0)]);
            bool found = methods.Any(m => m.Name == cs && (!IsNarrow(m) == !f32 || IsNeutral(m)));
            That(found, name + ": no C# method " + cs + (f32 ? " (float form)" : string.Empty));
        }
    }

    private static bool IsNarrow(MethodInfo m) =>
        m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType == typeof(SdofF32)
            || p.ParameterType == typeof(ReadOnlySpan<float>));

    private static bool IsNeutral(MethodInfo m) =>
        m.GetParameters().All(p => p.ParameterType == typeof(int));

    private static double Parse(string s) => s switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static double Num(string s) => s == "-" ? double.NaN : Parse(s);

    private static double[] Nums(string s) =>
        s is "-" or "" ? Array.Empty<double>() : s.Split(',').Select(Parse).ToArray();

    private static float[] F(double[] x) => x.Select(v => (float)v).ToArray();

    private static double[] D(float[] x) => x.Select(v => (double)v).ToArray();

    private static double[] Slice(double[] a, int from, int len) => a[from..(from + len)];

    private static double[] Pair(Sdof s) => new[] { s.Omega, s.Zeta, Dynamics.SdofPeriod(s), Dynamics.SdofDampedOmega(s) };

    private static double[] Pair(SdofF32 s) => new double[] { s.Omega, s.Zeta, Dynamics.SdofPeriod(s), Dynamics.SdofDampedOmega(s) };

    private static double[] Call(string fn, string method, double[] a, double[] rec, bool wide)
    {
        Sdof sys = a.Length > 1 ? new Sdof(a[0], a[1]) : default;
        SdofF32 sysF = a.Length > 1 ? new SdofF32((float)a[0], (float)a[1]) : default;
        switch (fn)
        {
            case "sdof":
                if (method == "mks")
                {
                    return wide ? Pair(Dynamics.SdofFromMassStiffness(a[0], a[1], a[2]))
                        : Pair(Dynamics.SdofFromMassStiffness((float)a[0], (float)a[1], (float)a[2]));
                }

                return wide ? Pair(Dynamics.SdofFromPeriod(a[0], a[1])) : Pair(Dynamics.SdofFromPeriod((float)a[0], (float)a[1]));
            case "free_response":
                return wide ? Dynamics.FreeResponse(sys, a[2], a[3], a[4])
                    : D(Dynamics.FreeResponse(sysF, (float)a[2], (float)a[3], (float)a[4]));
            case "harmonic_response":
                return wide ? Dynamics.HarmonicResponse(a[0], a[1]) : D(Dynamics.HarmonicResponse((float)a[0], (float)a[1]));
            case "resonance_peak":
                return wide ? Dynamics.ResonancePeak(a[0]) : D(Dynamics.ResonancePeak((float)a[0]));
            case "step_response":
                return wide ? Dynamics.StepResponse(sys, a[2]) : D(Dynamics.StepResponse(sysF, (float)a[2]));
            case "rectangular_pulse_response":
                return wide ? Dynamics.RectangularPulseResponse(sys, a[2], a[3])
                    : D(Dynamics.RectangularPulseResponse(sysF, (float)a[2], (float)a[3]));
            case "ramp_step_response":
                return wide ? Dynamics.RampStepResponse(sys, a[2], a[3])
                    : D(Dynamics.RampStepResponse(sysF, (float)a[2], (float)a[3]));
            case "newmark":
                {
                    double[] p = rec[..(int)a[7]];
                    return wide ? Dynamics.Newmark(sys, a[2], a[3], a[4], p, new[] { a[5], a[6] })
                        : D(Dynamics.Newmark(sysF, (float)a[2], (float)a[3], (float)a[4], F(p), new[] { (float)a[5], (float)a[6] }));
                }

            case "central_difference":
            case "piecewise_exact":
                {
                    double[] p = rec[..(int)a[5]];
                    double[] init = { a[3], a[4] };
                    bool c = fn == "central_difference";
                    if (wide)
                    {
                        return c ? Dynamics.CentralDifference(sys, a[2], p, init) : Dynamics.PiecewiseExact(sys, a[2], p, init);
                    }

                    return D(c ? Dynamics.CentralDifference(sysF, (float)a[2], F(p), F(init))
                        : Dynamics.PiecewiseExact(sysF, (float)a[2], F(p), F(init)));
                }

            case "piecewise_peak":
                {
                    double[] p = rec[..(int)a[3]];
                    return new[] { wide ? Dynamics.PiecewisePeak(sys, a[2], p) : Dynamics.PiecewisePeak(sysF, (float)a[2], F(p)) };
                }

            case "response_spectrum":
                {
                    double[] ag = rec[..(int)a[2]];
                    return wide ? Dynamics.ResponseSpectrum(ag, a[0], a[1], new[] { a[3] })
                        : D(Dynamics.ResponseSpectrum(F(ag), (float)a[0], (float)a[1], new[] { (float)a[3] }));
                }

            case "rayleigh_coefficients":
                return wide ? Dynamics.RayleighCoefficients(a[0], a[1], a[2], a[3])
                    : D(Dynamics.RayleighCoefficients((float)a[0], (float)a[1], (float)a[2], (float)a[3]));
            case "rayleigh_ratio":
                return new[] { wide ? Dynamics.RayleighRatio(a[0], a[1], a[2]) : Dynamics.RayleighRatio((float)a[0], (float)a[1], (float)a[2]) };
            case "zeta_from_decay":
                return new[] { wide ? Dynamics.ZetaFromDecay(a[0], a[1], (uint)a[2]) : Dynamics.ZetaFromDecay((float)a[0], (float)a[1], (uint)a[2]) };
            case "zeta_from_half_power":
                return new[] { wide ? Dynamics.ZetaFromHalfPower(a[0], a[1]) : Dynamics.ZetaFromHalfPower((float)a[0], (float)a[1]) };
            case "modes":
                {
                    int n = (int)a[0];
                    double[] k = Slice(a, 1, n * n);
                    double[] m = Slice(a, 1 + (n * n), n * n);
                    if (wide)
                    {
                        Modes r = Dynamics.Modes(k, m, n);
                        return r.Omega2.Concat(r.Phi).ToArray();
                    }

                    ModesF32 rf = Dynamics.Modes(F(k), F(m), n);
                    return D(rf.Omega2).Concat(D(rf.Phi)).ToArray();
                }

            case "participation":
                {
                    int n = (int)a[0];
                    double[] m = Slice(a, 1, n * n);
                    double[] phi = Slice(a, 1 + (n * n), n);
                    double[] iota = Slice(a, 1 + (n * n) + n, n);
                    return wide ? Dynamics.Participation(m, n, phi, iota) : D(Dynamics.Participation(F(m), n, F(phi), F(iota)));
                }

            case "srss":
                return new[] { wide ? Dynamics.Srss(a) : Dynamics.Srss(F(a)) };
            case "cqc_correlation":
                return new[] { wide ? Dynamics.CqcCorrelation(a[0], a[1]) : Dynamics.CqcCorrelation((float)a[0], (float)a[1]) };
            case "cqc":
                {
                    int nr = (int)a[1];
                    double[] r = Slice(a, 2, nr);
                    double[] w = Slice(a, 2 + nr, a.Length - 2 - nr);
                    return new[] { wide ? Dynamics.Cqc(r, w, a[0]) : Dynamics.Cqc(F(r), F(w), (float)a[0]) };
                }

            default:
                throw new InvalidOperationException("no C# call for " + fn);
        }
    }

    private static ErrorKind? Kind(string s) => s switch
    {
        "InvalidInput" => ErrorKind.InvalidInput,
        "Unstable" => ErrorKind.Unstable,
        "NotPositiveDefinite" => ErrorKind.NotPositiveDefinite,
        "NotConverged" => ErrorKind.NotConverged,
        _ => null,
    };

    private static int ReplayFile(string dir, string file, bool wide, Dictionary<string, double[]> records)
    {
        double eps = wide ? Math.BitIncrement(1.0) - 1.0 : MathF.BitIncrement(1.0f) - 1.0f;
        int rows = 0;
        int errors = 0;
        var bad = new System.Text.StringBuilder();
        foreach (string line in File.ReadLines(Path.Combine(dir, file)))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            if (c[2].StartsWith("short_", StringComparison.Ordinal))
            {
                continue; // C# sizes its own output buffers, so a short buffer cannot happen
            }

            string at = c[0] + " " + c[1] + " " + c[2] + " index=" + c[5];
            double[] rec = c[4] == "-" ? Array.Empty<double>() : records[c[4]];
            rows++;
            double[]? y = null;
            DynamicsException? caught = null;
            try
            {
                y = Call(c[0], c[1], Nums(c[3]), rec, wide);
            }
            catch (DynamicsException e)
            {
                caught = e;
            }

            if (c[6] != "-")
            {
                errors++;
                string[] want = c[6].Split(':');
                bool ok = caught != null && caught.Kind == Kind(want[0]) && (want.Length < 2 || caught.Field == want[1]);
                if (!ok)
                {
                    bad.Append(at).Append(": want ").Append(c[6]).Append(" got ").Append(caught?.Message ?? "no error").Append('\n');
                }

                continue;
            }

            int index = int.Parse(c[5], CultureInfo.InvariantCulture);
            if (caught != null || y == null || index >= y.Length)
            {
                bad.Append(at).Append(": ").Append(caught?.Message ?? "short result").Append('\n');
                continue;
            }

            double o = Num(c[7]);
            double bound = Num(c[9]) * eps * Num(c[8]);
            if (!(Math.Abs(y[index] - o) <= bound))
            {
                bad.Append(at).Append(": got ").Append(y[index]).Append(" oracle ").Append(o).Append('\n');
            }
            else if (c[10] != "-")
            {
                double x = Num(c[10]);
                if (!(Math.Abs(y[index] - x) <= bound + Math.Abs(x - o)))
                {
                    bad.Append(at).Append(": got ").Append(y[index]).Append(" x ").Append(x).Append('\n');
                }
            }
        }

        That(bad.Length == 0, file + " failed rows:\n" + bad);
        That(rows > 1000 && errors > 20, file + ": too few rows " + rows);
        Console.WriteLine(file + ": " + rows + " rows replayed (" + errors + " error rows)");
        return rows;
    }

    private static void Replay()
    {
        string dir = Path.Combine(Root(), "tests", "fixtures");
        var records = new Dictionary<string, double[]>();
        foreach (string line in File.ReadLines(Path.Combine(dir, "records.tsv")))
        {
            string[] c = line.Split('\t');
            if (!line.StartsWith('#') && c.Length == 2 && c[0] != "record")
            {
                records[c[0]] = Nums(c[1]);
            }
        }

        ReplayFile(dir, "cases.tsv", true, records);
        ReplayFile(dir, "cases_f32.tsv", false, records);
    }

    private static void Errors()
    {
        DynamicsException e = Assert<DynamicsException>(() => Dynamics.SdofNew(-1.0, 0.1));
        That(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
        That(e.Field.Length > 0, "field is empty");
        That(e.Message.Contains(e.Kind.ToString(), StringComparison.Ordinal), "message " + e.Message);
        DynamicsException g = Assert<DynamicsException>(() => Dynamics.SdofNew(1.0f, -3f));
        That(g.Kind == ErrorKind.InvalidInput, "kind f32 " + g.Kind);
        DynamicsException s = Assert<DynamicsException>(() => Dynamics.Modes(new double[3], new double[4], 2));
        That(s.Kind == ErrorKind.InvalidArgument, "size error kind " + s.Kind);
        That(Dynamics.Version().Length > 0, "version");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(T).Name + " was thrown");
    }

    private static void Threads()
    {
        double[] p = Enumerable.Range(0, 200).Select(i => Math.Sin(i * 0.1)).ToArray();
        Sdof sys = Dynamics.SdofFromPeriod(0.5, 0.05);
        double[] expect = Dynamics.Newmark(sys, 0.5, 0.25, 0.01, p, new[] { 0.0, 0.0 });
        var errs = new System.Collections.Concurrent.ConcurrentQueue<string>();
        var threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            threads[t] = new Thread(() =>
            {
                for (int i = 0; i < 200; i++)
                {
                    double[] r = Dynamics.Newmark(sys, 0.5, 0.25, 0.01, p, new[] { 0.0, 0.0 });
                    if (!r.AsSpan().SequenceEqual(expect))
                    {
                        errs.Enqueue("result differs");
                        return;
                    }

                    try
                    {
                        Dynamics.SdofNew(-1.0, 0.1);
                        errs.Enqueue("no error");
                        return;
                    }
                    catch (DynamicsException e) when (e.Kind == ErrorKind.InvalidInput)
                    {
                    }
                }
            });
            threads[t].Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        That(errs.IsEmpty, string.Join("; ", errs));
    }

    private static void Loader()
    {
        string m = NativeLoader.UnavailableMessage();
        That(m.Contains(NativeLoader.EnvironmentVariable, StringComparison.Ordinal), "message names no variable");
        That(m.Contains(NativeLoader.ExpectedFileName, StringComparison.Ordinal), "message names no file");
    }

    private static void ReadmeExample()
    {
        var o = new System.Text.StringBuilder();
        Sdof tank = Dynamics.SdofFromPeriod(0.5, 0.05);
        double[] state = Dynamics.FreeResponse(tank, 1.0, 0.0, 0.25);
        o.Append(CultureInfo.InvariantCulture, $"omega = {tank.Omega:F4}\n");
        o.Append(CultureInfo.InvariantCulture, $"u = {state[0]:F4}, v = {state[1]:F4}, a = {state[2]:F4}\n");
        try
        {
            Dynamics.SdofFromPeriod(-1.0, 0.05);
        }
        catch (DynamicsException e)
        {
            o.Append($"kind = {e.Kind}, field = {e.Field}\n");
        }

        string readme = File.ReadAllText(Path.Combine(Root(), "csharp", "README.md"));
        Match m = Regex.Match(readme, "This is what it prints:\\n\\n```text\\n(.*?)```", RegexOptions.Singleline);
        That(m.Success, "no output block in csharp/README.md");
        That(m.Groups[1].Value == o.ToString(), "README output differs: " + o);

        var u = new System.Text.StringBuilder();
        double plain = Dynamics.RayleighRatio(0.5, 0.002, 10.0);
        Uncertain measured = Dynamics.RayleighRatio(new Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0));
        u.Append(CultureInfo.InvariantCulture, $"plain = {plain:F4}\n");
        u.Append(CultureInfo.InvariantCulture, $"measured = {measured.Value:F4} +/- {measured.StdDev:F4}\n");
        Uncertain near = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), new Measured(1.0, 0.6));
        u.Append(CultureInfo.InvariantCulture, $"warning = {near.Warnings[0]}\n");
        Match mu = Regex.Match(readme, "This is what the uncertain call prints:\\n\\n```text\\n(.*?)```", RegexOptions.Singleline);
        That(mu.Success, "no uncertain output block in csharp/README.md");
        That(mu.Groups[1].Value == u.ToString(), "README uncertain output differs: " + u);
    }
}
