package com.ricemath.dynamics;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.Objects;

/**
 * Structural dynamics functions of the ricemath-dynamics C library.
 *
 * <p>Each method has a {@code double} form and a {@code float} form. A method with a slice takes
 * an array. Every call uses its own confined arena and keeps no memory after it returns. The
 * methods keep no state, so more than one thread may call them at once.
 */
public final class Dynamics {
    private Dynamics() {
    }

    /**
     * Returns the number of work values that {@code modes} uses.
     *
     * @param n number of degrees of freedom
     * @return the work length
     */
    public static long modesWorkLen(int n) {
        long nn = Natives.size("n", n);
        try {
            return (long) Natives.handle("rm_dynamics_modes_work_len", "j:j").invokeExact(nn);
        } catch (Throwable t) {
            throw Natives.rethrow(t);
        }
    }

    /**
     * Returns the number of work values that the multi-degree Newmark method uses.
     *
     * @param n number of degrees of freedom
     * @return the work length
     */
    public static long newmarkMdofWorkLen(int n) {
        long nn = Natives.size("n", n);
        try {
            return (long) Natives.handle("rm_dynamics_newmark_mdof_work_len", "j:j").invokeExact(nn);
        } catch (Throwable t) {
            throw Natives.rethrow(t);
        }
    }

    /**
     * Returns the version text of the C library.
     *
     * @return the version
     */
    @SuppressWarnings("restricted")
    public static String version() {
        try {
            MemorySegment s = (MemorySegment) Natives.handle("rm_dynamics_version", "p:").invokeExact();
            return s.reinterpret(256).getString(0);
        } catch (Throwable t) {
            throw Natives.rethrow(t);
        }
    }

    /**
     * Newmark: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
     *
     * @param sys the system
     * @param gamma Newmark gamma setting
     * @param beta Newmark beta setting, or the frequency ratio
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param init start displacement and speed, two values {@code [u0, v0]}
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] newmark(Sdof sys, double gamma, double beta, double dt, double[] p, double[] init) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        Objects.requireNonNull(init, "init");
        Natives.length("init", init.length, 2);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment initSeg = Natives.in(arena, init);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3 * nL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_newmark", "i:pdddpjppp").invokeExact(sysSeg, gamma, beta, dt, pSeg, nL, initSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Newmark: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
     *
     * @param sys the system
     * @param gamma Newmark gamma setting
     * @param beta Newmark beta setting, or the frequency ratio
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param init start displacement and speed, two values {@code [u0, v0]}
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] newmark(SdofF32 sys, float gamma, float beta, float dt, float[] p, float[] init) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        Objects.requireNonNull(init, "init");
        Natives.length("init", init.length, 2);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment initSeg = Natives.in(arena, init);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3 * nL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_newmark_f32", "i:pfffpjppp").invokeExact(sysSeg, gamma, beta, dt, pSeg, nL, initSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Central difference: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
     *
     * @param sys the system
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param init start displacement and speed, two values {@code [u0, v0]}
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] centralDifference(Sdof sys, double dt, double[] p, double[] init) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        Objects.requireNonNull(init, "init");
        Natives.length("init", init.length, 2);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment initSeg = Natives.in(arena, init);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3 * nL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_central_difference", "i:pdpjppp").invokeExact(sysSeg, dt, pSeg, nL, initSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Central difference: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
     *
     * @param sys the system
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param init start displacement and speed, two values {@code [u0, v0]}
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] centralDifference(SdofF32 sys, float dt, float[] p, float[] init) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        Objects.requireNonNull(init, "init");
        Natives.length("init", init.length, 2);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment initSeg = Natives.in(arena, init);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3 * nL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_central_difference_f32", "i:pfpjppp").invokeExact(sysSeg, dt, pSeg, nL, initSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Exact steps: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
     *
     * @param sys the system
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param init start displacement and speed, two values {@code [u0, v0]}
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] piecewiseExact(Sdof sys, double dt, double[] p, double[] init) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        Objects.requireNonNull(init, "init");
        Natives.length("init", init.length, 2);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment initSeg = Natives.in(arena, init);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3 * nL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_piecewise_exact", "i:pdpjppp").invokeExact(sysSeg, dt, pSeg, nL, initSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Exact steps: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
     *
     * @param sys the system
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param init start displacement and speed, two values {@code [u0, v0]}
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] piecewiseExact(SdofF32 sys, float dt, float[] p, float[] init) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        Objects.requireNonNull(init, "init");
        Natives.length("init", init.length, 2);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment initSeg = Natives.in(arena, init);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3 * nL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_piecewise_exact_f32", "i:pfpjppp").invokeExact(sysSeg, dt, pSeg, nL, initSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Peak: p has n samples in time order; out holds one peak displacement.
     *
     * @param sys the system
     * @param dt time step
     * @param p load per unit mass at each time step
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double piecewisePeak(Sdof sys, double dt, double[] p) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_piecewise_peak", "i:pdpjpp").invokeExact(sysSeg, dt, pSeg, nL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Peak: p has n samples in time order; out holds one peak displacement.
     *
     * @param sys the system
     * @param dt time step
     * @param p load per unit mass at each time step
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float piecewisePeak(SdofF32 sys, float dt, float[] p) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long nL = p.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_piecewise_peak_f32", "i:pfpjpp").invokeExact(sysSeg, dt, pSeg, nL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Spectrum: ag has ag_len time samples; periods has periods_len values; out has periods_len rows [SD,PSV,PSA] in period order. Earlier rows remain written if a later computed omega overflows.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] responseSpectrum(double[] ag, double dt, double zeta, double[] periods) {
        Objects.requireNonNull(ag, "ag");
        long agLenL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_response_spectrum", "i:pjddpjpp").invokeExact(agSeg, agLenL, dt, zeta, periodsSeg, periodsLenL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Spectrum: ag has ag_len time samples; periods has periods_len values; out has periods_len rows [SD,PSV,PSA] in period order. Earlier rows remain written if a later computed omega overflows.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] responseSpectrum(float[] ag, float dt, float zeta, float[] periods) {
        Objects.requireNonNull(ag, "ag");
        long agLenL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_response_spectrum_f32", "i:pjffpjpp").invokeExact(agSeg, agLenL, dt, zeta, periodsSeg, periodsLenL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on NotPositiveDefinite or NotConverged.
     *
     * @param k stiffness matrix, row-major, n by n values
     * @param m mass matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @return the eigenvalues and mode shapes
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static Modes modes(double[] k, double[] m, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(k, "k");
        Natives.length("k", k.length, nn * nn);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment kSeg = Natives.in(arena, k);
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment omega2Seg = Natives.alloc(arena, Double.BYTES, nn);
            MemorySegment phiSeg = Natives.alloc(arena, Double.BYTES, nn * nn);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, Dynamics.modesWorkLen(n));
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modes", "i:ppjpppp").invokeExact(kSeg, mSeg, nn, omega2Seg, phiSeg, workSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new Modes(omega2Seg.toArray(ValueLayout.JAVA_DOUBLE), phiSeg.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on NotPositiveDefinite or NotConverged.
     *
     * @param k stiffness matrix, row-major, n by n values
     * @param m mass matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @return the eigenvalues and mode shapes
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static ModesF32 modes(float[] k, float[] m, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(k, "k");
        Natives.length("k", k.length, nn * nn);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment kSeg = Natives.in(arena, k);
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment omega2Seg = Natives.alloc(arena, Float.BYTES, nn);
            MemorySegment phiSeg = Natives.alloc(arena, Float.BYTES, nn * nn);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, Dynamics.modesWorkLen(n));
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modes_f32", "i:ppjpppp").invokeExact(kSeg, mSeg, nn, omega2Seg, phiSeg, workSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new ModesF32(omega2Seg.toArray(ValueLayout.JAVA_FLOAT), phiSeg.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is [gamma,effective mass].
     *
     * @param m mass matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @param phi mode shapes
     * @param iota influence vector
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] participation(double[] m, int n, double[] phi, double[] iota) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn);
        Objects.requireNonNull(iota, "iota");
        Natives.length("iota", iota.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment iotaSeg = Natives.in(arena, iota);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_participation", "i:pjpppp").invokeExact(mSeg, nn, phiSeg, iotaSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is [gamma,effective mass].
     *
     * @param m mass matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @param phi mode shapes
     * @param iota influence vector
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] participation(float[] m, int n, float[] phi, float[] iota) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn);
        Objects.requireNonNull(iota, "iota");
        Natives.length("iota", iota.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment iotaSeg = Natives.in(arena, iota);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_participation_f32", "i:pjpppp").invokeExact(mSeg, nn, phiSeg, iotaSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * SRSS: r holds n responses in mode order; out holds one combined response.
     *
     * @param r responses in mode order
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double srss(double[] r) {
        Objects.requireNonNull(r, "r");
        long nL = r.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Natives.in(arena, r);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_srss", "i:pjpp").invokeExact(rSeg, nL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * SRSS: r holds n responses in mode order; out holds one combined response.
     *
     * @param r responses in mode order
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float srss(float[] r) {
        Objects.requireNonNull(r, "r");
        long nL = r.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Natives.in(arena, r);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_srss_f32", "i:pjpp").invokeExact(rSeg, nL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * CQC: r holds r_len responses and omega holds omega_len frequencies in matching mode order; out holds one combined response.
     *
     * @param r responses in mode order
     * @param omega angular frequency
     * @param zeta damping ratio
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double cqc(double[] r, double[] omega, double zeta) {
        Objects.requireNonNull(r, "r");
        long rLenL = r.length;
        Objects.requireNonNull(omega, "omega");
        long omegaLenL = omega.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Natives.in(arena, r);
            MemorySegment omegaSeg = Natives.in(arena, omega);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_cqc", "i:pjpjdpp").invokeExact(rSeg, rLenL, omegaSeg, omegaLenL, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * CQC: r holds r_len responses and omega holds omega_len frequencies in matching mode order; out holds one combined response.
     *
     * @param r responses in mode order
     * @param omega angular frequency
     * @param zeta damping ratio
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float cqc(float[] r, float[] omega, float zeta) {
        Objects.requireNonNull(r, "r");
        long rLenL = r.length;
        Objects.requireNonNull(omega, "omega");
        long omegaLenL = omega.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Natives.in(arena, r);
            MemorySegment omegaSeg = Natives.in(arena, omega);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_cqc_f32", "i:pjpjfpp").invokeExact(rSeg, rLenL, omegaSeg, omegaLenL, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns the system from angular frequency and damping ratio.
     *
     * @param omega angular frequency
     * @param zeta damping ratio
     * @return the system
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static Sdof sdofNew(double omega, double zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = arena.allocate(16, 8);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_new", "i:ddpp").invokeExact(omega, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new Sdof(outSeg.get(ValueLayout.JAVA_DOUBLE, 0), outSeg.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Returns the system from angular frequency and damping ratio.
     *
     * @param omega angular frequency
     * @param zeta damping ratio
     * @return the system
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static SdofF32 sdofNew(float omega, float zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = arena.allocate(8, 8);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_new_f32", "i:ffpp").invokeExact(omega, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new SdofF32(outSeg.get(ValueLayout.JAVA_FLOAT, 0), outSeg.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /**
     * Returns the system from period and damping ratio.
     *
     * @param period natural period
     * @param zeta damping ratio
     * @return the system
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static Sdof sdofFromPeriod(double period, double zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = arena.allocate(16, 8);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_from_period", "i:ddpp").invokeExact(period, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new Sdof(outSeg.get(ValueLayout.JAVA_DOUBLE, 0), outSeg.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Returns the system from period and damping ratio.
     *
     * @param period natural period
     * @param zeta damping ratio
     * @return the system
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static SdofF32 sdofFromPeriod(float period, float zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = arena.allocate(8, 8);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_from_period_f32", "i:ffpp").invokeExact(period, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new SdofF32(outSeg.get(ValueLayout.JAVA_FLOAT, 0), outSeg.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /**
     * Returns the system from mass, stiffness and viscous damping.
     *
     * @param m mass matrix, row-major, n by n values
     * @param k stiffness matrix, row-major, n by n values
     * @param c damping matrix, row-major, n by n values
     * @return the system
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static Sdof sdofFromMassStiffness(double m, double k, double c) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = arena.allocate(16, 8);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_from_mass_stiffness", "i:dddpp").invokeExact(m, k, c, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new Sdof(outSeg.get(ValueLayout.JAVA_DOUBLE, 0), outSeg.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Returns the system from mass, stiffness and viscous damping.
     *
     * @param m mass matrix, row-major, n by n values
     * @param k stiffness matrix, row-major, n by n values
     * @param c damping matrix, row-major, n by n values
     * @return the system
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static SdofF32 sdofFromMassStiffness(float m, float k, float c) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = arena.allocate(8, 8);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_from_mass_stiffness_f32", "i:fffpp").invokeExact(m, k, c, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return new SdofF32(outSeg.get(ValueLayout.JAVA_FLOAT, 0), outSeg.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /**
     * Returns harmonic factors [rd, phase, rv, ra, tr].
     *
     * @param zeta damping ratio
     * @param r responses in mode order
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] harmonicResponse(double zeta, double r) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 5);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_harmonic_response", "i:ddpp").invokeExact(zeta, r, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns harmonic factors [rd, phase, rv, ra, tr].
     *
     * @param zeta damping ratio
     * @param r responses in mode order
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] harmonicResponse(float zeta, float r) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 5);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_harmonic_response_f32", "i:ffpp").invokeExact(zeta, r, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns the resonance peak [r_peak, rd_peak].
     *
     * @param zeta damping ratio
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] resonancePeak(double zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_resonance_peak", "i:dpp").invokeExact(zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns the resonance peak [r_peak, rd_peak].
     *
     * @param zeta damping ratio
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] resonancePeak(float zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_resonance_peak_f32", "i:fpp").invokeExact(zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns Rayleigh coefficients [a0, a1].
     *
     * @param omegaI first angular frequency
     * @param omegaJ second angular frequency
     * @param zetaI first damping ratio
     * @param zetaJ second damping ratio
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] rayleighCoefficients(double omegaI, double omegaJ, double zetaI, double zetaJ) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rayleigh_coefficients", "i:ddddpp").invokeExact(omegaI, omegaJ, zetaI, zetaJ, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns Rayleigh coefficients [a0, a1].
     *
     * @param omegaI first angular frequency
     * @param omegaJ second angular frequency
     * @param zetaI first damping ratio
     * @param zetaJ second damping ratio
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] rayleighCoefficients(float omegaI, float omegaJ, float zetaI, float zetaJ) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rayleigh_coefficients_f32", "i:ffffpp").invokeExact(omegaI, omegaJ, zetaI, zetaJ, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns the Rayleigh damping ratio at omega.
     *
     * @param a0 mass-proportional coefficient
     * @param a1 stiffness-proportional coefficient
     * @param omega angular frequency
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double rayleighRatio(double a0, double a1, double omega) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rayleigh_ratio", "i:dddpp").invokeExact(a0, a1, omega, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns the Rayleigh damping ratio at omega.
     *
     * @param a0 mass-proportional coefficient
     * @param a1 stiffness-proportional coefficient
     * @param omega angular frequency
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float rayleighRatio(float a0, float a1, float omega) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rayleigh_ratio_f32", "i:fffpp").invokeExact(a0, a1, omega, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns damping ratio from free decay peaks separated by cycles.
     *
     * @param uFirst first peak
     * @param uLast last peak
     * @param cycles number of cycles between the two peaks
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double zetaFromDecay(double uFirst, double uLast, int cycles) {
        int cyclesU = Natives.count("cycles", cycles);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_zeta_from_decay", "i:ddipp").invokeExact(uFirst, uLast, cyclesU, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns damping ratio from free decay peaks separated by cycles.
     *
     * @param uFirst first peak
     * @param uLast last peak
     * @param cycles number of cycles between the two peaks
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float zetaFromDecay(float uFirst, float uLast, int cycles) {
        int cyclesU = Natives.count("cycles", cycles);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_zeta_from_decay_f32", "i:ffipp").invokeExact(uFirst, uLast, cyclesU, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns damping ratio from displacement half-power frequencies.
     *
     * @param f1 lower half-power frequency
     * @param f2 upper half-power frequency
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double zetaFromHalfPower(double f1, double f2) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_zeta_from_half_power", "i:ddpp").invokeExact(f1, f2, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns damping ratio from displacement half-power frequencies.
     *
     * @param f1 lower half-power frequency
     * @param f2 upper half-power frequency
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float zetaFromHalfPower(float f1, float f2) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_zeta_from_half_power_f32", "i:ffpp").invokeExact(f1, f2, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns the equal-damping CQC correlation coefficient.
     *
     * @param beta Newmark beta setting, or the frequency ratio
     * @param zeta damping ratio
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double cqcCorrelation(double beta, double zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_cqc_correlation", "i:ddpp").invokeExact(beta, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns the equal-damping CQC correlation coefficient.
     *
     * @param beta Newmark beta setting, or the frequency ratio
     * @param zeta damping ratio
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float cqcCorrelation(float beta, float zeta) {
        
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_cqc_correlation_f32", "i:ffpp").invokeExact(beta, zeta, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns the natural period.
     *
     * @param sys the system
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double sdofPeriod(Sdof sys) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_period", "i:ppp").invokeExact(sysSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns the natural period.
     *
     * @param sys the system
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float sdofPeriod(SdofF32 sys) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_period_f32", "i:ppp").invokeExact(sysSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns damped angular frequency, or zero for critical or overdamping.
     *
     * @param sys the system
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double sdofDampedOmega(Sdof sys) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_damped_omega", "i:ppp").invokeExact(sysSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns damped angular frequency, or zero for critical or overdamping.
     *
     * @param sys the system
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float sdofDampedOmega(SdofF32 sys) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_sdof_damped_omega_f32", "i:ppp").invokeExact(sysSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Returns free vibration [u, v, a] at time t.
     *
     * @param sys the system
     * @param u0 start displacement
     * @param v0 start speed
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] freeResponse(Sdof sys, double u0, double v0, double t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_free_response", "i:pdddpp").invokeExact(sysSeg, u0, v0, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns free vibration [u, v, a] at time t.
     *
     * @param sys the system
     * @param u0 start displacement
     * @param v0 start speed
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] freeResponse(SdofF32 sys, float u0, float v0, float t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_free_response_f32", "i:pfffpp").invokeExact(sysSeg, u0, v0, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns step response [u, v] per unit static deflection.
     *
     * @param sys the system
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] stepResponse(Sdof sys, double t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_step_response", "i:pdpp").invokeExact(sysSeg, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns step response [u, v] per unit static deflection.
     *
     * @param sys the system
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] stepResponse(SdofF32 sys, float t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_step_response_f32", "i:pfpp").invokeExact(sysSeg, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns rectangular pulse response [u, v] per unit static deflection.
     *
     * @param sys the system
     * @param td pulse length
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] rectangularPulseResponse(Sdof sys, double td, double t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rectangular_pulse_response", "i:pddpp").invokeExact(sysSeg, td, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns rectangular pulse response [u, v] per unit static deflection.
     *
     * @param sys the system
     * @param td pulse length
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] rectangularPulseResponse(SdofF32 sys, float td, float t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rectangular_pulse_response_f32", "i:pffpp").invokeExact(sysSeg, td, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns ramp step response [u, v] per unit static deflection.
     *
     * @param sys the system
     * @param tr rise time
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] rampStepResponse(Sdof sys, double tr, double t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_ramp_step_response", "i:pddpp").invokeExact(sysSeg, tr, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns ramp step response [u, v] per unit static deflection.
     *
     * @param sys the system
     * @param tr rise time
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] rampStepResponse(SdofF32 sys, float tr, float t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_ramp_step_response_f32", "i:pffpp").invokeExact(sysSeg, tr, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * m,k,c have n n values.
     *
     * @param a0 mass-proportional coefficient
     * @param a1 stiffness-proportional coefficient
     * @param m mass matrix, row-major, n by n values
     * @param k stiffness matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] rayleighDampingMatrix(double a0, double a1, double[] m, double[] k, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(k, "k");
        Natives.length("k", k.length, nn * nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment kSeg = Natives.in(arena, k);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, nn * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rayleigh_damping_matrix", "i:ddppjpp").invokeExact(a0, a1, mSeg, kSeg, nn, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * m,k,c have n n values.
     *
     * @param a0 mass-proportional coefficient
     * @param a1 stiffness-proportional coefficient
     * @param m mass matrix, row-major, n by n values
     * @param k stiffness matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] rayleighDampingMatrix(float a0, float a1, float[] m, float[] k, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(k, "k");
        Natives.length("k", k.length, nn * nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment kSeg = Natives.in(arena, k);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, nn * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_rayleigh_damping_matrix_f32", "i:ffppjpp").invokeExact(a0, a1, mSeg, kSeg, nn, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * m,phi,work,c have n n values; omega2,zeta have n.
     *
     * @param m mass matrix, row-major, n by n values
     * @param phi mode shapes
     * @param omega2 squared angular frequencies
     * @param zeta damping ratio
     * @param n number of degrees of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] modalDampingMatrix(double[] m, double[] phi, double[] omega2, double[] zeta, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(zeta, "zeta");
        Natives.length("zeta", zeta.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment zetaSeg = Natives.in(arena, zeta);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, nn * nn);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, nn * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_damping_matrix", "i:ppppjppp").invokeExact(mSeg, phiSeg, omega2Seg, zetaSeg, nn, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * m,phi,work,c have n n values; omega2,zeta have n.
     *
     * @param m mass matrix, row-major, n by n values
     * @param phi mode shapes
     * @param omega2 squared angular frequencies
     * @param zeta damping ratio
     * @param n number of degrees of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] modalDampingMatrix(float[] m, float[] phi, float[] omega2, float[] zeta, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(zeta, "zeta");
        Natives.length("zeta", zeta.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment zetaSeg = Natives.in(arena, zeta);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, nn * nn);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, nn * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_damping_matrix_f32", "i:ppppjppp").invokeExact(mSeg, phiSeg, omega2Seg, zetaSeg, nn, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * c,phi have n n values; omega2,zeta have n.
     *
     * @param c damping matrix, row-major, n by n values
     * @param phi mode shapes
     * @param omega2 squared angular frequencies
     * @param n number of degrees of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] modalDampingRatios(double[] c, double[] phi, double[] omega2, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(c, "c");
        Natives.length("c", c.length, nn * nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment cSeg = Natives.in(arena, c);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_damping_ratios", "i:pppjpp").invokeExact(cSeg, phiSeg, omega2Seg, nn, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * c,phi have n n values; omega2,zeta have n.
     *
     * @param c damping matrix, row-major, n by n values
     * @param phi mode shapes
     * @param omega2 squared angular frequencies
     * @param n number of degrees of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] modalDampingRatios(float[] c, float[] phi, float[] omega2, int n) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(c, "c");
        Natives.length("c", c.length, nn * nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment cSeg = Natives.in(arena, c);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_damping_ratios_f32", "i:pppjpp").invokeExact(cSeg, phiSeg, omega2Seg, nn, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * p has samples values; out has samples rows [u,v,a,plastic displacement].
     *
     * @param sys the system
     * @param yieldForce yield force
     * @param hardening hardening ratio
     * @param dt time step
     * @param p load per unit mass at each time step
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] newmarkBilinear(Sdof sys, double yieldForce, double hardening, double dt, double[] p) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long samplesL = p.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 4 * samplesL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_newmark_bilinear", "i:pdddpjpp").invokeExact(sysSeg, yieldForce, hardening, dt, pSeg, samplesL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * p has samples values; out has samples rows [u,v,a,plastic displacement].
     *
     * @param sys the system
     * @param yieldForce yield force
     * @param hardening hardening ratio
     * @param dt time step
     * @param p load per unit mass at each time step
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] newmarkBilinear(SdofF32 sys, float yieldForce, float hardening, float dt, float[] p) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(p, "p");
        long samplesL = p.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 4 * samplesL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_newmark_bilinear_f32", "i:pfffpjpp").invokeExact(sysSeg, yieldForce, hardening, dt, pSeg, samplesL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * m,c,k have n n values; u0,v0 have n; p has p_len values (sample-major); out has 3 p_len values; work has newmark_mdof_work_len(n). Work may change on error.
     *
     * @param m mass matrix, row-major, n by n values
     * @param c damping matrix, row-major, n by n values
     * @param k stiffness matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param u0 start displacement
     * @param v0 start speed
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] newmarkMdof(double[] m, double[] c, double[] k, int n, double dt, double[] p, double[] u0, double[] v0) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(c, "c");
        Natives.length("c", c.length, nn * nn);
        Objects.requireNonNull(k, "k");
        Natives.length("k", k.length, nn * nn);
        Objects.requireNonNull(p, "p");
        long pLenL = p.length;
        Objects.requireNonNull(u0, "u0");
        Natives.length("u0", u0.length, nn);
        Objects.requireNonNull(v0, "v0");
        Natives.length("v0", v0.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment cSeg = Natives.in(arena, c);
            MemorySegment kSeg = Natives.in(arena, k);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment u0Seg = Natives.in(arena, u0);
            MemorySegment v0Seg = Natives.in(arena, v0);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, Dynamics.newmarkMdofWorkLen(n));
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3 * pLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_newmark_mdof", "i:pppjdpjppppp").invokeExact(mSeg, cSeg, kSeg, nn, dt, pSeg, pLenL, u0Seg, v0Seg, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * m,c,k have n n values; u0,v0 have n; p has p_len values (sample-major); out has 3 p_len values; work has newmark_mdof_work_len(n). Work may change on error.
     *
     * @param m mass matrix, row-major, n by n values
     * @param c damping matrix, row-major, n by n values
     * @param k stiffness matrix, row-major, n by n values
     * @param n number of degrees of freedom
     * @param dt time step
     * @param p load per unit mass at each time step
     * @param u0 start displacement
     * @param v0 start speed
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] newmarkMdof(float[] m, float[] c, float[] k, int n, float dt, float[] p, float[] u0, float[] v0) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(m, "m");
        Natives.length("m", m.length, nn * nn);
        Objects.requireNonNull(c, "c");
        Natives.length("c", c.length, nn * nn);
        Objects.requireNonNull(k, "k");
        Natives.length("k", k.length, nn * nn);
        Objects.requireNonNull(p, "p");
        long pLenL = p.length;
        Objects.requireNonNull(u0, "u0");
        Natives.length("u0", u0.length, nn);
        Objects.requireNonNull(v0, "v0");
        Natives.length("v0", v0.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mSeg = Natives.in(arena, m);
            MemorySegment cSeg = Natives.in(arena, c);
            MemorySegment kSeg = Natives.in(arena, k);
            MemorySegment pSeg = Natives.in(arena, p);
            MemorySegment u0Seg = Natives.in(arena, u0);
            MemorySegment v0Seg = Natives.in(arena, v0);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, Dynamics.newmarkMdofWorkLen(n));
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3 * pLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_newmark_mdof_f32", "i:pppjfpjppppp").invokeExact(mSeg, cSeg, kSeg, nn, dt, pSeg, pLenL, u0Seg, v0Seg, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * ag has samples values; out has samples rows [kinetic,strain,damping,input].
     *
     * @param sys the system
     * @param dt time step
     * @param ag ground acceleration at each time step
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] energyHistory(Sdof sys, double dt, double[] ag) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 4 * samplesL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_energy_history", "i:pdpjpp").invokeExact(sysSeg, dt, agSeg, samplesL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * ag has samples values; out has samples rows [kinetic,strain,damping,input].
     *
     * @param sys the system
     * @param dt time step
     * @param ag ground acceleration at each time step
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] energyHistory(SdofF32 sys, float dt, float[] ag) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 4 * samplesL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_energy_history_f32", "i:pfpjpp").invokeExact(sysSeg, dt, agSeg, samplesL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * ag has samples values; periods has periods_len values; out has periods_len pairs. Earlier rows may change on error.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] inputEnergySpectrum(double[] ag, double dt, double zeta, double[] periods) {
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_input_energy_spectrum", "i:pjddpjpp").invokeExact(agSeg, samplesL, dt, zeta, periodsSeg, periodsLenL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * ag has samples values; periods has periods_len values; out has periods_len pairs. Earlier rows may change on error.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] inputEnergySpectrum(float[] ag, float dt, float zeta, float[] periods) {
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_input_energy_spectrum_f32", "i:pjffpjpp").invokeExact(agSeg, samplesL, dt, zeta, periodsSeg, periodsLenL, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
     *
     * @param omega2 squared angular frequencies
     * @param phi mode shapes
     * @param n number of degrees of freedom
     * @param gamma Newmark gamma setting
     * @param zeta damping ratio
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param dof zero-based index of the degree of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] modalTimeHistory(double[] omega2, double[] phi, int n, double[] gamma, double zeta, double[] ag, double dt, int dof) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(gamma, "gamma");
        Natives.length("gamma", gamma.length, nn);
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        long dofL = Natives.size("dof", dof);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment gammaSeg = Natives.in(arena, gamma);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, 3 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, samplesL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_time_history", "i:ppjpdpjdjppp").invokeExact(omega2Seg, phiSeg, nn, gammaSeg, zeta, agSeg, samplesL, dt, dofL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
     *
     * @param omega2 squared angular frequencies
     * @param phi mode shapes
     * @param n number of degrees of freedom
     * @param gamma Newmark gamma setting
     * @param zeta damping ratio
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param dof zero-based index of the degree of freedom
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] modalTimeHistory(float[] omega2, float[] phi, int n, float[] gamma, float zeta, float[] ag, float dt, int dof) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(gamma, "gamma");
        Natives.length("gamma", gamma.length, nn);
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        long dofL = Natives.size("dof", dof);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment gammaSeg = Natives.in(arena, gamma);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, 3 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, samplesL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_time_history_f32", "i:ppjpfpjfjppp").invokeExact(omega2Seg, phiSeg, nn, gammaSeg, zeta, agSeg, samplesL, dt, dofL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * omega2,force have n values; phi has n n; out has n [real,imaginary] pairs.
     *
     * @param omega2 squared angular frequencies
     * @param phi mode shapes
     * @param n number of degrees of freedom
     * @param zeta damping ratio
     * @param force force vector
     * @param w forcing angular frequency
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] modalForceFrf(double[] omega2, double[] phi, int n, double zeta, double[] force, double w) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(force, "force");
        Natives.length("force", force.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment forceSeg = Natives.in(arena, force);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2 * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_force_frf", "i:ppjdpdpp").invokeExact(omega2Seg, phiSeg, nn, zeta, forceSeg, w, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * omega2,force have n values; phi has n n; out has n [real,imaginary] pairs.
     *
     * @param omega2 squared angular frequencies
     * @param phi mode shapes
     * @param n number of degrees of freedom
     * @param zeta damping ratio
     * @param force force vector
     * @param w forcing angular frequency
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] modalForceFrf(float[] omega2, float[] phi, int n, float zeta, float[] force, float w) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(force, "force");
        Natives.length("force", force.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment forceSeg = Natives.in(arena, force);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2 * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_force_frf_f32", "i:ppjfpfpp").invokeExact(omega2Seg, phiSeg, nn, zeta, forceSeg, w, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * omega2,gamma have n values; phi has n n; out has n [real,imaginary] pairs.
     *
     * @param omega2 squared angular frequencies
     * @param phi mode shapes
     * @param n number of degrees of freedom
     * @param gamma Newmark gamma setting
     * @param zeta damping ratio
     * @param w forcing angular frequency
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] modalGroundFrf(double[] omega2, double[] phi, int n, double[] gamma, double zeta, double w) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(gamma, "gamma");
        Natives.length("gamma", gamma.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment gammaSeg = Natives.in(arena, gamma);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2 * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_ground_frf", "i:ppjpddpp").invokeExact(omega2Seg, phiSeg, nn, gammaSeg, zeta, w, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * omega2,gamma have n values; phi has n n; out has n [real,imaginary] pairs.
     *
     * @param omega2 squared angular frequencies
     * @param phi mode shapes
     * @param n number of degrees of freedom
     * @param gamma Newmark gamma setting
     * @param zeta damping ratio
     * @param w forcing angular frequency
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] modalGroundFrf(float[] omega2, float[] phi, int n, float[] gamma, float zeta, float w) {
        long nn = Natives.size("n", n);
        Objects.requireNonNull(omega2, "omega2");
        Natives.length("omega2", omega2.length, nn);
        Objects.requireNonNull(phi, "phi");
        Natives.length("phi", phi.length, nn * nn);
        Objects.requireNonNull(gamma, "gamma");
        Natives.length("gamma", gamma.length, nn);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment omega2Seg = Natives.in(arena, omega2);
            MemorySegment phiSeg = Natives.in(arena, phi);
            MemorySegment gammaSeg = Natives.in(arena, gamma);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2 * nn);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_modal_ground_frf_f32", "i:ppjpffpp").invokeExact(omega2Seg, phiSeg, nn, gammaSeg, zeta, w, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * ag has samples values; periods has periods_len values; work has samples triples; out has periods_len [SD,total acceleration] pairs. Work and earlier rows may change on error.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] responseSpectrumTotal(double[] ag, double dt, double zeta, double[] periods) {
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, 3 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_response_spectrum_total", "i:pjddpjppp").invokeExact(agSeg, samplesL, dt, zeta, periodsSeg, periodsLenL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * ag has samples values; periods has periods_len values; work has samples triples; out has periods_len [SD,total acceleration] pairs. Work and earlier rows may change on error.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] responseSpectrumTotal(float[] ag, float dt, float zeta, float[] periods) {
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, 3 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_response_spectrum_total_f32", "i:pjffpjppp").invokeExact(agSeg, samplesL, dt, zeta, periodsSeg, periodsLenL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
     *
     * @param sys the system
     * @param yieldForce yield force
     * @param hardening hardening ratio
     * @param dt time step
     * @param ag ground acceleration at each time step
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double ductilityDemand(Sdof sys, double yieldForce, double hardening, double dt, double[] ag) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, 4 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_ductility_demand", "i:pdddpjppp").invokeExact(sysSeg, yieldForce, hardening, dt, agSeg, samplesL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
     *
     * @param sys the system
     * @param yieldForce yield force
     * @param hardening hardening ratio
     * @param dt time step
     * @param ag ground acceleration at each time step
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float ductilityDemand(SdofF32 sys, float yieldForce, float hardening, float dt, float[] ag) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, 4 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_ductility_demand_f32", "i:pfffpjppp").invokeExact(sysSeg, yieldForce, hardening, dt, agSeg, samplesL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
     *
     * @param sys the system
     * @param mu target ductility
     * @param hardening hardening ratio
     * @param dt time step
     * @param ag ground acceleration at each time step
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double yieldStrengthForDuctility(Sdof sys, double mu, double hardening, double dt, double[] ag) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, 4 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_yield_strength_for_ductility", "i:pdddpjppp").invokeExact(sysSeg, mu, hardening, dt, agSeg, samplesL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
     *
     * @param sys the system
     * @param mu target ductility
     * @param hardening hardening ratio
     * @param dt time step
     * @param ag ground acceleration at each time step
     * @return the result value
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float yieldStrengthForDuctility(SdofF32 sys, float mu, float hardening, float dt, float[] ag) {
        Objects.requireNonNull(sys, "sys");
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, 4 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 1);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_yield_strength_for_ductility_f32", "i:pfffpjppp").invokeExact(sysSeg, mu, hardening, dt, agSeg, samplesL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * ag has samples values; periods has periods_len; work has samples quadruples; out has periods_len [yield force,SD,ductility] triples. Work and earlier rows may change on error.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param mu target ductility
     * @param hardening hardening ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] constantDuctilitySpectrum(double[] ag, double dt, double zeta, double mu, double hardening, double[] periods) {
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment workSeg = Natives.alloc(arena, Double.BYTES, 4 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 3 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_constant_ductility_spectrum", "i:pjddddpjppp").invokeExact(agSeg, samplesL, dt, zeta, mu, hardening, periodsSeg, periodsLenL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * ag has samples values; periods has periods_len; work has samples quadruples; out has periods_len [yield force,SD,ductility] triples. Work and earlier rows may change on error.
     *
     * @param ag ground acceleration at each time step
     * @param dt time step
     * @param zeta damping ratio
     * @param mu target ductility
     * @param hardening hardening ratio
     * @param periods natural periods
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] constantDuctilitySpectrum(float[] ag, float dt, float zeta, float mu, float hardening, float[] periods) {
        Objects.requireNonNull(ag, "ag");
        long samplesL = ag.length;
        Objects.requireNonNull(periods, "periods");
        long periodsLenL = periods.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment agSeg = Natives.in(arena, ag);
            MemorySegment periodsSeg = Natives.in(arena, periods);
            MemorySegment workSeg = Natives.alloc(arena, Float.BYTES, 4 * samplesL);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 3 * periodsLenL);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_constant_ductility_spectrum_f32", "i:pjffffpjppp").invokeExact(agSeg, samplesL, dt, zeta, mu, hardening, periodsSeg, periodsLenL, workSeg, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns half_sine_pulse_response [u,v].
     *
     * @param sys the system
     * @param td pulse length
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] halfSinePulseResponse(Sdof sys, double td, double t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_half_sine_pulse_response", "i:pddpp").invokeExact(sysSeg, td, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns half_sine_pulse_response [u,v].
     *
     * @param sys the system
     * @param td pulse length
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] halfSinePulseResponse(SdofF32 sys, float td, float t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_half_sine_pulse_response_f32", "i:pffpp").invokeExact(sysSeg, td, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Returns triangular_pulse_response [u,v].
     *
     * @param sys the system
     * @param td pulse length
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static double[] triangularPulseResponse(Sdof sys, double td, double t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Double.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_triangular_pulse_response", "i:pddpp").invokeExact(sysSeg, td, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Returns triangular_pulse_response [u,v].
     *
     * @param sys the system
     * @param td pulse length
     * @param t time
     * @return the result values, in the order of the C library
     * @throws DynamicsException when the library rejects the input or a length is wrong
     */
    public static float[] triangularPulseResponse(SdofF32 sys, float td, float t) {
        Objects.requireNonNull(sys, "sys");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sysSeg = Natives.sdof(arena, sys);
            MemorySegment outSeg = Natives.alloc(arena, Float.BYTES, 2);
            MemorySegment detail = Natives.detail(arena);
            int code;
            try {
                code = (int) Natives.handle("rm_dynamics_triangular_pulse_response_f32", "i:pffpp").invokeExact(sysSeg, td, t, outSeg, detail);
            } catch (Throwable failure) {
                throw Natives.rethrow(failure);
            }
            Natives.check(code, detail);
            return outSeg.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Uncertain form of rayleighCoefficients  [a0, a1]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param omegaI measured input omega_i
     * @param omegaJ measured input omega_j
     * @param zetaI measured input zeta_i
     * @param zetaJ measured input zeta_j
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] rayleighCoefficients(Measured omegaI, Measured omegaJ, Measured zetaI, Measured zetaJ) {
        Uncertain[] res = Propagation.measured("rayleigh_coefficients", new String[] {"omega_i", "omega_j", "zeta_i", "zeta_j"}, 2, -1, omegaI, omegaJ, zetaI, zetaJ);
        return res;
    }

    /**
     * Lower-level form of rayleighCoefficients  [a0, a1]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] rayleighCoefficientsPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rayleigh_coefficients", new String[] {"omega_i", "omega_j", "zeta_i", "zeta_j"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of rayleighRatio: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param a0 measured input a0
     * @param a1 measured input a1
     * @param omega measured input omega
     * @return the result with its standard deviation, gradient and warnings
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain rayleighRatio(Measured a0, Measured a1, Measured omega) {
        Uncertain[] res = Propagation.measured("rayleigh_ratio", new String[] {"a0", "a1", "omega"}, 1, -1, a0, a1, omega);
        return res[0];
    }

    /**
     * Lower-level form of rayleighRatio: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] rayleighRatioPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rayleigh_ratio", new String[] {"a0", "a1", "omega"}, 1, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of zetaFromDecay: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param uFirst measured input u_first
     * @param uLast measured input u_last
     * @param cycles number of cycles, an exact count
     * @return the result with its standard deviation, gradient and warnings
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain zetaFromDecay(Measured uFirst, Measured uLast, int cycles) {
        Natives.count("cycles", cycles);
        Uncertain[] res = Propagation.measured("zeta_from_decay", new String[] {"u_first", "u_last"}, 1, cycles, uFirst, uLast);
        return res[0];
    }

    /**
     * Lower-level form of zetaFromDecay: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @param cycles number of cycles, an exact count
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] zetaFromDecayPropagate(double[] value, double[] stdDev, double[][] corr, int cycles) {
        Natives.count("cycles", cycles);
        return Propagation.run("zeta_from_decay", new String[] {"u_first", "u_last"}, 1, cycles, value, stdDev, corr);
    }

    /**
     * Uncertain form of zetaFromHalfPower: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param f1 measured input f1
     * @param f2 measured input f2
     * @return the result with its standard deviation, gradient and warnings
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain zetaFromHalfPower(Measured f1, Measured f2) {
        Uncertain[] res = Propagation.measured("zeta_from_half_power", new String[] {"f1", "f2"}, 1, -1, f1, f2);
        return res[0];
    }

    /**
     * Lower-level form of zetaFromHalfPower: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] zetaFromHalfPowerPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("zeta_from_half_power", new String[] {"f1", "f2"}, 1, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of cqcCorrelation: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param beta measured input beta
     * @param zeta measured input zeta
     * @return the result with its standard deviation, gradient and warnings
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain cqcCorrelation(Measured beta, Measured zeta) {
        Uncertain[] res = Propagation.measured("cqc_correlation", new String[] {"beta", "zeta"}, 1, -1, beta, zeta);
        return res[0];
    }

    /**
     * Lower-level form of cqcCorrelation: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] cqcCorrelationPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cqc_correlation", new String[] {"beta", "zeta"}, 1, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of harmonicResponse  [rd, phase, rv, ra, tr]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param zeta measured input zeta
     * @param r measured input r
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] harmonicResponse(Measured zeta, Measured r) {
        Uncertain[] res = Propagation.measured("harmonic_response", new String[] {"zeta", "r"}, 5, -1, zeta, r);
        return res;
    }

    /**
     * Lower-level form of harmonicResponse  [rd, phase, rv, ra, tr]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] harmonicResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("harmonic_response", new String[] {"zeta", "r"}, 5, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of resonancePeak  [ratio, amplification]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param zeta measured input zeta
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] resonancePeak(Measured zeta) {
        Uncertain[] res = Propagation.measured("resonance_peak", new String[] {"zeta"}, 2, -1, zeta);
        return res;
    }

    /**
     * Lower-level form of resonancePeak  [ratio, amplification]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] resonancePeakPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("resonance_peak", new String[] {"zeta"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of freeResponse  [u, v, a]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @param u0 measured input u0
     * @param v0 measured input v0
     * @param t measured input t
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] freeResponse(MeasuredSdof sys, Measured u0, Measured v0, Measured t) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("free_response", new String[] {"omega", "zeta", "u0", "v0", "t"}, 3, -1, sys.omega(), sys.zeta(), u0, v0, t);
        return res;
    }

    /**
     * Lower-level form of freeResponse  [u, v, a]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] freeResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("free_response", new String[] {"omega", "zeta", "u0", "v0", "t"}, 3, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of stepResponse  [u, v]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @param t measured input t
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] stepResponse(MeasuredSdof sys, Measured t) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("step_response", new String[] {"omega", "zeta", "t"}, 2, -1, sys.omega(), sys.zeta(), t);
        return res;
    }

    /**
     * Lower-level form of stepResponse  [u, v]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] stepResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("step_response", new String[] {"omega", "zeta", "t"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of rectangularPulseResponse  [u, v]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @param td measured input td
     * @param t measured input t
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] rectangularPulseResponse(MeasuredSdof sys, Measured td, Measured t) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("rectangular_pulse_response", new String[] {"omega", "zeta", "td", "t"}, 2, -1, sys.omega(), sys.zeta(), td, t);
        return res;
    }

    /**
     * Lower-level form of rectangularPulseResponse  [u, v]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] rectangularPulseResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rectangular_pulse_response", new String[] {"omega", "zeta", "td", "t"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of rampStepResponse  [u, v]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @param tr measured input tr
     * @param t measured input t
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] rampStepResponse(MeasuredSdof sys, Measured tr, Measured t) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("ramp_step_response", new String[] {"omega", "zeta", "tr", "t"}, 2, -1, sys.omega(), sys.zeta(), tr, t);
        return res;
    }

    /**
     * Lower-level form of rampStepResponse  [u, v]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] rampStepResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("ramp_step_response", new String[] {"omega", "zeta", "tr", "t"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of halfSinePulseResponse  [u, v]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @param td measured input td
     * @param t measured input t
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] halfSinePulseResponse(MeasuredSdof sys, Measured td, Measured t) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("half_sine_pulse_response", new String[] {"omega", "zeta", "td", "t"}, 2, -1, sys.omega(), sys.zeta(), td, t);
        return res;
    }

    /**
     * Lower-level form of halfSinePulseResponse  [u, v]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] halfSinePulseResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("half_sine_pulse_response", new String[] {"omega", "zeta", "td", "t"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of triangularPulseResponse  [u, v]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @param td measured input td
     * @param t measured input t
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] triangularPulseResponse(MeasuredSdof sys, Measured td, Measured t) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("triangular_pulse_response", new String[] {"omega", "zeta", "td", "t"}, 2, -1, sys.omega(), sys.zeta(), td, t);
        return res;
    }

    /**
     * Lower-level form of triangularPulseResponse  [u, v]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] triangularPulseResponsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("triangular_pulse_response", new String[] {"omega", "zeta", "td", "t"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of sdofNew  [omega, zeta]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param omega measured input omega
     * @param zeta measured input zeta
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] sdofNew(Measured omega, Measured zeta) {
        Uncertain[] res = Propagation.measured("sdof_new", new String[] {"omega", "zeta"}, 2, -1, omega, zeta);
        return res;
    }

    /**
     * Lower-level form of sdofNew  [omega, zeta]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] sdofNewPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("sdof_new", new String[] {"omega", "zeta"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of sdofFromPeriod  [omega, zeta]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param period measured input period
     * @param zeta measured input zeta
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] sdofFromPeriod(Measured period, Measured zeta) {
        Uncertain[] res = Propagation.measured("sdof_from_period", new String[] {"period", "zeta"}, 2, -1, period, zeta);
        return res;
    }

    /**
     * Lower-level form of sdofFromPeriod  [omega, zeta]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] sdofFromPeriodPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("sdof_from_period", new String[] {"period", "zeta"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of sdofFromMassStiffness  [omega, zeta]: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param m measured input m
     * @param k measured input k
     * @param c measured input c
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain[] sdofFromMassStiffness(Measured m, Measured k, Measured c) {
        Uncertain[] res = Propagation.measured("sdof_from_mass_stiffness", new String[] {"m", "k", "c"}, 2, -1, m, k, c);
        return res;
    }

    /**
     * Lower-level form of sdofFromMassStiffness  [omega, zeta]: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] sdofFromMassStiffnessPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("sdof_from_mass_stiffness", new String[] {"m", "k", "c"}, 2, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of sdofPeriod: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @return the result with its standard deviation, gradient and warnings
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain sdofPeriod(MeasuredSdof sys) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("sdof_period", new String[] {"omega", "zeta"}, 1, -1, sys.omega(), sys.zeta());
        return res[0];
    }

    /**
     * Lower-level form of sdofPeriod: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] sdofPeriodPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("sdof_period", new String[] {"omega", "zeta"}, 1, -1, value, stdDev, corr);
    }

    /**
     * Uncertain form of sdofDampedOmega: the same name, one {@link Measured} for each input, in the order of the plain method.
     * The value has the same bits as the plain result.
     *
     * @param sys the system, with a measured omega and zeta
     * @return the result with its standard deviation, gradient and warnings
     * @throws DynamicsException when an input is rejected, or no output is available
     */
    public static Uncertain sdofDampedOmega(MeasuredSdof sys) {
        Objects.requireNonNull(sys, "sys");
        Uncertain[] res = Propagation.measured("sdof_damped_omega", new String[] {"omega", "zeta"}, 1, -1, sys.omega(), sys.zeta());
        return res[0];
    }

    /**
     * Lower-level form of sdofDampedOmega: arrays and an optional correlation matrix.
     *
     * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
     * @param stdDev standard deviations, one for each value
     * @param corr row-major correlation matrix, or null for independent inputs
     * @return one result for each output, in the order of the plain method
     * @throws DynamicsException when an input or the matrix is rejected, or no output is available
     */
    public static Uncertain[] sdofDampedOmegaPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("sdof_damped_omega", new String[] {"omega", "zeta"}, 1, -1, value, stdDev, corr);
    }
}
