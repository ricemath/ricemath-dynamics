namespace RiceMath.Dynamics;

using System.Runtime.InteropServices;

public static unsafe partial class Dynamics
{
    private static Uncertain Single(Uncertain[] all) => all[0];

    private static Uncertain[] Measure(string function, int outputs, int cycles, string[] names, params Measured[] input)
    {
        var value = new double[input.Length];
        var std = new double[input.Length];
        for (int i = 0; i < input.Length; i++)
        {
            value[i] = input[i].Value;
            std[i] = new Measured(input[i].Value, input[i].StdDev).StdDev;
        }

        return Propagate(function, outputs, cycles, names, value, std, default);
    }

    private static Uncertain[] Propagate(
        string function,
        int outputs,
        int cycles,
        string[] names,
        ReadOnlySpan<double> value,
        ReadOnlySpan<double> stdDev,
        ReadOnlySpan<double> corr)
    {
        int n = names.Length;
        Length("value", value.Length, n);
        Length("std_dev", stdDev.Length, n);
        if (!corr.IsEmpty)
        {
            Length("corr", corr.Length, (long)n * n);
        }

        foreach (double s in stdDev)
        {
            _ = new Measured(0.0, s);
        }

        _ = Native.rm_dynamics_version();
        IntPtr export = NativeLibrary.GetExport(NativeLoader.Handle, "rm_dynamics_" + function + "_propagate");
        var ov = new double[outputs];
        var os = new double[outputs];
        var on = new int[outputs];
        var og = new double[outputs * n];
        ErrorDetail detail = default;
        int code;
        fixed (double* pv = Pin(value))
        fixed (double* ps = Pin(stdDev))
        fixed (double* pc = Pin(corr))
        fixed (double* qv = ov)
        fixed (double* qs = os)
        fixed (int* qn = on)
        fixed (double* qg = og)
        {
            double* c = corr.IsEmpty ? null : pc;
            code = cycles >= 0
                ? ((delegate* unmanaged<double*, double*, double*, double*, double*, int*, double*, uint, ErrorDetail*, int>)export)(pv, ps, c, qv, qs, qn, qg, (uint)cycles, &detail)
                : ((delegate* unmanaged<double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)export)(pv, ps, c, qv, qs, qn, qg, &detail);
        }

        if (code != 0)
        {
            throw DynamicsException.FromUncertainCode(code, in detail);
        }

        var result = new Uncertain[outputs];
        for (int i = 0; i < outputs; i++)
        {
            int kind = on[i] & 0xFF;
            int input = (on[i] >> 8) - 1;
            string who = input >= 0 && input < n ? names[input] : string.Empty;
            var warnings = new List<string>();
            string? reason = null;
            if (kind == 1)
            {
                warnings.Add("near_limit: " + who);
            }
            else if (kind == 2)
            {
                reason = NoteText(on[i]) + (who.Length == 0 ? string.Empty : " (input " + who + ")");
            }

            result[i] = new Uncertain(ov[i], os[i], og[(i * n)..((i + 1) * n)], warnings, reason);
        }

        return result;
    }

    private static string NoteText(int note)
    {
        IntPtr export = NativeLibrary.GetExport(NativeLoader.Handle, "rm_dynamics_note_text");
        return Marshal.PtrToStringUTF8(((delegate* unmanaged<int, IntPtr>)export)(note)) ?? string.Empty;
    }
}
