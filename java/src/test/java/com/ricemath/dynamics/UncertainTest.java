package com.ricemath.dynamics;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.function.Supplier;

/** Uncertain overloads: plain calls, the reference table, errors, warnings and correlation. */
public final class UncertainTest {
    private UncertainTest() {
    }

    private static double[] nums(String s) {
        return Arrays.stream(s.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.max(Math.max(Math.abs(a), Math.abs(b)), 1e-12);
    }

    private static Uncertain[] propagate(String name, double[] x) {
        double[] z = new double[x.length];
        return switch (name) {
            case "rayleigh_coefficients" -> Dynamics.rayleighCoefficientsPropagate(x, z, null);
            case "rayleigh_ratio" -> Dynamics.rayleighRatioPropagate(x, z, null);
            case "zeta_from_decay_3" -> Dynamics.zetaFromDecayPropagate(x, z, null, 3);
            case "zeta_from_half_power" -> Dynamics.zetaFromHalfPowerPropagate(x, z, null);
            case "harmonic_response" -> Dynamics.harmonicResponsePropagate(x, z, null);
            case "resonance_peak" -> Dynamics.resonancePeakPropagate(x, z, null);
            case "cqc_correlation" -> Dynamics.cqcCorrelationPropagate(x, z, null);
            case "sdof_new" -> Dynamics.sdofNewPropagate(x, z, null);
            case "sdof_from_period" -> Dynamics.sdofFromPeriodPropagate(x, z, null);
            case "sdof_from_mass_stiffness" -> Dynamics.sdofFromMassStiffnessPropagate(x, z, null);
            case "sdof_period" -> Dynamics.sdofPeriodPropagate(x, z, null);
            case "sdof_damped_omega" -> Dynamics.sdofDampedOmegaPropagate(x, z, null);
            default -> throw new AssertionError("unknown function " + name);
        };
    }

    private static void plainCalls() {
        // Plain calls with double and with float arguments: no cast, no ambiguity, same bits as the exact result.
        Sdof s = Dynamics.sdofNew(6.0, 0.05);
        SdofF32 f = Dynamics.sdofNew(6.0f, 0.05f);
        Check.that(f.omega() == 6.0f && s.omega() == 6.0, "plain sdofNew");
        double r = Dynamics.rayleighRatio(0.5, 0.002, 10.0);
        float rf = Dynamics.rayleighRatio(0.5f, 0.002f, 10.0f);
        Check.that(rf > 0, "plain float rayleighRatio");
        Uncertain u = Dynamics.rayleighRatio(Measured.exact(0.5), Measured.exact(0.002), Measured.exact(10.0));
        Check.that(Double.doubleToRawLongBits(u.value()) == Double.doubleToRawLongBits(r), "value bits");
        Check.that(u.stdDev() == 0.0 && u.isAvailable() && u.warnings().isEmpty(), "exact gives 0: " + u);
        double[] h = Dynamics.harmonicResponse(0.05, 0.5);
        Uncertain[] hu = Dynamics.harmonicResponse(Measured.exact(0.05), Measured.exact(0.5));
        for (int i = 0; i < 5; i++) {
            Check.that(Double.doubleToRawLongBits(hu[i].value()) == Double.doubleToRawLongBits(h[i]), "harmonic bits " + i);
        }
        double[] st = Dynamics.stepResponse(s, 0.3);
        Uncertain[] su = Dynamics.stepResponse(MeasuredSdof.exact(s), Measured.exact(0.3));
        Check.that(Double.doubleToRawLongBits(su[1].value()) == Double.doubleToRawLongBits(st[1]), "step bits");
        Check.that(Dynamics.stepResponse(f, 0.3f).length == 2, "plain float step");
    }

    private static void reference(Path file) throws IOException {
        int rows = 0;
        for (String line : Files.readAllLines(file)) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t");
            int k = Integer.parseInt(c[1]);
            double value = Double.parseDouble(c[3]);
            double[] grad = nums(c[4]);
            Uncertain u = propagate(c[0], nums(c[2]))[k];
            Check.that(close(u.value(), value), line + ": value " + u.value());
            double[] g = u.gradient();
            for (int i = 0; i < g.length; i++) {
                boolean tiny = Math.abs(g[i]) < 1e-13 && Math.abs(grad[i]) < 1e-13;
                Check.that(close(g[i], grad[i]) || tiny, line + ": gradient " + i + " " + g[i]);
            }
            rows++;
        }
        Check.that(rows > 40, "rows " + rows);
    }

    private static DynamicsException expect(Supplier<Object> call) {
        try {
            call.get();
        } catch (DynamicsException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void errors() {
        for (double bad : new double[] {-1.0, Double.NaN, Double.POSITIVE_INFINITY}) {
            DynamicsException e = expect(() -> new Measured(1.0, bad));
            Check.that(e.kind() == ErrorKind.BAD_STD_DEV && e.getMessage().contains("std_dev"), "std_dev: " + e);
        }
        double[] v = {0.5, 0.002, 10};
        DynamicsException e = expect(() -> Dynamics.rayleighRatioPropagate(v, new double[] {0, -1, 0}, null));
        Check.that(e.kind() == ErrorKind.BAD_STD_DEV && e.getMessage().contains("std_dev"), "array std_dev: " + e);
        double[][] asym = {{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}};
        e = expect(() -> Dynamics.rayleighRatioPropagate(v, new double[] {0.1, 0.1, 0.1}, asym));
        Check.that(e.kind() == ErrorKind.BAD_CORRELATION, "correlation: " + e);
        e = expect(() -> Dynamics.rayleighRatioPropagate(v, new double[] {0.1, 0.1}, null));
        Check.that(e.kind() == ErrorKind.INVALID_ARGUMENT && e.field().equals("std_dev"), "length: " + e);
        e = expect(() -> Dynamics.rayleighRatio(Measured.exact(0.5), Measured.exact(0.002), Measured.exact(-1.0)));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("omega"), "plain error names the input: " + e);
        e = expect(() -> Dynamics.zetaFromDecay(Measured.exact(1.0), Measured.exact(0.5), -1));
        Check.that(e.kind() == ErrorKind.INVALID_ARGUMENT, "cycles: " + e);
    }

    private static void warningsAndCorrelation() {
        Uncertain near = Dynamics.rayleighRatio(Measured.exact(0.5), Measured.exact(0.002), new Measured(1.0, 0.6));
        Check.that(near.warnings().equals(java.util.List.of("near_limit: omega")), "near_limit: " + near);
        Check.that(near.toString().contains("near_limit: omega") && near.isAvailable(), "toString: " + near);
        Uncertain far = Dynamics.rayleighRatio(Measured.exact(0.5), Measured.exact(0.002), new Measured(1.0, 0.4));
        Check.that(far.warnings().isEmpty(), "no warning: " + far);
        double[] v = {0.5, 0.002, 10};
        double[] s = {0.01, 0.0001, 0.2};
        Uncertain[] g0 = Dynamics.rayleighRatioPropagate(v, new double[3], null);
        double[] g = g0[0].gradient();
        double sum = 0;
        for (int i = 0; i < 3; i++) {
            sum += g[i] * s[i] * g[i] * s[i];
        }
        double indep = Dynamics.rayleighRatioPropagate(v, s, null)[0].stdDev();
        Check.that(close(indep, Math.sqrt(sum)), "independent " + indep);
        double[][] r = {{1, 0.6, 0}, {0.6, 1, 0}, {0, 0, 1}};
        double linked = Dynamics.rayleighRatioPropagate(v, s, r)[0].stdDev();
        Check.that(close(linked, Math.sqrt(sum + 2 * 0.6 * g[0] * g[1] * s[0] * s[1])), "linked " + linked);
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws IOException when the reference table cannot be read
     */
    public static void main(String[] args) throws IOException {
        plainCalls();
        reference(Path.of(System.getProperty("ricemath.uncertain", "tests/data/uncertain_reference.tsv")));
        errors();
        warningsAndCorrelation();
        System.out.println("UncertainTest ok");
    }
}
