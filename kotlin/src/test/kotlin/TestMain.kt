import com.ricemath.hepspectral.kotlin.Complex
import com.ricemath.hepspectral.kotlin.ComplexF
import com.ricemath.hepspectral.kotlin.Hep
import com.ricemath.hepspectral.kotlin.HepSpectralException
import com.ricemath.hepspectral.kotlin.Limits
import com.ricemath.hepspectral.kotlin.LimitsF
import java.io.File
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.sqrt
import kotlin.math.ulp

private val EPS = 1.0.ulp
private val EPSF = 1.0f.ulp.toDouble()

private class Row(val args: List<String>, val value: String, val scale: Double)

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun check(ok: Boolean, message: String) {
    if (!ok) fail(message)
}

private fun rows(name: String): List<Row> {
    val out = File("tests/fixtures/values.tsv").readLines().map { it.split("\t") }
        .filter { it[0] == name && it[2].isEmpty() }
        .map { Row(it[1].split(";"), it[3], it[4].toDouble()) }
    check(out.isNotEmpty(), "no fixture rows for $name")
    return out
}

private fun list(s: String): DoubleArray = s.split(",").filter { it.isNotEmpty() }.map { it.toDouble() }.toDoubleArray()

private fun triples(flat: DoubleArray): Array<DoubleArray> =
    Array(flat.size / 3) { i -> doubleArrayOf(flat[3 * i], flat[3 * i + 1], flat[3 * i + 2]) }

private fun narrow(v: Array<DoubleArray>): Array<FloatArray> =
    Array(v.size) { i -> FloatArray(3) { j -> v[i][j].toFloat() } }

private fun close(got: DoubleArray, want: DoubleArray, limit: Double, label: String) {
    check(got.size == want.size, "$label: length ${got.size} vs ${want.size}")
    for (i in want.indices) check(abs(got[i] - want[i]) <= limit, "$label[$i]: ${got[i]} vs ${want[i]}")
}

private fun law(name: String, t: Double): Complex = when (name) {
    "normal" -> Complex(exp(-0.5 * t * t), 0.0)
    "cauchy" -> Complex(exp(-t), 0.0)
    "laplace" -> Complex(1 / (1 + t * t), 0.0)
    else -> {
        val d = (1 + t * t).pow(3)
        Complex((1 - 3 * t * t) / d, (3 * t - t * t * t) / d)
    }
}

private fun rejected(body: () -> Unit): HepSpectralException {
    try {
        body()
    } catch (e: HepSpectralException) {
        return e
    }
    fail("no exception")
}

private val replayed = mutableSetOf<String>()

private fun shapeRows(name: String): List<List<String>> {
    val out = mutableListOf<List<String>>()
    for (line in File("tests/fixtures/event_shapes.tsv").readLines()) {
        val c = line.split("\t")
        if (c[0] != name) continue
        if (c[2].isNotEmpty()) {
            val args = c[1].split(";")
            val m = triples(list(args[0]))
            val field = c[2].split(":")[1]
            when (name) {
                "thrust" -> check(rejected { Hep.thrust(m) }.name() == field, "thrust error row")
                "tensors" -> {
                    check(rejected { Hep.sphericity(m) }.name() == field, "sphericity error row")
                    check(rejected { Hep.linearTensor(m) }.name() == field, "linear tensor error row")
                }
                else -> check(rejected { Hep.eventIsotropy(m, args[1].toLong()) }.name() == field, "isotropy error row")
            }
        } else {
            out.add(c)
        }
    }
    return out
}

private fun eventShapes() {
    val tol = 256 * EPS
    val tolF = 256 * EPSF
    for (c in shapeRows("thrust")) {
        val m = triples(list(c[1]))
        val want = list(c[3])
        val t = Hep.thrust(m)
        close(doubleArrayOf(t.thrust(), t.major(), t.minor()), want, tol, "thrust")
        val u = Hep.thrustU(m, Array(m.size) { DoubleArray(3) })
        check(u.value().thrust() == t.thrust() && u.stdDev() == 0.0, "thrustU")
        val f = Hep.thrust(narrow(m))
        close(doubleArrayOf(f.thrust(), f.major(), f.minor()), want, tolF, "thrust f32")
    }
    for (c in shapeRows("tensors")) {
        val m = triples(list(c[1]))
        val v = list(c[3])
        val s = Hep.sphericity(m)
        val l = Hep.linearTensor(m)
        val got = doubleArrayOf(s.sphericity(), s.aplanarity(), l.c(), l.d(), *s.eigenvalues(), *l.eigenvalues())
        close(got, v, tol, "tensors")
        val su = Hep.sphericityU(m, Array(m.size) { DoubleArray(3) })
        val lu = Hep.linearTensorU(m, Array(m.size) { DoubleArray(3) })
        check(su.value().sphericity() == s.sphericity() && su.stdDev().first() == 0.0, "sphericityU")
        check(lu.value().c() == l.c() && lu.stdDev().second() == 0.0, "linearTensorU")
        val sf = Hep.sphericity(narrow(m))
        close(doubleArrayOf(sf.sphericity(), sf.aplanarity()), doubleArrayOf(v[0], v[1]), tolF, "sphericity f32")
    }
    for (c in shapeRows("event_isotropy")) {
        val m = triples(list(c[1].split(";")[0]))
        val ring = c[1].split(";")[1].toLong()
        val want = list(c[3])
        check(Hep.eventIsotropyWorkLen(m.size.toLong()) == 2L * m.size, "work len")
        close(doubleArrayOf(Hep.eventIsotropy(m, ring)), want, 1024 * EPS, "event_isotropy")
        close(doubleArrayOf(Hep.eventIsotropy(narrow(m), ring).toDouble()), want, 1024 * EPSF, "event_isotropy f32")
    }
    replayed += listOf("thrust", "thrustU", "sphericity", "sphericityU", "linearTensor", "linearTensorU",
        "eventIsotropy", "eventIsotropyWorkLen")
}

private fun replay() {
    eventShapes()
    for (r in rows("fox_wolfram")) {
        val want = list(r.value)
        close(Hep.foxWolfram(triples(list(r.args[0])), want.size.toLong()), want, 64 * EPS, "fox_wolfram")
    }
    for (r in rows("smear")) {
        val want = list(r.value)
        close(Hep.smear(list(r.args[2]), r.args[0].toDouble(), r.args[1].toDouble()), want, 256 * EPS * r.scale, "smear")
    }
    for (r in rows("langaus")) {
        val p = doubleArrayOf(0.0, 1.0, r.args[1].toDouble())
        val x = r.args[0].toDouble()
        close(doubleArrayOf(Hep.langausPdf(x, p), Hep.langausCdf(x, p)), list(r.value), 256 * EPS * r.scale, "langaus")
    }
    for (r in rows("compound_poisson")) {
        val want = list(r.value)
        val mean = r.args[0].toDouble()
        val single = list(r.args[1])
        val limit = 256 * EPS * r.scale
        close(Hep.compoundPoisson(mean, single, want.size.toLong()), want, limit, "fft")
        close(Hep.compoundPoissonPanjer(mean, single, want.size.toLong()), want, limit, "panjer")
    }
    for (r in rows("characteristic_inversion")) {
        val name = r.args[0]
        val tolerance = if (name == "normal" || name == "cauchy") 1e-10 else 1e-7
        val limits = Limits(tolerance, 1e8, 200000)
        val x = r.args[1].toDouble()
        val d = Hep.densityAt(x, limits) { t -> law(name, t) }
        val c = Hep.distributionAt(x, limits = limits) { t -> law(name, t) }
        close(doubleArrayOf(d.value(), c.value()), list(r.value), tolerance * r.scale, "inversion $name")
    }
    for (r in rows("transverse_momentum")) {
        val gauss = r.args[0] == "gauss"
        val got = Hep.transverseMomentum(r.args[1].toDouble(), 0.001, 4096) { b ->
            if (gauss) exp(-b * b / 2) else 1 / ((1 + b * b) * sqrt(1 + b * b))
        }
        close(doubleArrayOf(got.value()), doubleArrayOf(r.value.toDouble()), 1e-10 * r.scale, "transverse")
    }
    for (r in rows("wiener_deconvolve")) {
        close(Hep.wienerDeconvolve(list(r.args[0]), list(r.args[1]), list(r.args[2]), list(r.args[3])),
            list(r.value), 256 * EPS * r.scale, "wiener")
    }
    for (r in rows("optimal_filter")) {
        val got = Hep.optimalFilter(list(r.args[0]), list(r.args[1]), list(r.args[2]))
        close(got.amplitudeWeights() + got.timeWeights(), list(r.value), 512 * EPS * r.scale, "optimal_filter")
        check(got.amplitudeVariance() > 0 && got.timeVariance() > 0, "variances")
    }
    for (r in rows("jet_image_filter")) {
        val shape = intArrayOf(r.args[0].toInt(), r.args[1].toInt())
        val kshape = intArrayOf(r.args[3].toInt(), r.args[4].toInt())
        close(Hep.jetImageFilter(list(r.args[2]), shape, list(r.args[5]), kshape), list(r.value), 64 * EPS * r.scale, "jet")
    }
    for (r in rows("beam_tune")) {
        val n = r.args[0].toInt()
        val phase = r.args[1].toDouble()
        val tune = r.value.toDouble()
        val turns = DoubleArray(n) { j -> cos(2 * PI * (tune * j + phase)) }
        close(doubleArrayOf(Hep.beamTune(turns)), doubleArrayOf(tune), max(32 * EPS, 1e-6) * r.scale, "beam_tune")
    }
    replayed += listOf("foxWolfram", "smear", "langausPdf", "langausCdf", "compoundPoisson", "compoundPoissonPanjer",
        "densityAt", "distributionAt", "transverseMomentum", "wienerDeconvolve", "optimalFilter", "jetImageFilter",
        "beamTune")
    // The float forms and the forms with a standard deviation: agreement with the double forms, as in the Java tests.
    val d = doubleArrayOf(0.1f.toDouble(), 0.5, 1.0, 0.5, 0.1f.toDouble())
    val f = floatArrayOf(0.1f, 0.5f, 1.0f, 0.5f, 0.1f)
    val a = Hep.smear(d, 1.0, 0.7)
    val b = Hep.smear(f, 1.0f, 0.7f)
    for (i in a.indices) check(abs(a[i] - b[i]) < 1e-5, "smear f32 $i")
    check(abs(Hep.langausPdf(1.0, doubleArrayOf(0.0, 1.0, 0.5)) - Hep.langausPdf(1.0f, floatArrayOf(0f, 1f, 0.5f))) < 1e-5, "langaus f32")
    val i32 = Hep.densityAt(0.0f, LimitsF(1e-4f, 1e4f, 20000)) { t -> ComplexF(exp(-t.toDouble()).toFloat(), 0f) }
    check(abs(i32.value() - 1 / PI) < 1e-3, "density f32 ${i32.value()}")
    val u = Hep.smearU(doubleArrayOf(1.0), doubleArrayOf(0.2), 1.0, 0.0)
    check(u.value()[0] == 1.0 && abs(u.stdDev()[0] - 0.2) < 1e-15, "smearU")
    val q = Hep.applyFilterU(doubleArrayOf(2.0), doubleArrayOf(1.0), doubleArrayOf(0.5), doubleArrayOf(0.0))
    check(q.value().first() == 2.0 && q.value().second() == 1.0 && q.stdDev().first() == 0.0, "applyFilterU")
    val p = Hep.langausPdfU(1.0, doubleArrayOf(0.0, 1.0, 0.5), doubleArrayOf(0.0, 0.0, 0.0))
    check(p.first() == Hep.langausPdf(1.0, doubleArrayOf(0.0, 1.0, 0.5)) && p.second() == 0.0, "langausPdfU")
    check(Hep.compoundPoissonU(1.0, doubleArrayOf(0.0, 1.0), 0.0, doubleArrayOf(0.0), 3).stdDev().size == 3, "compoundPoissonU")
    val fw = Hep.foxWolframU(arrayOf(doubleArrayOf(1.0, 0.0, 0.0)), arrayOf(doubleArrayOf(0.0, 0.0, 0.0)), 2)
    check(fw.value()[0] == 1.0 && fw.stdDev()[0] == 0.0, "foxWolframU")
    check(Hep.beamTuneU(doubleArrayOf(1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0, 0.0), doubleArrayOf(0.0)).second() >= 0, "beamTuneU")
    replayed += listOf("smearU", "applyFilterU", "langausPdfU", "compoundPoissonU", "foxWolframU", "beamTuneU")
    // Every function of the headers that this run did not compare gets a line with the reason.
    for (name in headerNames().map { it.first }.toSortedSet() - replayed) {
        println("no replay data: $name: the fixtures hold no rows for it; only the Java package checks its calls")
    }
}

private fun errors() {
    val e = rejected { Hep.smear(doubleArrayOf(1.0, 2.0, 3.0), 0.0, 1.0) }
    check(e.kind() == com.ricemath.hepspectral.HepSpectralException.Kind.INVALID, "kind ${e.kind()}")
    check(e.name() == "step", "name ${e.name()}")
    check(e.reason().isNotEmpty(), "reason")
    check(rejected { Hep.langausPdf(0.0, doubleArrayOf(0.0, -1.0, 1.0)) }.name() == "width", "width")
    check(rejected { Hep.beamTune(doubleArrayOf(1.0, 2.0)) }.name() == "turns", "turns")
    check(rejected { Hep.foxWolfram(arrayOf<DoubleArray>(), 7) }.name() == "momenta", "momenta")
    check(rejected { Hep.langausPdf(0.0, doubleArrayOf(0.0, 1.0)) }.kind() == com.ricemath.hepspectral.HepSpectralException.Kind.LENGTH, "length")
    check(rejected { Hep.compoundPoissonScratchLen(-1, 2) }.kind() == com.ricemath.hepspectral.HepSpectralException.Kind.INVALID, "negative")
    check(rejected { Hep.densityAt(0.0, Limits(-1.0, 1.0, 10)) { Complex(1.0, 0.0) } }.name() == "limits", "limits")
    check(rejected { Hep.eventIsotropy(arrayOf(doubleArrayOf(1.0, 0.0, 0.0)), 0) }.name() == "ring_points", "ring_points")
    val boom = IllegalStateException("boom")
    var seen: Throwable? = null
    try {
        Hep.densityAt(0.0) { throw boom }
    } catch (x: IllegalStateException) {
        seen = x
    }
    check(seen === boom, "a callback exception is thrown again")
    println("errors ok")
}

/** The function names of the C headers: (Kotlin name, is float form). */
private fun headerNames(): List<Pair<String, Boolean>> {
    val header = File("capi/include/ricemath_hep_spectral.h").readText()
    val out = Regex("int32_t rm_hepspectral_(\\w+)\\(").findAll(header).map { m ->
        val s = m.groupValues[1]
        val f32 = s.endsWith("_f32")
        val base = if (f32) s.dropLast(4) else s
        val camel = base.split("_").mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }.joinToString("")
        Pair(camel, f32)
    }.toList()
    check(out.isNotEmpty(), "no function found in the C headers")
    return out
}

private val SAME_SIGNATURE = setOf("smearKernelScratchLen", "compoundPoissonScratchLen", "eventIsotropyWorkLen")

/** Read the deferred names with the reason required for each omission. */
private fun notInThisPackage(): Map<String, String> {
    return File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.associate {
        val c = it.split("\t")
        check(c.size == 2 && c[1].isNotBlank(), "bad line in not-in-this-package.tsv: $it")
        c[0] to c[1]
    }
}

private fun coverage() {
    val src = File("kotlin/src/main/kotlin/com/ricemath/hepspectral/kotlin").walk().filter { it.extension == "kt" }
        .joinToString("\n") { it.readText() }
    val notIn = notInThisPackage()
    val missing = sortedSetOf<String>()
    for ((name, f32) in headerNames()) {
        if (name in notIn) continue
        val lines = src.lines().filter { it.trimStart().startsWith("fun $name(") }
        val ok = lines.any { l ->
            !f32 || name in SAME_SIGNATURE || l.contains("Float") || l.contains("ComplexF") || l.contains("LimitsF")
        } && src.contains("J.$name(")
        if (!ok) missing += name + if (f32) " (float)" else ""
    }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    println("coverage ok: ${headerNames().size} header functions checked, ${notIn.size} listed as not in this package")
}

/** Bound names need page entries; deferred forms need entries in the omission list. */
private fun missingPageNames(names: Set<String>, text: String, notIn: Set<String>): Set<String> =
    names.filter { it !in notIn && !text.contains("`$it`") }.toSortedSet()

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    check(text.contains("\n## Release notes"), "no release notes")
    val names = headerNames().map { it.first }.toSortedSet()
    val notIn = notInThisPackage()
    check(notIn.keys.all { it in names }, "not-in-this-package.tsv has a name absent from the C header")
    val missing = missingPageNames(names, text, notIn.keys)
    check(missing.isEmpty(), "the page does not name: $missing")
    val staleRegistryText = Regex("(?i)\\bnot\\s+(?:yet\\s+)?(?:on|in)\\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\\.io)\\b")
    check(!staleRegistryText.containsMatchIn(text), "registry availability text appears in kotlin/README.md")
    val example = "The package is not on NuGet yet"
    check(staleRegistryText.containsMatchIn(example), "the registry wording check missed its regression example")
    // An omission must not hide an undocumented function that the package binds.
    val sample = setOf("bound", "deferredRatio")
    check(missingPageNames(sample, "", setOf("deferredRatio")) == setOf("bound"),
        "the page check hid a bound function")
    check(missingPageNames(sample, "`bound`", setOf("deferredRatio")).isEmpty(),
        "the page check rejected a documented function or a deferred form")
    check(missingPageNames(sample, "`bound`", emptySet()) == setOf("deferredRatio"),
        "an unlisted omission passed the page check")
    println("page ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> { replay(); println("replay ok") }
        "errors" -> errors()
        "page" -> page()
        else -> fail("test name needed: coverage, replay, errors or page")
    }
}
