// Generated from one template for Float. Do not edit by hand: change the template and make both files again.
import CRiceMathHepSpectral

extension Arena {
    func input(_ v: [Float]) -> Input32 {
        let p = alloc(Float.self, v.count)
        for i in v.indices {
            p[i] = v[i]
        }
        return Input32(data: UnsafePointer(p), len: v.count)
    }

    func triples(_ v: [[Float]], _ name: String) throws -> Triples32 {
        for row in v where row.count != 3 {
            throw HepSpectralError(kind: .length, name: name, reason: "each row needs 3 numbers")
        }
        let p = alloc((Float, Float, Float).self, v.count)
        for i in v.indices {
            p[i] = (v[i][0], v[i][1], v[i][2])
        }
        return Triples32(data: UnsafePointer(p), len: v.count)
    }

    func output32(_ n: Int) throws -> Output32 {
        let size = try nonNegative(n, "length")
        return Output32(data: alloc(Float.self, size), staging: alloc(Float.self, size), len: size)
    }

    func read(_ o: Output32) -> [Float] {
        Array(UnsafeBufferPointer(start: o.data, count: o.len))
    }

    func read(_ p: UnsafeMutablePointer<Float>, _ n: Int) -> [Float] {
        Array(UnsafeBufferPointer(start: p, count: n))
    }
}

private func langaus32(_ v: [Float], _ name: String) throws -> Langaus32 {
    try langausLength(v, name)
    return Langaus32(location: v[0], width: v[1], sigma: v[2])
}

private func limits32(_ l: Limits<Float>) throws -> Limits32 {
    Limits32(tolerance: l.tolerance, t_max: l.tMax, max_panels: try nonNegative(l.maxPanels, "limits"))
}

private final class PhiBox32 {
    let function: (Float) throws -> Complex<Float>
    var error: Error?
    init(_ function: @escaping (Float) throws -> Complex<Float>) {
        self.function = function
    }
}

private func phiThunk32(_ t: Float, _ context: UnsafeMutableRawPointer?) -> Pair32 {
    let box = Unmanaged<PhiBox32>.fromOpaque(context!).takeUnretainedValue()
    if box.error == nil {
        do {
            let c = try box.function(t)
            return Pair32(first: c.re, second: c.im)
        } catch {
            box.error = error
        }
    }
    return Pair32(first: .nan, second: .nan)
}

private final class IntegrandBox32 {
    let function: (Float) throws -> Float
    var error: Error?
    init(_ function: @escaping (Float) throws -> Float) {
        self.function = function
    }
}

private func integrandThunk32(_ b: Float, _ context: UnsafeMutableRawPointer?) -> Float {
    let box = Unmanaged<IntegrandBox32>.fromOpaque(context!).takeUnretainedValue()
    if box.error == nil {
        do {
            return try box.function(b)
        } catch {
            box.error = error
        }
    }
    return .nan
}

private func invert32(
    _ phi: @escaping (Float) throws -> Complex<Float>, _ x: Float, _ limits: Limits<Float>, distribution: Bool
) throws -> Inverted<Float> {
    let a = Arena()
    let box = PhiBox32(phi)
    let r = a.alloc(Inverted32.self, 1)
    let lim = try limits32(limits)
    var d = Detail()
    let context = Unmanaged.passUnretained(box).toOpaque()
    let code: Int32
    if distribution {
        code = rm_hepspectral_distribution_at_f32(DistributionAt32(phi: phiThunk32, context: context, x: x, limits: lim, result: r), &d)
    } else {
        code = rm_hepspectral_density_at_f32(DensityAt32(phi: phiThunk32, context: context, x: x, limits: lim, result: r), &d)
    }
    if let e = box.error {
        throw e
    }
    try check(code, d)
    return Inverted(value: r[0].value, error: r[0].error)
}

extension HepSpectral {
    public static func smearScratchLen(_ n: Int, step: Float, resolution: Float) throws -> Int {
        let a = Arena()
        let r = a.alloc(Int.self, 1)
        var d = Detail()
        try check(rm_hepspectral_smear_scratch_len_f32(SmearScratchLen32(n: try nonNegative(n, "n"), step: step, resolution: resolution, result: r), &d), d)
        return r[0]
    }

    public static func smear(_ density: [Float], step: Float, resolution: Float) throws -> [Float] {
        let scratch = try smearScratchLen(density.count, step: step, resolution: resolution)
        let a = Arena()
        let out = try a.output32(density.count)
        let args = Smear32(density: a.input(density), step: step, resolution: resolution, out: out, scratch: try a.output32(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_f32(args, &d), d)
        return a.read(out)
    }

    public static func smearU(_ density: [Float], stdDev: [Float], step: Float, resolution: Float) throws -> Uncertain<Float> {
        let scratch = try smearScratchLen(density.count, step: step, resolution: resolution)
        let a = Arena()
        let out = try a.output32(density.count)
        let dev = try a.output32(density.count)
        let args = SmearU32(
            density: a.input(density), std_dev: a.input(stdDev), step: step, resolution: resolution,
            out: out, out_std_dev: dev, scratch: try a.output32(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_u_f32(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func smearKernel(_ density: [Float], kernel: [Float]) throws -> [Float] {
        let scratch = try smearKernelScratchLen(density.count, kernel.count, precision: .float)
        let a = Arena()
        let out = try a.output32(density.count)
        let args = SmearKernel32(density: a.input(density), kernel: a.input(kernel), out: out, scratch: try a.output32(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_kernel_f32(args, &d), d)
        return a.read(out)
    }

    public static func smearKernelU(_ density: [Float], stdDev: [Float], kernel: [Float]) throws -> Uncertain<Float> {
        let scratch = try smearKernelScratchLen(density.count, kernel.count, precision: .float)
        let a = Arena()
        let out = try a.output32(density.count)
        let dev = try a.output32(density.count)
        let args = SmearKernelU32(
            density: a.input(density), std_dev: a.input(stdDev), kernel: a.input(kernel),
            out: out, out_std_dev: dev, scratch: try a.output32(scratch))
        var d = Detail()
        try check(rm_hepspectral_smear_kernel_u_f32(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func langausPdf(_ x: Float, parameters: [Float]) throws -> Float {
        let a = Arena()
        let r = a.alloc(Float.self, 1)
        var d = Detail()
        try check(rm_hepspectral_langaus_pdf_f32(LangausPdf32(x: x, parameters: try langaus32(parameters, "parameters"), result: r), &d), d)
        return r[0]
    }

    public static func langausCdf(_ x: Float, parameters: [Float]) throws -> Float {
        let a = Arena()
        let r = a.alloc(Float.self, 1)
        var d = Detail()
        try check(rm_hepspectral_langaus_cdf_f32(LangausCdf32(x: x, parameters: try langaus32(parameters, "parameters"), result: r), &d), d)
        return r[0]
    }

    public static func langausMode(parameters: [Float]) throws -> Float {
        let a = Arena()
        let r = a.alloc(Float.self, 1)
        var d = Detail()
        try check(rm_hepspectral_langaus_mode_f32(LangausMode32(parameters: try langaus32(parameters, "parameters"), result: r), &d), d)
        return r[0]
    }

    public static func langausPdfU(_ x: Float, parameters: [Float], stdDev: [Float]) throws -> Pair<Float> {
        let a = Arena()
        let r = a.alloc(Pair32.self, 1)
        var d = Detail()
        let args = LangausPdfU32(x: x, parameters: try langaus32(parameters, "parameters"), std_dev: try langaus32(stdDev, "std_dev"), result: r)
        try check(rm_hepspectral_langaus_pdf_u_f32(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func langausCdfU(_ x: Float, parameters: [Float], stdDev: [Float]) throws -> Pair<Float> {
        let a = Arena()
        let r = a.alloc(Pair32.self, 1)
        var d = Detail()
        let args = LangausCdfU32(x: x, parameters: try langaus32(parameters, "parameters"), std_dev: try langaus32(stdDev, "std_dev"), result: r)
        try check(rm_hepspectral_langaus_cdf_u_f32(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func foxWolfram(_ momenta: [[Float]], moments: Int) throws -> [Float] {
        let a = Arena()
        let out = try a.output32(moments)
        var d = Detail()
        try check(rm_hepspectral_fox_wolfram_f32(FoxWolfram32(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return a.read(out)
    }

    public static func foxWolframU(_ momenta: [[Float]], stdDev: [[Float]], moments: Int) throws -> Uncertain<Float> {
        let a = Arena()
        let out = try a.output32(moments)
        let dev = try a.output32(moments)
        let args = FoxWolframU32(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"),
            out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_fox_wolfram_u_f32(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func jetImageFilter(_ image: [Float], shape: (Int, Int), kernel: [Float], kernelShape: (Int, Int)) throws -> [Float] {
        let a = Arena()
        let out = try a.output32(image.count)
        let args = JetImageFilter32(
            image: a.input(image), shape: (try nonNegative(shape.0, "shape"), try nonNegative(shape.1, "shape")),
            kernel: a.input(kernel), kernel_shape: (try nonNegative(kernelShape.0, "kernel_shape"), try nonNegative(kernelShape.1, "kernel_shape")),
            out: out, scratch: try a.output32(shape.1))
        var d = Detail()
        try check(rm_hepspectral_jet_image_filter_f32(args, &d), d)
        return a.read(out)
    }

    public static func jetImageFilterU(
        _ image: [Float], stdDev: [Float], shape: (Int, Int), kernel: [Float], kernelShape: (Int, Int)
    ) throws -> Uncertain<Float> {
        let a = Arena()
        let out = try a.output32(image.count)
        let dev = try a.output32(image.count)
        let args = JetImageFilterU32(
            image: a.input(image), std_dev: a.input(stdDev),
            shape: (try nonNegative(shape.0, "shape"), try nonNegative(shape.1, "shape")),
            kernel: a.input(kernel), kernel_shape: (try nonNegative(kernelShape.0, "kernel_shape"), try nonNegative(kernelShape.1, "kernel_shape")),
            out: out, out_std_dev: dev, scratch: try a.output32(shape.1))
        var d = Detail()
        try check(rm_hepspectral_jet_image_filter_u_f32(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func densityAt(
        _ phi: @escaping (Float) throws -> Complex<Float>, at x: Float, limits: Limits<Float> = .standard
    ) throws -> Inverted<Float> {
        try invert32(phi, x, limits, distribution: false)
    }

    public static func distributionAt(
        _ phi: @escaping (Float) throws -> Complex<Float>, at x: Float, limits: Limits<Float> = .standard
    ) throws -> Inverted<Float> {
        try invert32(phi, x, limits, distribution: true)
    }

    public static func transverseMomentum(
        _ f: @escaping (Float) throws -> Float, q: Float, step: Float, terms: Int
    ) throws -> Inverted<Float> {
        let a = Arena()
        let box = IntegrandBox32(f)
        let r = a.alloc(Inverted32.self, 1)
        var d = Detail()
        let args = TransverseMomentum32(
            f: integrandThunk32, context: Unmanaged.passUnretained(box).toOpaque(), q: q, step: step,
            terms: try nonNegative(terms, "terms"), result: r)
        let code = rm_hepspectral_transverse_momentum_f32(args, &d)
        if let e = box.error {
            throw e
        }
        try check(code, d)
        return Inverted(value: r[0].value, error: r[0].error)
    }

    public static func compoundPoisson(mean: Float, single: [Float], count n: Int) throws -> [Float] {
        let scratch = try compoundPoissonScratchLen(n, single.count, precision: .float)
        let a = Arena()
        let out = try a.output32(n)
        let args = CompoundPoisson32(mean: mean, single: a.input(single), out: out, scratch: try a.output32(scratch))
        var d = Detail()
        try check(rm_hepspectral_compound_poisson_f32(args, &d), d)
        return a.read(out)
    }

    public static func compoundPoissonPanjer(mean: Float, single: [Float], count n: Int) throws -> [Float] {
        let a = Arena()
        let out = try a.output32(n)
        var d = Detail()
        try check(rm_hepspectral_compound_poisson_panjer_f32(CompoundPoissonPanjer32(mean: mean, single: a.input(single), out: out), &d), d)
        return a.read(out)
    }

    public static func compoundPoissonU(
        mean: Float, single: [Float], stdMean: Float, stdSingle: [Float], count n: Int
    ) throws -> Uncertain<Float> {
        let scratch = try compoundPoissonScratchLen(n, single.count, precision: .float)
        let a = Arena()
        let out = try a.output32(n)
        let dev = try a.output32(n)
        let args = CompoundPoissonU32(
            mean: mean, single: a.input(single), std_mean: stdMean, std_single: a.input(stdSingle),
            out: out, out_std_dev: dev, scratch: try a.output32(scratch))
        var d = Detail()
        try check(rm_hepspectral_compound_poisson_u_f32(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    public static func optimalFilter(pulse: [Float], slope: [Float], covariance: [Float]) throws -> OptimalFilterResult<Float> {
        let size = pulse.count
        let a = Arena()
        let aw = try a.output32(size)
        let tw = try a.output32(size)
        let r = a.alloc(Pair32.self, 1)
        let args = OptimalFilter32(
            pulse: a.input(pulse), slope: a.input(slope), covariance: a.input(covariance),
            amplitude_weights: aw, time_weights: tw, work: try a.output32(size * size + 2 * size), result: r)
        var d = Detail()
        try check(rm_hepspectral_optimal_filter_f32(args, &d), d)
        return OptimalFilterResult(
            amplitudeWeights: a.read(aw), timeWeights: a.read(tw), amplitudeVariance: r[0].first, timeVariance: r[0].second)
    }

    public static func applyFilter(samples: [Float], amplitudeWeights: [Float], timeWeights: [Float]) throws -> Pair<Float> {
        let a = Arena()
        let r = a.alloc(Pair32.self, 1)
        let args = ApplyFilter32(
            samples: a.input(samples), amplitude_weights: a.input(amplitudeWeights), time_weights: a.input(timeWeights), result: r)
        var d = Detail()
        try check(rm_hepspectral_apply_filter_f32(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func applyFilterU(
        samples: [Float], amplitudeWeights: [Float], timeWeights: [Float], stdDev: [Float]
    ) throws -> Quad<Float> {
        let a = Arena()
        let r = a.alloc(Quad32.self, 1)
        let args = ApplyFilterU32(
            samples: a.input(samples), amplitude_weights: a.input(amplitudeWeights), time_weights: a.input(timeWeights),
            std_dev: a.input(stdDev), result: r)
        var d = Detail()
        try check(rm_hepspectral_apply_filter_u_f32(args, &d), d)
        return Quad(
            value: Pair(first: r[0].value.first, second: r[0].value.second),
            stdDev: Pair(first: r[0].std_dev.first, second: r[0].std_dev.second))
    }

    public static func beamTune(turns: [Float]) throws -> Float {
        let a = Arena()
        let r = a.alloc(Float.self, 1)
        var d = Detail()
        try check(rm_hepspectral_beam_tune_f32(BeamTune32(turns: a.input(turns), work: try a.output32(turns.count), result: r), &d), d)
        return r[0]
    }

    public static func beamTuneU(turns: [Float], stdDev: [Float]) throws -> Pair<Float> {
        let a = Arena()
        let r = a.alloc(Pair32.self, 1)
        var d = Detail()
        let args = BeamTuneU32(turns: a.input(turns), std_dev: a.input(stdDev), work: try a.output32(turns.count), result: r)
        try check(rm_hepspectral_beam_tune_u_f32(args, &d), d)
        return Pair(first: r[0].first, second: r[0].second)
    }

    public static func wienerDeconvolve(
        data: [Float], response: [Float], noisePower: [Float], signalPower: [Float]
    ) throws -> [Float] {
        let a = Arena()
        let out = try a.output32(data.count)
        let args = WienerDeconvolve32(
            data: a.input(data), response: a.input(response), noise_power: a.input(noisePower),
            signal_power: a.input(signalPower), out: out, scratch: try a.output32(6 * data.count))
        var d = Detail()
        try check(rm_hepspectral_wiener_deconvolve_f32(args, &d), d)
        return a.read(out)
    }

    public static func wienerDeconvolveU(
        data: [Float], response: [Float], noisePower: [Float], signalPower: [Float], stdDev: [Float]
    ) throws -> Uncertain<Float> {
        let a = Arena()
        let out = try a.output32(data.count)
        let dev = try a.output32(data.count)
        let args = WienerDeconvolveU32(
            data: a.input(data), response: a.input(response), noise_power: a.input(noisePower),
            signal_power: a.input(signalPower), std_dev: a.input(stdDev), out: out, out_std_dev: dev,
            scratch: try a.output32(6 * data.count))
        var d = Detail()
        try check(rm_hepspectral_wiener_deconvolve_u_f32(args, &d), d)
        return Uncertain(value: a.read(out), stdDev: a.read(dev))
    }

    private static func thrustResult(_ v: [Float]) -> ThrustResult<Float> {
        ThrustResult(thrust: v[0], axis: part(v, 1), major: v[4], majorAxis: part(v, 5), minor: v[8], minorAxis: part(v, 9))
    }

    public static func thrust(_ momenta: [[Float]]) throws -> ThrustResult<Float> {
        let a = Arena()
        let out = a.alloc(Float.self, 12)
        var d = Detail()
        try check(rm_hepspectral_thrust_f32(ThrustArgs32(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return thrustResult(a.read(out, 12))
    }

    public static func thrustU(_ momenta: [[Float]], stdDev: [[Float]]) throws -> ThrustU<Float> {
        let a = Arena()
        let out = a.alloc(Float.self, 12)
        let dev = a.alloc(Float.self, 1)
        let args = ThrustUArgs32(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"), out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_thrust_u_f32(args, &d), d)
        return ThrustU(value: thrustResult(a.read(out, 12)), stdDev: dev[0])
    }

    public static func sphericity(_ momenta: [[Float]]) throws -> SphericityResult<Float> {
        let a = Arena()
        let out = a.alloc(Float.self, 5)
        var d = Detail()
        try check(rm_hepspectral_sphericity_f32(SphericityArgs32(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return SphericityResult(sphericity: out[0], aplanarity: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 })
    }

    public static func sphericityU(_ momenta: [[Float]], stdDev: [[Float]]) throws -> SphericityU<Float> {
        let a = Arena()
        let out = a.alloc(Float.self, 5)
        let dev = a.alloc(Float.self, 2)
        let args = SphericityUArgs32(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"), out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_sphericity_u_f32(args, &d), d)
        return SphericityU(
            value: SphericityResult(sphericity: out[0], aplanarity: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 }),
            stdDev: Pair(first: dev[0], second: dev[1]))
    }

    public static func linearTensor(_ momenta: [[Float]]) throws -> LinearTensorResult<Float> {
        let a = Arena()
        let out = a.alloc(Float.self, 5)
        var d = Detail()
        try check(rm_hepspectral_linear_tensor_f32(LinearTensorArgs32(momenta: try a.triples(momenta, "momenta"), out: out), &d), d)
        return LinearTensorResult(c: out[0], d: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 })
    }

    public static func linearTensorU(_ momenta: [[Float]], stdDev: [[Float]]) throws -> LinearTensorU<Float> {
        let a = Arena()
        let out = a.alloc(Float.self, 5)
        let dev = a.alloc(Float.self, 2)
        let args = LinearTensorUArgs32(
            momenta: try a.triples(momenta, "momenta"), std_dev: try a.triples(stdDev, "std_dev"), out: out, out_std_dev: dev)
        var d = Detail()
        try check(rm_hepspectral_linear_tensor_u_f32(args, &d), d)
        return LinearTensorU(
            value: LinearTensorResult(c: out[0], d: out[1], eigenvalues: a.read(out, 5).suffix(3).map { $0 }),
            stdDev: Pair(first: dev[0], second: dev[1]))
    }

    public static func eventIsotropy(_ momenta: [[Float]], ringPoints: Int) throws -> Float {
        let work = try eventIsotropyWorkLen(momenta.count, precision: .float)
        let a = Arena()
        let w = a.alloc(Float.self, work)
        let out = a.alloc(Float.self, 1)
        let args = Iso32(
            momenta: try a.triples(momenta, "momenta"), ring_points: try nonNegative(ringPoints, "ring_points"),
            work: w, work_len: work, out: out)
        var d = Detail()
        try check(rm_hepspectral_event_isotropy_f32(args, &d), d)
        return out[0]
    }
}
