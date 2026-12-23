namespace RiceMath.HepSpectral;

/// <summary>A complex number, the result of a characteristic function.</summary>
public readonly record struct Complex<T>(T Re, T Im);

/// <summary>Two numbers.</summary>
public readonly record struct Pair<T>(T First, T Second);

/// <summary>Two values and their standard uncertainties.</summary>
public readonly record struct Quad<T>(Pair<T> Value, Pair<T> StdDev);

/// <summary>A value and its absolute error estimate.</summary>
public readonly record struct Inverted<T>(T Value, T Error);

/// <summary>The three Landau-Gauss parameters: location, width and sigma.</summary>
public readonly record struct Langaus<T>(T Location, T Width, T Sigma);

/// <summary>Limits of an inversion: tolerance, largest argument and largest number of panels.</summary>
public readonly record struct Limits<T>(T Tolerance, T TMax, long MaxPanels);

/// <summary>An array result with the array of its standard uncertainties.</summary>
public readonly record struct Uncertain<T>(T[] Value, T[] StdDev);

/// <summary>The weights of an optimal filter and their variances.</summary>
public readonly record struct OptimalFilterResult<T>(T[] AmplitudeWeights, T[] TimeWeights, T AmplitudeVariance, T TimeVariance);
