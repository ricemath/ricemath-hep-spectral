<?php

declare(strict_types=1);

namespace RiceMath\HepSpectral;

/**
 * The functions of the library. Each method has the last parameter $single:
 * false gives the double form, true gives the float form of the C library.
 * All values are PHP floats; a float result holds the float value as a PHP float.
 */
final class HepSpectral
{
    private function __construct()
    {
    }

    /**
     * Return the Landau density with Gauss resolution.
     *
     * @param list<float|int> $parameters location, width, sigma
     */
    public static function langausPdf(float $x, array $parameters, bool $single = false): float
    {
        return self::langausScalar('langaus_pdf', 'LangausPdf', $x, $parameters, $single);
    }

    /**
     * Return the Landau distribution with Gauss resolution.
     *
     * @param list<float|int> $parameters location, width, sigma
     */
    public static function langausCdf(float $x, array $parameters, bool $single = false): float
    {
        return self::langausScalar('langaus_cdf', 'LangausCdf', $x, $parameters, $single);
    }

    /**
     * Return the density and its standard deviation.
     *
     * @param list<float|int> $parameters location, width, sigma
     * @param list<float|int> $stdDev standard deviations of the three parameters
     */
    public static function langausPdfU(float $x, array $parameters, array $stdDev, bool $single = false): Pair
    {
        return self::langausPair('langaus_pdf_u', 'LangausPdfU', $x, $parameters, $stdDev, $single);
    }

    /**
     * Return the distribution and its standard deviation.
     *
     * @param list<float|int> $parameters location, width, sigma
     * @param list<float|int> $stdDev standard deviations of the three parameters
     */
    public static function langausCdfU(float $x, array $parameters, array $stdDev, bool $single = false): Pair
    {
        return self::langausPair('langaus_cdf_u', 'LangausCdfU', $x, $parameters, $stdDev, $single);
    }

    /**
     * Return the mode of the Landau density with Gauss resolution.
     *
     * @param list<float|int> $parameters location, width, sigma
     */
    public static function langausMode(array $parameters, bool $single = false): float
    {
        $c = Call::to('langaus_mode', 'LangausMode', $single)
            ->langaus('parameters', $parameters)->slot('result', 1)->run();

        return $c->read('result', 1)[0];
    }

    /**
     * Return the Fox-Wolfram moments.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     * @return list<float>
     */
    public static function foxWolfram(array $momenta, int $moments, bool $single = false): array
    {
        $c = Call::to('fox_wolfram', 'FoxWolfram', $single)
            ->tri('momenta', $momenta)->out('out', $moments)->run();

        return $c->read('out');
    }

    /**
     * Return the Fox-Wolfram moments and their standard deviations.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     * @param list<list<float|int>> $stdDev same shape as the momenta
     */
    public static function foxWolframU(array $momenta, array $stdDev, int $moments, bool $single = false): Uncertain
    {
        $c = Call::to('fox_wolfram_u', 'FoxWolframU', $single)
            ->tri('momenta', $momenta)->tri('std_dev', $stdDev)
            ->out('out', $moments)->out('out_std_dev', $moments)->run();

        return new Uncertain($c->read('out'), $c->read('out_std_dev'));
    }

    /**
     * Filter a jet image with a kernel.
     *
     * @param list<float|int> $image row by row
     * @param list<int> $shape rows and columns of the image
     * @param list<float|int> $kernel row by row
     * @param list<int> $kernelShape rows and columns of the kernel
     * @return list<float>
     */
    public static function jetImageFilter(
        array $image,
        array $shape,
        array $kernel,
        array $kernelShape,
        bool $single = false,
    ): array {
        $c = Call::to('jet_image_filter', 'JetImageFilter', $single)
            ->vec('image', $image)->shape('shape', $shape)->vec('kernel', $kernel)
            ->shape('kernel_shape', $kernelShape)->out('out', count($image))
            ->out('scratch', $shape[1] ?? 0)->run();

        return $c->read('out');
    }

    /**
     * Filter a jet image with a kernel, and give the standard deviation of each pixel.
     *
     * @param list<float|int> $image row by row
     * @param list<float|int> $stdDev one value for each pixel
     * @param list<int> $shape rows and columns of the image
     * @param list<float|int> $kernel row by row
     * @param list<int> $kernelShape rows and columns of the kernel
     */
    public static function jetImageFilterU(
        array $image,
        array $stdDev,
        array $shape,
        array $kernel,
        array $kernelShape,
        bool $single = false,
    ): Uncertain {
        $c = Call::to('jet_image_filter_u', 'JetImageFilterU', $single)
            ->vec('image', $image)->vec('std_dev', $stdDev)->shape('shape', $shape)
            ->vec('kernel', $kernel)->shape('kernel_shape', $kernelShape)
            ->out('out', count($image))->out('out_std_dev', count($image))
            ->out('scratch', $shape[1] ?? 0)->run();

        return new Uncertain($c->read('out'), $c->read('out_std_dev'));
    }

    /**
     * Return the density at x from a characteristic function.
     *
     * @param callable(float): Complex $phi the characteristic function
     */
    public static function densityAt(callable $phi, float $x, ?Limits $limits = null, bool $single = false): Inverted
    {
        return self::invert('density_at', 'DensityAt', $phi, $x, $limits, $single);
    }

    /**
     * Return the distribution at x from a characteristic function.
     *
     * @param callable(float): Complex $phi the characteristic function
     */
    public static function distributionAt(
        callable $phi,
        float $x,
        ?Limits $limits = null,
        bool $single = false,
    ): Inverted {
        return self::invert('distribution_at', 'DistributionAt', $phi, $x, $limits, $single);
    }

    /** Return the size of the scratch space of compoundPoisson. */
    public static function compoundPoissonScratchLen(int $n, int $singleLen, bool $single = false): int
    {
        return self::lengths('compound_poisson_scratch_len', 'CompoundPoissonScratchLen', $n, $singleLen, $single);
    }

    /**
     * Return the probabilities of the energy of a random number of deposits, by the FFT.
     *
     * @param list<float|int> $singleDeposit probabilities of one deposit
     * @return list<float>
     */
    public static function compoundPoisson(float $mean, array $singleDeposit, int $n, bool $single = false): array
    {
        $scratch = self::compoundPoissonScratchLen($n, count($singleDeposit), $single);
        $c = Call::to('compound_poisson', 'CompoundPoisson', $single)
            ->real('mean', $mean)->vec('single', $singleDeposit)->out('out', $n)->out('scratch', $scratch)->run();

        return $c->read('out');
    }

    /**
     * Return the same probabilities by the recursion of Panjer.
     *
     * @param list<float|int> $singleDeposit probabilities of one deposit
     * @return list<float>
     */
    public static function compoundPoissonPanjer(
        float $mean,
        array $singleDeposit,
        int $n,
        bool $single = false,
    ): array {
        $c = Call::to('compound_poisson_panjer', 'CompoundPoissonPanjer', $single)
            ->real('mean', $mean)->vec('single', $singleDeposit)->out('out', $n)->run();

        return $c->read('out');
    }

    /**
     * Return the probabilities and their standard deviations.
     *
     * @param list<float|int> $singleDeposit probabilities of one deposit
     * @param list<float|int> $stdSingle standard deviation of each probability
     */
    public static function compoundPoissonU(
        float $mean,
        array $singleDeposit,
        float $stdMean,
        array $stdSingle,
        int $n,
        bool $single = false,
    ): Uncertain {
        $scratch = self::compoundPoissonScratchLen($n, count($singleDeposit), $single);
        $c = Call::to('compound_poisson_u', 'CompoundPoissonU', $single)
            ->real('mean', $mean)->vec('single', $singleDeposit)->real('std_mean', $stdMean)
            ->vec('std_single', $stdSingle)->out('out', $n)->out('out_std_dev', $n)
            ->out('scratch', $scratch)->run();

        return new Uncertain($c->read('out'), $c->read('out_std_dev'));
    }

    /**
     * Return the optimal filter weights for the amplitude and the time of a pulse.
     *
     * @param list<float|int> $pulse the pulse shape
     * @param list<float|int> $slope the slope of the pulse shape
     * @param list<float|int> $covariance noise covariance, row by row
     */
    public static function optimalFilter(
        array $pulse,
        array $slope,
        array $covariance,
        bool $single = false,
    ): OptimalFilterResult {
        $size = count($pulse);
        $c = Call::to('optimal_filter', 'OptimalFilter', $single)
            ->vec('pulse', $pulse)->vec('slope', $slope)->vec('covariance', $covariance)
            ->out('amplitude_weights', $size)->out('time_weights', $size)
            ->out('work', $size * $size + 2 * $size)->slot('result', 2, 'Pair')->run();
        $v = $c->read('result', 2);

        return new OptimalFilterResult($c->read('amplitude_weights'), $c->read('time_weights'), $v[0], $v[1]);
    }

    /**
     * Apply the weights to samples. Return the amplitude and the time.
     *
     * @param list<float|int> $samples
     * @param list<float|int> $amplitudeWeights
     * @param list<float|int> $timeWeights
     */
    public static function applyFilter(
        array $samples,
        array $amplitudeWeights,
        array $timeWeights,
        bool $single = false,
    ): Pair {
        $c = Call::to('apply_filter', 'ApplyFilter', $single)
            ->vec('samples', $samples)->vec('amplitude_weights', $amplitudeWeights)
            ->vec('time_weights', $timeWeights)->slot('result', 2, 'Pair')->run();
        $v = $c->read('result', 2);

        return new Pair($v[0], $v[1]);
    }

    /**
     * Apply the weights to samples with a standard deviation for each sample.
     *
     * @param list<float|int> $samples
     * @param list<float|int> $amplitudeWeights
     * @param list<float|int> $timeWeights
     * @param list<float|int> $stdDev
     */
    public static function applyFilterU(
        array $samples,
        array $amplitudeWeights,
        array $timeWeights,
        array $stdDev,
        bool $single = false,
    ): Quad {
        $c = Call::to('apply_filter_u', 'ApplyFilterU', $single)
            ->vec('samples', $samples)->vec('amplitude_weights', $amplitudeWeights)
            ->vec('time_weights', $timeWeights)->vec('std_dev', $stdDev)->slot('result', 4, 'Quad')->run();
        $v = $c->read('result', 4);

        return new Quad(new Pair($v[0], $v[1]), new Pair($v[2], $v[3]));
    }

    /** Return the size of the scratch space of smear. */
    public static function smearScratchLen(int $n, float $step, float $resolution, bool $single = false): int
    {
        $c = Call::to('smear_scratch_len', 'SmearScratchLen', $single)
            ->size('n', $n)->real('step', $step)->real('resolution', $resolution)->sizeResult()->run();

        return $c->readSize();
    }

    /** Return the size of the scratch space of smearKernel. */
    public static function smearKernelScratchLen(int $n, int $kernelLen, bool $single = false): int
    {
        return self::lengths('smear_kernel_scratch_len', 'SmearKernelScratchLen', $n, $kernelLen, $single, 'kernel_len');
    }

    /**
     * Smear a density with a Gauss resolution.
     *
     * @param list<float|int> $density values on a grid
     * @return list<float>
     */
    public static function smear(array $density, float $step, float $resolution, bool $single = false): array
    {
        $scratch = self::smearScratchLen(count($density), $step, $resolution, $single);
        $c = Call::to('smear', 'Smear', $single)
            ->vec('density', $density)->real('step', $step)->real('resolution', $resolution)
            ->out('out', count($density))->out('scratch', $scratch)->run();

        return $c->read('out');
    }

    /**
     * Smear a density with a kernel on the same grid.
     *
     * @param list<float|int> $density values on a grid
     * @param list<float|int> $kernel
     * @return list<float>
     */
    public static function smearKernel(array $density, array $kernel, bool $single = false): array
    {
        $scratch = self::smearKernelScratchLen(count($density), count($kernel), $single);
        $c = Call::to('smear_kernel', 'SmearKernel', $single)
            ->vec('density', $density)->vec('kernel', $kernel)
            ->out('out', count($density))->out('scratch', $scratch)->run();

        return $c->read('out');
    }

    /**
     * Smear a density and give the standard deviation of each value.
     *
     * @param list<float|int> $density values on a grid
     * @param list<float|int> $stdDev one value for each density value, or one value for all
     */
    public static function smearU(
        array $density,
        array $stdDev,
        float $step,
        float $resolution,
        bool $single = false,
    ): Uncertain {
        $n = count($density);
        $scratch = self::smearScratchLen($n, $step, $resolution, $single);
        $c = Call::to('smear_u', 'SmearU', $single)
            ->vec('density', $density)->vec('std_dev', $stdDev)->real('step', $step)
            ->real('resolution', $resolution)->out('out', $n)->out('out_std_dev', $n)
            ->out('scratch', $scratch)->run();

        return new Uncertain($c->read('out'), $c->read('out_std_dev'));
    }

    /**
     * Smear with a kernel and give the standard deviation of each value.
     *
     * @param list<float|int> $density values on a grid
     * @param list<float|int> $stdDev one value for each density value, or one value for all
     * @param list<float|int> $kernel
     */
    public static function smearKernelU(array $density, array $stdDev, array $kernel, bool $single = false): Uncertain
    {
        $n = count($density);
        $scratch = self::smearKernelScratchLen($n, count($kernel), $single);
        $c = Call::to('smear_kernel_u', 'SmearKernelU', $single)
            ->vec('density', $density)->vec('std_dev', $stdDev)->vec('kernel', $kernel)
            ->out('out', $n)->out('out_std_dev', $n)->out('scratch', $scratch)->run();

        return new Uncertain($c->read('out'), $c->read('out_std_dev'));
    }

    /**
     * Return the transverse-momentum integral of a function.
     *
     * @param callable(float): float $f the function of the impact parameter
     */
    public static function transverseMomentum(
        callable $f,
        float $q,
        float $step,
        int $terms,
        bool $single = false,
    ): Inverted {
        $c = Call::to('transverse_momentum', 'TransverseMomentum', $single)
            ->callback('f', $f, false)->real('q', $q)->real('step', $step)->size('terms', $terms)
            ->slot('result', 2, 'Inverted')->run();
        $v = $c->read('result', 2);

        return new Inverted($v[0], $v[1]);
    }

    /**
     * Return the tune of a beam from the positions of the turns.
     *
     * @param list<float|int> $turns
     */
    public static function beamTune(array $turns, bool $single = false): float
    {
        $c = Call::to('beam_tune', 'BeamTune', $single)
            ->vec('turns', $turns)->out('work', count($turns))->slot('result', 1)->run();

        return $c->read('result', 1)[0];
    }

    /**
     * Return the tune of a beam and its standard deviation.
     *
     * @param list<float|int> $turns
     * @param list<float|int> $stdDev one value for each turn, or one value for all
     */
    public static function beamTuneU(array $turns, array $stdDev, bool $single = false): Pair
    {
        $c = Call::to('beam_tune_u', 'BeamTuneU', $single)
            ->vec('turns', $turns)->vec('std_dev', $stdDev)->out('work', count($turns))
            ->slot('result', 2, 'Pair')->run();
        $v = $c->read('result', 2);

        return new Pair($v[0], $v[1]);
    }

    /**
     * Deconvolve a waveform with a Wiener filter.
     *
     * @param list<float|int> $data
     * @param list<float|int> $response
     * @param list<float|int> $noisePower
     * @param list<float|int> $signalPower
     * @return list<float>
     */
    public static function wienerDeconvolve(
        array $data,
        array $response,
        array $noisePower,
        array $signalPower,
        bool $single = false,
    ): array {
        $n = count($data);
        $c = Call::to('wiener_deconvolve', 'WienerDeconvolve', $single)
            ->vec('data', $data)->vec('response', $response)->vec('noise_power', $noisePower)
            ->vec('signal_power', $signalPower)->out('out', $n)->out('scratch', 6 * $n)->run();

        return $c->read('out');
    }

    /**
     * Deconvolve a waveform and give the standard deviation of each value.
     *
     * @param list<float|int> $data
     * @param list<float|int> $response
     * @param list<float|int> $noisePower
     * @param list<float|int> $signalPower
     * @param list<float|int> $stdDev
     */
    public static function wienerDeconvolveU(
        array $data,
        array $response,
        array $noisePower,
        array $signalPower,
        array $stdDev,
        bool $single = false,
    ): Uncertain {
        $n = count($data);
        $c = Call::to('wiener_deconvolve_u', 'WienerDeconvolveU', $single)
            ->vec('data', $data)->vec('response', $response)->vec('noise_power', $noisePower)
            ->vec('signal_power', $signalPower)->vec('std_dev', $stdDev)->out('out', $n)
            ->out('out_std_dev', $n)->out('scratch', 6 * $n)->run();

        return new Uncertain($c->read('out'), $c->read('out_std_dev'));
    }

    /**
     * Return the thrust of an event, the thrust major and the thrust minor.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     */
    public static function thrust(array $momenta, bool $single = false): ThrustResult
    {
        $c = Call::to('thrust', 'ThrustArgs', $single)->tri('momenta', $momenta)->slot('out', 12)->run();

        return self::toThrust($c->read('out', 12));
    }

    /**
     * Return the thrust with the first-order standard deviation of the thrust.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     * @param list<list<float|int>> $stdDev same shape as the momenta
     */
    public static function thrustU(array $momenta, array $stdDev, bool $single = false): ThrustU
    {
        $c = Call::to('thrust_u', 'ThrustUArgs', $single)->tri('momenta', $momenta)->tri('std_dev', $stdDev)
            ->slot('out', 12)->slot('out_std_dev', 1)->run();

        return new ThrustU(self::toThrust($c->read('out', 12)), $c->read('out_std_dev', 1)[0]);
    }

    /**
     * Return the sphericity and the aplanarity of an event.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     */
    public static function sphericity(array $momenta, bool $single = false): SphericityResult
    {
        $c = Call::to('sphericity', 'SphericityArgs', $single)->tri('momenta', $momenta)->slot('out', 5)->run();
        $v = $c->read('out', 5);

        return new SphericityResult($v[0], $v[1], array_slice($v, 2, 3));
    }

    /**
     * Return the sphericity with its first-order standard deviations.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     * @param list<list<float|int>> $stdDev same shape as the momenta
     */
    public static function sphericityU(array $momenta, array $stdDev, bool $single = false): SphericityU
    {
        $c = Call::to('sphericity_u', 'SphericityUArgs', $single)->tri('momenta', $momenta)
            ->tri('std_dev', $stdDev)->slot('out', 5)->slot('out_std_dev', 2)->run();
        $v = $c->read('out', 5);
        $d = $c->read('out_std_dev', 2);

        return new SphericityU(new SphericityResult($v[0], $v[1], array_slice($v, 2, 3)), new Pair($d[0], $d[1]));
    }

    /**
     * Return the C and D parameters of the linear tensor of an event.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     */
    public static function linearTensor(array $momenta, bool $single = false): LinearTensorResult
    {
        $c = Call::to('linear_tensor', 'LinearTensorArgs', $single)->tri('momenta', $momenta)->slot('out', 5)->run();
        $v = $c->read('out', 5);

        return new LinearTensorResult($v[0], $v[1], array_slice($v, 2, 3));
    }

    /**
     * Return the linear tensor with its first-order standard deviations.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     * @param list<list<float|int>> $stdDev same shape as the momenta
     */
    public static function linearTensorU(array $momenta, array $stdDev, bool $single = false): LinearTensorU
    {
        $c = Call::to('linear_tensor_u', 'LinearTensorUArgs', $single)->tri('momenta', $momenta)
            ->tri('std_dev', $stdDev)->slot('out', 5)->slot('out_std_dev', 2)->run();
        $v = $c->read('out', 5);
        $d = $c->read('out_std_dev', 2);

        return new LinearTensorU(new LinearTensorResult($v[0], $v[1], array_slice($v, 2, 3)), new Pair($d[0], $d[1]));
    }

    /** Return the size of the work space of eventIsotropy. */
    public static function eventIsotropyWorkLen(int $particles, bool $single = false): int
    {
        $c = Call::to('event_isotropy_work_len', 'IsoLen', $single)
            ->size('particles', $particles)->sizeResult()->run();

        return $c->readSize();
    }

    /**
     * Return the isotropy of the transverse momentum of an event: the distance in radians to an even ring.
     *
     * @param list<list<float|int>> $momenta three components for each particle
     */
    public static function eventIsotropy(array $momenta, int $ringPoints, bool $single = false): float
    {
        $work = self::eventIsotropyWorkLen(count($momenta), $single);
        $c = Call::to('event_isotropy', 'Iso', $single)->tri('momenta', $momenta)
            ->size('ring_points', $ringPoints)->slot('work', $work)->size('work_len', $work)
            ->slot('out', 1)->run();

        return $c->read('out', 1)[0];
    }

    /** @param list<float|int> $parameters */
    private static function langausScalar(string $name, string $struct, float $x, array $parameters, bool $single): float
    {
        $c = Call::to($name, $struct, $single)->real('x', $x)->langaus('parameters', $parameters)
            ->slot('result', 1)->run();

        return $c->read('result', 1)[0];
    }

    /**
     * @param list<float|int> $parameters
     * @param list<float|int> $stdDev
     */
    private static function langausPair(
        string $name,
        string $struct,
        float $x,
        array $parameters,
        array $stdDev,
        bool $single,
    ): Pair {
        $c = Call::to($name, $struct, $single)->real('x', $x)->langaus('parameters', $parameters)
            ->langaus('std_dev', $stdDev)->slot('result', 2, 'Pair')->run();
        $v = $c->read('result', 2);

        return new Pair($v[0], $v[1]);
    }

    private static function lengths(
        string $name,
        string $struct,
        int $n,
        int $length,
        bool $single,
        string $second = 'single_len',
    ): int {
        $c = Call::to($name, $struct, $single)->size('n', $n)->size($second, $length)->sizeResult()->run();

        return $c->readSize();
    }

    /** @param callable(float): Complex $phi */
    private static function invert(
        string $name,
        string $struct,
        callable $phi,
        float $x,
        ?Limits $limits,
        bool $single,
    ): Inverted {
        $c = Call::to($name, $struct, $single)->callback('phi', $phi, true)->real('x', $x)
            ->limits($limits ?? new Limits())->slot('result', 2, 'Inverted')->run();
        $v = $c->read('result', 2);

        return new Inverted($v[0], $v[1]);
    }

    /**
     * @param list<float> $v
     */
    private static function toThrust(array $v): ThrustResult
    {
        return new ThrustResult(
            $v[0],
            array_slice($v, 1, 3),
            $v[4],
            array_slice($v, 5, 3),
            $v[8],
            array_slice($v, 9, 3),
        );
    }
}
