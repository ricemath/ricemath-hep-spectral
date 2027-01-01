package com.ricemath.hepspectral;

/**
 * Calls of the ricemath hep-spectral C library. Each method has a {@code double} form and a
 * {@code float} form. A function with uncertainties has the name of the plain function with
 * {@code U} at the end. A rejected input throws {@link HepSpectralException}.
 *
 * <p>Run Java with {@code --enable-native-access=ALL-UNNAMED}. The methods are safe to call
 * from more than one thread.
 */
public final class HepSpectral {
    private HepSpectral() {
    }

    /**
     * A complex number.
     *
     * @param re the real part
     * @param im the imaginary part
     */
    public record Complex(double re, double im) {
    }

    /** A characteristic function: from a real argument to a complex value. */
    @FunctionalInterface
    public interface Characteristic {
        /**
         * Evaluates the function.
         *
         * @param t the argument
         * @return the complex value
         */
        Complex apply(double t);
    }

    /** A real function of one real argument. */
    @FunctionalInterface
    public interface Integrand {
        /**
         * Evaluates the function.
         *
         * @param b the argument
         * @return the value
         */
        double apply(double b);
    }

    /**
     * Limits of an inversion.
     *
     * @param tolerance the absolute tolerance, finite and above 0
     * @param tMax the largest integration argument, finite and above 0
     * @param maxPanels the largest number of panels
     */
    public record Limits(double tolerance, double tMax, long maxPanels) {
        /** The default limits: tolerance 1e-8, tMax 1e8 and 200000 panels. */
        public static final Limits DEFAULT = new Limits(1e-8, 1e8, 200000);
    }

    /**
     * Two numbers.
     *
     * @param first the first number
     * @param second the second number
     */
    public record Pair(double first, double second) {
    }

    /**
     * Two values and their standard uncertainties.
     *
     * @param value the values
     * @param stdDev the standard uncertainties
     */
    public record Quad(Pair value, Pair stdDev) {
    }

    /**
     * A value and its absolute error estimate.
     *
     * @param value the value
     * @param error the error estimate
     */
    public record Inverted(double value, double error) {
    }

    /**
     * Values and their standard uncertainties.
     *
     * @param value the values
     * @param stdDev the standard uncertainties
     */
    public record Uncertain(double[] value, double[] stdDev) {
    }

    /**
     * The result of an optimal filter.
     *
     * @param amplitudeWeights the weights for the amplitude
     * @param timeWeights the weights for the time
     * @param amplitudeVariance the variance of the amplitude
     * @param timeVariance the variance of the time
     */
    public record OptimalFilterResult(double[] amplitudeWeights, double[] timeWeights, double amplitudeVariance,
            double timeVariance) {
    }

    /**
     * A complex number, {@code float} form.
     *
     * @param re the real part
     * @param im the imaginary part
     */
    public record ComplexF(float re, float im) {
    }

    /** A characteristic function, {@code float} form. */
    @FunctionalInterface
    public interface CharacteristicF {
        /**
         * Evaluates the function.
         *
         * @param t the argument
         * @return the complex value
         */
        ComplexF apply(float t);
    }

    /** A real function of one real argument, {@code float} form. */
    @FunctionalInterface
    public interface IntegrandF {
        /**
         * Evaluates the function.
         *
         * @param b the argument
         * @return the value
         */
        float apply(float b);
    }

    /**
     * Limits of an inversion, {@code float} form.
     *
     * @param tolerance the absolute tolerance, finite and above 0
     * @param tMax the largest integration argument, finite and above 0
     * @param maxPanels the largest number of panels
     */
    public record LimitsF(float tolerance, float tMax, long maxPanels) {
    }

    /**
     * Two numbers, {@code float} form.
     *
     * @param first the first number
     * @param second the second number
     */
    public record PairF(float first, float second) {
    }

    /**
     * Two values and their standard uncertainties, {@code float} form.
     *
     * @param value the values
     * @param stdDev the standard uncertainties
     */
    public record QuadF(PairF value, PairF stdDev) {
    }

    /**
     * A value and its absolute error estimate, {@code float} form.
     *
     * @param value the value
     * @param error the error estimate
     */
    public record InvertedF(float value, float error) {
    }

    /**
     * Values and their standard uncertainties, {@code float} form.
     *
     * @param value the values
     * @param stdDev the standard uncertainties
     */
    public record UncertainF(float[] value, float[] stdDev) {
    }

    /**
     * The result of an optimal filter, {@code float} form.
     *
     * @param amplitudeWeights the weights for the amplitude
     * @param timeWeights the weights for the time
     * @param amplitudeVariance the variance of the amplitude
     * @param timeVariance the variance of the time
     */
    public record OptimalFilterResultF(float[] amplitudeWeights, float[] timeWeights, float amplitudeVariance,
            float timeVariance) {
    }

    private static double[] up(float[] v) {
        double[] r = new double[v.length];
        for (int i = 0; i < v.length; i++) {
            r[i] = v[i];
        }
        return r;
    }

    private static double[][] up(float[][] v) {
        double[][] r = new double[v.length][];
        for (int i = 0; i < v.length; i++) {
            r[i] = up(v[i]);
        }
        return r;
    }

    private static Limits up(LimitsF l) {
        return new Limits(l.tolerance(), l.tMax(), l.maxPanels());
    }

    private static Characteristic adaptPhi(CharacteristicF p) {
        return t -> {
            ComplexF c = p.apply((float) t);
            return new Complex(c.re(), c.im());
        };
    }

    private static Integrand adaptIntegrand(IntegrandF p) {
        return b -> p.apply((float) b);
    }

    private static float[] down(double[] v) {
        float[] r = new float[v.length];
        for (int i = 0; i < v.length; i++) {
            r[i] = (float) v[i];
        }
        return r;
    }

    private static UncertainF down(Uncertain u) {
        return new UncertainF(down(u.value()), down(u.stdDev()));
    }

    private static PairF down(Pair p) {
        return new PairF((float) p.first(), (float) p.second());
    }

    private static QuadF down(Quad q) {
        return new QuadF(down(q.value()), down(q.stdDev()));
    }

    private static InvertedF down(Inverted i) {
        return new InvertedF((float) i.value(), (float) i.error());
    }

    private static OptimalFilterResultF down(OptimalFilterResult o) {
        return new OptimalFilterResultF(down(o.amplitudeWeights()), down(o.timeWeights()),
                (float) o.amplitudeVariance(), (float) o.timeVariance());
    }

    /**
     * Returns the work size for a smear.
     *
     * @param n number of output bins
     * @param step grid step, finite and above 0
     * @param resolution Gaussian resolution in the unit of the grid step, finite and not negative
     * @return work size in elements
     */
    public static long smearScratchLen(long n, double step, double resolution) {
        return Engine.smearScratchLen(false, n, step, resolution);
    }

    /**
     * Returns the work size for a smear. This is the {@code float} form.
     *
     * @param n number of output bins
     * @param step grid step, finite and above 0
     * @param resolution Gaussian resolution in the unit of the grid step, finite and not negative
     * @return work size in elements
     */
    public static long smearScratchLen(long n, float step, float resolution) {
        return Engine.smearScratchLen(true, n, (double) step, (double) resolution);
    }

    /**
     * Returns the work size for a smear with a kernel.
     *
     * @param n number of output bins
     * @param kernelLen length of the kernel
     * @return work size in elements
     */
    public static long smearKernelScratchLen(long n, long kernelLen) {
        return Engine.smearKernelScratchLen(false, n, kernelLen);
    }

    /**
     * Returns the work size for a compound Poisson.
     *
     * @param n number of output bins
     * @param singleLen length of the single-deposit probabilities
     * @return work size in elements
     */
    public static long compoundPoissonScratchLen(long n, long singleLen) {
        return Engine.compoundPoissonScratchLen(false, n, singleLen);
    }

    /**
     * Smears a density with a Gaussian resolution.
     *
     * @param density density samples on a uniform grid
     * @param step grid step, finite and above 0
     * @param resolution Gaussian resolution in the unit of the grid step, finite and not negative
     * @return the smeared density
     */
    public static double[] smear(double[] density, double step, double resolution) {
        return Engine.smear(false, density, step, resolution);
    }

    /**
     * Smears a density with a Gaussian resolution. This is the {@code float} form.
     *
     * @param density density samples on a uniform grid
     * @param step grid step, finite and above 0
     * @param resolution Gaussian resolution in the unit of the grid step, finite and not negative
     * @return the smeared density
     */
    public static float[] smear(float[] density, float step, float resolution) {
        return down(Engine.smear(true, up(density), (double) step, (double) resolution));
    }

    /**
     * Smears a density and propagates independent standard uncertainties; the result has the values and their uncertainties.
     *
     * @param density density samples on a uniform grid
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param step grid step, finite and above 0
     * @param resolution Gaussian resolution in the unit of the grid step, finite and not negative
     * @return values and uncertainties
     */
    public static Uncertain smearU(double[] density, double[] stdDev, double step, double resolution) {
        return Engine.smearU(false, density, stdDev, step, resolution);
    }

    /**
     * Smears a density and propagates independent standard uncertainties; the result has the values and their uncertainties. This is the {@code float} form.
     *
     * @param density density samples on a uniform grid
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param step grid step, finite and above 0
     * @param resolution Gaussian resolution in the unit of the grid step, finite and not negative
     * @return values and uncertainties
     */
    public static UncertainF smearU(float[] density, float[] stdDev, float step, float resolution) {
        return down(Engine.smearU(true, up(density), up(stdDev), (double) step, (double) resolution));
    }

    /**
     * Smears a density with a fixed kernel.
     *
     * @param density density samples on a uniform grid
     * @param kernel fixed, odd, dimensionless kernel
     * @return the smeared density
     */
    public static double[] smearKernel(double[] density, double[] kernel) {
        return Engine.smearKernel(false, density, kernel);
    }

    /**
     * Smears a density with a fixed kernel. This is the {@code float} form.
     *
     * @param density density samples on a uniform grid
     * @param kernel fixed, odd, dimensionless kernel
     * @return the smeared density
     */
    public static float[] smearKernel(float[] density, float[] kernel) {
        return down(Engine.smearKernel(true, up(density), up(kernel)));
    }

    /**
     * Smears with a kernel and propagates independent standard uncertainties; the result has the values and their uncertainties.
     *
     * @param density density samples on a uniform grid
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param kernel fixed, odd, dimensionless kernel
     * @return values and uncertainties
     */
    public static Uncertain smearKernelU(double[] density, double[] stdDev, double[] kernel) {
        return Engine.smearKernelU(false, density, stdDev, kernel);
    }

    /**
     * Smears with a kernel and propagates independent standard uncertainties; the result has the values and their uncertainties. This is the {@code float} form.
     *
     * @param density density samples on a uniform grid
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param kernel fixed, odd, dimensionless kernel
     * @return values and uncertainties
     */
    public static UncertainF smearKernelU(float[] density, float[] stdDev, float[] kernel) {
        return down(Engine.smearKernelU(true, up(density), up(stdDev), up(kernel)));
    }

    /**
     * Returns the Landau-Gauss density.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @return the density
     */
    public static double langausPdf(double x, double[] parameters) {
        return Engine.langausPdf(false, x, parameters);
    }

    /**
     * Returns the Landau-Gauss density. This is the {@code float} form.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @return the density
     */
    public static float langausPdf(float x, float[] parameters) {
        return (float) Engine.langausPdf(true, (double) x, up(parameters));
    }

    /**
     * Returns the Landau-Gauss distribution.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @return the cumulative probability
     */
    public static double langausCdf(double x, double[] parameters) {
        return Engine.langausCdf(false, x, parameters);
    }

    /**
     * Writes density values with the bits of {@link #langausPdf(double, double[])}.
     * An invalid row gets NaN. Other rows are written before the scalar error is thrown.
     * For example, {@code langausPdfBatch(new double[] {0}, new double[] {0, 1, 0.5}, out)}
     * writes one density value to a one-element {@code out} array.
     *
     * @param x the points, in the sample unit
     * @param parameters three values: location, width and sigma
     * @param out the caller's result array, with the same length as x
     * @throws HepSpectralException for a length mismatch (nothing written) or invalid scalar input
     */
    public static void langausPdfBatch(double[] x, double[] parameters, double[] out) {
        Engine.langausBatch("langaus_pdf_batch", x, parameters, out);
    }

    /**
     * Writes cumulative probabilities with the bits of {@link #langausCdf(double, double[])}.
     * An invalid row gets NaN. Other rows are written before the scalar error is thrown.
     * For example, {@code langausCdfBatch(new double[] {0}, new double[] {0, 1, 0.5}, out)}
     * writes one probability to a one-element {@code out} array.
     *
     * @param x the points, in the sample unit
     * @param parameters three values: location, width and sigma
     * @param out the caller's result array, with the same length as x
     * @throws HepSpectralException for a length mismatch (nothing written) or invalid scalar input
     */
    public static void langausCdfBatch(double[] x, double[] parameters, double[] out) {
        Engine.langausBatch("langaus_cdf_batch", x, parameters, out);
    }

    /**
     * Returns the Landau-Gauss distribution. This is the {@code float} form.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @return the cumulative probability
     */
    public static float langausCdf(float x, float[] parameters) {
        return (float) Engine.langausCdf(true, (double) x, up(parameters));
    }

    /**
     * Returns the Landau-Gauss density with its uncertainty.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the density as first and its standard uncertainty as second
     */
    public static Pair langausPdfU(double x, double[] parameters, double[] stdDev) {
        return Engine.langausPdfU(false, x, parameters, stdDev);
    }

    /**
     * Returns the Landau-Gauss density with its uncertainty. This is the {@code float} form.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the density as first and its standard uncertainty as second
     */
    public static PairF langausPdfU(float x, float[] parameters, float[] stdDev) {
        return down(Engine.langausPdfU(true, (double) x, up(parameters), up(stdDev)));
    }

    /**
     * Returns the Landau-Gauss distribution with its uncertainty.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the probability as first and its standard uncertainty as second
     */
    public static Pair langausCdfU(double x, double[] parameters, double[] stdDev) {
        return Engine.langausCdfU(false, x, parameters, stdDev);
    }

    /**
     * Returns the Landau-Gauss distribution with its uncertainty. This is the {@code float} form.
     *
     * @param x the point, in the sample unit
     * @param parameters three values: location, width and sigma
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the probability as first and its standard uncertainty as second
     */
    public static PairF langausCdfU(float x, float[] parameters, float[] stdDev) {
        return down(Engine.langausCdfU(true, (double) x, up(parameters), up(stdDev)));
    }

    /**
     * Returns the most probable value of the Landau-Gauss law.
     *
     * @param parameters three values: location, width and sigma
     * @return the mode
     */
    public static double langausMode(double[] parameters) {
        return Engine.langausMode(false, parameters);
    }

    /**
     * Returns the most probable value of the Landau-Gauss law. This is the {@code float} form.
     *
     * @param parameters three values: location, width and sigma
     * @return the mode
     */
    public static float langausMode(float[] parameters) {
        return (float) Engine.langausMode(true, up(parameters));
    }

    /**
     * Returns the Fox-Wolfram moments of an event.
     *
     * @param momenta momenta, one array of three components for each particle
     * @param moments number of moments H0 to H(moments-1)
     * @return the dimensionless moments
     */
    public static double[] foxWolfram(double[][] momenta, long moments) {
        return Engine.foxWolfram(false, momenta, moments);
    }

    /**
     * Returns the Fox-Wolfram moments of an event. This is the {@code float} form.
     *
     * @param momenta momenta, one array of three components for each particle
     * @param moments number of moments H0 to H(moments-1)
     * @return the dimensionless moments
     */
    public static float[] foxWolfram(float[][] momenta, long moments) {
        return down(Engine.foxWolfram(true, up(momenta), moments));
    }

    /**
     * Returns the Fox-Wolfram moments with first-order uncertainties.
     *
     * @param momenta momenta, one array of three components for each particle
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param moments number of moments H0 to H(moments-1)
     * @return moments and uncertainties
     */
    public static Uncertain foxWolframU(double[][] momenta, double[][] stdDev, long moments) {
        return Engine.foxWolframU(false, momenta, stdDev, moments);
    }

    /**
     * Returns the Fox-Wolfram moments with first-order uncertainties. This is the {@code float} form.
     *
     * @param momenta momenta, one array of three components for each particle
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param moments number of moments H0 to H(moments-1)
     * @return moments and uncertainties
     */
    public static UncertainF foxWolframU(float[][] momenta, float[][] stdDev, long moments) {
        return down(Engine.foxWolframU(true, up(momenta), up(stdDev), moments));
    }

    /**
     * Filters a jet image with a fixed kernel.
     *
     * @param image row-major image
     * @param shape image shape: rows and columns
     * @param kernel fixed, odd, dimensionless kernel
     * @param kernelShape kernel shape: rows and columns, both odd
     * @return the filtered image
     */
    public static double[] jetImageFilter(double[] image, int[] shape, double[] kernel, int[] kernelShape) {
        return Engine.jetImageFilter(false, image, shape, kernel, kernelShape);
    }

    /**
     * Filters a jet image with a fixed kernel. This is the {@code float} form.
     *
     * @param image row-major image
     * @param shape image shape: rows and columns
     * @param kernel fixed, odd, dimensionless kernel
     * @param kernelShape kernel shape: rows and columns, both odd
     * @return the filtered image
     */
    public static float[] jetImageFilter(float[] image, int[] shape, float[] kernel, int[] kernelShape) {
        return down(Engine.jetImageFilter(true, up(image), shape, up(kernel), kernelShape));
    }

    /**
     * Filters a jet image and propagates independent standard uncertainties; the result has the values and their uncertainties.
     *
     * @param image row-major image
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param shape image shape: rows and columns
     * @param kernel fixed, odd, dimensionless kernel
     * @param kernelShape kernel shape: rows and columns, both odd
     * @return image and uncertainties
     */
    public static Uncertain jetImageFilterU(double[] image, double[] stdDev, int[] shape, double[] kernel, int[] kernelShape) {
        return Engine.jetImageFilterU(false, image, stdDev, shape, kernel, kernelShape);
    }

    /**
     * Filters a jet image and propagates independent standard uncertainties; the result has the values and their uncertainties. This is the {@code float} form.
     *
     * @param image row-major image
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @param shape image shape: rows and columns
     * @param kernel fixed, odd, dimensionless kernel
     * @param kernelShape kernel shape: rows and columns, both odd
     * @return image and uncertainties
     */
    public static UncertainF jetImageFilterU(float[] image, float[] stdDev, int[] shape, float[] kernel, int[] kernelShape) {
        return down(Engine.jetImageFilterU(true, up(image), up(stdDev), shape, up(kernel), kernelShape));
    }

    /**
     * Inverts a characteristic function to a density.
     *
     * @param phi the characteristic function, from a real argument to a complex value
     * @param x the point, in the sample unit
     * @param limits integration limits
     * @return the density and its error estimate
     */
    @SuppressWarnings("overloads")
    public static Inverted densityAt(Characteristic phi, double x, Limits limits) {
        return Engine.densityAt(false, phi, x, limits);
    }

    /**
     * Inverts a characteristic function to a density. This is the {@code float} form.
     *
     * @param phi the characteristic function, from a real argument to a complex value
     * @param x the point, in the sample unit
     * @param limits integration limits
     * @return the density and its error estimate
     */
    @SuppressWarnings("overloads")
    public static InvertedF densityAt(CharacteristicF phi, float x, LimitsF limits) {
        return down(Engine.densityAt(true, adaptPhi(phi), (double) x, up(limits)));
    }

    /**
     * Inverts a characteristic function to a distribution.
     *
     * @param phi the characteristic function, from a real argument to a complex value
     * @param x the point, in the sample unit
     * @param limits integration limits
     * @return the probability and its error estimate
     */
    @SuppressWarnings("overloads")
    public static Inverted distributionAt(Characteristic phi, double x, Limits limits) {
        return Engine.distributionAt(false, phi, x, limits);
    }

    /**
     * Inverts a characteristic function to a distribution. This is the {@code float} form.
     *
     * @param phi the characteristic function, from a real argument to a complex value
     * @param x the point, in the sample unit
     * @param limits integration limits
     * @return the probability and its error estimate
     */
    @SuppressWarnings("overloads")
    public static InvertedF distributionAt(CharacteristicF phi, float x, LimitsF limits) {
        return down(Engine.distributionAt(true, adaptPhi(phi), (double) x, up(limits)));
    }

    /**
     * Returns compound Poisson probabilities by the fast Fourier transform.
     *
     * @param mean mean number of deposits, finite and not negative
     * @param single probabilities of one deposit, in bins
     * @param n number of output bins
     * @return the probabilities
     */
    public static double[] compoundPoisson(double mean, double[] single, long n) {
        return Engine.compoundPoisson(false, mean, single, n);
    }

    /**
     * Returns compound Poisson probabilities by the fast Fourier transform. This is the {@code float} form.
     *
     * @param mean mean number of deposits, finite and not negative
     * @param single probabilities of one deposit, in bins
     * @param n number of output bins
     * @return the probabilities
     */
    public static float[] compoundPoisson(float mean, float[] single, long n) {
        return down(Engine.compoundPoisson(true, (double) mean, up(single), n));
    }

    /**
     * Returns compound Poisson probabilities by Panjer recursion.
     *
     * @param mean mean number of deposits, finite and not negative
     * @param single probabilities of one deposit, in bins
     * @param n number of output bins
     * @return the probabilities
     */
    public static double[] compoundPoissonPanjer(double mean, double[] single, long n) {
        return Engine.compoundPoissonPanjer(false, mean, single, n);
    }

    /**
     * Returns compound Poisson probabilities by Panjer recursion. This is the {@code float} form.
     *
     * @param mean mean number of deposits, finite and not negative
     * @param single probabilities of one deposit, in bins
     * @param n number of output bins
     * @return the probabilities
     */
    public static float[] compoundPoissonPanjer(float mean, float[] single, long n) {
        return down(Engine.compoundPoissonPanjer(true, (double) mean, up(single), n));
    }

    /**
     * Returns compound Poisson probabilities with first-order uncertainties.
     *
     * @param mean mean number of deposits, finite and not negative
     * @param single probabilities of one deposit, in bins
     * @param stdMean standard uncertainty of the mean
     * @param stdSingle standard uncertainties of the single-deposit probabilities
     * @param n number of output bins
     * @return probabilities and uncertainties
     */
    public static Uncertain compoundPoissonU(double mean, double[] single, double stdMean, double[] stdSingle, long n) {
        return Engine.compoundPoissonU(false, mean, single, stdMean, stdSingle, n);
    }

    /**
     * Returns compound Poisson probabilities with first-order uncertainties. This is the {@code float} form.
     *
     * @param mean mean number of deposits, finite and not negative
     * @param single probabilities of one deposit, in bins
     * @param stdMean standard uncertainty of the mean
     * @param stdSingle standard uncertainties of the single-deposit probabilities
     * @param n number of output bins
     * @return probabilities and uncertainties
     */
    public static UncertainF compoundPoissonU(float mean, float[] single, float stdMean, float[] stdSingle, long n) {
        return down(Engine.compoundPoissonU(true, (double) mean, up(single), (double) stdMean, up(stdSingle), n));
    }

    /**
     * Builds the optimal amplitude and time weights of a pulse.
     *
     * @param pulse pulse shape samples
     * @param slope pulse slope samples
     * @param covariance noise covariance, row-major, size samples by samples
     * @return the weights and their variances
     */
    public static OptimalFilterResult optimalFilter(double[] pulse, double[] slope, double[] covariance) {
        return Engine.optimalFilter(false, pulse, slope, covariance);
    }

    /**
     * Builds the optimal amplitude and time weights of a pulse. This is the {@code float} form.
     *
     * @param pulse pulse shape samples
     * @param slope pulse slope samples
     * @param covariance noise covariance, row-major, size samples by samples
     * @return the weights and their variances
     */
    public static OptimalFilterResultF optimalFilter(float[] pulse, float[] slope, float[] covariance) {
        return down(Engine.optimalFilter(true, up(pulse), up(slope), up(covariance)));
    }

    /**
     * Applies fixed weights to samples.
     *
     * @param samples measured samples
     * @param amplitudeWeights fixed amplitude weights
     * @param timeWeights fixed time weights
     * @return the amplitude as first and the time as second
     */
    public static Pair applyFilter(double[] samples, double[] amplitudeWeights, double[] timeWeights) {
        return Engine.applyFilter(false, samples, amplitudeWeights, timeWeights);
    }

    /**
     * Applies fixed weights to samples. This is the {@code float} form.
     *
     * @param samples measured samples
     * @param amplitudeWeights fixed amplitude weights
     * @param timeWeights fixed time weights
     * @return the amplitude as first and the time as second
     */
    public static PairF applyFilter(float[] samples, float[] amplitudeWeights, float[] timeWeights) {
        return down(Engine.applyFilter(true, up(samples), up(amplitudeWeights), up(timeWeights)));
    }

    /**
     * Applies fixed weights and propagates independent standard uncertainties; the result has the values and their uncertainties.
     *
     * @param samples measured samples
     * @param amplitudeWeights fixed amplitude weights
     * @param timeWeights fixed time weights
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the values and their standard uncertainties
     */
    public static Quad applyFilterU(double[] samples, double[] amplitudeWeights, double[] timeWeights, double[] stdDev) {
        return Engine.applyFilterU(false, samples, amplitudeWeights, timeWeights, stdDev);
    }

    /**
     * Applies fixed weights and propagates independent standard uncertainties; the result has the values and their uncertainties. This is the {@code float} form.
     *
     * @param samples measured samples
     * @param amplitudeWeights fixed amplitude weights
     * @param timeWeights fixed time weights
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the values and their standard uncertainties
     */
    public static QuadF applyFilterU(float[] samples, float[] amplitudeWeights, float[] timeWeights, float[] stdDev) {
        return down(Engine.applyFilterU(true, up(samples), up(amplitudeWeights), up(timeWeights), up(stdDev)));
    }

    /**
     * Computes the integral of b J0(q b) f(b) by Ogata quadrature.
     *
     * @param f the function of b
     * @param q transverse momentum, finite and above 0
     * @param step grid step, finite and above 0
     * @param terms largest number of terms, above 0
     * @return the integral and its truncation error
     */
    @SuppressWarnings("overloads")
    public static Inverted transverseMomentum(Integrand f, double q, double step, long terms) {
        return Engine.transverseMomentum(false, f, q, step, terms);
    }

    /**
     * Computes the integral of b J0(q b) f(b) by Ogata quadrature. This is the {@code float} form.
     *
     * @param f the function of b
     * @param q transverse momentum, finite and above 0
     * @param step grid step, finite and above 0
     * @param terms largest number of terms, above 0
     * @return the integral and its truncation error
     */
    @SuppressWarnings("overloads")
    public static InvertedF transverseMomentum(IntegrandF f, float q, float step, long terms) {
        return down(Engine.transverseMomentum(true, adaptIntegrand(f), (double) q, (double) step, terms));
    }

    /**
     * Returns the beam tune from turn-by-turn readings.
     *
     * @param turns turn-by-turn readings
     * @return the tune in inverse turns
     */
    public static double beamTune(double[] turns) {
        return Engine.beamTune(false, turns);
    }

    /**
     * Returns the beam tune from turn-by-turn readings. This is the {@code float} form.
     *
     * @param turns turn-by-turn readings
     * @return the tune in inverse turns
     */
    public static float beamTune(float[] turns) {
        return (float) Engine.beamTune(true, up(turns));
    }

    /**
     * Returns the beam tune with its first-order uncertainty.
     *
     * @param turns turn-by-turn readings
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the tune as first and its standard uncertainty as second
     */
    public static Pair beamTuneU(double[] turns, double[] stdDev) {
        return Engine.beamTuneU(false, turns, stdDev);
    }

    /**
     * Returns the beam tune with its first-order uncertainty. This is the {@code float} form.
     *
     * @param turns turn-by-turn readings
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return the tune as first and its standard uncertainty as second
     */
    public static PairF beamTuneU(float[] turns, float[] stdDev) {
        return down(Engine.beamTuneU(true, up(turns), up(stdDev)));
    }

    /**
     * Undoes a response with a circular Wiener filter.
     *
     * @param data measured samples
     * @param response response samples
     * @param noisePower noise power spectrum
     * @param signalPower signal power spectrum
     * @return the deconvolved samples
     */
    public static double[] wienerDeconvolve(double[] data, double[] response, double[] noisePower, double[] signalPower) {
        return Engine.wienerDeconvolve(false, data, response, noisePower, signalPower);
    }

    /**
     * Undoes a response with a circular Wiener filter. This is the {@code float} form.
     *
     * @param data measured samples
     * @param response response samples
     * @param noisePower noise power spectrum
     * @param signalPower signal power spectrum
     * @return the deconvolved samples
     */
    public static float[] wienerDeconvolve(float[] data, float[] response, float[] noisePower, float[] signalPower) {
        return down(Engine.wienerDeconvolve(true, up(data), up(response), up(noisePower), up(signalPower)));
    }

    /**
     * Deconvolves and propagates independent standard uncertainties; the result has the values and their uncertainties.
     *
     * @param data measured samples
     * @param response response samples
     * @param noisePower noise power spectrum
     * @param signalPower signal power spectrum
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return values and uncertainties
     */
    public static Uncertain wienerDeconvolveU(double[] data, double[] response, double[] noisePower, double[] signalPower, double[] stdDev) {
        return Engine.wienerDeconvolveU(false, data, response, noisePower, signalPower, stdDev);
    }

    /**
     * Deconvolves and propagates independent standard uncertainties; the result has the values and their uncertainties. This is the {@code float} form.
     *
     * @param data measured samples
     * @param response response samples
     * @param noisePower noise power spectrum
     * @param signalPower signal power spectrum
     * @param stdDev independent standard uncertainties, in the units of the matching input; same length as the input
     * @return values and uncertainties
     */
    public static UncertainF wienerDeconvolveU(float[] data, float[] response, float[] noisePower, float[] signalPower, float[] stdDev) {
        return down(Engine.wienerDeconvolveU(true, up(data), up(response), up(noisePower), up(signalPower), up(stdDev)));
    }

    /**
     * The thrust of an event with its axes and the thrust major and minor.
     *
     * @param thrust the thrust, from 1/2 to 1 (no unit)
     * @param axis the thrust axis, a unit vector
     * @param major the thrust major (no unit)
     * @param majorAxis the axis of the thrust major, a unit vector
     * @param minor the thrust minor (no unit)
     * @param minorAxis the axis of the thrust minor, a unit vector
     */
    public record ThrustResult(double thrust, double[] axis, double major, double[] majorAxis, double minor,
            double[] minorAxis) {
    }

    /**
     * The sphericity and aplanarity of an event.
     *
     * @param sphericity the sphericity (no unit)
     * @param aplanarity the aplanarity (no unit)
     * @param eigenvalues the three eigenvalues of the momentum tensor
     */
    public record SphericityResult(double sphericity, double aplanarity, double[] eigenvalues) {
    }

    /**
     * The C and D parameters of an event.
     *
     * @param c the C parameter (no unit)
     * @param d the D parameter (no unit)
     * @param eigenvalues the three eigenvalues of the linear momentum tensor
     */
    public record LinearTensorResult(double c, double d, double[] eigenvalues) {
    }

    /**
     * A thrust with the standard uncertainty of the thrust.
     *
     * @param value the thrust result
     * @param stdDev the standard uncertainty of the thrust
     */
    public record ThrustU(ThrustResult value, double stdDev) {
    }

    /**
     * A sphericity result with the standard uncertainties of the sphericity and the aplanarity.
     *
     * @param value the sphericity result
     * @param stdDev the uncertainties: first the sphericity, then the aplanarity
     */
    public record SphericityU(SphericityResult value, Pair stdDev) {
    }

    /**
     * A linear tensor result with the standard uncertainties of C and D.
     *
     * @param value the linear tensor result
     * @param stdDev the uncertainties: first C, then D
     */
    public record LinearTensorU(LinearTensorResult value, Pair stdDev) {
    }

    private static double[] part(double[] v, int from, int n) {
        return java.util.Arrays.copyOfRange(v, from, from + n);
    }

    private static ThrustResult toThrust(double[] v) {
        return new ThrustResult(v[0], part(v, 1, 3), v[4], part(v, 5, 3), v[8], part(v, 9, 3));
    }

    private static SphericityResult toSphericity(double[] v) {
        return new SphericityResult(v[0], v[1], part(v, 2, 3));
    }

    private static LinearTensorResult toLinear(double[] v) {
        return new LinearTensorResult(v[0], v[1], part(v, 2, 3));
    }

    private static double[][] widen(float[][] v) {
        return up(v);
    }

    /**
     * Returns the thrust of an event, its axis, the thrust major and the thrust minor.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static ThrustResult thrust(double[][] momenta) {
        double[][] r = Engine.thrust(false, momenta);
        return toThrust(r[0]);
    }

    /**
     * Returns the thrust of an event, its axis, the thrust major and the thrust minor. This is the {@code float} form. The result holds the {@code float} values as {@code double}.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static ThrustResult thrust(float[][] momenta) {
        double[][] r = Engine.thrust(true, widen(momenta));
        return toThrust(r[0]);
    }

    /**
     * Returns the thrust with the first-order uncertainty of the thrust.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param stdDev independent standard uncertainties, same shape as the momenta
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static ThrustU thrustU(double[][] momenta, double[][] stdDev) {
        double[][] r = Engine.thrustU(false, momenta, stdDev);
        return new ThrustU(toThrust(r[0]), r[1][0]);
    }

    /**
     * Returns the thrust with the first-order uncertainty of the thrust. This is the {@code float} form. The result holds the {@code float} values as {@code double}.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param stdDev independent standard uncertainties, same shape as the momenta
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static ThrustU thrustU(float[][] momenta, float[][] stdDev) {
        double[][] r = Engine.thrustU(true, widen(momenta), widen(stdDev));
        return new ThrustU(toThrust(r[0]), r[1][0]);
    }

    /**
     * Returns the sphericity and aplanarity of an event.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static SphericityResult sphericity(double[][] momenta) {
        double[][] r = Engine.sphericity(false, momenta);
        return toSphericity(r[0]);
    }

    /**
     * Returns the sphericity and aplanarity of an event. This is the {@code float} form. The result holds the {@code float} values as {@code double}.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static SphericityResult sphericity(float[][] momenta) {
        double[][] r = Engine.sphericity(true, widen(momenta));
        return toSphericity(r[0]);
    }

    /**
     * Returns the sphericity and aplanarity with first-order uncertainties.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param stdDev independent standard uncertainties, same shape as the momenta
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static SphericityU sphericityU(double[][] momenta, double[][] stdDev) {
        double[][] r = Engine.sphericityU(false, momenta, stdDev);
        return new SphericityU(toSphericity(r[0]), new Pair(r[1][0], r[1][1]));
    }

    /**
     * Returns the sphericity and aplanarity with first-order uncertainties. This is the {@code float} form. The result holds the {@code float} values as {@code double}.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param stdDev independent standard uncertainties, same shape as the momenta
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static SphericityU sphericityU(float[][] momenta, float[][] stdDev) {
        double[][] r = Engine.sphericityU(true, widen(momenta), widen(stdDev));
        return new SphericityU(toSphericity(r[0]), new Pair(r[1][0], r[1][1]));
    }

    /**
     * Returns the C and D parameters of an event.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static LinearTensorResult linearTensor(double[][] momenta) {
        double[][] r = Engine.linearTensor(false, momenta);
        return toLinear(r[0]);
    }

    /**
     * Returns the C and D parameters of an event. This is the {@code float} form. The result holds the {@code float} values as {@code double}.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static LinearTensorResult linearTensor(float[][] momenta) {
        double[][] r = Engine.linearTensor(true, widen(momenta));
        return toLinear(r[0]);
    }

    /**
     * Returns the C and D parameters with first-order uncertainties.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param stdDev independent standard uncertainties, same shape as the momenta
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static LinearTensorU linearTensorU(double[][] momenta, double[][] stdDev) {
        double[][] r = Engine.linearTensorU(false, momenta, stdDev);
        return new LinearTensorU(toLinear(r[0]), new Pair(r[1][0], r[1][1]));
    }

    /**
     * Returns the C and D parameters with first-order uncertainties. This is the {@code float} form. The result holds the {@code float} values as {@code double}.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param stdDev independent standard uncertainties, same shape as the momenta
     * @return the result
     * @throws HepSpectralException when an input is not valid, for example no particles or more than 24 for the thrust
     */
    public static LinearTensorU linearTensorU(float[][] momenta, float[][] stdDev) {
        double[][] r = Engine.linearTensorU(true, widen(momenta), widen(stdDev));
        return new LinearTensorU(toLinear(r[0]), new Pair(r[1][0], r[1][1]));
    }

    /**
     * Returns the isotropy of the transverse momentum of an event: the distance, in radians, to an even ring.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param ringPoints number of points of the ring, from 1 to 65536
     * @return the distance in radians
     * @throws HepSpectralException when an input is not valid
     */
    public static double eventIsotropy(double[][] momenta, long ringPoints) {
        return Engine.eventIsotropy(false, momenta, ringPoints);
    }

    /**
     * Returns the isotropy of the transverse momentum of an event: the distance, in radians, to an even ring. This is the {@code float} form.
     *
     * @param momenta momenta, one array of three components for each particle, in one unit
     * @param ringPoints number of points of the ring, from 1 to 65536
     * @return the distance in radians
     * @throws HepSpectralException when an input is not valid
     */
    public static float eventIsotropy(float[][] momenta, long ringPoints) {
        return (float) Engine.eventIsotropy(true, widen(momenta), ringPoints);
    }

    /**
     * Returns the size of the work space that the C call of {@code eventIsotropy} needs. The library does this for you.
     * The value is the same for {@code double} and {@code float}.
     *
     * @param particles number of particles
     * @return the number of values
     */
    public static long eventIsotropyWorkLen(long particles) {
        return Engine.eventIsotropyWorkLen(false, particles);
    }
}
