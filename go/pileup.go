package hepspectral

import "math"

// This file ports src/pileup.rs: the energy of a random number of deposits
// (compound Poisson). The sum has the transform exp(mean (phi - 1)), where phi
// is the transform of single. The FFT version tilts the input with exp(-8 k / m)
// and removes the tilt after the inverse transform.

const (
	pileupTilt   = 8.0
	pileupMaxLen = 1 << 30
)

// pileupFFT is the in-place FFT of a power-of-two length. The inverse is not scaled.
func pileupFFT[T Float](re, im []T, inverse bool) {
	m := min(len(re), len(im))
	pileupBitReverse(re, im, m)
	sign := -1.0
	if inverse {
		sign = 1.0
	}
	for length := 2; length <= m; length *= 2 {
		half := length / 2
		for k := 0; k < half; k++ {
			angle := sign * math.Pi * 2 * float64(k) / float64(length)
			s, c := sinCos(fromF64[T](angle))
			for start := 0; start+length <= m; start += length {
				x, y := start+k, start+k+half
				tr := T(re[y]*c) - T(im[y]*s)
				ti := T(re[y]*s) + T(im[y]*c)
				re[y] = re[x] - tr
				im[y] = im[x] - ti
				re[x] += tr
				im[x] += ti
			}
		}
	}
}

// pileupBitReverse puts the first m items in bit-reversed order.
func pileupBitReverse[T Float](re, im []T, m int) {
	j := 0
	for i := 1; i < m; i++ {
		bit := m >> 1
		for j&bit != 0 {
			j ^= bit
			bit >>= 1
		}
		j |= bit
		if i < j {
			re[i], re[j] = re[j], re[i]
			im[i], im[j] = im[j], im[i]
		}
	}
}

func pileupEmpty(name string) error { return &LengthError{Name: name, Expected: 1, Found: 0} }

// pileupCheck checks the mean, the probabilities and the length of out.
func pileupCheck[T Float](mean T, single []T, outLen int) error {
	if !isFinite(mean) || mean < 0 {
		return &InvalidInputError{Name: "mean", Reason: "must be finite and not negative"}
	}
	if len(single) == 0 {
		return pileupEmpty("single")
	}
	for _, p := range single {
		if !isFinite(p) || p < 0 {
			return &InvalidInputError{Name: "single", Reason: "must be finite and not negative"}
		}
	}
	if outLen == 0 {
		return pileupEmpty("out")
	}
	return nil
}

// pileupPadded is the padded length for n outputs and s probabilities.
func pileupPadded(n, s int) (int, error) {
	need := max(n, s)
	if need > math.MaxInt/4 {
		need = math.MaxInt
	} else {
		need *= 4
	}
	m := 4
	for m < need {
		if m > pileupMaxLen/2 {
			return 0, &OverflowError{Function: "compound_poisson"}
		}
		m *= 2
	}
	return m, nil
}

// CompoundPoissonScratchLen is the Rust function compound_poisson_scratch_len.
// It gives the length of the scratch buffer of CompoundPoisson and
// CompoundPoissonU: 2 * the padded grid length (at least 4 * max(n, singleLen),
// a power of two). Call it before you allocate the buffer. The unit is items.
//
// Errors: *LengthError named "out" when n is 0, named "single" when singleLen
// is 0; *OverflowError when the padded grid has more than 2^30 points.
func CompoundPoissonScratchLen(n int, singleLen int) (int, error) {
	if n <= 0 {
		return 0, pileupEmpty("out")
	}
	if singleLen <= 0 {
		return 0, pileupEmpty("single")
	}
	m, err := pileupPadded(n, singleLen)
	if err != nil {
		return 0, err
	}
	return 2 * m, nil
}

// CompoundPoisson is the Rust function compound_poisson. It writes the law of
// the sum of a Poisson number of deposits by FFT with a tilt:
// out[k] = probability that the sum is k, from the transform exp(mean (phi - 1)).
// The result above len(out) is not returned. mean is the mean number of
// deposits (no unit); single is the law of one deposit on the grid 0, 1, 2, ...
// (probabilities, need not sum to 1).
//
// Errors: *InvalidInputError named "mean" or "single"; *LengthError named
// "out" (empty), "single" (empty) or "scratch" (shorter than
// CompoundPoissonScratchLen); *OverflowError when the padded grid is too large.
func CompoundPoisson[T Float](mean T, single []T, out []T, scratch []T) error {
	if err := pileupCheck(mean, single, len(out)); err != nil {
		return err
	}
	m, err := pileupPadded(len(out), len(single))
	if err != nil {
		return err
	}
	if len(scratch) < 2*m {
		return &LengthError{Name: "scratch", Expected: 2 * m, Found: len(scratch)}
	}
	re, im := scratch[:m], scratch[m:2*m]
	rate := pileupTilt / float64(m)
	clear(re)
	clear(im)
	for k, p := range single {
		re[k] = T(p * exp(fromF64[T](-rate*float64(k))))
	}
	pileupFFT(re, im, false)
	for k := range re {
		magnitude := exp(T(mean * (re[k] - 1)))
		s, c := sinCos(T(mean * im[k]))
		re[k] = T(magnitude * c)
		im[k] = T(magnitude * s)
	}
	pileupFFT(re, im, true)
	scale := 1 / fromF64[T](float64(m))
	value := func(k int) T { return T(T(re[k]*scale) * exp(fromF64[T](rate*float64(k)))) }
	for k := range out {
		if !isFinite(value(k)) {
			return &OverflowError{Function: "compound_poisson"}
		}
	}
	for k := range out {
		out[k] = value(k)
	}
	return nil
}

// CompoundPoissonPanjer is the Rust function compound_poisson_panjer. It gives
// the same law as CompoundPoisson by the recursion of Panjer:
// g_0 = exp(mean (p_0 - 1)), g_k = (mean / k) * sum over j of j p_j g_(k-j).
// It needs no buffer. When exp(mean (p_0 - 1)) underflows (mean above about
// 700) use CompoundPoisson.
//
// Errors: *InvalidInputError named "mean" or "single"; *LengthError named
// "out" or "single" when it is empty; *OverflowError when a result does not fit.
func CompoundPoissonPanjer[T Float](mean T, single []T, out []T) error {
	if err := pileupCheck(mean, single, len(out)); err != nil {
		return err
	}
	out[0] = exp(T(mean * (single[0] - 1)))
	for k := 1; k < len(out); k++ {
		var acc T
		for j := 1; j < len(single) && j <= k; j++ {
			acc += T(T(fromF64[T](float64(j))*single[j]) * out[k-j])
		}
		out[k] = T(mean/fromF64[T](float64(k))) * acc
	}
	for _, v := range out {
		if !isFinite(v) {
			return &OverflowError{Function: "compound_poisson_panjer"}
		}
	}
	return nil
}

// pileupStdCheck checks the standard uncertainties of CompoundPoissonU.
func pileupStdCheck[T Float](stdMean T, stdSingle []T, singleLen int) error {
	ok := func(s T) bool { return isFinite(s) && s >= 0 }
	good := ok(stdMean)
	for _, s := range stdSingle {
		good = good && ok(s)
	}
	if !good {
		return &InvalidInputError{Name: "std_dev", Reason: "must be finite and not negative"}
	}
	if len(stdSingle) != singleLen && len(stdSingle) != 1 {
		return &LengthError{Name: "std_dev", Expected: singleLen, Found: len(stdSingle)}
	}
	return nil
}

// CompoundPoissonU is the Rust function compound_poisson_u. It gives the
// values of CompoundPoisson (the same bits) and a first-order standard
// uncertainty of each: with a probability p_j the derivative is mean * g_(k-j);
// with the mean it is the convolution of single - delta_0 with g; the errors
// are independent. stdMean is the uncertainty of mean; stdSingle has one value
// for each probability, or one value for all. Zeros give zero.
//
// Errors: as CompoundPoisson, and *InvalidInputError or *LengthError named
// "std_dev" (negative, not finite, wrong length); *LengthError named
// "out_std_dev" when it is shorter than out.
func CompoundPoissonU[T Float](mean T, single []T, stdMean T, stdSingle []T, out []T, outStdDev []T, scratch []T) error {
	if err := pileupCheck(mean, single, len(out)); err != nil {
		return err
	}
	if err := pileupStdCheck(stdMean, stdSingle, len(single)); err != nil {
		return err
	}
	if len(outStdDev) < len(out) {
		return &LengthError{Name: "out_std_dev", Expected: len(out), Found: len(outStdDev)}
	}
	if err := CompoundPoisson(mean, single, out, scratch); err != nil {
		return err
	}
	for k := range out {
		dMean := -out[k]
		var variance T
		for j := 0; j < len(single) && j <= k; j++ {
			g := out[k-j]
			dMean += T(single[j] * g)
			s := stdSingle[0]
			if j < len(stdSingle) {
				s = stdSingle[j]
			}
			d := T(T(mean*g) * s)
			variance += T(d * d)
		}
		dm := T(dMean * stdMean)
		outStdDev[k] = sqrt(variance + T(dm*dm))
	}
	return nil
}
