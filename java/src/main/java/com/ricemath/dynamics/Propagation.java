package com.ricemath.dynamics;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** Calls of the C functions with the ending _propagate. Not public API. */
final class Propagation {
    private static final System.Logger LOG = System.getLogger("com.ricemath.dynamics");

    private Propagation() {
    }

    private static String noteText(int note) {
        try {
            MemorySegment p = (MemorySegment) Natives.handle("rm_dynamics_note_text", "p:i").invokeExact(note);
            return Natives.text(p);
        } catch (Throwable t) {
            throw Natives.rethrow(t);
        }
    }

    /**
     * Runs one C _propagate function.
     *
     * @param function name of the plain function, such as rayleigh_ratio
     * @param names names of the inputs, in order
     * @param k number of outputs
     * @param cycles the extra count argument, or -1 when the function has none
     * @param value nominal values, one for each input
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix, or null for independent inputs
     * @return the outputs, in the order of the plain result
     */
    static Uncertain[] run(String function, String[] names, int k, int cycles, double[] value, double[] stdDev,
            double[][] corr) {
        int n = names.length;
        Natives.length("value", value.length, n);
        Natives.length("std_dev", stdDev.length, n);
        for (int i = 0; i < n; i++) {
            new Measured(value[i], stdDev[i]);
        }
        double[] flat = null;
        if (corr != null) {
            Natives.length("corr", corr.length, n);
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                Natives.length("corr", corr[i].length, n);
                System.arraycopy(corr[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = Natives.in(arena, value);
            MemorySegment s = Natives.in(arena, stdDev);
            MemorySegment c = flat == null ? MemorySegment.NULL : Natives.in(arena, flat);
            MemorySegment ov = Natives.alloc(arena, Double.BYTES, k);
            MemorySegment os = Natives.alloc(arena, Double.BYTES, k);
            MemorySegment on = Natives.alloc(arena, Integer.BYTES, k);
            MemorySegment og = Natives.alloc(arena, Double.BYTES, (long) k * n);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                String name = "rm_dynamics_" + function + "_propagate";
                if (cycles >= 0) {
                    code = (int) Natives.handle(name, "i:ppppppp" + "ip").invokeExact(v, s, c, ov, os, on, og, cycles,
                            detail);
                } else {
                    code = (int) Natives.handle(name, "i:pppppppp").invokeExact(v, s, c, ov, os, on, og, detail);
                }
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            Uncertain[] out = new Uncertain[k];
            boolean warned = false;
            for (int i = 0; i < k; i++) {
                double[] grad = new double[n];
                MemorySegment.copy(og, ValueLayout.JAVA_DOUBLE, (long) i * n * Double.BYTES, grad, 0, n);
                int note = on.getAtIndex(ValueLayout.JAVA_INT, i);
                int kind = note & 0xFF;
                int input = (note >>> 8) - 1;
                String who = input >= 0 && input < n ? names[input] : "";
                List<String> warnings = new ArrayList<>();
                String reason = null;
                if (kind == 1) {
                    warnings.add("near_limit: " + who);
                    warned = true;
                } else if (kind == 2) {
                    reason = noteText(note) + (who.isEmpty() ? "" : " (input " + who + ")");
                }
                out[i] = new Uncertain(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, i),
                        os.getAtIndex(ValueLayout.JAVA_DOUBLE, i), grad, warnings, reason);
            }
            if (warned) {
                LOG.log(System.Logger.Level.WARNING, "{0}: {1}", function, java.util.Arrays.toString(out));
            }
            return out;
        }
    }

    static double[] values(Measured... m) {
        double[] r = new double[m.length];
        for (int i = 0; i < m.length; i++) {
            r[i] = java.util.Objects.requireNonNull(m[i], "input").value();
        }
        return r;
    }

    static double[] stds(Measured... m) {
        double[] r = new double[m.length];
        for (int i = 0; i < m.length; i++) {
            r[i] = m[i].stdDev();
        }
        return r;
    }

    static Measured[] withSystem(MeasuredSdof sys, Measured... rest) {
        java.util.Objects.requireNonNull(sys, "sys");
        Measured[] all = new Measured[rest.length + 2];
        all[0] = sys.omega();
        all[1] = sys.zeta();
        System.arraycopy(rest, 0, all, 2, rest.length);
        return all;
    }

    /** Overload form: all inputs measured, independent. */
    static Uncertain[] measured(String function, String[] names, int k, int cycles, Measured... in) {
        return run(function, names, k, cycles, values(in), stds(in), null);
    }
}
