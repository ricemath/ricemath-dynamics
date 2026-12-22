package com.ricemath.dynamics;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays the reference tables of the repository (cases.tsv and cases_f32.tsv) through the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double parse(String s) {
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    private static double num(String s) {
        return s.equals("-") ? Double.NaN : parse(s);
    }

    private static double[] nums(String s) {
        if (s.equals("-") || s.isEmpty()) {
            return new double[0];
        }
        return Arrays.stream(s.split(",")).mapToDouble(ReplayTest::parse).toArray();
    }

    private static double[] slice(double[] a, int from, int len) {
        return Arrays.copyOfRange(a, from, from + len);
    }

    private static double[] pair(Sdof s) {
        return new double[] {s.omega(), s.zeta(), Dynamics.sdofPeriod(s), Dynamics.sdofDampedOmega(s)};
    }

    private static double[] pair(SdofF32 s) {
        return new double[] {s.omega(), s.zeta(), Dynamics.sdofPeriod(s), Dynamics.sdofDampedOmega(s)};
    }

    /** Calls the Java method that the row names; the arguments follow the order of the fixture columns. */
    static double[] call(String fn, String method, double[] a, double[] rec, boolean wide) {
        double[] fa = Check.d(Check.f(a));
        Sdof sys = a.length > 1 ? new Sdof(a[0], a[1]) : null;
        SdofF32 sysF = a.length > 1 ? new SdofF32((float) a[0], (float) a[1]) : null;
        switch (fn) {
            case "sdof":
                if (method.equals("mks")) {
                    return wide ? pair(Dynamics.sdofFromMassStiffness(a[0], a[1], a[2]))
                            : pair(Dynamics.sdofFromMassStiffness((float) a[0], (float) a[1], (float) a[2]));
                }
                return wide ? pair(Dynamics.sdofFromPeriod(a[0], a[1]))
                        : pair(Dynamics.sdofFromPeriod((float) a[0], (float) a[1]));
            case "free_response":
                return wide ? Dynamics.freeResponse(sys, a[2], a[3], a[4])
                        : Check.d(Dynamics.freeResponse(sysF, (float) a[2], (float) a[3], (float) a[4]));
            case "harmonic_response":
                return wide ? Dynamics.harmonicResponse(a[0], a[1])
                        : Check.d(Dynamics.harmonicResponse((float) a[0], (float) a[1]));
            case "resonance_peak":
                return wide ? Dynamics.resonancePeak(a[0]) : Check.d(Dynamics.resonancePeak((float) a[0]));
            case "step_response":
                return wide ? Dynamics.stepResponse(sys, a[2]) : Check.d(Dynamics.stepResponse(sysF, (float) a[2]));
            case "rectangular_pulse_response":
                return wide ? Dynamics.rectangularPulseResponse(sys, a[2], a[3])
                        : Check.d(Dynamics.rectangularPulseResponse(sysF, (float) a[2], (float) a[3]));
            case "ramp_step_response":
                return wide ? Dynamics.rampStepResponse(sys, a[2], a[3])
                        : Check.d(Dynamics.rampStepResponse(sysF, (float) a[2], (float) a[3]));
            case "newmark": {
                double[] p = Arrays.copyOf(rec, (int) a[7]);
                return wide ? Dynamics.newmark(sys, a[2], a[3], a[4], p, new double[] {a[5], a[6]})
                        : Check.d(Dynamics.newmark(sysF, (float) a[2], (float) a[3], (float) a[4], Check.f(p),
                                new float[] {(float) a[5], (float) a[6]}));
            }
            case "central_difference":
            case "piecewise_exact": {
                double[] p = Arrays.copyOf(rec, (int) a[5]);
                double[] init = {a[3], a[4]};
                boolean c = fn.equals("central_difference");
                if (wide) {
                    return c ? Dynamics.centralDifference(sys, a[2], p, init) : Dynamics.piecewiseExact(sys, a[2], p, init);
                }
                float[] pf = Check.f(p);
                float[] in = Check.f(init);
                return Check.d(c ? Dynamics.centralDifference(sysF, (float) a[2], pf, in)
                        : Dynamics.piecewiseExact(sysF, (float) a[2], pf, in));
            }
            case "piecewise_peak": {
                double[] p = Arrays.copyOf(rec, (int) a[3]);
                return new double[] {wide ? Dynamics.piecewisePeak(sys, a[2], p)
                        : Dynamics.piecewisePeak(sysF, (float) a[2], Check.f(p))};
            }
            case "response_spectrum": {
                double[] ag = Arrays.copyOf(rec, (int) a[2]);
                return wide ? Dynamics.responseSpectrum(ag, a[0], a[1], new double[] {a[3]})
                        : Check.d(Dynamics.responseSpectrum(Check.f(ag), (float) a[0], (float) a[1],
                                new float[] {(float) a[3]}));
            }
            case "rayleigh_coefficients":
                return wide ? Dynamics.rayleighCoefficients(a[0], a[1], a[2], a[3])
                        : Check.d(Dynamics.rayleighCoefficients((float) a[0], (float) a[1], (float) a[2], (float) a[3]));
            case "rayleigh_ratio":
                return new double[] {wide ? Dynamics.rayleighRatio(a[0], a[1], a[2])
                        : Dynamics.rayleighRatio((float) a[0], (float) a[1], (float) a[2])};
            case "zeta_from_decay":
                return new double[] {wide ? Dynamics.zetaFromDecay(a[0], a[1], (int) a[2])
                        : Dynamics.zetaFromDecay((float) a[0], (float) a[1], (int) a[2])};
            case "zeta_from_half_power":
                return new double[] {wide ? Dynamics.zetaFromHalfPower(a[0], a[1])
                        : Dynamics.zetaFromHalfPower((float) a[0], (float) a[1])};
            case "modes": {
                int n = (int) a[0];
                double[] k = slice(a, 1, n * n);
                double[] m = slice(a, 1 + n * n, n * n);
                if (wide) {
                    Modes r = Dynamics.modes(k, m, n);
                    return Check.join(r.omega2(), r.phi());
                }
                ModesF32 r = Dynamics.modes(Check.f(k), Check.f(m), n);
                return Check.join(Check.d(r.omega2()), Check.d(r.phi()));
            }
            case "participation": {
                int n = (int) a[0];
                double[] m = slice(a, 1, n * n);
                double[] phi = slice(a, 1 + n * n, n);
                double[] iota = slice(a, 1 + n * n + n, n);
                return wide ? Dynamics.participation(m, n, phi, iota)
                        : Check.d(Dynamics.participation(Check.f(m), n, Check.f(phi), Check.f(iota)));
            }
            case "srss":
                return new double[] {wide ? Dynamics.srss(a) : Dynamics.srss(Check.f(a))};
            case "cqc_correlation":
                return new double[] {wide ? Dynamics.cqcCorrelation(a[0], a[1])
                        : Dynamics.cqcCorrelation((float) a[0], (float) a[1])};
            case "cqc": {
                int nr = (int) a[1];
                double[] r = slice(a, 2, nr);
                double[] w = slice(a, 2 + nr, a.length - 2 - nr);
                return new double[] {wide ? Dynamics.cqc(r, w, a[0])
                        : Dynamics.cqc(Check.f(r), Check.f(w), (float) a[0])};
            }
            default:
                throw new IllegalStateException("no Java call for " + fn + " " + fa.length);
        }
    }

    private static int run(Path dir, String file, boolean wide, Map<String, double[]> records) throws IOException {
        List<String> lines = Files.readAllLines(dir.resolve(file));
        double eps = wide ? Math.ulp(1.0) : Math.ulp(1.0f);
        int rows = 0;
        int errors = 0;
        int skipped = 0;
        StringBuilder failures = new StringBuilder();
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] c = line.split("\t", -1);
            String at = c[0] + " " + c[1] + " " + c[2] + " index=" + c[5];
            if (c[2].startsWith("short_")) {
                skipped++; // Java sizes its own output buffers, so a short buffer cannot happen
                continue;
            }
            double[] rec = c[4].equals("-") ? new double[0] : records.get(c[4]);
            double[] a = nums(c[3]);
            rows++;
            double[] y = null;
            DynamicsException caught = null;
            try {
                y = call(c[0], c[1], a, rec, wide);
            } catch (DynamicsException e) {
                caught = e;
            }
            if (!c[6].equals("-")) {
                errors++;
                String[] want = c[6].split(":");
                ErrorKind kind = switch (want[0]) {
                    case "InvalidInput" -> ErrorKind.INVALID_INPUT;
                    case "Unstable" -> ErrorKind.UNSTABLE;
                    case "NotPositiveDefinite" -> ErrorKind.NOT_POSITIVE_DEFINITE;
                    case "NotConverged" -> ErrorKind.NOT_CONVERGED;
                    default -> null;
                };
                boolean ok = caught != null && caught.kind() == kind
                        && (want.length < 2 || caught.field().equals(want[1]));
                if (!ok) {
                    failures.append(at).append(": want ").append(c[6]).append(" got ").append(caught).append('\n');
                }
                continue;
            }
            int index = Integer.parseInt(c[5]);
            if (caught != null || index >= y.length) {
                failures.append(at).append(": ").append(caught).append('\n');
                continue;
            }
            double o = num(c[7]);
            double scale = num(c[8]);
            double k = num(c[9]);
            double bound = k * eps * scale;
            if (!(Math.abs(y[index] - o) <= bound)) {
                failures.append(at).append(": got ").append(y[index]).append(" oracle ").append(o).append('\n');
            } else if (!c[10].equals("-")) {
                double x = num(c[10]);
                if (!(Math.abs(y[index] - x) <= bound + Math.abs(x - o))) {
                    failures.append(at).append(": got ").append(y[index]).append(" x ").append(x).append('\n');
                }
            }
        }
        Check.that(failures.length() == 0, file + " failed rows:\n" + failures);
        Check.that(rows > 1000 && errors > 20, file + ": too few rows " + rows);
        System.out.println(file + ": " + rows + " rows replayed (" + errors + " error rows, " + skipped
                + " short-buffer rows skipped)");
        return rows;
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws IOException when a table cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path dir = Path.of(System.getProperty("ricemath.fixtures", "tests/fixtures"));
        Map<String, double[]> records = new HashMap<>();
        for (String line : Files.readAllLines(dir.resolve("records.tsv"))) {
            String[] c = line.split("\t");
            if (!line.startsWith("#") && c.length == 2 && !c[0].equals("record")) {
                records.put(c[0], nums(c[1]));
            }
        }
        run(dir, "cases.tsv", true, records);
        run(dir, "cases_f32.tsv", false, records);
        System.out.println("ReplayTest ok");
    }
}
