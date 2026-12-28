// Generated from one template for Double. Do not edit by hand: change the template and make both files again.
import CRiceMathHepSpectral

extension Arena {
    func input(_ v: [Double]) -> Input64 {
        let p = alloc(Double.self, v.count)
        for i in v.indices {
            p[i] = v[i]
        }
        return Input64(data: UnsafePointer(p), len: v.count)
    }

    func triples(_ v: [[Double]], _ name: String) throws -> Triples64 {
        for row in v where row.count != 3 {
            throw HepSpectralError(kind: .length, name: name, reason: "each row needs 3 numbers")
        }
        let p = alloc((Double, Double, Double).self, v.count)
        for i in v.indices {
            p[i] = (v[i][0], v[i][1], v[i][2])
        }
        return Triples64(data: UnsafePointer(p), len: v.count)
    }

    func output64(_ n: Int) throws -> Output64 {
        let size = try nonNegative(n, "length")
        return Output64(data: alloc(Double.self, size), staging: alloc(Double.self, size), len: size)
    }

    func read(_ o: Output64) -> [Double] {
        Array(UnsafeBufferPointer(start: o.data, count: o.len))
    }

    func read(_ p: UnsafeMutablePointer<Double>, _ n: Int) -> [Double] {
        Array(UnsafeBufferPointer(start: p, count: n))
    }
}

private func langaus64(_ v: [Double], _ name: String) throws -> Langaus64 {
    try langausLength(v, name)
    return Langaus64(location: v[0], width: v[1], sigma: v[2])
}

private func limits64(_ l: Limits<Double>) throws -> Limits64 {
    Limits64(tolerance: l.tolerance, t_max: l.tMax, max_panels: try nonNegative(l.maxPanels, "limits"))
}

private final class PhiBox64 {
    let function: (Double) throws -> Complex<Double>
    var error: Error?
    init(_ function: @escaping (Double) throws -> Complex<Double>) {
        self.function = function
    }
}

private func phiThunk64(_ t: Double, _ context: UnsafeMutableRawPointer?) -> Pair64 {
    let box = Unmanaged<PhiBox64>.fromOpaque(context!).takeUnretainedValue()
    if box.error == nil {
        do {
            let c = try box.function(t)
            return Pair64(first: c.re, second: c.im)
        } catch {
            box.error = error
        }
    }
    return Pair64(first: .nan, second: .nan)
}

private final class IntegrandBox64 {
    let function: (Double) throws -> Double
    var error: Error?
    init(_ function: @escaping (Double) throws -> Double) {
        self.function = function
    }
}

private func integrandThunk64(_ b: Double, _ context: UnsafeMutableRawPointer?) -> Double {
    let box = Unmanaged<IntegrandBox64>.fromOpaque(context!).takeUnretainedValue()
    if box.error == nil {
        do {
            return try box.function(b)
        } catch {
            box.error = error
        }
    }
    return .nan
}

private func invert64(
    _ phi: @escaping (Double) throws -> Complex<Double>, _ x: Double, _ limits: Limits<Double>, distribution: Bool
) throws -> Inverted<Double> {
    let a = Arena()
    let box = PhiBox64(phi)
    let r = a.alloc(Inverted64.self, 1)
    let lim = try limits64(limits)
    var d = Detail()
    let context = Unmanaged.passUnretained(box).toOpaque()
    let code: Int32
    if distribution {
        code = rm_hepspectral_distribution_at(DistributionAt64(phi: phiThunk64, context: context, x: x, limits: lim, result: r), &d)
    } else {
        code = rm_hepspectral_density_at(DensityAt64(phi: phiThunk64, context: context, x: x, limits: lim, result: r), &d)
    }
    if let e = box.error {
        throw e
    }
    try check(code, d)
    return Inverted(value: r[0].value, error: r[0].error)
}

extension HepSpectral {
    public static func smearScratchLen(_ n: Int, step: Double, resolution: Double) throws -> Int {
        let a = Arena()
        let r = a.alloc(Int.self, 1)
        var d = Detail()
        try check(rm_hepspectral_smear_scratch_len(SmearScratchLen64(n: try nonNegative(n, "n"), step: step, resolution: resolution, result: r), &d), d)
        return r[0]
    }

    public static func smear(_ density: [Double], step: Double, resolution: Double) throws -> [Double] {
        let scratch = try smearScratchLen(density.count, step: step, resolution: resolution)
        let a = Arena()
        let out = try a.output64(density.count)
        let args = Smear64(density: a.input(density), step: step, resolution: resolution, out: out, scratch: try a.output64(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear(args, &d), d)
        return a.read(out)
    }

    public static func smearU(_ density: [Double], stdDev: [Double], step: Double, resolution: Double) throws -> Uncertain<Double> {
        let scratch = try smearScratchLen(density.count, step: step, resolution: resolution)
        let a = Arena()
        let out = try a.output64(density.count)
        let dev = try a.output64(density.count)
        let args = SmearU64(
            density: a.input(density), std_dev: a.input(stdDev), step: step, resolution: resolution,
            out: out, out_std_dev: dev, scratch: try a.output64(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_u(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func smearKernel(_ density: [Double], kernel: [Double]) throws -> [Double] {
        let scratch = try smearKernelScratchLen(density.count, kernel.count, precision: .double)
        let a = Arena()
        let out = try a.output64(density.count)
        let args = SmearKernel64(density: a.input(density), kernel: a.input(kernel), out: out, scratch: try a.output64(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_kernel(args, &d), d)
        return a.read(out)
    }

    public static func smearKernelU(_ density: [Double], stdDev: [Double], kernel: [Double]) throws -> Uncertain<Double> {
        let scratch = try smearKernelScratchLen(density.count, kernel.count, precision: .double)
        let a = Arena()
        let out = try a.output64(density.count)
        let dev = try a.output64(density.count)
        let args = SmearKernelU64(
            density: a.input(density), std_dev: a.input(stdDev), kernel: a.input(kernel),
            out: out, out_std_dev: dev, scratch: try a.output64(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_kernel_u(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func langausPdf(_ x: Double, parameters: [Double]) throws -> Double {
        let a = Arena()
        let r = a.alloc(Double.self, 1)
        var d = Detail()
        try check(rm_hepspectral_langaus_pdf(LangausPdf64(x: x, parameters: try langaus64(parameters, "parameters"), result: r), &d), d)
        return r[0]
    }

    public static func langausCdf(_ x: Double, parameters: [Double]) throws -> Double {
        let a = Arena()
        let r = a.alloc(Double.self, 1)
        var d = Detail()
        try check(rm_hepspectral_langaus_cdf(LangausCdf64(x: x, parameters: try langaus64(parameters, "parameters"), result: r), &d), d)
        return r[0]
    }

    public static func langausMode(parameters: [Double]) throws -> Double {
        let a = Arena()
        let r = a.alloc(Double.self, 1)
        var d = Detail()
        try check(rm_hepspectral_langaus_mode(LangausMode64(parameters: try langaus64(parameters, "parameters"), result: r), &d), d)
        return r[0]
    }

    public static func langausPdfU(_ x: Double, parameters: [Double], stdDev: [Double]) throws -> Pair<Double> {
        let a = Arena()
        let r = a.alloc(Pair64.self, 1)
        var d = Detail()
        let args = LangausPdfU64(x: x, parameters: try langaus64(parameters, "parameters"), std_dev: try langaus64(stdDev, "std_dev"), result: r)
        try check(rm_hepspectral_langaus_pdf_u(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func langausCdfU(_ x: Double, parameters: [Double], stdDev: [Double]) throws -> Pair<Double> {
        let a = Arena()
        let r = a.alloc(Pair64.self, 1)
        var d = Detail()
        let args = LangausCdfU64(x: x, parameters: try langaus64(parameters, "parameters"), std_dev: try langaus64(stdDev, "std_dev"), result: r)
        try check(rm_hepspectral_langaus_cdf_u(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func foxWolfram(_ momenta: [[Double]], moments: Int) throws -> [Double] {
        let a = Arena()
        let out = try a.output64(moments)
        var d = Detail()
        try check(rm_hepspectral_fox_wolfram(FoxWolfram64(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return a.read(out)
    }

    public static func foxWolframU(_ momenta: [[Double]], stdDev: [[Double]], moments: Int) throws -> Uncertain<Double> {
        let a = Arena()
        let out = try a.output64(moments)
        let dev = try a.output64(moments)
        let args = FoxWolframU64(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"),
            out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_fox_wolfram_u(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func jetImageFilter(_ image: [Double], shape: (Int, Int), kernel: [Double], kernelShape: (Int, Int)) throws -> [Double] {
        let a = Arena()
        let out = try a.output64(image.count)
        let args = JetImageFilter64(
            image: a.input(image), shape: (try nonNegative(shape.0, "shape"), try nonNegative(shape.1, "shape")),
            kernel: a.input(kernel), kernel_shape: (try nonNegative(kernelShape.0, "kernel_shape"), try nonNegative(kernelShape.1, "kernel_shape")),
            out: out, scratch: try a.output64(shape.1))
        var d = Detail()
        try check(rm_hepspectral_jet_image_filter(args, &d), d)
        return a.read(out)
    }

    public static func jetImageFilterU(
        _ image: [Double], stdDev: [Double], shape: (Int, Int), kernel: [Double], kernelShape: (Int, Int)
    ) throws -> Uncertain<Double> {
        let a = Arena()
        let out = try a.output64(image.count)
        let dev = try a.output64(image.count)
        let args = JetImageFilterU64(
            image: a.input(image), std_dev: a.input(stdDev),
            shape: (try nonNegative(shape.0, "shape"), try nonNegative(shape.1, "shape")),
            kernel: a.input(kernel), kernel_shape: (try nonNegative(kernelShape.0, "kernel_shape"), try nonNegative(kernelShape.1, "kernel_shape")),
            out: out, out_std_dev: dev, scratch: try a.output64(shape.1))
        var d = Detail()
        try check(rm_hepspectral_jet_image_filter_u(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func densityAt(
        _ phi: @escaping (Double) throws -> Complex<Double>, at x: Double, limits: Limits<Double> = .standard
    ) throws -> Inverted<Double> {
        try invert64(phi, x, limits, distribution: false)
    }

    public static func distributionAt(
        _ phi: @escaping (Double) throws -> Complex<Double>, at x: Double, limits: Limits<Double> = .standard
    ) throws -> Inverted<Double> {
        try invert64(phi, x, limits, distribution: true)
    }

    public static func transverseMomentum(
        _ f: @escaping (Double) throws -> Double, q: Double, step: Double, terms: Int
    ) throws -> Inverted<Double> {
        let a = Arena()
        let box = IntegrandBox64(f)
        let r = a.alloc(Inverted64.self, 1)
        var d = Detail()
        let args = TransverseMomentum64(
            f: integrandThunk64, context: Unmanaged.passUnretained(box).toOpaque(), q: q, step: step,
            terms: try nonNegative(terms, "terms"), result: r)
        let code = rm_hepspectral_transverse_momentum(args, &d)
        if let e = box.error {
            throw e
        }
        try check(code, d)
        return Inverted(value: r[0].value, error: r[0].error)
    }

    public static func compoundPoisson(mean: Double, single: [Double], count n: Int) throws -> [Double] {
        let scratch = try compoundPoissonScratchLen(n, single.count, precision: .double)
        let a = Arena()
        let out = try a.output64(n)
        let args = CompoundPoisson64(mean: mean, single: a.input(single), out: out, scratch: try a.output64(scratch))
        var d = Detail()
        try check(rm_hepspectral_compound_poisson(args, &d), d)
        return a.read(out)
    }

    public static func compoundPoissonPanjer(mean: Double, single: [Double], count n: Int) throws -> [Double] {
        let a = Arena()
        let out = try a.output64(n)
        var d = Detail()
        try check(rm_hepspectral_compound_poisson_panjer(CompoundPoissonPanjer64(mean: mean, single: a.input(single), out: out), &d), d)
        return a.read(out)
    }

    public static func compoundPoissonU(
        mean: Double, single: [Double], stdMean: Double, stdSingle: [Double], count n: Int
    ) throws -> Uncertain<Double> {
        let scratch = try compoundPoissonScratchLen(n, single.count, precision: .double)
        let a = Arena()
        let out = try a.output64(n)
        let dev = try a.output64(n)
        let args = CompoundPoissonU64(
            mean: mean, single: a.input(single), std_mean: stdMean, std_single: a.input(stdSingle),
            out: out, out_std_dev: dev, scratch: try a.output64(scratch))
        var d = Detail()
        try check(rm_hepspectral_compound_poisson_u(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func optimalFilter(pulse: [Double], slope: [Double], covariance: [Double]) throws -> OptimalFilterResult<Double> {
        let size = pulse.count
        let a = Arena()
        let aw = try a.output64(size)
        let tw = try a.output64(size)
        let r = a.alloc(Pair64.self, 1)
        let args = OptimalFilter64(
            pulse: a.input(pulse), slope: a.input(slope), covariance: a.input(covariance),
            amplitude_weights: aw, time_weights: tw, work: try a.output64(size * size + 2 * size), result: r)
        var d = Detail()
        try check(rm_hepspectral_optimal_filter(args, &d), d)
        return OptimalFilterResult(
            amplitudeWeights: a.read(aw), timeWeights: a.read(tw), amplitudeVariance: r[0].first, timeVariance: r[0].second)
    }

    public static func applyFilter(samples: [Double], amplitudeWeights: [Double], timeWeights: [Double]) throws -> Pair<Double> {
        let a = Arena()
        let r = a.alloc(Pair64.self, 1)
        let args = ApplyFilter64(
            samples: a.input(samples), amplitude_weights: a.input(amplitudeWeights), time_weights: a.input(timeWeights), result: r)
        var d = Detail()
        try check(rm_hepspectral_apply_filter(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func applyFilterU(
        samples: [Double], amplitudeWeights: [Double], timeWeights: [Double], stdDev: [Double]
    ) throws -> Quad<Double> {
        let a = Arena()
        let r = a.alloc(Quad64.self, 1)
        let args = ApplyFilterU64(
            samples: a.input(samples), amplitude_weights: a.input(amplitudeWeights), time_weights: a.input(timeWeights),
            std_dev: a.input(stdDev), result: r)
        var d = Detail()
        try check(rm_hepspectral_apply_filter_u(args, &d), d)
        return Quad(
            value: Pair(first: r[0].value.first, second: r[0].value.second),
            stdDev: Pair(first: r[0].std_dev.first, second: r[0].std_dev.second))
    }

    public static func beamTune(turns: [Double]) throws -> Double {
        let a = Arena()
        let r = a.alloc(Double.self, 1)
        var d = Detail()
        try check(rm_hepspectral_beam_tune(BeamTune64(turns: a.input(turns), work: try a.output64(turns.count), result: r), &d), d)
        return r[0]
    }

    public static func beamTuneU(turns: [Double], stdDev: [Double]) throws -> Pair<Double> {
        let a = Arena()
        let r = a.alloc(Pair64.self, 1)
        var d = Detail()
        let args = BeamTuneU64(turns: a.input(turns), std_dev: a.input(stdDev), work: try a.output64(turns.count), result: r)
        try check(rm_hepspectral_beam_tune_u(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func wienerDeconvolve(
        data: [Double], response: [Double], noisePower: [Double], signalPower: [Double]
    ) throws -> [Double] {
        let a = Arena()
        let out = try a.output64(data.count)
        let args = WienerDeconvolve64(
            data: a.input(data), response: a.input(response), noise_power: a.input(noisePower),
            signal_power: a.input(signalPower), out: out, scratch: try a.output64(6 * data.count))
        var d = Detail()
        try check(rm_hepspectral_wiener_deconvolve(args, &d), d)
        return a.read(out)
    }

    public static func wienerDeconvolveU(
        data: [Double], response: [Double], noisePower: [Double], signalPower: [Double], stdDev: [Double]
    ) throws -> Uncertain<Double> {
        let a = Arena()
        let out = try a.output64(data.count)
        let dev = try a.output64(data.count)
        let args = WienerDeconvolveU64(
            data: a.input(data), response: a.input(response), noise_power: a.input(noisePower),
            signal_power: a.input(signalPower), std_dev: a.input(stdDev), out: out, out_std_dev: dev,
            scratch: try a.output64(6 * data.count))
        var d = Detail()
        try check(rm_hepspectral_wiener_deconvolve_u(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    private static func thrustResult(_ v: [Double]) -> ThrustResult<Double> {
        ThrustResult(thrust: v[0], axis: part(v, 1), major: v[4], majorAxis: part(v, 5), minor: v[8], minorAxis: part(v, 9))
    }

    public static func thrust(_ momenta: [[Double]]) throws -> ThrustResult<Double> {
        let a = Arena()
        let out = a.alloc(Double.self, 12)
        var d = Detail()
        try check(rm_hepspectral_thrust(ThrustArgs64(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return thrustResult(a.read(out, 12))
    }

    public static func thrustU(_ momenta: [[Double]], stdDev: [[Double]]) throws -> ThrustU<Double> {
        let a = Arena()
        let out = a.alloc(Double.self, 12)
        let dev = a.alloc(Double.self, 1)
        let args = ThrustUArgs64(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"), out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_thrust_u(args, &d), d)
        return ThrustU(value: thrustResult(a.read(out, 12)), stdDev: dev[0])
    }

    public static func sphericity(_ momenta: [[Double]]) throws -> SphericityResult<Double> {
        let a = Arena()
        let out = a.alloc(Double.self, 5)
        var d = Detail()
        try check(rm_hepspectral_sphericity(SphericityArgs64(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return SphericityResult(sphericity: out[0], aplanarity: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 })
    }

    public static func sphericityU(_ momenta: [[Double]], stdDev: [[Double]]) throws -> SphericityU<Double> {
        let a = Arena()
        let out = a.alloc(Double.self, 5)
        let dev = a.alloc(Double.self, 2)
        let args = SphericityUArgs64(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"), out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_sphericity_u(args, &d), d)
        return SphericityU(
            value: SphericityResult(sphericity: out[0], aplanarity: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 }),
            stdDev: Pair(first: dev[0], second: dev[1]))
    }

    public static func linearTensor(_ momenta: [[Double]]) throws -> LinearTensorResult<Double> {
        let a = Arena()
        let out = a.alloc(Double.self, 5)
        var d = Detail()
        try check(rm_hepspectral_linear_tensor(LinearTensorArgs64(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return LinearTensorResult(c: out[0], d: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 })
    }

    public static func linearTensorU(_ momenta: [[Double]], stdDev: [[Double]]) throws -> LinearTensorU<Double> {
        let a = Arena()
        let out = a.alloc(Double.self, 5)
        let dev = a.alloc(Double.self, 2)
        let args = LinearTensorUArgs64(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"), out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_linear_tensor_u(args, &d), d)
        return LinearTensorU(
            value: LinearTensorResult(c: out[0], d: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 }),
            stdDev: Pair(first: dev[0], second: dev[1]))
    }

    public static func eventIsotropy(_ momenta: [[Double]], ringPoints: Int) throws -> Double {
        let work = try eventIsotropyWorkLen(momenta.count, precision: .double)
        let a = Arena()
        let w = a.alloc(Double.self, work)
        let out = a.alloc(Double.self, 1)
        let args = Iso64(
            momenta: try a.triples(momenta, "momenta"), ring_points: try nonNegative(ringPoints, "ring_points"),
            work: w, work_len: work, out: out)
        var d = Detail()
        try check(rm_hepspectral_event_isotropy(args, &d), d)
        return out[0]
    }
}
