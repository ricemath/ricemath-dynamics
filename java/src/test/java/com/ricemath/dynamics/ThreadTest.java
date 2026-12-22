package com.ricemath.dynamics;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Four threads call the library at the same time and every result equals the single-thread result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        Sdof s = new Sdof(6.28, 0.05);
        double[] p = new double[400];
        for (int i = 0; i < p.length; i++) {
            p[i] = Math.sin(0.05 * i);
        }
        double[] init = {0, 0};
        double[] k = {3000, -1000, -1000, 1000};
        double[] m = {2, 0, 0, 1};
        double[] wantHistory = Dynamics.newmark(s, 0.5, 0.25, 0.01, p, init);
        Modes wantModes = Dynamics.modes(k, m, 2);
        ExecutorService pool = Executors.newFixedThreadPool(4);
        List<Future<Integer>> jobs = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Callable<Integer> job = () -> {
                for (int i = 0; i < 300; i++) {
                    Check.that(Arrays.equals(wantHistory, Dynamics.newmark(s, 0.5, 0.25, 0.01, p, init)),
                            "history differs");
                    Modes r = Dynamics.modes(k, m, 2);
                    Check.that(Arrays.equals(wantModes.omega2(), r.omega2()) && Arrays.equals(wantModes.phi(), r.phi()),
                            "modes differ");
                }
                return 1;
            };
            jobs.add(pool.submit(job));
        }
        int done = 0;
        for (Future<Integer> f : jobs) {
            done += f.get();
        }
        pool.shutdown();
        Check.that(done == 4, "threads finished");
        System.out.println("ThreadTest ok: 4 threads");
    }
}
