package hepspectral

// This file ports src/tune.rs: a Hann-windowed spectral peak and its local
// sample derivative.

import "math"

func tuneSize(n int) (float64, error) {
	if int64(n) > math.MaxUint32 {
		return 0, filterBad("turns", "length must fit u32")
	}
	return float64(n), nil
}

// tuneCoordinate is the centred position and the Hann weight of sample j.
func tuneCoordinate(j, n float64) (float64, float64) {
	return j - 0.5*(n-1), 0.5 * (1 - math.Cos(2*math.Pi*j/(n-1)))
}

type tuneMoment [2]float64

// tuneMoments gives the Fourier sum and its first two derivatives.
func tuneMoments[T Float](windowed []T, frequency, n float64) [3]tuneMoment {
	var a, b, c tuneMoment
	j := 0.0
	for _, v := range windowed {
		t := 2 * math.Pi * (j - 0.5*(n-1)) / n
		s, co := math.Sincos(frequency * t)
		re, im := float64(v)*co, -float64(v)*s
		a[0] += re
		a[1] += im
		b[0] += t * im
		b[1] -= t * re
		c[0] -= t * t * re
		c[1] -= t * t * im
		j++
	}
	return [3]tuneMoment{a, b, c}
}

// tunePower gives the power and its first two derivatives.
func tunePower(m [3]tuneMoment) (float64, float64, float64) {
	a, b, c := m[0], m[1], m[2]
	return a[0]*a[0] + a[1]*a[1],
		2 * (a[0]*b[0] + a[1]*b[1]),
		2 * (b[0]*b[0] + b[1]*b[1] + a[0]*c[0] + a[1]*c[1])
}

// tuneRefine finds the maximum near best by a safeguarded Newton search.
func tuneRefine[T Float](windowed []T, n, best float64) float64 {
	lo, hi := math.Max(best-0.5, 0), math.Min(best+0.5, n/2)
	x := best
	for i := 0; i < 48; i++ {
		_, slope, curvature := tunePower(tuneMoments(windowed, x, n))
		if slope > 0 {
			lo = x
		} else {
			hi = x
		}
		next := x - slope/curvature
		if !(curvature < 0 && next > lo && next < hi) {
			next = (lo + hi) / 2
		}
		if math.Abs(next-x) < 8*epsilon[float64]()*n {
			break
		}
		x = next
	}
	return x
}

// tunePeak finds the frequency of the largest line, in lines per window.
func tunePeak[T Float](windowed []T, n float64) float64 {
	best, top := 0.0, -1.0
	for f := 0.0; f <= n/2; f += 0.5 {
		p, _, _ := tunePower(tuneMoments(windowed, f, n))
		if p > top {
			top, best = p, f
		}
	}
	x := tuneRefine(windowed, n, best)
	for _, endpoint := range []float64{0, n / 2} {
		pe, _, _ := tunePower(tuneMoments(windowed, endpoint, n))
		px, _, _ := tunePower(tuneMoments(windowed, x, n))
		if pe > px {
			x = endpoint
		}
	}
	return x / n
}

func tuneScale[T Float](turns []T) float64 {
	scale := 0.0
	for _, v := range turns {
		scale = math.Max(scale, math.Abs(float64(v)))
	}
	return scale
}

// BeamTune is the tune of a beam from the position readings of many turns
// (Rust beam_tune): the largest Hann-windowed Fourier line in [0, 0.5]
// turns^-1, in oscillations per turn. turns are scaled by their largest
// absolute value and weighted by 0.5 (1 - cos(2 pi j / (n - 1))); the
// windowed samples are left in work.
//
// Errors: *InvalidInputError naming turns (fewer than four samples, not
// finite, all zero, or a zero window) or *LengthError naming work (too
// short).
func BeamTune[T Float](turns []T, work []T) (T, error) {
	if len(turns) < 4 {
		return 0, filterBad("turns", "needs at least four samples")
	}
	if err := filterFinite("turns", turns); err != nil {
		return 0, err
	}
	n, err := tuneSize(len(turns))
	if err != nil {
		return 0, err
	}
	if err := filterLength("work", len(work), len(turns), false); err != nil {
		return 0, err
	}
	scale := tuneScale(turns)
	if scale == 0 {
		return 0, filterBad("turns", "must have a nonzero sample")
	}
	allZero := true
	for j, v := range turns {
		_, w := tuneCoordinate(float64(j), n)
		work[j] = fromF64[T]((float64(v) / scale) * w)
		allZero = allZero && work[j] == 0
	}
	if allZero {
		return 0, filterBad("turns", "window must contain a nonzero sample")
	}
	return fromF64[T](tunePeak(work[:len(turns)], n)), nil
}

// tuneSlopeSum is the sum of the squared uncertainty terms of the peak.
func tuneSlopeSum[T Float](turns, stdDev []T, frequency, n, curvature float64, m [3]tuneMoment) float64 {
	scale := tuneScale(turns)
	a, b := m[0], m[1]
	uncertainty := 0.0
	for index := range turns {
		t, w := tuneCoordinate(float64(index), n)
		t = 2 * math.Pi * t / n
		s, c := math.Sincos(frequency * t)
		mixed := 2 * w * (t*(-s*a[0]-c*a[1]) + c*b[0] - s*b[1])
		sd := float64(stdDev[0])
		if len(stdDev) != 1 {
			sd = float64(stdDev[index])
		}
		uncertainty = math.Hypot(uncertainty, mixed/curvature*(sd/scale)/n)
	}
	return uncertainty
}

// BeamTuneU is BeamTune with the uncertainty of the tune (Rust beam_tune_u).
//
// stdDev has one value or one per turn; the errors are independent. The
// uncertainty is the exact first-order propagation through the peak
// condition: sqrt(sum (dx/dturn_j sd_j)^2). A stdDev of zeros gives zero.
//
// Errors: as BeamTune, *LengthError or *InvalidInputError naming std_dev, and
// *InvalidInputError naming turns when the peak is not an isolated interior
// maximum; *OverflowError when the uncertainty is not finite.
func BeamTuneU[T Float](turns []T, stdDev []T, work []T) (T, T, error) {
	if err := filterDeviations(stdDev, len(turns)); err != nil {
		return 0, 0, err
	}
	value, err := BeamTune(turns, work)
	if err != nil {
		return 0, 0, err
	}
	allZero := true
	for _, v := range stdDev {
		allZero = allZero && v == 0
	}
	if allZero {
		return value, 0, nil
	}
	n, err := tuneSize(len(turns))
	if err != nil {
		return 0, 0, err
	}
	frequency := float64(value) * n
	m := tuneMoments(work[:len(turns)], frequency, n)
	_, _, curvature := tunePower(m)
	if frequency <= 0 || frequency >= n/2 || curvature >= 0 {
		return 0, 0, filterBad("turns", "uncertainty needs an isolated interior peak")
	}
	u := fromF64[T](tuneSlopeSum(turns, stdDev, frequency, n, curvature, m))
	if !isFinite(u) {
		return 0, 0, &OverflowError{Function: "beam_tune_u"}
	}
	return value, u, nil
}
