import XCTest
import RiceMathHepSpectral

/// Replay of the fixtures that the Java tests replay, with the tolerances of the Java tests.
final class ReplayTests: XCTestCase {
    func testFoxWolframFixtures() throws {
        for r in try valueRows("fox_wolfram") {
            let want = list(r.value)
            close(try HepSpectral.foxWolfram(triples(list(r.args[0])), moments: want.count), want, 64 * eps, "fox_wolfram")
        }
    }

    func testSmearFixtures() throws {
        for r in try valueRows("smear") {
            let want = list(r.value)
            let got = try HepSpectral.smear(list(r.args[2]), step: Double(r.args[0])!, resolution: Double(r.args[1])!)
            close(got, want, 256 * eps * r.scale, "smear")
        }
    }

    func testLangausFixtures() throws {
        for r in try valueRows("langaus") {
            let p = [0.0, 1.0, Double(r.args[1])!]
            let x = Double(r.args[0])!
            let got = [try HepSpectral.langausPdf(x, parameters: p), try HepSpectral.langausCdf(x, parameters: p)]
            close(got, list(r.value), 256 * eps * r.scale, "langaus")
        }
    }

    func testCompoundPoissonFixtures() throws {
        for r in try valueRows("compound_poisson") {
            let want = list(r.value)
            let mean = Double(r.args[0])!
            let single = list(r.args[1])
            let limit = 256 * eps * r.scale
            close(try HepSpectral.compoundPoisson(mean: mean, single: single, count: want.count), want, limit, "fft")
            close(try HepSpectral.compoundPoissonPanjer(mean: mean, single: single, count: want.count), want, limit, "panjer")
        }
    }

    func testCharacteristicInversionFixtures() throws {
        for r in try valueRows("characteristic_inversion") {
            let name = r.args[0]
            let tolerance = name == "normal" || name == "cauchy" ? 1e-10 : 1e-7
            let limits = Limits<Double>(tolerance: tolerance, tMax: 1e8, maxPanels: 200_000)
            let x = Double(r.args[1])!
            let d = try HepSpectral.densityAt({ law(name, $0) }, at: x, limits: limits)
            let c = try HepSpectral.distributionAt({ law(name, $0) }, at: x, limits: limits)
            close([d.value, c.value], list(r.value), tolerance * r.scale, "inversion \(name)")
        }
    }

    func testTransverseMomentumFixtures() throws {
        for r in try valueRows("transverse_momentum") {
            let gauss = r.args[0] == "gauss"
            let got = try HepSpectral.transverseMomentum(
                { b in gauss ? exp(-b * b / 2) : 1 / ((1 + b * b) * (1 + b * b).squareRoot()) },
                q: Double(r.args[1])!, step: 0.001, terms: 4096)
            close([got.value], [Double(r.value)!], 1e-10 * r.scale, "transverse")
        }
    }

    func testWienerDeconvolveFixtures() throws {
        for r in try valueRows("wiener_deconvolve") {
            let got = try HepSpectral.wienerDeconvolve(
                data: list(r.args[0]), response: list(r.args[1]), noisePower: list(r.args[2]), signalPower: list(r.args[3]))
            close(got, list(r.value), 256 * eps * r.scale, "wiener")
        }
    }

    func testOptimalFilterFixtures() throws {
        for r in try valueRows("optimal_filter") {
            let got = try HepSpectral.optimalFilter(pulse: list(r.args[0]), slope: list(r.args[1]), covariance: list(r.args[2]))
            close(got.amplitudeWeights + got.timeWeights, list(r.value), 512 * eps * r.scale, "optimal_filter")
            XCTAssertGreaterThan(got.amplitudeVariance, 0)
            XCTAssertGreaterThan(got.timeVariance, 0)
        }
    }

    func testJetImageFilterFixtures() throws {
        for r in try valueRows("jet_image_filter") {
            let got = try HepSpectral.jetImageFilter(
                list(r.args[2]), shape: (Int(r.args[0])!, Int(r.args[1])!),
                kernel: list(r.args[5]), kernelShape: (Int(r.args[3])!, Int(r.args[4])!))
            close(got, list(r.value), 64 * eps * r.scale, "jet")
        }
    }

    func testBeamTuneFixtures() throws {
        for r in try valueRows("beam_tune") {
            let n = Int(r.args[0])!
            let phase = Double(r.args[1])!
            let tune = Double(r.value)!
            let turns = (0..<n).map { cos(2 * Double.pi * (tune * Double($0) + phase)) }
            close([try HepSpectral.beamTune(turns: turns)], [tune], max(32 * eps, 1e-6) * r.scale, "beam_tune")
        }
    }

    func testEventShapeFixtures() throws {
        let tol = 256 * eps
        let tolF = 256 * epsF
        for c in try rows("event_shapes.tsv", "thrust") {
            let m = triples(list(c[1]))
            let want = list(c[3])
            let t = try HepSpectral.thrust(m)
            close([t.thrust, t.major, t.minor], want, tol, "thrust")
            let u = try HepSpectral.thrustU(m, stdDev: m.map { _ in [0, 0, 0] })
            XCTAssertEqual(u.value.thrust, t.thrust)
            XCTAssertEqual(u.stdDev, 0.0)
            let f = try HepSpectral.thrust(narrow(m))
            close([f.thrust, f.major, f.minor].map(Double.init), want, tolF, "thrust float")
        }
        for c in try rows("event_shapes.tsv", "tensors") {
            let m = triples(list(c[1]))
            let v = list(c[3])
            let s = try HepSpectral.sphericity(m)
            let l = try HepSpectral.linearTensor(m)
            close([s.sphericity, s.aplanarity, l.c, l.d] + s.eigenvalues + l.eigenvalues, v, tol, "tensors")
            let zero = m.map { _ in [0.0, 0.0, 0.0] }
            let su = try HepSpectral.sphericityU(m, stdDev: zero)
            let lu = try HepSpectral.linearTensorU(m, stdDev: zero)
            XCTAssertEqual(su.value.sphericity, s.sphericity)
            XCTAssertEqual(su.stdDev.first, 0.0)
            XCTAssertEqual(lu.value.c, l.c)
            XCTAssertEqual(lu.stdDev.second, 0.0)
            let sf = try HepSpectral.sphericity(narrow(m))
            close([Double(sf.sphericity), Double(sf.aplanarity)], [v[0], v[1]], tolF, "sphericity float")
            let lf = try HepSpectral.linearTensor(narrow(m))
            close([Double(lf.c), Double(lf.d)], [v[2], v[3]], tolF, "linear tensor float")
        }
        for c in try rows("event_shapes.tsv", "event_isotropy") {
            let parts = c[1].split(separator: ";").map(String.init)
            let m = triples(list(parts[0]))
            let ring = Int(parts[1])!
            let want = list(c[3])
            XCTAssertEqual(try HepSpectral.eventIsotropyWorkLen(m.count), 2 * m.count)
            close([try HepSpectral.eventIsotropy(m, ringPoints: ring)], want, 1024 * eps, "event_isotropy")
            close([Double(try HepSpectral.eventIsotropy(narrow(m), ringPoints: ring))], want, 1024 * epsF, "event_isotropy float")
        }
    }

    func testEventShapeErrorRows() throws {
        for name in ["thrust", "tensors", "event_isotropy"] {
            for c in try rows("event_shapes.tsv", name, errors: true) {
                let args = c[1].split(separator: ";").map(String.init)
                let m = triples(list(args[0]))
                let field = String(c[2].split(separator: ":")[1])
                if name == "thrust" {
                    XCTAssertEqual(rejected { try HepSpectral.thrust(m) }.name, field)
                } else if name == "tensors" {
                    XCTAssertEqual(rejected { try HepSpectral.sphericity(m) }.name, field)
                    XCTAssertEqual(rejected { try HepSpectral.linearTensor(m) }.name, field)
                } else {
                    XCTAssertEqual(rejected { try HepSpectral.eventIsotropy(m, ringPoints: Int(args[1])!) }.name, field)
                }
            }
        }
    }

    func testFloatFormsAgreeWithDoubleForms() throws {
        let d: [Double] = [0.1, 0.5, 1.0, 0.5, 0.1].map { Double(Float($0)) }
        let f: [Float] = [0.1, 0.5, 1.0, 0.5, 0.1]
        let a = try HepSpectral.smear(d, step: 1.0, resolution: 0.7)
        let b = try HepSpectral.smear(f, step: 1.0, resolution: 0.7)
        for i in a.indices {
            XCTAssertLessThan(abs(a[i] - Double(b[i])), 1e-5, "smear float \(i)")
        }
        let pdf = try HepSpectral.langausPdf(1.0, parameters: [0, 1, 0.5])
        let pdfF = try HepSpectral.langausPdf(Float(1.0), parameters: [0, 1, 0.5])
        XCTAssertLessThan(abs(pdf - Double(pdfF)), 1e-5)
        let inv = try HepSpectral.densityAt({ Complex<Float>(re: exp(-$0), im: 0) }, at: Float(0))
        XCTAssertLessThan(abs(Double(inv.value) - 1 / Double.pi), 1e-3)
        let u = try HepSpectral.smearU(f, stdDev: [0.01], step: 1.0, resolution: 0.7)
        XCTAssertEqual(u.value.count, 5)
        XCTAssertEqual(u.stdDev.count, 5)
    }

    func testUncertaintyForms() throws {
        let u = try HepSpectral.smearU([1.0], stdDev: [0.2], step: 1.0, resolution: 0.0)
        XCTAssertEqual(u.value[0], 1.0)
        XCTAssertEqual(u.stdDev[0], 0.2, accuracy: 1e-15)
        let q = try HepSpectral.applyFilterU(samples: [2.0], amplitudeWeights: [1.0], timeWeights: [0.5], stdDev: [0.0])
        XCTAssertEqual(q.value.first, 2.0)
        XCTAssertEqual(q.value.second, 1.0)
        XCTAssertEqual(q.stdDev.first, 0.0)
        let p = try HepSpectral.langausPdfU(1.0, parameters: [0, 1, 0.5], stdDev: [0, 0, 0])
        XCTAssertEqual(p.first, try HepSpectral.langausPdf(1.0, parameters: [0, 1, 0.5]))
        XCTAssertEqual(p.second, 0.0)
        let cp = try HepSpectral.compoundPoissonU(mean: 1.0, single: [0.0, 1.0], stdMean: 0.0, stdSingle: [0.0], count: 3)
        XCTAssertEqual(cp.stdDev.count, 3)
        let fw = try HepSpectral.foxWolframU([[1.0, 0, 0]], stdDev: [[0.0, 0, 0]], moments: 2)
        XCTAssertEqual(fw.value[0], 1.0)
        XCTAssertEqual(fw.stdDev[0], 0.0)
        XCTAssertGreaterThanOrEqual(try HepSpectral.compoundPoissonScratchLen(3, 2), 0)
        XCTAssertGreaterThanOrEqual(try HepSpectral.beamTuneU(turns: [1, 0, -1, 0, 1, 0, -1, 0], stdDev: [0.0]).second, 0)
    }

    /// Functions with no fixture rows. They are not a failure: the output of the test names them.
    func testFunctionsWithoutReplayData() throws {
        let reasons = [
            "langausMode": "the fixtures have no mode rows",
            "applyFilter": "the fixtures have no rows for the filter output alone",
            "smearKernel": "the fixtures have no rows for a user kernel",
            "wienerDeconvolveU, jetImageFilterU, smearKernelU, langausCdfU": "the fixtures have no rows for uncertain forms",
        ]
        for (name, reason) in reasons.sorted(by: { $0.key < $1.key }) {
            print("NO REPLAY DATA: \(name): \(reason)")
        }
        XCTAssertGreaterThan(try HepSpectral.langausMode(parameters: [0, 1, 0.5]), -10)
        XCTAssertEqual(try HepSpectral.applyFilter(samples: [2.0], amplitudeWeights: [1.0], timeWeights: [0.5]).first, 2.0)
        XCTAssertEqual(try HepSpectral.smearKernel([0, 1, 0], kernel: [1.0]).count, 3)
    }
}
