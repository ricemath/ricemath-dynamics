package com.ricemath.dynamics;

/** Small helpers shared by the test programs. */
final class Check {
    private Check() {
    }

    static void that(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    static float[] f(double[] x) {
        float[] r = new float[x.length];
        for (int i = 0; i < x.length; i++) {
            r[i] = (float) x[i];
        }
        return r;
    }

    static double[] d(float[] x) {
        double[] r = new double[x.length];
        for (int i = 0; i < x.length; i++) {
            r[i] = x[i];
        }
        return r;
    }

    static double[] join(double[] a, double[] b) {
        double[] r = new double[a.length + b.length];
        System.arraycopy(a, 0, r, 0, a.length);
        System.arraycopy(b, 0, r, a.length, b.length);
        return r;
    }

    /** The float result must agree with the double result to a loose relative bound. */
    static void agree(String name, double[] wide, double[] narrow) {
        that(wide.length == narrow.length && wide.length > 0, name + ": length");
        double scale = 1;
        for (double v : wide) {
            scale = Math.max(scale, Math.abs(v));
        }
        for (int i = 0; i < wide.length; i++) {
            that(Double.isFinite(wide[i]) && Math.abs(wide[i] - narrow[i]) <= 2e-3 * scale,
                    name + ": value " + i + " " + wide[i] + " vs " + narrow[i]);
        }
    }
}
