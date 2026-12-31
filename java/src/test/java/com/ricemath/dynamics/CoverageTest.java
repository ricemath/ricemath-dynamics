package com.ricemath.dynamics;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method, or a named reason in java/README.md. */
public final class CoverageTest {
    private static final Set<String> EXCEPTIONS = Set.of("rm_dynamics_error_kind", "rm_dynamics_error_kind_name",
        "rm_dynamics_rayleigh_ratio_batch",
        "rm_dynamics_rayleigh_ratio_batch_f32",
        "rm_dynamics_rayleigh_ratio_batch_ratio",
        "rm_dynamics_rayleigh_ratio_batch_i64",
        "rm_dynamics_cqc_correlation_batch",
        "rm_dynamics_cqc_correlation_batch_f32",
        "rm_dynamics_cqc_correlation_batch_ratio",
        "rm_dynamics_cqc_correlation_batch_i64");

    private CoverageTest() {
    }

    static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(p[i].substring(0, 1).toUpperCase(Locale.ROOT)).append(p[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws IOException when the header or the page cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of(System.getProperty("ricemath.header", "capi/include/ricemath_dynamics.h")));
        String readme = Files.readString(Path.of(System.getProperty("ricemath.readme", "java/README.md")));
        Matcher m = Pattern.compile("(?m)^[a-z0-9_ *]*?\\b(rm_dynamics_[a-z0-9_]+)\\(.*\\);$").matcher(header);
        List<String> names = new ArrayList<>();
        while (m.find()) {
            names.add(m.group(1));
        }
        Check.that(names.size() > 80, "header functions found: " + names.size());
        Method[] methods = Dynamics.class.getDeclaredMethods();
        int covered = 0;
        for (String name : names) {
            boolean f32 = name.endsWith("_f32");
            String javaName = camel(name.substring("rm_dynamics_".length(), name.length() - (f32 ? 4 : 0)));
            boolean found = false;
            for (Method method : methods) {
                if (!method.getName().equals(javaName) || !java.lang.reflect.Modifier.isPublic(method.getModifiers())) {
                    continue;
                }
                boolean narrow = false;
                for (Class<?> t : method.getParameterTypes()) {
                    narrow |= t == float.class || t == float[].class || t == SdofF32.class;
                }
                boolean wide = !narrow;
                if (!f32 && wide) {
                    found = true;
                } else if (f32 && narrow) {
                    found = true;
                }
            }
            if (found) {
                covered++;
            } else {
                Check.that(EXCEPTIONS.contains(name), name + " has no Java method " + javaName + " and is not in the exception list");
                Check.that(readme.contains(name) && readme.contains("Not in Java:"),
                        name + " has no named reason in java/README.md");
            }
        }
        System.out.println("CoverageTest ok: " + covered + " of " + names.size() + " functions have a Java method");
    }
}
