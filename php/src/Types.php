<?php

declare(strict_types=1);

namespace RiceMath\HepSpectral;

/** A pair of numbers. */
final readonly class Pair
{
    public function __construct(public float $first, public float $second)
    {
    }
}

/** A value pair and the standard deviation pair of the two values. */
final readonly class Quad
{
    public function __construct(public Pair $value, public Pair $stdDev)
    {
    }
}

/** A value and the estimate of its error. */
final readonly class Inverted
{
    public function __construct(public float $value, public float $error)
    {
    }
}

/** A complex number: the result of a characteristic function. */
final readonly class Complex
{
    public function __construct(public float $re, public float $im = 0.0)
    {
    }
}

/** The limits of a numeric inversion. */
final readonly class Limits
{
    public function __construct(
        public float $tolerance = 1e-8,
        public float $tMax = 1e6,
        public int $maxPanels = 100000,
    ) {
    }
}

/** A list of values, and the standard deviation of each value. */
final readonly class Uncertain
{
    /**
     * @param list<float> $value
     * @param list<float> $stdDev
     */
    public function __construct(public array $value, public array $stdDev)
    {
    }
}

/** The weights of an optimal filter and the variances of the amplitude and the time. */
final readonly class OptimalFilterResult
{
    /**
     * @param list<float> $amplitudeWeights
     * @param list<float> $timeWeights
     */
    public function __construct(
        public array $amplitudeWeights,
        public array $timeWeights,
        public float $amplitudeVariance,
        public float $timeVariance,
    ) {
    }
}

/** The thrust of an event, with the thrust major and the thrust minor and their axes. */
final readonly class ThrustResult
{
    /**
     * @param list<float> $axis
     * @param list<float> $majorAxis
     * @param list<float> $minorAxis
     */
    public function __construct(
        public float $thrust,
        public array $axis,
        public float $major,
        public array $majorAxis,
        public float $minor,
        public array $minorAxis,
    ) {
    }
}

/** The sphericity of an event, its aplanarity and the eigenvalues. */
final readonly class SphericityResult
{
    /** @param list<float> $eigenvalues */
    public function __construct(public float $sphericity, public float $aplanarity, public array $eigenvalues)
    {
    }
}

/** The C and D parameters of the linear tensor of an event, and the eigenvalues. */
final readonly class LinearTensorResult
{
    /** @param list<float> $eigenvalues */
    public function __construct(public float $c, public float $d, public array $eigenvalues)
    {
    }
}

/** The thrust and its standard deviation. */
final readonly class ThrustU
{
    public function __construct(public ThrustResult $value, public float $stdDev)
    {
    }
}

/** The sphericity and the standard deviations of the sphericity and the aplanarity. */
final readonly class SphericityU
{
    public function __construct(public SphericityResult $value, public Pair $stdDev)
    {
    }
}

/** The linear tensor and the standard deviations of C and D. */
final readonly class LinearTensorU
{
    public function __construct(public LinearTensorResult $value, public Pair $stdDev)
    {
    }
}
