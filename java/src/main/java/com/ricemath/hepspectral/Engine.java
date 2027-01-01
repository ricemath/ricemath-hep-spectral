package com.ricemath.hepspectral;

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
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** The calls into the C library. Each call has its own confined arena. */
@SuppressWarnings("restricted")
final class Engine {
    private static final String LIB = "ricemath_hep_spectral_capi";
    private static final String PROPERTY = "ricemath.hep-spectral.lib";
    private static final String ENVIRONMENT = "RICEMATH_HEP_SPECTRAL_LIB";
    private static final long BUFFER_LIMIT = 1L << 26;
    private static final int DETAIL_BYTES = 280;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final MemoryLayout PAIR64 = MemoryLayout.structLayout(ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout PAIR32 = MemoryLayout.structLayout(ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT);
    private static volatile SymbolLookup lookup;

    private Engine() {
    }

    // ---- loader ----

    private static SymbolLookup lookup() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (Engine.class) {
                found = lookup;
                if (found == null) {
                    found = load();
                    lookup = found;
                }
            }
        }
        return found;
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName(LIB);
        String path = System.getProperty(PROPERTY);
        if (path != null && !path.isEmpty()) {
            SymbolLookup l = tryPath(Path.of(path));
            if (l != null) {
                return l;
            }
        }
        String env = System.getenv(ENVIRONMENT);
        if (env != null && !env.isEmpty()) {
            SymbolLookup l = tryPath(Path.of(env));
            if (l != null) {
                return l;
            }
        }
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        String resource = "/native/" + platform + "/" + file;
        try (InputStream in = Engine.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("hepspectral");
                Path target = dir.resolve(file);
                target.toFile().deleteOnExit();
                dir.toFile().deleteOnExit();
                Files.copy(in, target, StandardCopyOption.REPLACE_EXISTING);
                SymbolLookup l = tryPath(target);
                if (l != null) {
                    return l;
                }
            }
        } catch (IOException ignored) {
            // fall through to the system library path
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException ignored) {
            throw new UnsatisfiedLinkError(missingMessage(platform, file));
        }
    }

    /** The platform name of the jar folder: os and arch, for example linux-x86_64. */
    static String platform(String osName, String osArch) {
        String n = osName.toLowerCase(java.util.Locale.ROOT);
        String os = n.contains("win") ? "windows" : n.contains("mac") || n.contains("darwin") ? "macos"
                : n.contains("linux") ? "linux" : n.replace(' ', '_');
        String a = osArch.toLowerCase(java.util.Locale.ROOT);
        String arch = a.equals("amd64") || a.equals("x86_64") ? "x86_64"
                : a.equals("aarch64") || a.equals("arm64") ? "aarch64" : a;
        return os + "-" + arch;
    }

    /** The error text when no library is found for a platform. */
    static String missingMessage(String platform, String file) {
        return "cannot load the native library " + file + " for the platform " + platform
                + ": the jar holds no native/" + platform + "/" + file + "; set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the path of " + file;
    }

    private static SymbolLookup tryPath(Path p) {
        try {
            return SymbolLookup.libraryLookup(p, Arena.global());
        } catch (IllegalArgumentException | UnsupportedOperationException e) {
            return null;
        }
    }

    // ---- request builder ----

    /** A by-value argument structure, built from flat fields with natural alignment. */
    static final class Req {
        final Arena arena;
        final boolean f32;
        private final List<Object[]> items = new ArrayList<>();

        Req(Arena arena, boolean f32) {
            this.arena = arena;
            this.f32 = f32;
        }

        int es() {
            return f32 ? 4 : 8;
        }

        private Req add(char type, Object value) {
            items.add(new Object[] {type, value});
            return this;
        }

        Req e(double v) {
            return add('e', v);
        }

        Req z(long v) {
            return add('z', v);
        }

        Req p(MemorySegment s) {
            return add('p', s);
        }


        Req vec(double[] v) {
            MemorySegment s = arena.allocate((long) Math.max(v.length, 1) * es(), 8);
            for (int i = 0; i < v.length; i++) {
                put(s, i, v[i]);
            }
            return p(s).z(v.length);
        }

        Req tri(String name, double[][] v) {
            MemorySegment s = arena.allocate((long) Math.max(v.length, 1) * 3 * es(), 8);
            for (int i = 0; i < v.length; i++) {
                if (v[i].length != 3) {
                    throw new HepSpectralException(HepSpectralException.Kind.LENGTH, name,
                            "each vector must have three components");
                }
                for (int j = 0; j < 3; j++) {
                    put(s, 3L * i + j, v[i][j]);
                }
            }
            return p(s).z(v.length);
        }

        Req shape(String name, int[] s) {
            if (s.length != 2) {
                throw new HepSpectralException(HepSpectralException.Kind.LENGTH, name, "must have two dimensions");
            }
            return z(count(name, s[0])).z(count(name, s[1]));
        }

        Req langaus(String name, double[] v) {
            if (v.length != 3) {
                throw new HepSpectralException(HepSpectralException.Kind.LENGTH, name,
                        "needs three values: location, width and sigma");
            }
            return e(v[0]).e(v[1]).e(v[2]);
        }

        Req limits(HepSpectral.Limits l) {
            return add('l', new double[] {l.tolerance(), l.tMax(), count("limits", l.maxPanels())});
        }

        Out out(long n) {
            long size = count("n", n);
            if (size > BUFFER_LIMIT) {
                throw new HepSpectralException(HepSpectralException.Kind.OVERFLOW, "n", "exceeds the buffer limit");
            }
            Out o = new Out(this, (int) size);
            p(o.data).p(o.staging).z(size);
            return o;
        }

        MemorySegment result(long bytes) {
            MemorySegment s = arena.allocate(bytes, 8);
            p(s);
            return s;
        }

        void put(MemorySegment s, long index, double v) {
            if (f32) {
                s.setAtIndex(ValueLayout.JAVA_FLOAT, index, (float) v);
            } else {
                s.setAtIndex(ValueLayout.JAVA_DOUBLE, index, v);
            }
        }

        double get(MemorySegment s, long index) {
            return f32 ? s.getAtIndex(ValueLayout.JAVA_FLOAT, index) : s.getAtIndex(ValueLayout.JAVA_DOUBLE, index);
        }

        private long alignOf(char type) {
            return type == 'e' ? es() : 8;
        }

        private long sizeOf(char type) {
            return type == 'l' ? (f32 ? 16 : 24) : alignOf(type);
        }

        private MemoryLayout limitsLayout() {
            MemoryLayout e = f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
            return MemoryLayout.structLayout(e, e, ValueLayout.JAVA_LONG);
        }

        MemoryLayout layout() {
            List<MemoryLayout> parts = new ArrayList<>();
            long offset = 0;
            long maxAlign = 1;
            for (Object[] item : items) {
                char type = (Character) item[0];
                long align = alignOf(type);
                long pad = (align - offset % align) % align;
                if (pad > 0) {
                    parts.add(MemoryLayout.paddingLayout(pad));
                    offset += pad;
                }
                maxAlign = Math.max(maxAlign, align);
                parts.add(switch (type) {
                    case 'e' -> f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
                    case 'z' -> ValueLayout.JAVA_LONG;
                    case 'l' -> limitsLayout();
                    default -> ValueLayout.ADDRESS;
                });
                offset += sizeOf(type);
            }
            long tail = (maxAlign - offset % maxAlign) % maxAlign;
            if (tail > 0) {
                parts.add(MemoryLayout.paddingLayout(tail));
            }
            return MemoryLayout.structLayout(parts.toArray(new MemoryLayout[0]));
        }

        MemorySegment build(MemoryLayout layout) {
            MemorySegment s = arena.allocate(layout);
            long offset = 0;
            for (Object[] item : items) {
                char type = (Character) item[0];
                long align = alignOf(type);
                offset += (align - offset % align) % align;
                switch (type) {
                    case 'e' -> {
                        if (f32) {
                            s.set(ValueLayout.JAVA_FLOAT, offset, (float) (double) (Double) item[1]);
                        } else {
                            s.set(ValueLayout.JAVA_DOUBLE, offset, (Double) item[1]);
                        }
                    }
                    case 'z' -> s.set(ValueLayout.JAVA_LONG, offset, (Long) item[1]);
                    case 'l' -> {
                        double[] v = (double[]) item[1];
                        long step = f32 ? 4 : 8;
                        if (f32) {
                            s.set(ValueLayout.JAVA_FLOAT, offset, (float) v[0]);
                            s.set(ValueLayout.JAVA_FLOAT, offset + step, (float) v[1]);
                        } else {
                            s.set(ValueLayout.JAVA_DOUBLE, offset, v[0]);
                            s.set(ValueLayout.JAVA_DOUBLE, offset + step, v[1]);
                        }
                        s.set(ValueLayout.JAVA_LONG, offset + 2 * step, (long) v[2]);
                    }
                    default -> s.set(ValueLayout.ADDRESS, offset, (MemorySegment) item[1]);
                }
                offset += sizeOf(type);
            }
            return s;
        }
    }

    /** An output buffer with its staging buffer. */
    static final class Out {
        final Req req;
        final int n;
        final MemorySegment data;
        final MemorySegment staging;

        Out(Req req, int n) {
            this.req = req;
            this.n = n;
            long bytes = (long) Math.max(n, 1) * req.es();
            this.data = req.arena.allocate(bytes, 8);
            this.staging = req.arena.allocate(bytes, 8);
        }

        double[] read() {
            double[] v = new double[n];
            for (int i = 0; i < n; i++) {
                v[i] = req.get(data, i);
            }
            return v;
        }
    }

    static long count(String name, long v) {
        if (v < 0) {
            throw new HepSpectralException(HepSpectralException.Kind.INVALID, name, "must not be negative");
        }
        return v;
    }

    // ---- the call ----

    static void run(String base, Req r) {
        String symbol = "rm_hepspectral_" + base + (r.f32 ? "_f32" : "");
        MemoryLayout layout = r.layout();
        MethodHandle h = HANDLES.computeIfAbsent(symbol, s -> LINKER.downcallHandle(
                lookup().find(s).orElseThrow(() -> new UnsatisfiedLinkError("missing symbol " + s)),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, layout, ValueLayout.ADDRESS)));
        MemorySegment struct = r.build(layout);
        MemorySegment detail = r.arena.allocate(DETAIL_BYTES, 8);
        int code;
        try {
            code = (int) h.invokeExact(struct, detail);
        } catch (Throwable t) {
            throw new IllegalStateException("native call failed: " + symbol, t);
        }
        if (code != 0) {
            long nameLen = Math.min(detail.get(ValueLayout.JAVA_LONG, 264), 64);
            long reasonLen = Math.min(detail.get(ValueLayout.JAVA_LONG, 272), 192);
            String name = new String(detail.asSlice(4, nameLen).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
            String reason = new String(detail.asSlice(68, reasonLen).toArray(ValueLayout.JAVA_BYTE),
                    StandardCharsets.UTF_8);
            throw new HepSpectralException(HepSpectralException.kindOf(code), name, reason);
        }
    }

    // ---- callbacks ----

    /** The state of one callback: the Java function, a result slot and the first exception. */
    static final class State {
        final HepSpectral.Characteristic phi;
        final HepSpectral.Integrand integrand;
        final MemorySegment slot;
        Throwable error;

        State(Arena arena, HepSpectral.Characteristic phi, HepSpectral.Integrand integrand) {
            this.phi = phi;
            this.integrand = integrand;
            this.slot = arena.allocate(16, 8);
        }

        void rethrow() {
            if (error instanceof RuntimeException e) {
                throw e;
            }
            if (error instanceof Error e) {
                throw e;
            }
            if (error != null) {
                throw new IllegalStateException(error);
            }
        }
    }

    static MemorySegment phi64(State s, double t, MemorySegment context) {
        double re = Double.NaN;
        double im = Double.NaN;
        if (s.error == null) {
            try {
                HepSpectral.Complex c = s.phi.apply(t);
                re = c.re();
                im = c.im();
            } catch (Throwable e) {
                s.error = e;
            }
        }
        s.slot.set(ValueLayout.JAVA_DOUBLE, 0, re);
        s.slot.set(ValueLayout.JAVA_DOUBLE, 8, im);
        return s.slot;
    }

    static MemorySegment phi32(State s, float t, MemorySegment context) {
        float re = Float.NaN;
        float im = Float.NaN;
        if (s.error == null) {
            try {
                HepSpectral.Complex c = s.phi.apply(t);
                re = (float) c.re();
                im = (float) c.im();
            } catch (Throwable e) {
                s.error = e;
            }
        }
        s.slot.set(ValueLayout.JAVA_FLOAT, 0, re);
        s.slot.set(ValueLayout.JAVA_FLOAT, 4, im);
        return s.slot;
    }

    static double integrand64(State s, double b, MemorySegment context) {
        if (s.error == null) {
            try {
                return s.integrand.apply(b);
            } catch (Throwable e) {
                s.error = e;
            }
        }
        return Double.NaN;
    }

    static float integrand32(State s, float b, MemorySegment context) {
        if (s.error == null) {
            try {
                return (float) s.integrand.apply(b);
            } catch (Throwable e) {
                s.error = e;
            }
        }
        return Float.NaN;
    }

    private static MemorySegment stub(Arena arena, State s, String method, boolean f32, boolean pair) {
        try {
            Class<?> element = f32 ? float.class : double.class;
            Class<?> ret = pair ? MemorySegment.class : element;
            MethodHandle target = MethodHandles.lookup().findStatic(Engine.class, method,
                    MethodType.methodType(ret, State.class, element, MemorySegment.class));
            target = MethodHandles.insertArguments(target, 0, s);
            MemoryLayout ev = f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
            FunctionDescriptor fd = FunctionDescriptor.of(pair ? (f32 ? PAIR32 : PAIR64) : ev, ev,
                    ValueLayout.ADDRESS);
            return LINKER.upcallStub(target, fd, arena);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    // ---- functions ----

    static long smearScratchLen(boolean f, long n, double step, double resolution) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).z(count("n", n)).e(step).e(resolution);
            MemorySegment res = r.result(8);
            run("smear_scratch_len", r);
            return res.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    static long smearKernelScratchLen(boolean f, long n, long kernelLen) {
        return lengths(f, "smear_kernel_scratch_len", n, kernelLen);
    }

    static long compoundPoissonScratchLen(boolean f, long n, long singleLen) {
        return lengths(f, "compound_poisson_scratch_len", n, singleLen);
    }

    private static long lengths(boolean f, String base, long a, long b) {
        try (Arena arena = Arena.ofConfined()) {
            Req r = new Req(arena, f).z(count("n", a)).z(count("length", b));
            MemorySegment res = r.result(8);
            run(base, r);
            return res.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    static double[] smear(boolean f, double[] density, double step, double resolution) {
        long scratch = smearScratchLen(f, density.length, step, resolution);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(density).e(step).e(resolution);
            Out out = r.out(density.length);
            r.out(scratch);
            run("smear", r);
            return out.read();
        }
    }

    static HepSpectral.Uncertain smearU(boolean f, double[] density, double[] stdDev, double step, double resolution) {
        long scratch = smearScratchLen(f, density.length, step, resolution);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(density).vec(stdDev).e(step).e(resolution);
            Out out = r.out(density.length);
            Out dev = r.out(density.length);
            r.out(scratch);
            run("smear_u", r);
            return new HepSpectral.Uncertain(out.read(), dev.read());
        }
    }

    static double[] smearKernel(boolean f, double[] density, double[] kernel) {
        long scratch = smearKernelScratchLen(f, density.length, kernel.length);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(density).vec(kernel);
            Out out = r.out(density.length);
            r.out(scratch);
            run("smear_kernel", r);
            return out.read();
        }
    }

    static HepSpectral.Uncertain smearKernelU(boolean f, double[] density, double[] stdDev, double[] kernel) {
        long scratch = smearKernelScratchLen(f, density.length, kernel.length);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(density).vec(stdDev).vec(kernel);
            Out out = r.out(density.length);
            Out dev = r.out(density.length);
            r.out(scratch);
            run("smear_kernel_u", r);
            return new HepSpectral.Uncertain(out.read(), dev.read());
        }
    }

    private static double langausScalar(boolean f, String base, double x, double[] parameters) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).e(x).langaus("parameters", parameters);
            MemorySegment res = r.result(8);
            run(base, r);
            return r.get(res, 0);
        }
    }

    static double langausPdf(boolean f, double x, double[] parameters) {
        return langausScalar(f, "langaus_pdf", x, parameters);
    }

    static double langausCdf(boolean f, double x, double[] parameters) {
        return langausScalar(f, "langaus_cdf", x, parameters);
    }

    static void langausBatch(String base, double[] x, double[] parameters, double[] result) {
        if (result.length != x.length) {
            throw new HepSpectralException(HepSpectralException.Kind.LENGTH, "out",
                    "must have the same length as x");
        }
        try (Arena arena = Arena.ofConfined()) {
            Req r = new Req(arena, false).vec(x).langaus("parameters", parameters);
            Out out = new Out(r, x.length);
            r.p(out.data);
            try {
                run(base, r);
            } finally {
                System.arraycopy(out.read(), 0, result, 0, result.length);
            }
        }
    }

    static double langausMode(boolean f, double[] parameters) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).langaus("parameters", parameters);
            MemorySegment res = r.result(8);
            run("langaus_mode", r);
            return r.get(res, 0);
        }
    }

    private static HepSpectral.Pair langausU(boolean f, String base, double x, double[] parameters, double[] stdDev) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).e(x).langaus("parameters", parameters).langaus("std_dev", stdDev);
            MemorySegment res = r.result(16);
            run(base, r);
            return new HepSpectral.Pair(r.get(res, 0), r.get(res, 1));
        }
    }

    static HepSpectral.Pair langausPdfU(boolean f, double x, double[] parameters, double[] stdDev) {
        return langausU(f, "langaus_pdf_u", x, parameters, stdDev);
    }

    static HepSpectral.Pair langausCdfU(boolean f, double x, double[] parameters, double[] stdDev) {
        return langausU(f, "langaus_cdf_u", x, parameters, stdDev);
    }

    static double[] foxWolfram(boolean f, double[][] momenta, long moments) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).tri("momenta", momenta);
            Out out = r.out(moments);
            run("fox_wolfram", r);
            return out.read();
        }
    }

    static HepSpectral.Uncertain foxWolframU(boolean f, double[][] momenta, double[][] stdDev, long moments) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).tri("momenta", momenta).tri("std_dev", stdDev);
            Out out = r.out(moments);
            Out dev = r.out(moments);
            run("fox_wolfram_u", r);
            return new HepSpectral.Uncertain(out.read(), dev.read());
        }
    }

    static double[] jetImageFilter(boolean f, double[] image, int[] shape, double[] kernel, int[] kernelShape) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(image).shape("shape", shape).vec(kernel).shape("kernel_shape", kernelShape);
            Out out = r.out(image.length);
            r.out(shape[1]);
            run("jet_image_filter", r);
            return out.read();
        }
    }

    static HepSpectral.Uncertain jetImageFilterU(boolean f, double[] image, double[] stdDev, int[] shape,
            double[] kernel, int[] kernelShape) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(image).vec(stdDev).shape("shape", shape).vec(kernel)
                    .shape("kernel_shape", kernelShape);
            Out out = r.out(image.length);
            Out dev = r.out(image.length);
            r.out(shape[1]);
            run("jet_image_filter_u", r);
            return new HepSpectral.Uncertain(out.read(), dev.read());
        }
    }

    private static HepSpectral.Inverted invert(boolean f, String base, HepSpectral.Characteristic phi, double x,
            HepSpectral.Limits limits) {
        try (Arena a = Arena.ofConfined()) {
            State s = new State(a, phi, null);
            MemorySegment stub = stub(a, s, f ? "phi32" : "phi64", f, true);
            Req r = new Req(a, f).p(stub).p(MemorySegment.NULL).e(x).limits(limits);
            MemorySegment res = r.result(16);
            try {
                run(base, r);
            } catch (HepSpectralException e) {
                s.rethrow();
                throw e;
            }
            s.rethrow();
            return new HepSpectral.Inverted(r.get(res, 0), r.get(res, 1));
        }
    }

    static HepSpectral.Inverted densityAt(boolean f, HepSpectral.Characteristic phi, double x,
            HepSpectral.Limits limits) {
        return invert(f, "density_at", phi, x, limits);
    }

    static HepSpectral.Inverted distributionAt(boolean f, HepSpectral.Characteristic phi, double x,
            HepSpectral.Limits limits) {
        return invert(f, "distribution_at", phi, x, limits);
    }

    static HepSpectral.Inverted transverseMomentum(boolean f, HepSpectral.Integrand fn, double q, double step,
            long terms) {
        try (Arena a = Arena.ofConfined()) {
            State s = new State(a, null, fn);
            MemorySegment stub = stub(a, s, f ? "integrand32" : "integrand64", f, false);
            Req r = new Req(a, f).p(stub).p(MemorySegment.NULL).e(q).e(step).z(count("terms", terms));
            MemorySegment res = r.result(16);
            try {
                run("transverse_momentum", r);
            } catch (HepSpectralException e) {
                s.rethrow();
                throw e;
            }
            s.rethrow();
            return new HepSpectral.Inverted(r.get(res, 0), r.get(res, 1));
        }
    }

    static double[] compoundPoisson(boolean f, double mean, double[] single, long n) {
        long scratch = compoundPoissonScratchLen(f, n, single.length);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).e(mean).vec(single);
            Out out = r.out(n);
            r.out(scratch);
            run("compound_poisson", r);
            return out.read();
        }
    }

    static double[] compoundPoissonPanjer(boolean f, double mean, double[] single, long n) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).e(mean).vec(single);
            Out out = r.out(n);
            run("compound_poisson_panjer", r);
            return out.read();
        }
    }

    static HepSpectral.Uncertain compoundPoissonU(boolean f, double mean, double[] single, double stdMean,
            double[] stdSingle, long n) {
        long scratch = compoundPoissonScratchLen(f, n, single.length);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).e(mean).vec(single).e(stdMean).vec(stdSingle);
            Out out = r.out(n);
            Out dev = r.out(n);
            r.out(scratch);
            run("compound_poisson_u", r);
            return new HepSpectral.Uncertain(out.read(), dev.read());
        }
    }

    static HepSpectral.OptimalFilterResult optimalFilter(boolean f, double[] pulse, double[] slope,
            double[] covariance) {
        long size = pulse.length;
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(pulse).vec(slope).vec(covariance);
            Out aw = r.out(size);
            Out tw = r.out(size);
            r.out(size * size + 2 * size);
            MemorySegment res = r.result(16);
            run("optimal_filter", r);
            return new HepSpectral.OptimalFilterResult(aw.read(), tw.read(), r.get(res, 0), r.get(res, 1));
        }
    }

    static HepSpectral.Pair applyFilter(boolean f, double[] samples, double[] amplitudeWeights,
            double[] timeWeights) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(samples).vec(amplitudeWeights).vec(timeWeights);
            MemorySegment res = r.result(16);
            run("apply_filter", r);
            return new HepSpectral.Pair(r.get(res, 0), r.get(res, 1));
        }
    }

    static HepSpectral.Quad applyFilterU(boolean f, double[] samples, double[] amplitudeWeights,
            double[] timeWeights, double[] stdDev) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(samples).vec(amplitudeWeights).vec(timeWeights).vec(stdDev);
            MemorySegment res = r.result(32);
            run("apply_filter_u", r);
            return new HepSpectral.Quad(new HepSpectral.Pair(r.get(res, 0), r.get(res, 1)),
                    new HepSpectral.Pair(r.get(res, 2), r.get(res, 3)));
        }
    }

    static double beamTune(boolean f, double[] turns) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(turns);
            r.out(turns.length);
            MemorySegment res = r.result(8);
            run("beam_tune", r);
            return r.get(res, 0);
        }
    }

    static HepSpectral.Pair beamTuneU(boolean f, double[] turns, double[] stdDev) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(turns).vec(stdDev);
            r.out(turns.length);
            MemorySegment res = r.result(16);
            run("beam_tune_u", r);
            return new HepSpectral.Pair(r.get(res, 0), r.get(res, 1));
        }
    }

    static double[] wienerDeconvolve(boolean f, double[] data, double[] response, double[] noisePower,
            double[] signalPower) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(data).vec(response).vec(noisePower).vec(signalPower);
            Out out = r.out(data.length);
            r.out(6L * data.length);
            run("wiener_deconvolve", r);
            return out.read();
        }
    }

    static HepSpectral.Uncertain wienerDeconvolveU(boolean f, double[] data, double[] response, double[] noisePower,
            double[] signalPower, double[] stdDev) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).vec(data).vec(response).vec(noisePower).vec(signalPower).vec(stdDev);
            Out out = r.out(data.length);
            Out dev = r.out(data.length);
            r.out(6L * data.length);
            run("wiener_deconvolve_u", r);
            return new HepSpectral.Uncertain(out.read(), dev.read());
        }
    }

    private static double[][] shape(boolean f, String base, double[][] momenta, double[][] stdDev, int n, int u) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).tri("momenta", momenta);
            if (stdDev != null) {
                r.tri("std_dev", stdDev);
            }
            MemorySegment out = r.result((long) n * r.es());
            MemorySegment dev = u > 0 ? r.result((long) u * r.es()) : null;
            run(base, r);
            double[] values = new double[n];
            for (int i = 0; i < n; i++) {
                values[i] = r.get(out, i);
            }
            double[] spread = new double[u];
            for (int i = 0; i < u; i++) {
                spread[i] = r.get(dev, i);
            }
            return new double[][] {values, spread};
        }
    }

    static double[][] thrust(boolean f, double[][] momenta) {
        return shape(f, "thrust", momenta, null, 12, 0);
    }

    static double[][] thrustU(boolean f, double[][] momenta, double[][] stdDev) {
        return shape(f, "thrust_u", momenta, stdDev, 12, 1);
    }

    static double[][] sphericity(boolean f, double[][] momenta) {
        return shape(f, "sphericity", momenta, null, 5, 0);
    }

    static double[][] sphericityU(boolean f, double[][] momenta, double[][] stdDev) {
        return shape(f, "sphericity_u", momenta, stdDev, 5, 2);
    }

    static double[][] linearTensor(boolean f, double[][] momenta) {
        return shape(f, "linear_tensor", momenta, null, 5, 0);
    }

    static double[][] linearTensorU(boolean f, double[][] momenta, double[][] stdDev) {
        return shape(f, "linear_tensor_u", momenta, stdDev, 5, 2);
    }

    static long eventIsotropyWorkLen(boolean f, long particles) {
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).z(count("particles", particles));
            MemorySegment res = r.result(8);
            run("event_isotropy_work_len", r);
            return res.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    static double eventIsotropy(boolean f, double[][] momenta, long ringPoints) {
        long work = eventIsotropyWorkLen(f, momenta.length);
        try (Arena a = Arena.ofConfined()) {
            Req r = new Req(a, f).tri("momenta", momenta).z(count("ring_points", ringPoints));
            MemorySegment w = r.result(Math.max(work, 1) * r.es());
            r.z(work);
            MemorySegment out = r.result(r.es());
            run("event_isotropy", r);
            return r.get(out, 0);
        }
    }
}
