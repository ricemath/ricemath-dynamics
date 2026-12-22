package com.ricemath.dynamics;

/** The example of java/README.md. */
public final class ReadmeExample {
    private ReadmeExample() {
    }

    /**
     * Prints the example output.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Sdof tank = Dynamics.sdofFromPeriod(0.5, 0.05);
        double[] state = Dynamics.freeResponse(tank, 1.0, 0.0, 0.25);
        System.out.printf("omega = %.4f%n", tank.omega());
        System.out.printf("u = %.4f, v = %.4f, a = %.4f%n", state[0], state[1], state[2]);
        try {
            Dynamics.sdofFromPeriod(-1.0, 0.05);
        } catch (DynamicsException e) {
            System.out.println("kind = " + e.kind() + ", field = " + e.field());
        }
    }
}
