using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.HepSpectral;
using H = RiceMath.HepSpectral.HepSpectral;

namespace RiceMath.HepSpectral.Tests;

internal static class Program
{
    private static readonly double Eps = Math.BitIncrement(1.0) - 1.0;
    private static readonly string Root = FindRoot();
    private static int failures;
    private static int passed;

    private sealed record Row(string[] Args, string Value, double Scale);

    private static string FindRoot()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir is not null && !File.Exists(Path.Combine(dir.FullName, "tests", "fixtures", "values.tsv")))
        {
            dir = dir.Parent;
        }

        return dir?.FullName ?? throw new InvalidOperationException("repository root not found");
    }

    private static List<Row> Rows(string name)
    {
        var rows = new List<Row>();
        foreach (string line in File.ReadAllLines(Path.Combine(Root, "tests", "fixtures", "values.tsv")))
        {
            string[] c = line.Split('\t');
            // A row with an error kind has no value; the rejection tests cover the errors.
            if (c[0] == name && c[2].Length == 0)
            {
                rows.Add(new Row(c[1].Split(';'), c[3], Num(c[4])));
            }
        }

        Check(rows.Count > 0, "no fixture rows for " + name);
        return rows;
    }

    private static double Num(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static double[] List(string s) => s.Split(',', StringSplitOptions.RemoveEmptyEntries).Select(Num).ToArray();

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void Close(double[] got, double[] want, double limit, string label)
    {
        Check(got.Length == want.Length, $"{label}: length {got.Length} vs {want.Length}");
        for (int i = 0; i < want.Length; i++)
        {
            Check(Math.Abs(got[i] - want[i]) <= limit, $"{label}[{i}]: {got[i]} vs {want[i]}");
        }
    }

    private static void Test(string name, Action body)
    {
        try
        {
            body();
            passed++;
            Console.WriteLine("ok " + name);
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine($"FAIL {name}: {e.Message}");
        }
    }

    private static Complex<double> Law(string name, double t)
    {
        switch (name)
        {
            case "normal": return new(Math.Exp(-0.5 * t * t), 0);
            case "cauchy": return new(Math.Exp(-t), 0);
            case "laplace": return new(1 / (1 + (t * t)), 0);
            default:
                double d = Math.Pow(1 + (t * t), 3);
                return new((1 - (3 * t * t)) / d, ((3 * t) - (t * t * t)) / d);
        }
    }

    private static HepSpectralException Rejected(Action body)
    {
        try
        {
            body();
        }
        catch (HepSpectralException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static int Main()
    {
#if !FROM_PACKAGE
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_HEP_SPECTRAL_LIB")))
        {
            string file = Path.Combine(Root, "target", "release", OperatingSystem.IsWindows() ? "ricemath_hep_spectral_capi.dll" : OperatingSystem.IsMacOS() ? "libricemath_hep_spectral_capi.dylib" : "libricemath_hep_spectral_capi.so");
            Environment.SetEnvironmentVariable("RICEMATH_HEP_SPECTRAL_LIB", file);
        }
#endif

        Test("every function of the header has a method or a named reason", Coverage);
#if !FROM_PACKAGE
        Test("missing library message names the variable and the file", () =>
        {
            string m = NativeLoader.MissingMessage(NativeLoader.FileName());
            Check(m.Contains("RICEMATH_HEP_SPECTRAL_LIB") && m.Contains("ricemath_hep_spectral_capi"), m);
        });
#endif
        Test("event shape fixtures", EventShapes);
        Test("event shape invalid input", () =>
        {
            double[] m = [1, 0, 0];
            Check(Rejected(() => H.EventIsotropy(m, 0)).Message.Contains("ring_points", StringComparison.Ordinal), "ring_points");
            Check(Rejected(() => H.Thrust(new double[] { 1, 2 })).Kind == HepSpectralErrorKind.Length, "length");
            Check(Rejected(() => H.SphericityU(m, new double[] { 1 })) is not null, "std_dev");
            Check(Rejected(() => H.EventIsotropy(new float[] { 1, 0, 0 }, 70000)).Message.Contains("ring_points", StringComparison.Ordinal), "f32");
        });
        Test("fox_wolfram fixtures", () =>
        {
            foreach (Row r in Rows("fox_wolfram"))
            {
                double[] want = List(r.Value);
                Close(H.FoxWolfram(List(r.Args[0]), want.Length), want, 64 * Eps, "fox_wolfram");
            }
        });
        Test("smear fixtures", () =>
        {
            foreach (Row r in Rows("smear"))
            {
                Close(H.Smear(List(r.Args[2]), Num(r.Args[0]), Num(r.Args[1])), List(r.Value), 256 * Eps * r.Scale, "smear");
            }
        });
        Test("langaus fixtures", () =>
        {
            foreach (Row r in Rows("langaus"))
            {
                var p = new Langaus<double>(0, 1, Num(r.Args[1]));
                double x = Num(r.Args[0]);
                Close([H.LangausPdf(x, p), H.LangausCdf(x, p)], List(r.Value), 256 * Eps * r.Scale, "langaus");
            }
        });
        Test("compound_poisson fixtures", () =>
        {
            foreach (Row r in Rows("compound_poisson"))
            {
                double[] want = List(r.Value);
                double[] single = List(r.Args[1]);
                double limit = 256 * Eps * r.Scale;
                Close(H.CompoundPoisson(Num(r.Args[0]), single, want.Length), want, limit, "fft");
                Close(H.CompoundPoissonPanjer(Num(r.Args[0]), single, want.Length), want, limit, "panjer");
            }
        });
        Test("characteristic_inversion fixtures", () =>
        {
            foreach (Row r in Rows("characteristic_inversion"))
            {
                string name = r.Args[0];
                double tolerance = name is "normal" or "cauchy" ? 1e-10 : 1e-7;
                var limits = new Limits<double>(tolerance, 1e8, 200000);
                double x = Num(r.Args[1]);
                var d = H.DensityAt(t => Law(name, t), x, limits);
                var c = H.DistributionAt(t => Law(name, t), x, limits);
                Close([d.Value, c.Value], List(r.Value), tolerance * r.Scale, "inversion " + name);
            }
        });
        Test("transverse_momentum fixtures", () =>
        {
            foreach (Row r in Rows("transverse_momentum"))
            {
                Func<double, double> f = r.Args[0] == "gauss" ? b => Math.Exp(-b * b / 2) : b => 1 / ((1 + (b * b)) * Math.Sqrt(1 + (b * b)));
                var got = H.TransverseMomentum(f, Num(r.Args[1]), 0.001, 4096);
                Close([got.Value], [Num(r.Value)], 1e-10 * r.Scale, "transverse");
            }
        });
        Test("wiener_deconvolve fixtures", () =>
        {
            foreach (Row r in Rows("wiener_deconvolve"))
            {
                Close(H.WienerDeconvolve(List(r.Args[0]), List(r.Args[1]), List(r.Args[2]), List(r.Args[3])), List(r.Value), 256 * Eps * r.Scale, "wiener");
            }
        });
        Test("optimal_filter fixtures", () =>
        {
            foreach (Row r in Rows("optimal_filter"))
            {
                var got = H.OptimalFilter(List(r.Args[0]), List(r.Args[1]), List(r.Args[2]));
                Close([.. got.AmplitudeWeights, .. got.TimeWeights], List(r.Value), 512 * Eps * r.Scale, "optimal_filter");
                Check(got.AmplitudeVariance > 0 && got.TimeVariance > 0, "variances");
            }
        });
        Test("jet_image_filter fixtures", () =>
        {
            foreach (Row r in Rows("jet_image_filter"))
            {
                var shape = ((int)Num(r.Args[0]), (int)Num(r.Args[1]));
                var kshape = ((int)Num(r.Args[3]), (int)Num(r.Args[4]));
                Close(H.JetImageFilter(List(r.Args[2]), shape, List(r.Args[5]), kshape), List(r.Value), 64 * Eps * r.Scale, "jet");
            }
        });
        Test("beam_tune fixtures", () =>
        {
            foreach (Row r in Rows("beam_tune"))
            {
                int n = (int)Num(r.Args[0]);
                double phase = Num(r.Args[1]);
                double tune = Num(r.Value);
                double[] turns = Enumerable.Range(0, n).Select(j => Math.Cos(2 * Math.PI * ((tune * j) + phase))).ToArray();
                Close([H.BeamTune(turns)], [tune], Math.Max(32 * Eps, 1e-6) * r.Scale, "beam_tune");
            }
        });
        Test("float forms agree with the double forms", () =>
        {
            double[] a = H.Smear(new double[] { 0.1f, 0.5f, 1f, 0.5f, 0.1f }, 1.0, 0.7);
            float[] b = H.Smear(new[] { 0.1f, 0.5f, 1f, 0.5f, 0.1f }, 1f, 0.7f);
            for (int i = 0; i < a.Length; i++)
            {
                Check(Math.Abs(a[i] - b[i]) < 1e-5, "smear f32 " + i);
            }

            double pdf = H.LangausPdf(1.0, new Langaus<double>(0, 1, 0.5));
            float pdf32 = H.LangausPdf(1f, new Langaus<float>(0, 1, 0.5f));
            Check(Math.Abs(pdf - pdf32) < 1e-5, "langaus f32");
            var inv = H.DensityAt(t => new Complex<float>(MathF.Exp(-0.5f * t * t), 0), 0f, new Limits<float>(1e-4f, 1e3f, 20000));
            Check(Math.Abs(inv.Value - 0.39894228f) < 1e-3, "density f32 " + inv.Value);
        });
        Test("uncertainty forms return values and deviations", () =>
        {
            var u = H.SmearU(new[] { 0.1, 0.5, 1.0, 0.5, 0.1 }, new[] { 0.01, 0.01, 0.01, 0.01, 0.01 }, 1.0, 0.7);
            Check(u.Value.Length == 5 && u.StdDev.Length == 5 && u.StdDev.All(v => v >= 0), "smearU");
            var p = H.LangausPdfU(1.0, new Langaus<double>(0, 1, 0.5), new Langaus<double>(0.01, 0.01, 0.01));
            Check(p.First == H.LangausPdf(1.0, new Langaus<double>(0, 1, 0.5)) && p.Second >= 0, "langausPdfU");
        });
        Test("rejected input throws an exception with kind and fields", () =>
        {
            var e = Rejected(() => H.Smear(new[] { 1.0, 2.0 }, -1.0, 1.0));
            Check(e.Kind != HepSpectralErrorKind.Internal && e.Name.Length > 0 && e.Reason.Length > 0, e.Message);
            var l = Rejected(() => H.FoxWolfram(new[] { 1.0, 2.0 }, 3));
            Check(l.Kind == HepSpectralErrorKind.Length && l.Name == "momenta", l.Message);
            var n = Rejected(() => H.SmearKernelScratchLen(-1, 1));
            Check(n.Kind == HepSpectralErrorKind.Invalid, n.Message);
            Check(H.Smear(new[] { 0.5, 1.0 }, 1.0, 0.5).Length == 2, "process still runs");
        });
        Test("a callback exception is thrown again in C#", () =>
        {
            var e = Assert<ArithmeticException>(() => H.DensityAt(_ => throw new ArithmeticException("boom"), 0.0, new Limits<double>(1e-8, 1e8, 200000)));
            Check(e.Message == "boom", e.Message);
            Assert<ArithmeticException>(() => H.TransverseMomentum(_ => throw new ArithmeticException("boom"), 0.5, 0.001, 16));
        });
        Test("4 threads give the same results", () =>
        {
            double[] want = H.Smear(List("0.1,0.5,1.0,0.5,0.1"), 1.0, 0.7);
            var errors = new List<string>();
            var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
            {
                try
                {
                    for (int i = 0; i < 200; i++)
                    {
                        Close(H.Smear(List("0.1,0.5,1.0,0.5,0.1"), 1.0, 0.7), want, 0, "thread");
                        Check(H.DensityAt(t => Law("normal", t), 0.0, new Limits<double>(1e-8, 1e8, 200000)).Value > 0.39, "density");
                    }
                }
                catch (Exception e)
                {
                    lock (errors)
                    {
                        errors.Add(e.Message);
                    }
                }
            })).ToList();
            threads.ForEach(t => t.Start());
            threads.ForEach(t => t.Join());
            Check(errors.Count == 0, string.Join("; ", errors));
        });

        Console.WriteLine($"{passed} passed, {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    private static TException Assert<TException>(Action body)
        where TException : Exception
    {
        try
        {
            body();
        }
        catch (TException e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(TException).Name);
    }

    private static string Pascal(string s) => string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static List<(string[] Args, double[] Value)> ShapeRows(string name) =>
        File.ReadAllLines(Path.Combine(Root, "tests", "fixtures", "event_shapes.tsv"))
            .Skip(2).Select(l => l.Split('\t')).Where(c => c[0] == name)
            .Where(c =>
            {
                if (c[2].Length == 0) return true;
                string[] a = c[1].Split(';');
                double[] m = List(a[0]);
                string field = c[2].Split(':')[1];
                if (name == "thrust")
                {
                    Check(Rejected(() => H.Thrust(m)).Name == field, "thrust error row");
                }
                else if (name == "tensors")
                {
                    Check(Rejected(() => H.Sphericity(m)).Name == field, "sphericity error row");
                    Check(Rejected(() => H.LinearTensor(m)).Name == field, "linear tensor error row");
                }
                else
                {
                    int ring = int.Parse(a[1], CultureInfo.InvariantCulture);
                    Check(Rejected(() => H.EventIsotropy(m, ring)).Name == field, "isotropy error row");
                }
                return false;
            })
            .Select(c => (c[1].Split(';'), List(c[3]))).ToList();

    private static void EventShapes()
    {
        double tol = 256 * Eps;
        foreach (var (a, v) in ShapeRows("thrust"))
        {
            double[] m = List(a[0]);
            ThrustResult<double> t = H.Thrust(m);
            Close([t.Thrust, t.Major, t.Minor], v, tol, "thrust");
            var u = H.ThrustU(m, new double[m.Length]);
            Check(u.Value.Thrust == t.Thrust && u.Value.Major == t.Major && u.StdDev == 0, "thrust_u");
            ThrustResult<float> f = H.Thrust(m.Select(x => (float)x).ToArray());
            Close([f.Thrust, f.Major, f.Minor], v, 256 * 1.1920929e-7, "thrust f32");
        }

        foreach (var (a, v) in ShapeRows("tensors"))
        {
            double[] m = List(a[0]);
            SphericityResult<double> s = H.Sphericity(m);
            LinearTensorResult<double> l = H.LinearTensor(m);
            Close([s.Sphericity, s.Aplanarity, l.C, l.D, .. s.Eigenvalues, .. l.Eigenvalues], v, tol, "tensors");
            var su = H.SphericityU(m, new double[m.Length]);
            var lu = H.LinearTensorU(m, new double[m.Length]);
            Check(su.Value.Sphericity == s.Sphericity && su.StdDev == new Pair<double>(0, 0), "sphericity_u");
            Check(lu.Value.C == l.C && lu.StdDev == new Pair<double>(0, 0), "linear_tensor_u");
            SphericityResult<float> sf = H.Sphericity(m.Select(x => (float)x).ToArray());
            Close([sf.Sphericity, sf.Aplanarity], v[..2], 256 * 1.1920929e-7, "sphericity f32");
        }

        foreach (var (a, v) in ShapeRows("event_isotropy"))
        {
            double[] m = List(a[0]);
            int ring = int.Parse(a[1], CultureInfo.InvariantCulture);
            Check(H.EventIsotropyWorkLen(m.Length / 3) == m.Length / 3 * 2, "work len");
            Close([H.EventIsotropy(m, ring)], v, 1024 * Eps, "event_isotropy");
            Close([H.EventIsotropy(m.Select(x => (float)x).ToArray(), ring)], v, 1024 * 1.1920929e-7, "event_isotropy f32");
        }
    }

    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(Root, "capi", "include", "ricemath_hep_spectral.h"));
        string readme = File.ReadAllText(Path.Combine(Root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"int32_t rm_hepspectral_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
        Check(names.Count >= 58, "header functions found: " + names.Count);
        MethodInfo[] methods = typeof(H).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var shared = new HashSet<string> { "SmearKernelScratchLen", "CompoundPoissonScratchLen", "EventIsotropyWorkLen" };
        foreach (string n in names)
        {
            // The forms of this language come with its own task.
            if (n.EndsWith("_ratio", StringComparison.Ordinal) || n.EndsWith("_i64", StringComparison.Ordinal))
            {
                continue;
            }

            bool f32 = n.EndsWith("_f32", StringComparison.Ordinal);
            string method = Pascal(f32 ? n[..^4] : n);
            MethodInfo[] found = methods.Where(m => m.Name == method).ToArray();
            bool ok = found.Length > 0;
            if (f32 && !shared.Contains(method))
            {
                ok = found.Any(m => m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal)));
            }

            if (!ok)
            {
                ok = readme.Contains(method + " cannot", StringComparison.Ordinal);
            }

            Check(ok, $"{n}: no method {method} and no reason in csharp/README.md");
        }

        foreach (string s in shared)
        {
            Check(readme.Contains(s, StringComparison.Ordinal), s + " is not named in csharp/README.md");
        }
    }
}
