package com.ricemath.dynamics;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.List;

/** Errors, the loader message, and the functions that the reference tables do not cover. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static DynamicsException expect(Runnable r) {
        try {
            r.run();
        } catch (DynamicsException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void errors() {
        DynamicsException e = expect(() -> Dynamics.sdofFromPeriod(-1.0, 0.05));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("period"), "period error: " + e);
        Check.that(e.position() == 0, "position " + e.position());
        e = expect(() -> Dynamics.sdofFromPeriod(-1.0f, 0.05f));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("period"), "f32 period error: " + e);
        e = expect(() -> Dynamics.stepResponse(new Sdof(Double.NaN, 0.1), 1.0));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && !e.field().isEmpty(), "nan omega: " + e);
        e = expect(() -> Dynamics.newmark(new Sdof(6.28, 0.05), 0.5, 0.25, 0.01, new double[] {1, 2}, new double[] {1}));
        Check.that(e.kind() == ErrorKind.INVALID_ARGUMENT && e.field().equals("init"), "init length: " + e);
        e = expect(() -> Dynamics.modes(new double[] {1, 2, 3}, new double[] {1, 0, 0, 1}, 2));
        Check.that(e.kind() == ErrorKind.INVALID_ARGUMENT, "k length: " + e);
        e = expect(() -> Dynamics.modes(new double[] {1, 0, 0, 1}, new double[] {-1, 0, 0, -1}, 2));
        Check.that(e.kind() == ErrorKind.NOT_POSITIVE_DEFINITE, "indefinite mass: " + e);
        e = expect(() -> Dynamics.newmark(new Sdof(6.28, 0.05), 0.5, 0.25, 0.01, new double[0], new double[] {0, 0}));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT, "empty load: " + e);
        Check.that(!Dynamics.version().isEmpty(), "version");
        // The process is still alive and a good call still works after the errors.
        Check.that(Dynamics.srss(new double[] {3, 4}) == 5.0, "srss after errors");
    }

    private static void extended() {
        Sdof s = new Sdof(6.28, 0.05);
        SdofF32 sf = new SdofF32(6.28f, 0.05f);
        double[] ag = new double[50];
        for (int i = 0; i < ag.length; i++) {
            ag[i] = Math.sin(0.4 * i);
        }
        float[] af = Check.f(ag);
        double[] periods = {0.3, 0.6};
        float[] pf = Check.f(periods);
        double dt = 0.02;
        float dtf = (float) dt;
        double[] m = {2, 0, 0, 1};
        double[] k = {3000, -1000, -1000, 1000};
        Modes md = Dynamics.modes(k, m, 2);
        ModesF32 mf = Dynamics.modes(Check.f(k), Check.f(m), 2);
        double[] c = Dynamics.rayleighDampingMatrix(0.1, 0.001, m, k, 2);
        Check.agree("rayleighDampingMatrix", c,
                Check.d(Dynamics.rayleighDampingMatrix(0.1f, 0.001f, Check.f(m), Check.f(k), 2)));
        Check.agree("modalDampingMatrix",
                Dynamics.modalDampingMatrix(m, md.phi(), md.omega2(), new double[] {0.05, 0.05}, 2),
                Check.d(Dynamics.modalDampingMatrix(Check.f(m), mf.phi(), mf.omega2(), new float[] {0.05f, 0.05f}, 2)));
        Check.agree("modalDampingRatios", Dynamics.modalDampingRatios(c, md.phi(), md.omega2(), 2),
                Check.d(Dynamics.modalDampingRatios(Check.f(c), mf.phi(), mf.omega2(), 2)));
        Check.agree("newmarkBilinear", Dynamics.newmarkBilinear(s, 5.0, 0.1, dt, ag),
                Check.d(Dynamics.newmarkBilinear(sf, 5.0f, 0.1f, dtf, af)));
        double[] p2 = new double[100];
        for (int i = 0; i < 100; i++) {
            p2[i] = i % 2 == 0 ? Math.sin(0.1 * i) : 0.5;
        }
        double[] z2 = {0, 0};
        Check.agree("newmarkMdof", Dynamics.newmarkMdof(m, c, k, 2, dt, p2, z2, z2),
                Check.d(Dynamics.newmarkMdof(Check.f(m), Check.f(c), Check.f(k), 2, dtf, Check.f(p2), Check.f(z2),
                        Check.f(z2))));
        Check.agree("energyHistory", Dynamics.energyHistory(s, dt, ag), Check.d(Dynamics.energyHistory(sf, dtf, af)));
        Check.agree("inputEnergySpectrum", Dynamics.inputEnergySpectrum(ag, dt, 0.05, periods),
                Check.d(Dynamics.inputEnergySpectrum(af, dtf, 0.05f, pf)));
        double[] g = {1, 0.5};
        Check.agree("modalTimeHistory", Dynamics.modalTimeHistory(md.omega2(), md.phi(), 2, g, 0.05, ag, dt, 0),
                Check.d(Dynamics.modalTimeHistory(mf.omega2(), mf.phi(), 2, Check.f(g), 0.05f, af, dtf, 0)));
        Check.agree("modalForceFrf", Dynamics.modalForceFrf(md.omega2(), md.phi(), 2, 0.05, g, 5.0),
                Check.d(Dynamics.modalForceFrf(mf.omega2(), mf.phi(), 2, 0.05f, Check.f(g), 5.0f)));
        Check.agree("modalGroundFrf", Dynamics.modalGroundFrf(md.omega2(), md.phi(), 2, g, 0.05, 5.0),
                Check.d(Dynamics.modalGroundFrf(mf.omega2(), mf.phi(), 2, Check.f(g), 0.05f, 5.0f)));
        Check.agree("responseSpectrumTotal", Dynamics.responseSpectrumTotal(ag, dt, 0.05, periods),
                Check.d(Dynamics.responseSpectrumTotal(af, dtf, 0.05f, pf)));
        Check.agree("ductilityDemand", new double[] {Dynamics.ductilityDemand(s, 0.5, 0.05, dt, ag)},
                new double[] {Dynamics.ductilityDemand(sf, 0.5f, 0.05f, dtf, af)});
        Check.agree("yieldStrengthForDuctility",
                new double[] {Dynamics.yieldStrengthForDuctility(s, 2.0, 0.05, dt, ag)},
                new double[] {Dynamics.yieldStrengthForDuctility(sf, 2.0f, 0.05f, dtf, af)});
        Check.agree("constantDuctilitySpectrum", Dynamics.constantDuctilitySpectrum(ag, dt, 0.05, 2.0, 0.05, periods),
                Check.d(Dynamics.constantDuctilitySpectrum(af, dtf, 0.05f, 2.0f, 0.05f, pf)));
        Check.agree("halfSinePulseResponse", Dynamics.halfSinePulseResponse(s, 0.4, 0.3),
                Check.d(Dynamics.halfSinePulseResponse(sf, 0.4f, 0.3f)));
        Check.agree("triangularPulseResponse", Dynamics.triangularPulseResponse(s, 0.4, 0.3),
                Check.d(Dynamics.triangularPulseResponse(sf, 0.4f, 0.3f)));
        Sdof made = Dynamics.sdofNew(6.28, 0.05);
        Check.that(made.omega() == 6.28 && made.zeta() == 0.05, "sdofNew");
        Check.agree("sdofPeriod", new double[] {Dynamics.sdofPeriod(s)}, new double[] {Dynamics.sdofPeriod(sf)});
        Check.agree("sdofDampedOmega", new double[] {Dynamics.sdofDampedOmega(s)},
                new double[] {Dynamics.sdofDampedOmega(sf)});
        Check.that(Dynamics.modesWorkLen(2) > 0 && Dynamics.newmarkMdofWorkLen(2) > 0, "work lengths");
    }

    private static void loader() throws IOException, InterruptedException {
        String java = ProcessHandle.current().info().command().orElse("java");
        ProcessBuilder pb = new ProcessBuilder(List.of(java, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.dynamics.lib=/no/such/dir/missing.so", "-cp", System.getProperty("java.class.path"),
                "com.ricemath.dynamics.ErrorTest", "probe")).redirectErrorStream(true);
        pb.environment().remove("RICEMATH_DYNAMICS_LIB");
        pb.environment().put("LD_LIBRARY_PATH", "/no/such/dir");
        Process proc = pb.start();
        String out = new String(proc.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        proc.waitFor();
        Check.that(out.contains("LIBRARY_UNAVAILABLE") && out.contains("ricemath.dynamics.lib")
                && out.contains("libricemath_dynamics_capi.so"), "loader message: " + out);
    }

    /**
     * Runs the checks.
     *
     * @param args {@code probe} makes one call and prints the error
     * @throws Exception when the loader probe fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            try {
                Dynamics.version();
            } catch (DynamicsException e) {
                System.out.println(e.kind() + " " + e.getMessage());
            }
            return;
        }
        errors();
        extended();
        loader();
        System.out.println("ErrorTest ok");
    }
}
