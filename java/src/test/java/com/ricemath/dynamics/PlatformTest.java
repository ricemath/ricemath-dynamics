package com.ricemath.dynamics;

/** The loader names a platform that the jar does not hold, and the property that overrides it. */
public final class PlatformTest {
    private PlatformTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Check.that(Natives.platform("Linux", "amd64").equals("linux-x86_64"), "linux-x86_64");
        Check.that(Natives.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos-aarch64");
        Check.that(Natives.resourcePath("Windows 11", "amd64").equals("/native/windows-x86_64/ricemath_dynamics_capi.dll"),
                "windows path");
        try {
            Natives.platform("Linux", "riscv64");
            throw new AssertionError("no error");
        } catch (DynamicsException e) {
            Check.that(e.getMessage().contains("Linux-riscv64"), "names the platform: " + e.getMessage());
            Check.that(e.getMessage().contains("ricemath.dynamics.lib"), "names the property: " + e.getMessage());
        }
        System.out.println("PlatformTest ok");
    }
}
