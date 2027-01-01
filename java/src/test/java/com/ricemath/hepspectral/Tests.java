package com.ricemath.hepspectral;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.concurrent.atomic.AtomicReference;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Plain tests with a main method. Run from the repository root with
 * {@code --enable-native-access=ALL-UNNAMED} and the system property
 * {@code ricemath.hep-spectral.lib} set to the C library.
 */
public final class Tests {
    private static final double EPS = Math.ulp(1.0);
    private static int checks;

    private Tests() {
    }

    private record Row(String[] args, String value, double scale) {
    }

    private static List<Row> rows(String name) throws IOException {
        List<Row> out = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/values.tsv"))) {
            String[] c = line.split("\t", -1);
            // A row with an error kind has no value; the rejection tests cover the errors.
            if (c[0].equals(name) && c[2].isEmpty()) {
                out.add(new Row(c[1].split(";", -1), c[3], Double.parseDouble(c[4])));
            }
        }
        if (out.isEmpty()) {
            throw new AssertionError("no fixture rows for " + name);
        }
        return out;
    }

    private static double[] list(String s) {
        return Arrays.stream(s.split(",")).filter(t -> !t.isEmpty()).mapToDouble(Double::parseDouble).toArray();
    }

    private static double[][] triples(double[] flat) {
        double[][] r = new double[flat.length / 3][3];
        for (int i = 0; i < r.length; i++) {
            System.arraycopy(flat, 3 * i, r[i], 0, 3);
        }
        return r;
    }

    private static void close(double[] got, double[] want, double limit, String label) {
        check(got.length == want.length, label + ": length " + got.length + " vs " + want.length);
        for (int i = 0; i < want.length; i++) {
            check(Math.abs(got[i] - want[i]) <= limit, label + "[" + i + "]: " + got[i] + " vs " + want[i]);
        }
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private interface Body {
        void run() throws Exception;
    }

    private static void test(String name, Body body) throws Exception {
        body.run();
        checks++;
        System.out.println("ok " + name);
    }

    private static HepSpectral.Complex law(String name, double t) {
        return switch (name) {
            case "normal" -> new HepSpectral.Complex(Math.exp(-0.5 * t * t), 0);
            case "cauchy" -> new HepSpectral.Complex(Math.exp(-t), 0);
            case "laplace" -> new HepSpectral.Complex(1 / (1 + t * t), 0);
            default -> {
                double d = Math.pow(1 + t * t, 3);
                yield new HepSpectral.Complex((1 - 3 * t * t) / d, (3 * t - t * t * t) / d);
            }
        };
    }

    private static HepSpectralException rejected(Body body) throws Exception {
        try {
            body.run();
        } catch (HepSpectralException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    /**
     * Runs all tests.
     *
     * @param args not used
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        test("missing platform error names platform and property", () -> {
            String p = Engine.platform("Plan 9", "sparc");
            String m = Engine.missingMessage(p, "x.so");
            check(m.contains("plan_9-sparc") && m.contains("ricemath.hep-spectral.lib"), m);
            check(Engine.platform("Linux", "amd64").equals("linux-x86_64"), "linux");
            check(Engine.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos");
            check(Engine.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows");
        });
        test("event shape fixtures", Tests::eventShapes);
        test("event shape invalid input", () -> {
            double[][] one = {{1, 0, 0}};
            check(rejected(() -> HepSpectral.eventIsotropy(one, 0)).name().equals("ring_points"), "ring_points");
            check(rejected(() -> HepSpectral.thrust(new double[][] {{1, 2}})).kind()
                    == HepSpectralException.Kind.LENGTH, "length");
            check(rejected(() -> HepSpectral.eventIsotropy(new float[][] {{1, 0, 0}}, 70000)).name()
                    .equals("ring_points"), "f32 ring_points");
        });
        test("fox_wolfram fixtures", () -> {
            for (Row r : rows("fox_wolfram")) {
                double[] want = list(r.value());
                close(HepSpectral.foxWolfram(triples(list(r.args()[0])), want.length), want, 64 * EPS, "fox_wolfram");
            }
        });
        test("smear fixtures", () -> {
            for (Row r : rows("smear")) {
                double[] want = list(r.value());
                close(HepSpectral.smear(list(r.args()[2]), Double.parseDouble(r.args()[0]),
                        Double.parseDouble(r.args()[1])), want, 256 * EPS * r.scale(), "smear");
            }
        });
        test("langaus fixtures", () -> {
            for (Row r : rows("langaus")) {
                double[] p = {0, 1, Double.parseDouble(r.args()[1])};
                double x = Double.parseDouble(r.args()[0]);
                close(new double[] {HepSpectral.langausPdf(x, p), HepSpectral.langausCdf(x, p)}, list(r.value()),
                        256 * EPS * r.scale(), "langaus");
            }
        });
        test("compound_poisson fixtures", () -> {
            for (Row r : rows("compound_poisson")) {
                double[] want = list(r.value());
                double mean = Double.parseDouble(r.args()[0]);
                double[] single = list(r.args()[1]);
                double limit = 256 * EPS * r.scale();
                close(HepSpectral.compoundPoisson(mean, single, want.length), want, limit, "fft");
                close(HepSpectral.compoundPoissonPanjer(mean, single, want.length), want, limit, "panjer");
            }
        });
        test("characteristic_inversion fixtures", () -> {
            for (Row r : rows("characteristic_inversion")) {
                String name = r.args()[0];
                double tolerance = name.equals("normal") || name.equals("cauchy") ? 1e-10 : 1e-7;
                HepSpectral.Limits limits = new HepSpectral.Limits(tolerance, 1e8, 200000);
                double x = Double.parseDouble(r.args()[1]);
                double[] want = list(r.value());
                HepSpectral.Inverted d = HepSpectral.densityAt(t -> law(name, t), x, limits);
                HepSpectral.Inverted c = HepSpectral.distributionAt(t -> law(name, t), x, limits);
                close(new double[] {d.value(), c.value()}, want, tolerance * r.scale(), "inversion " + name);
            }
        });
        test("transverse_momentum fixtures", () -> {
            for (Row r : rows("transverse_momentum")) {
                HepSpectral.Integrand f = r.args()[0].equals("gauss") ? b -> Math.exp(-b * b / 2)
                        : b -> 1 / ((1 + b * b) * Math.sqrt(1 + b * b));
                HepSpectral.Inverted got = HepSpectral.transverseMomentum(f, Double.parseDouble(r.args()[1]), 0.001,
                        4096);
                close(new double[] {got.value()}, new double[] {Double.parseDouble(r.value())}, 1e-10 * r.scale(),
                        "transverse");
            }
        });
        test("wiener_deconvolve fixtures", () -> {
            for (Row r : rows("wiener_deconvolve")) {
                close(HepSpectral.wienerDeconvolve(list(r.args()[0]), list(r.args()[1]), list(r.args()[2]),
                        list(r.args()[3])), list(r.value()), 256 * EPS * r.scale(), "wiener");
            }
        });
        test("optimal_filter fixtures", () -> {
            for (Row r : rows("optimal_filter")) {
                HepSpectral.OptimalFilterResult got = HepSpectral.optimalFilter(list(r.args()[0]), list(r.args()[1]),
                        list(r.args()[2]));
                double[] all = new double[got.amplitudeWeights().length + got.timeWeights().length];
                System.arraycopy(got.amplitudeWeights(), 0, all, 0, got.amplitudeWeights().length);
                System.arraycopy(got.timeWeights(), 0, all, got.amplitudeWeights().length, got.timeWeights().length);
                close(all, list(r.value()), 512 * EPS * r.scale(), "optimal_filter");
                check(got.amplitudeVariance() > 0 && got.timeVariance() > 0, "variances");
            }
        });
        test("jet_image_filter fixtures", () -> {
            for (Row r : rows("jet_image_filter")) {
                int[] shape = {Integer.parseInt(r.args()[0]), Integer.parseInt(r.args()[1])};
                int[] kshape = {Integer.parseInt(r.args()[3]), Integer.parseInt(r.args()[4])};
                close(HepSpectral.jetImageFilter(list(r.args()[2]), shape, list(r.args()[5]), kshape),
                        list(r.value()), 64 * EPS * r.scale(), "jet");
            }
        });
        test("beam_tune fixtures", () -> {
            for (Row r : rows("beam_tune")) {
                int n = Integer.parseInt(r.args()[0]);
                double phase = Double.parseDouble(r.args()[1]);
                double tune = Double.parseDouble(r.value());
                double[] turns = new double[n];
                for (int j = 0; j < n; j++) {
                    turns[j] = Math.cos(2 * Math.PI * (tune * j + phase));
                }
                close(new double[] {HepSpectral.beamTune(turns)}, new double[] {tune},
                        Math.max(32 * EPS, 1e-6) * r.scale(), "beam_tune");
            }
        });
        test("float forms agree with the double forms", () -> {
            double[] d = {0.1f, 0.5f, 1.0f, 0.5f, 0.1f};
            float[] f = {0.1f, 0.5f, 1.0f, 0.5f, 0.1f};
            double[] a = HepSpectral.smear(d, 1.0, 0.7);
            float[] b = HepSpectral.smear(f, 1.0f, 0.7f);
            for (int i = 0; i < a.length; i++) {
                check(Math.abs(a[i] - b[i]) < 1e-5, "smear f32 " + i);
            }
            double pdf = HepSpectral.langausPdf(1.0, new double[] {0, 1, 0.5});
            float pdf32 = HepSpectral.langausPdf(1.0f, new float[] {0, 1, 0.5f});
            check(Math.abs(pdf - pdf32) < 1e-5, "langaus f32");
            HepSpectral.InvertedF i32 =HepSpectral.densityAt(t -> new HepSpectral.ComplexF((float) Math.exp(-t), 0),
                    0.0f, new HepSpectral.LimitsF(1e-4f, 1e4f, 20000));
            check(Math.abs(i32.value() - 1 / Math.PI) < 1e-3, "density f32 " + i32.value());
            HepSpectral.UncertainF u = HepSpectral.smearU(f, new float[] {0.01f}, 1.0f, 0.7f);
            check(u.value().length == 5 && u.stdDev().length == 5, "smearU f32");
        });
        test("uncertainty forms", () -> {
            HepSpectral.Uncertain u = HepSpectral.smearU(new double[] {1.0}, new double[] {0.2}, 1.0, 0.0);
            check(u.value()[0] == 1.0 && Math.abs(u.stdDev()[0] - 0.2) < 1e-15, "smearU");
            HepSpectral.Quad q = HepSpectral.applyFilterU(new double[] {2.0}, new double[] {1.0}, new double[] {0.5},
                    new double[] {0.0});
            check(q.value().first() == 2.0 && q.value().second() == 1.0 && q.stdDev().first() == 0.0, "applyFilterU");
            HepSpectral.Pair p = HepSpectral.langausPdfU(1.0, new double[] {0, 1, 0.5}, new double[] {0, 0, 0});
            check(p.first() == HepSpectral.langausPdf(1.0, new double[] {0, 1, 0.5}) && p.second() == 0.0,
                    "langausPdfU");
            HepSpectral.Uncertain cp = HepSpectral.compoundPoissonU(1.0, new double[] {0.0, 1.0}, 0.0,
                    new double[] {0.0}, 3);
            check(cp.stdDev().length == 3, "compoundPoissonU");
            HepSpectral.Uncertain fw = HepSpectral.foxWolframU(new double[][] {{1, 0, 0}}, new double[][] {{0, 0, 0}},
                    2);
            check(fw.value()[0] == 1.0 && fw.stdDev()[0] == 0.0, "foxWolframU");
            check(HepSpectral.compoundPoissonScratchLen(3, 2) >= 0, "scratch length");
            check(HepSpectral.beamTuneU(new double[] {1, 0, -1, 0, 1, 0, -1, 0}, new double[] {0.0}).second() >= 0,
                    "beamTuneU");
        });
        test("errors name the kind, the argument and the reason", () -> {
            HepSpectralException e = rejected(() -> HepSpectral.smear(new double[] {1, 2, 3}, 0, 1));
            check(e.kind() == HepSpectralException.Kind.INVALID, "kind " + e.kind());
            check(e.name().equals("step"), "name " + e.name());
            check(!e.reason().isEmpty(), "reason");
            check(rejected(() -> HepSpectral.langausPdf(0, new double[] {0, -1, 1})).name().equals("width"), "width");
            check(rejected(() -> HepSpectral.beamTune(new double[] {1, 2})).name().equals("turns"), "turns");
            check(rejected(() -> HepSpectral.foxWolfram(new double[0][], 7)).name().equals("momenta"), "momenta");
            check(rejected(() -> HepSpectral.langausPdf(0, new double[] {0, 1})).kind()
                    == HepSpectralException.Kind.LENGTH, "length");
            check(rejected(() -> HepSpectral.foxWolfram(new double[][] {{1, 2}}, 2)).kind()
                    == HepSpectralException.Kind.LENGTH, "triple length");
            check(rejected(() -> HepSpectral.compoundPoissonScratchLen(-1, 2)).kind()
                    == HepSpectralException.Kind.INVALID, "negative");
            check(rejected(() -> HepSpectral.densityAt(t -> new HepSpectral.Complex(1, 0), 0,
                    new HepSpectral.Limits(-1, 1, 10))).name().equals("limits"), "limits");
        });
        test("a callback exception stops the solve and is thrown again", () -> {
            IllegalStateException boom = new IllegalStateException("boom");
            AtomicReference<Throwable> seen = new AtomicReference<>();
            try {
                HepSpectral.densityAt(t -> {
                    throw boom;
                }, 0.0, HepSpectral.Limits.DEFAULT);
            } catch (IllegalStateException e) {
                seen.set(e);
            }
            check(seen.get() == boom, "same exception");
            seen.set(null);
            try {
                HepSpectral.transverseMomentum(b -> {
                    throw boom;
                }, 1.0, 0.01, 64);
            } catch (IllegalStateException e) {
                seen.set(e);
            }
            check(seen.get() == boom, "same exception from the integrand");
        });
        test("four threads give the same results", () -> {
            double[] density = new double[64];
            for (int i = 0; i < density.length; i++) {
                density[i] = Math.exp(-0.01 * (i - 32) * (i - 32));
            }
            double[] baseline = HepSpectral.smear(density, 0.5, 1.0);
            double[][] momenta = {{1, 2, 3}, {-3, 1, 2}, {0, 5, -1}};
            double[] fw = HepSpectral.foxWolfram(momenta, 7);
            AtomicReference<Throwable> failure = new AtomicReference<>();
            List<Thread> threads = new ArrayList<>();
            for (int k = 0; k < 4; k++) {
                Thread t = new Thread(() -> {
                    try {
                        for (int i = 0; i < 200; i++) {
                            check(Arrays.equals(HepSpectral.smear(density, 0.5, 1.0), baseline), "smear");
                            check(Arrays.equals(HepSpectral.foxWolfram(momenta, 7), fw), "fox_wolfram");
                        }
                    } catch (Throwable e) {
                        failure.compareAndSet(null, e);
                    }
                });
                threads.add(t);
                t.start();
            }
            for (Thread t : threads) {
                t.join();
            }
            check(failure.get() == null, "thread failure: " + failure.get());
        });
        test("batch calls preserve bits and valid rows", Tests::batch);
        test("every function of the header has a Java method", Tests::coverage);
        System.out.println("TESTS PASSED " + checks);
    }

    /** The functions whose f32 form has the same Java signature as the f64 form. */
    private static final Set<String> SAME_SIGNATURE = Set.of("smearKernelScratchLen", "compoundPoissonScratchLen", "eventIsotropyWorkLen");

    private static String camel(String snake) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return b.toString();
    }

    private static boolean hasFloat(Method m) {
        for (Class<?> p : m.getParameterTypes()) {
            if (p == float.class || p == float[].class || p == float[][].class
                    || p.getSimpleName().endsWith("F")) {
                return true;
            }
        }
        return false;
    }

    private static List<String[]> shapeRows(String name) throws Exception {
        List<String[]> out = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/event_shapes.tsv"))) {
            String[] c = line.split("\t", -1);
            if (c[0].equals(name)) {
                if (!c[2].isEmpty()) {
                    String[] args = c[1].split(";");
                    double[][] m = triples(list(args[0]));
                    String field = c[2].split(":")[1];
                    if (name.equals("thrust")) {
                        check(rejected(() -> HepSpectral.thrust(m)).name().equals(field), "thrust error row");
                    } else if (name.equals("tensors")) {
                        check(rejected(() -> HepSpectral.sphericity(m)).name().equals(field), "sphericity error row");
                        check(rejected(() -> HepSpectral.linearTensor(m)).name().equals(field), "linear tensor error row");
                    } else {
                        check(rejected(() -> HepSpectral.eventIsotropy(m, Long.parseLong(args[1]))).name().equals(field),
                                "isotropy error row");
                    }
                } else {
                    out.add(c);
                }
            }
        }
        return out;
    }

    private static float[][] narrow(double[][] v) {
        float[][] r = new float[v.length][3];
        for (int i = 0; i < v.length; i++) {
            for (int j = 0; j < 3; j++) {
                r[i][j] = (float) v[i][j];
            }
        }
        return r;
    }

    private static void eventShapes() throws Exception {
        double tol = 256 * EPS;
        double tolF = 256 * Math.ulp(1.0f);
        for (String[] c : shapeRows("thrust")) {
            double[][] m = triples(list(c[1]));
            double[] want = list(c[3]);
            HepSpectral.ThrustResult t = HepSpectral.thrust(m);
            close(new double[] {t.thrust(), t.major(), t.minor()}, want, tol, "thrust");
            HepSpectral.ThrustU u = HepSpectral.thrustU(m, new double[m.length][3]);
            check(u.value().thrust() == t.thrust() && u.stdDev() == 0.0, "thrustU");
            HepSpectral.ThrustResult f = HepSpectral.thrust(narrow(m));
            close(new double[] {f.thrust(), f.major(), f.minor()}, want, tolF, "thrust f32");
        }
        for (String[] c : shapeRows("tensors")) {
            double[][] m = triples(list(c[1]));
            double[] v = list(c[3]);
            HepSpectral.SphericityResult s = HepSpectral.sphericity(m);
            HepSpectral.LinearTensorResult l = HepSpectral.linearTensor(m);
            double[] got = {s.sphericity(), s.aplanarity(), l.c(), l.d(), s.eigenvalues()[0], s.eigenvalues()[1],
                s.eigenvalues()[2], l.eigenvalues()[0], l.eigenvalues()[1], l.eigenvalues()[2]};
            close(got, v, tol, "tensors");
            HepSpectral.SphericityU su = HepSpectral.sphericityU(m, new double[m.length][3]);
            HepSpectral.LinearTensorU lu = HepSpectral.linearTensorU(m, new double[m.length][3]);
            check(su.value().sphericity() == s.sphericity() && su.stdDev().first() == 0.0, "sphericityU");
            check(lu.value().c() == l.c() && lu.stdDev().second() == 0.0, "linearTensorU");
            HepSpectral.SphericityResult sf = HepSpectral.sphericity(narrow(m));
            close(new double[] {sf.sphericity(), sf.aplanarity()}, new double[] {v[0], v[1]}, tolF, "sphericity f32");
        }
        for (String[] c : shapeRows("event_isotropy")) {
            double[][] m = triples(list(c[1].split(";")[0]));
            long ring = Long.parseLong(c[1].split(";")[1]);
            double[] want = list(c[3]);
            check(HepSpectral.eventIsotropyWorkLen(m.length) == 2L * m.length, "work len");
            close(new double[] {HepSpectral.eventIsotropy(m, ring)}, want, 1024 * EPS, "event_isotropy");
            close(new double[] {HepSpectral.eventIsotropy(narrow(m), ring)}, want, 1024 * Math.ulp(1.0f),
                    "event_isotropy f32");
        }
    }

    private static void batch() throws Exception {
        double[] parameters = {0.5, 1.25, 0.5};
        for (boolean cdf : new boolean[] {false, true}) {
            for (int n : new int[] {0, 1, 63, 64, 65, 200}) {
                for (double bad : new double[] {0, Double.NaN, Double.POSITIVE_INFINITY,
                        Double.NEGATIVE_INFINITY}) {
                    double[] x = new double[n];
                    double[] out = new double[n];
                    for (int i = 0; i < n; i++) {
                        x[i] = -3.0 + 0.173 * i;
                    }
                    if (bad != 0 && n != 0) {
                        x[n / 2] = bad;
                    }
                    Body call = () -> {
                        if (cdf) {
                            HepSpectral.langausCdfBatch(x, parameters, out);
                        } else {
                            HepSpectral.langausPdfBatch(x, parameters, out);
                        }
                    };
                    if (bad != 0 && n != 0) {
                        check(rejected(call).name().equals("x"), "batch invalid row");
                    } else {
                        call.run();
                    }
                    for (int i = 0; i < n; i++) {
                        if (!Double.isFinite(x[i])) {
                            check(Double.isNaN(out[i]), "batch invalid row is NaN");
                        } else {
                            double expected = cdf ? HepSpectral.langausCdf(x[i], parameters)
                                    : HepSpectral.langausPdf(x[i], parameters);
                            check(Double.doubleToRawLongBits(out[i]) == Double.doubleToRawLongBits(expected),
                                    "batch scalar bits");
                        }
                    }
                }
            }
            for (int length : new int[] {0, 2}) {
                double[] out = new double[length];
                Arrays.fill(out, 7.0);
                check(rejected(() -> {
                    if (cdf) {
                        HepSpectral.langausCdfBatch(new double[] {0}, parameters, out);
                    } else {
                        HepSpectral.langausPdfBatch(new double[] {0}, parameters, out);
                    }
                }).kind() == HepSpectralException.Kind.LENGTH, "batch output length");
                check(Arrays.stream(out).allMatch(v -> v == 7.0), "length error writes nothing");
            }
        }
    }

    private static void coverage() throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_hep_spectral.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("int32_t rm_hepspectral_(\\w+)\\(").matcher(header);
        Set<String> missing = new TreeSet<>();
        int found = 0;
        while (m.find()) {
            String symbol = m.group(1);
            // The forms of this language come with its own task.
            if (symbol.endsWith("_ratio") || symbol.endsWith("_i64")) {
                continue;
            }
            found++;
            boolean f32 = symbol.endsWith("_f32");
            String name = camel(f32 ? symbol.substring(0, symbol.length() - 4) : symbol);
            boolean method = false;
            for (Method j : HepSpectral.class.getMethods()) {
                if (j.getName().equals(name) && (!f32 || hasFloat(j) || SAME_SIGNATURE.contains(name))) {
                    method = true;
                }
            }
            boolean reason = readme.contains("`" + name + "`");
            if (!method) {
                missing.add(symbol + (reason ? " (named in README)" : ""));
            }
            check(reason, "java/README.md does not name " + name);
        }
        check(found == 76, "functions in the header: " + found);
        check(missing.isEmpty(), "no Java method for " + missing);
    }
}
