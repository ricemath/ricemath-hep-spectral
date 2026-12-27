package com.ricemath.hepspectral.kotlin

import com.ricemath.hepspectral.HepSpectral as J

/** A complex number, `double` form. */
typealias Complex = J.Complex
/** A complex number, `float` form. */
typealias ComplexF = J.ComplexF
/** Limits of an inversion, `double` form. */
typealias Limits = J.Limits
/** Limits of an inversion, `float` form. */
typealias LimitsF = J.LimitsF
/** A value with its standard deviation (`first` and `second`), `double` form. */
typealias Pair = J.Pair
/** A value with its standard deviation (`first` and `second`), `float` form. */
typealias PairF = J.PairF
/** Two values, each with a standard deviation, `double` form. */
typealias Quad = J.Quad
/** Two values, each with a standard deviation, `float` form. */
typealias QuadF = J.QuadF
/** An inversion result: `value` and `error`, `double` form. */
typealias Inverted = J.Inverted
/** An inversion result: `value` and `error`, `float` form. */
typealias InvertedF = J.InvertedF
/** Arrays `value` and `stdDev`, `double` form. */
typealias Uncertain = J.Uncertain
/** Arrays `value` and `stdDev`, `float` form. */
typealias UncertainF = J.UncertainF
/** Result of [Hep.optimalFilter], `double` form. */
typealias OptimalFilterResult = J.OptimalFilterResult
/** Result of [Hep.optimalFilter], `float` form. */
typealias OptimalFilterResultF = J.OptimalFilterResultF
/** Result of [Hep.thrust]. */
typealias ThrustResult = J.ThrustResult
/** Result of [Hep.thrustU]. */
typealias ThrustU = J.ThrustU
/** Result of [Hep.sphericity]. */
typealias SphericityResult = J.SphericityResult
/** Result of [Hep.sphericityU]. */
typealias SphericityU = J.SphericityU
/** Result of [Hep.linearTensor]. */
typealias LinearTensorResult = J.LinearTensorResult
/** Result of [Hep.linearTensorU]. */
typealias LinearTensorU = J.LinearTensorU
/** An error from the C library. It is the Java exception: read `kind`, `name` and `reason`. */
typealias HepSpectralException = com.ricemath.hepspectral.HepSpectralException

/** The `float` default limits of an inversion. */
val DEFAULT_LIMITS_F: LimitsF = LimitsF(1e-4f, 1e4f, 20000)

/**
 * The functions of the library, in Kotlin. Each function calls the Java class
 * `com.ricemath.hepspectral.HepSpectral`. This layer does no calculation.
 * A name that ends in `U` also gives a standard deviation.
 */
object Hep {
    /** Scratch length for [smear]. */
    fun smearScratchLen(n: Long, step: Double, resolution: Double): Long = J.smearScratchLen(n, step, resolution)
    /** Scratch length for [smear]. `float` form. */
    fun smearScratchLen(n: Long, step: Float, resolution: Float): Long = J.smearScratchLen(n, step, resolution)
    /** Scratch length for [smearKernel]. */
    fun smearKernelScratchLen(n: Long, kernelLen: Long): Long = J.smearKernelScratchLen(n, kernelLen)
    /** Scratch length for [compoundPoisson]. */
    fun compoundPoissonScratchLen(n: Long, singleLen: Long): Long = J.compoundPoissonScratchLen(n, singleLen)
    /** Work length for [eventIsotropy]. */
    fun eventIsotropyWorkLen(particles: Long): Long = J.eventIsotropyWorkLen(particles)
    /** Gaussian smearing of a density. */
    fun smear(density: DoubleArray, step: Double, resolution: Double): DoubleArray = J.smear(density, step, resolution)
    /** Gaussian smearing of a density. `float` form. */
    fun smear(density: FloatArray, step: Float, resolution: Float): FloatArray = J.smear(density, step, resolution)
    /** Gaussian smearing with standard deviations. */
    fun smearU(density: DoubleArray, stdDev: DoubleArray, step: Double, resolution: Double): Uncertain = J.smearU(density, stdDev, step, resolution)
    /** Gaussian smearing with standard deviations. `float` form. */
    fun smearU(density: FloatArray, stdDev: FloatArray, step: Float, resolution: Float): UncertainF = J.smearU(density, stdDev, step, resolution)
    /** Smearing with a given kernel. */
    fun smearKernel(density: DoubleArray, kernel: DoubleArray): DoubleArray = J.smearKernel(density, kernel)
    /** Smearing with a given kernel. `float` form. */
    fun smearKernel(density: FloatArray, kernel: FloatArray): FloatArray = J.smearKernel(density, kernel)
    /** Kernel smearing with standard deviations. */
    fun smearKernelU(density: DoubleArray, stdDev: DoubleArray, kernel: DoubleArray): Uncertain = J.smearKernelU(density, stdDev, kernel)
    /** Kernel smearing with standard deviations. `float` form. */
    fun smearKernelU(density: FloatArray, stdDev: FloatArray, kernel: FloatArray): UncertainF = J.smearKernelU(density, stdDev, kernel)
    /** Langau density at x. Parameters: location, width, shape. */
    fun langausPdf(x: Double, parameters: DoubleArray): Double = J.langausPdf(x, parameters)
    /** Langau density at x. Parameters: location, width, shape. `float` form. */
    fun langausPdf(x: Float, parameters: FloatArray): Float = J.langausPdf(x, parameters)
    /** Langau distribution at x. */
    fun langausCdf(x: Double, parameters: DoubleArray): Double = J.langausCdf(x, parameters)
    /** Langau distribution at x. `float` form. */
    fun langausCdf(x: Float, parameters: FloatArray): Float = J.langausCdf(x, parameters)
    /** Langau density with standard deviation. */
    fun langausPdfU(x: Double, parameters: DoubleArray, stdDev: DoubleArray): Pair = J.langausPdfU(x, parameters, stdDev)
    /** Langau density with standard deviation. `float` form. */
    fun langausPdfU(x: Float, parameters: FloatArray, stdDev: FloatArray): PairF = J.langausPdfU(x, parameters, stdDev)
    /** Langau distribution with standard deviation. */
    fun langausCdfU(x: Double, parameters: DoubleArray, stdDev: DoubleArray): Pair = J.langausCdfU(x, parameters, stdDev)
    /** Langau distribution with standard deviation. `float` form. */
    fun langausCdfU(x: Float, parameters: FloatArray, stdDev: FloatArray): PairF = J.langausCdfU(x, parameters, stdDev)
    /** Mode of the Langau law. */
    fun langausMode(parameters: DoubleArray): Double = J.langausMode(parameters)
    /** Mode of the Langau law. `float` form. */
    fun langausMode(parameters: FloatArray): Float = J.langausMode(parameters)
    /** Fox-Wolfram moments of an event. */
    fun foxWolfram(momenta: Array<DoubleArray>, moments: Long): DoubleArray = J.foxWolfram(momenta, moments)
    /** Fox-Wolfram moments of an event. `float` form. */
    fun foxWolfram(momenta: Array<FloatArray>, moments: Long): FloatArray = J.foxWolfram(momenta, moments)
    /** Fox-Wolfram moments with standard deviations. */
    fun foxWolframU(momenta: Array<DoubleArray>, stdDev: Array<DoubleArray>, moments: Long): Uncertain = J.foxWolframU(momenta, stdDev, moments)
    /** Fox-Wolfram moments with standard deviations. `float` form. */
    fun foxWolframU(momenta: Array<FloatArray>, stdDev: Array<FloatArray>, moments: Long): UncertainF = J.foxWolframU(momenta, stdDev, moments)
    /** Filter of a jet image. */
    fun jetImageFilter(image: DoubleArray, shape: IntArray, kernel: DoubleArray, kernelShape: IntArray): DoubleArray = J.jetImageFilter(image, shape, kernel, kernelShape)
    /** Filter of a jet image. `float` form. */
    fun jetImageFilter(image: FloatArray, shape: IntArray, kernel: FloatArray, kernelShape: IntArray): FloatArray = J.jetImageFilter(image, shape, kernel, kernelShape)
    /** Jet image filter with standard deviations. */
    fun jetImageFilterU(image: DoubleArray, stdDev: DoubleArray, shape: IntArray, kernel: DoubleArray, kernelShape: IntArray): Uncertain = J.jetImageFilterU(image, stdDev, shape, kernel, kernelShape)
    /** Jet image filter with standard deviations. `float` form. */
    fun jetImageFilterU(image: FloatArray, stdDev: FloatArray, shape: IntArray, kernel: FloatArray, kernelShape: IntArray): UncertainF = J.jetImageFilterU(image, stdDev, shape, kernel, kernelShape)
    /** Compound Poisson law by FFT. */
    fun compoundPoisson(mean: Double, single: DoubleArray, n: Long): DoubleArray = J.compoundPoisson(mean, single, n)
    /** Compound Poisson law by FFT. `float` form. */
    fun compoundPoisson(mean: Float, single: FloatArray, n: Long): FloatArray = J.compoundPoisson(mean, single, n)
    /** Compound Poisson law by the Panjer recursion. */
    fun compoundPoissonPanjer(mean: Double, single: DoubleArray, n: Long): DoubleArray = J.compoundPoissonPanjer(mean, single, n)
    /** Compound Poisson law by the Panjer recursion. `float` form. */
    fun compoundPoissonPanjer(mean: Float, single: FloatArray, n: Long): FloatArray = J.compoundPoissonPanjer(mean, single, n)
    /** Compound Poisson law with standard deviations. */
    fun compoundPoissonU(mean: Double, single: DoubleArray, stdMean: Double, stdSingle: DoubleArray, n: Long): Uncertain = J.compoundPoissonU(mean, single, stdMean, stdSingle, n)
    /** Compound Poisson law with standard deviations. `float` form. */
    fun compoundPoissonU(mean: Float, single: FloatArray, stdMean: Float, stdSingle: FloatArray, n: Long): UncertainF = J.compoundPoissonU(mean, single, stdMean, stdSingle, n)
    /** Optimal filter weights. */
    fun optimalFilter(pulse: DoubleArray, slope: DoubleArray, covariance: DoubleArray): OptimalFilterResult = J.optimalFilter(pulse, slope, covariance)
    /** Optimal filter weights. `float` form. */
    fun optimalFilter(pulse: FloatArray, slope: FloatArray, covariance: FloatArray): OptimalFilterResultF = J.optimalFilter(pulse, slope, covariance)
    /** Apply an optimal filter: amplitude and time. */
    fun applyFilter(samples: DoubleArray, amplitudeWeights: DoubleArray, timeWeights: DoubleArray): Pair = J.applyFilter(samples, amplitudeWeights, timeWeights)
    /** Apply an optimal filter: amplitude and time. `float` form. */
    fun applyFilter(samples: FloatArray, amplitudeWeights: FloatArray, timeWeights: FloatArray): PairF = J.applyFilter(samples, amplitudeWeights, timeWeights)
    /** Apply an optimal filter with standard deviations. */
    fun applyFilterU(samples: DoubleArray, amplitudeWeights: DoubleArray, timeWeights: DoubleArray, stdDev: DoubleArray): Quad = J.applyFilterU(samples, amplitudeWeights, timeWeights, stdDev)
    /** Apply an optimal filter with standard deviations. `float` form. */
    fun applyFilterU(samples: FloatArray, amplitudeWeights: FloatArray, timeWeights: FloatArray, stdDev: FloatArray): QuadF = J.applyFilterU(samples, amplitudeWeights, timeWeights, stdDev)
    /** Beam tune from turn-by-turn data. */
    fun beamTune(turns: DoubleArray): Double = J.beamTune(turns)
    /** Beam tune from turn-by-turn data. `float` form. */
    fun beamTune(turns: FloatArray): Float = J.beamTune(turns)
    /** Beam tune with standard deviation. */
    fun beamTuneU(turns: DoubleArray, stdDev: DoubleArray): Pair = J.beamTuneU(turns, stdDev)
    /** Beam tune with standard deviation. `float` form. */
    fun beamTuneU(turns: FloatArray, stdDev: FloatArray): PairF = J.beamTuneU(turns, stdDev)
    /** Wiener deconvolution. */
    fun wienerDeconvolve(data: DoubleArray, response: DoubleArray, noisePower: DoubleArray, signalPower: DoubleArray): DoubleArray = J.wienerDeconvolve(data, response, noisePower, signalPower)
    /** Wiener deconvolution. `float` form. */
    fun wienerDeconvolve(data: FloatArray, response: FloatArray, noisePower: FloatArray, signalPower: FloatArray): FloatArray = J.wienerDeconvolve(data, response, noisePower, signalPower)
    /** Wiener deconvolution with standard deviations. */
    fun wienerDeconvolveU(data: DoubleArray, response: DoubleArray, noisePower: DoubleArray, signalPower: DoubleArray, stdDev: DoubleArray): Uncertain = J.wienerDeconvolveU(data, response, noisePower, signalPower, stdDev)
    /** Wiener deconvolution with standard deviations. `float` form. */
    fun wienerDeconvolveU(data: FloatArray, response: FloatArray, noisePower: FloatArray, signalPower: FloatArray, stdDev: FloatArray): UncertainF = J.wienerDeconvolveU(data, response, noisePower, signalPower, stdDev)
    /** Thrust, major and minor of an event. */
    fun thrust(momenta: Array<DoubleArray>): ThrustResult = J.thrust(momenta)
    /** Thrust, major and minor of an event. `float` form. */
    fun thrust(momenta: Array<FloatArray>): ThrustResult = J.thrust(momenta)
    /** Thrust with standard deviation. */
    fun thrustU(momenta: Array<DoubleArray>, stdDev: Array<DoubleArray>): ThrustU = J.thrustU(momenta, stdDev)
    /** Thrust with standard deviation. `float` form. */
    fun thrustU(momenta: Array<FloatArray>, stdDev: Array<FloatArray>): ThrustU = J.thrustU(momenta, stdDev)
    /** Sphericity and aplanarity. */
    fun sphericity(momenta: Array<DoubleArray>): SphericityResult = J.sphericity(momenta)
    /** Sphericity and aplanarity. `float` form. */
    fun sphericity(momenta: Array<FloatArray>): SphericityResult = J.sphericity(momenta)
    /** Sphericity with standard deviations. */
    fun sphericityU(momenta: Array<DoubleArray>, stdDev: Array<DoubleArray>): SphericityU = J.sphericityU(momenta, stdDev)
    /** Sphericity with standard deviations. `float` form. */
    fun sphericityU(momenta: Array<FloatArray>, stdDev: Array<FloatArray>): SphericityU = J.sphericityU(momenta, stdDev)
    /** Linear tensor C and D. */
    fun linearTensor(momenta: Array<DoubleArray>): LinearTensorResult = J.linearTensor(momenta)
    /** Linear tensor C and D. `float` form. */
    fun linearTensor(momenta: Array<FloatArray>): LinearTensorResult = J.linearTensor(momenta)
    /** Linear tensor with standard deviations. */
    fun linearTensorU(momenta: Array<DoubleArray>, stdDev: Array<DoubleArray>): LinearTensorU = J.linearTensorU(momenta, stdDev)
    /** Linear tensor with standard deviations. `float` form. */
    fun linearTensorU(momenta: Array<FloatArray>, stdDev: Array<FloatArray>): LinearTensorU = J.linearTensorU(momenta, stdDev)
    /** Event isotropy. */
    fun eventIsotropy(momenta: Array<DoubleArray>, ringPoints: Long): Double = J.eventIsotropy(momenta, ringPoints)
    /** Event isotropy. `float` form. */
    fun eventIsotropy(momenta: Array<FloatArray>, ringPoints: Long): Float = J.eventIsotropy(momenta, ringPoints)
    /** Density of a law at [x], from its characteristic function [phi]. */
    fun densityAt(x: Double, limits: Limits = Limits.DEFAULT, phi: (Double) -> Complex): Inverted =
        J.densityAt(J.Characteristic { t -> phi(t) }, x, limits)

    /** Density of a law at [x], `float` form. */
    fun densityAt(x: Float, limits: LimitsF = DEFAULT_LIMITS_F, phi: (Float) -> ComplexF): InvertedF =
        J.densityAt(J.CharacteristicF { t -> phi(t) }, x, limits)

    /** Distribution of a law at [x], from its characteristic function [phi]. */
    fun distributionAt(x: Double, limits: Limits = Limits.DEFAULT, phi: (Double) -> Complex): Inverted =
        J.distributionAt(J.Characteristic { t -> phi(t) }, x, limits)

    /** Distribution of a law at [x], `float` form. */
    fun distributionAt(x: Float, limits: LimitsF = DEFAULT_LIMITS_F, phi: (Float) -> ComplexF): InvertedF =
        J.distributionAt(J.CharacteristicF { t -> phi(t) }, x, limits)

    /** Transverse momentum transform of [f] at [q]. */
    fun transverseMomentum(q: Double, step: Double = 0.001, terms: Long = 4096, f: (Double) -> Double): Inverted =
        J.transverseMomentum(J.Integrand { b -> f(b) }, q, step, terms)

    /** Transverse momentum transform, `float` form. */
    fun transverseMomentum(q: Float, step: Float = 0.001f, terms: Long = 4096, f: (Float) -> Float): InvertedF =
        J.transverseMomentum(J.IntegrandF { b -> f(b) }, q, step, terms)
}
