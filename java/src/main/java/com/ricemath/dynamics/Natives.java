package com.ricemath.dynamics;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** Loader, calls and memory helpers. Not public API. */
@SuppressWarnings("restricted")
final class Natives {
    private static final String PROPERTY = "ricemath.dynamics.lib";
    private static final String ENVIRONMENT = "RICEMATH_DYNAMICS_LIB";
    private static final long DETAIL_SIZE = 208;
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Natives() {
    }

    static String fileName() {
        return fileName(System.getProperty("os.name", ""));
    }

    static String fileName(String osName) {
        String os = osName.toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "ricemath_dynamics_capi.dll";
        }
        return os.contains("mac") ? "libricemath_dynamics_capi.dylib" : "libricemath_dynamics_capi.so";
    }

    /** Platform name such as linux-x86_64. An unknown platform gives an error that names it and the property. */
    static String platform(String osName, String archName) {
        String os = osName.toLowerCase(Locale.ROOT);
        String arch = archName.toLowerCase(Locale.ROOT);
        String o = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : os.contains("linux") ? "linux" : null;
        String a = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : null;
        if (o == null || a == null) {
            throw unsupported(osName + "-" + archName);
        }
        return o + "-" + a;
    }

    /** Text of a C string that the library owns (a static text). */
    static String text(MemorySegment p) {
        return p.reinterpret(512).getString(0);
    }

    static DynamicsException unsupported(String platform) {
        return new DynamicsException(ErrorKind.LIBRARY_UNAVAILABLE, "", "this jar holds no library for the platform "
                + platform + ". Set the system property " + PROPERTY + " to the path of a library built for it");
    }

    /** Path of the library inside the jar for a platform. */
    static String resourcePath(String osName, String archName) {
        return "/native/" + platform(osName, archName) + "/" + fileName(osName);
    }

    private static SymbolLookup load() {
        List<String> tried = new ArrayList<>();
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(property), Arena.global());
            } catch (RuntimeException e) {
                tried.add("property " + PROPERTY + "=" + property + " (" + e.getMessage() + ")");
            }
        }
        String env = System.getenv(ENVIRONMENT);
        if (env != null && !env.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(env), Arena.global());
            } catch (RuntimeException e) {
                tried.add("environment variable " + ENVIRONMENT + "=" + env + " (" + e.getMessage() + ")");
            }
        }
        String osName = System.getProperty("os.name", "");
        String archName = System.getProperty("os.arch", "");
        Path temp = null;
        try {
            String resource = resourcePath(osName, archName);
            try (InputStream in = Natives.class.getResourceAsStream(resource)) {
                if (in == null) {
                    tried.add(unsupported(platform(osName, archName)).getMessage());
                } else {
                    temp = Files.createTempDirectory("ricemath-dynamics");
                    Path file = temp.resolve(fileName());
                    Files.copy(in, file);
                    SymbolLookup found = SymbolLookup.libraryLookup(file, Arena.global());
                    removeAtExit(file, temp);
                    return found;
                }
            }
        } catch (IOException | RuntimeException e) {
            tried.add("library packed in the jar (" + e.getMessage() + ")");
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (RuntimeException e) {
            tried.add("system library path (" + e.getMessage() + ")");
        }
        throw new DynamicsException(ErrorKind.LIBRARY_UNAVAILABLE, "", "cannot load " + fileName()
                + ". Set the system property " + PROPERTY + " or the environment variable " + ENVIRONMENT
                + " to the path of the file " + fileName() + ". Tried: " + String.join("; ", tried));
    }

    private static void removeAtExit(Path file, Path dir) {
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            try {
                Files.deleteIfExists(file);
                Files.deleteIfExists(dir);
            } catch (IOException e) {
                file.toFile().deleteOnExit();
                dir.toFile().deleteOnExit();
            }
        }));
    }

    private static SymbolLookup lookup() {
        SymbolLookup l = lookup;
        if (l == null) {
            synchronized (Natives.class) {
                l = lookup;
                if (l == null) {
                    l = load();
                    lookup = l;
                }
            }
        }
        return l;
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'i' -> ValueLayout.JAVA_INT;
            case 'j' -> ValueLayout.JAVA_LONG;
            case 'p' -> ValueLayout.ADDRESS;
            default -> throw new IllegalArgumentException("bad signature letter " + c);
        };
    }

    /** Signature: the return letter, a colon, then one letter per argument (d f i j p). */
    static MethodHandle handle(String name, String signature) {
        return HANDLES.computeIfAbsent(name, key -> {
            MemorySegment address = lookup().find(key).orElseThrow(() -> new DynamicsException(
                    ErrorKind.LIBRARY_UNAVAILABLE, "", "the library has no function " + key));
            int colon = signature.indexOf(':');
            MemoryLayout[] args = new MemoryLayout[signature.length() - colon - 1];
            for (int i = 0; i < args.length; i++) {
                args[i] = layout(signature.charAt(colon + 1 + i));
            }
            return Linker.nativeLinker().downcallHandle(address, FunctionDescriptor.of(layout(signature.charAt(0)), args));
        });
    }

    static RuntimeException rethrow(Throwable t) {
        if (t instanceof RuntimeException r) {
            return r;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException(t);
    }

    static long size(String name, int n) {
        if (n < 0) {
            throw new DynamicsException(ErrorKind.INVALID_ARGUMENT, name, name + " is negative");
        }
        return n;
    }

    static int count(String name, int n) {
        size(name, n);
        return n;
    }

    static void length(String name, int have, long want) {
        if (have != want) {
            throw new DynamicsException(ErrorKind.INVALID_ARGUMENT, name,
                    name + " has " + have + " values but needs " + want);
        }
    }

    private static MemorySegment room(Arena arena, long bytes) {
        return arena.allocate(Math.max(bytes, 8), 8);
    }

    static MemorySegment alloc(Arena arena, int elementBytes, long count) {
        return room(arena, Math.multiplyExact(count, (long) elementBytes));
    }

    static MemorySegment in(Arena arena, double[] x) {
        MemorySegment s = room(arena, 8L * x.length);
        MemorySegment.copy(x, 0, s, ValueLayout.JAVA_DOUBLE, 0, x.length);
        return s;
    }

    static MemorySegment in(Arena arena, float[] x) {
        MemorySegment s = room(arena, 4L * x.length);
        MemorySegment.copy(x, 0, s, ValueLayout.JAVA_FLOAT, 0, x.length);
        return s;
    }

    static MemorySegment sdof(Arena arena, Sdof s) {
        MemorySegment m = arena.allocate(16, 8);
        m.set(ValueLayout.JAVA_DOUBLE, 0, s.omega());
        m.set(ValueLayout.JAVA_DOUBLE, 8, s.zeta());
        return m;
    }

    static MemorySegment sdof(Arena arena, SdofF32 s) {
        MemorySegment m = arena.allocate(8, 4);
        m.set(ValueLayout.JAVA_FLOAT, 0, s.omega());
        m.set(ValueLayout.JAVA_FLOAT, 4, s.zeta());
        return m;
    }

    static MemorySegment detail(Arena arena) {
        return arena.allocate(DETAIL_SIZE, 8);
    }

    private static String text(MemorySegment d, long offset, long max) {
        int len = 0;
        while (len < max && d.get(ValueLayout.JAVA_BYTE, offset + len) != 0) {
            len++;
        }
        byte[] bytes = new byte[len];
        MemorySegment.copy(d, ValueLayout.JAVA_BYTE, offset, bytes, 0, len);
        return new String(bytes, java.nio.charset.StandardCharsets.UTF_8);
    }

    /** Turns a nonzero status into an exception; the number never leaves this class. */
    static void check(int code, MemorySegment d) {
        if (code == 0) {
            return;
        }
        int k = code & 0xFF;
        ErrorKind kind = k >= 1 && k <= 7 ? ErrorKind.values()[k - 1] : switch (k) {
            case 8 -> ErrorKind.BAD_STD_DEV;
            case 9 -> ErrorKind.BAD_CORRELATION;
            case 10 -> ErrorKind.UNAVAILABLE;
            default -> ErrorKind.UNKNOWN_ERROR;
        };
        int position = (code >>> 8) - 1;
        throw new DynamicsException(kind, position, d.get(ValueLayout.JAVA_INT, 0), d.get(ValueLayout.JAVA_INT, 4),
                d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16), d.get(ValueLayout.JAVA_LONG, 24),
                d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40), text(d, 48, 32),
                text(d, 80, 128));
    }
}
