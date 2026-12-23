package hepspectral

// This file ports src/waveform.rs: circular Wiener deconvolution of real
// detector samples.

import "math"

// waveformTransform is a radix-two transform, or a direct transform for other
// lengths. Inverses are scaled.
func waveformTransform[T Float](re, im, tr, ti []T, inverse bool) {
	n := len(re)
	sign := -1.0
	if inverse {
		sign = 1.0
	}
	if n&(n-1) == 0 && n > 0 {
		waveformRadix(re, im, sign)
	} else {
		waveformDirect(re, im, tr, ti, sign)
	}
	if inverse {
		scale := fromF64[T](float64(n))
		for i := range re {
			re[i] = re[i] / scale
			im[i] = im[i] / scale
		}
	}
}

// waveformRadix is the radix-two transform in place.
func waveformRadix[T Float](re, im []T, sign float64) {
	n := len(re)
	pileupBitReverse(re, im, n)
	for width := 2; width <= n; width *= 2 {
		half := width / 2
		for start := 0; start+width <= n; start += width {
			for k := 0; k < half; k++ {
				s, c := sinCos(fromF64[T](sign * (2 * math.Pi) * float64(k) / float64(width)))
				x, y := start+k, start+half+k
				r := T(T(re[y]*c) - T(im[y]*s))
				i := T(T(re[y]*s) + T(im[y]*c))
				re[y] = re[x] - r
				im[y] = im[x] - i
				re[x] = re[x] + r
				im[x] = im[x] + i
			}
		}
	}
}

// waveformDirect is the direct transform for any length.
func waveformDirect[T Float](re, im, tr, ti []T, sign float64) {
	n := len(re)
	for k := range tr {
		var r, i T
		for j := range re {
			turns := math.Mod(float64(k)*float64(j), float64(n))
			s, c := sinCos(fromF64[T](sign * (2 * math.Pi) * turns / float64(n)))
			r = T(T(r+T(re[j]*c)) - T(im[j]*s))
			i = T(T(i+T(re[j]*s)) + T(im[j]*c))
		}
		tr[k], ti[k] = r, i
	}
	copy(re, tr)
	copy(im, ti)
}

// waveformMultiply multiplies two complex spectra in place.
func waveformMultiply[T Float](re, im, kr, ki []T) {
	for i := range re {
		v := T(T(re[i]*kr[i]) - T(im[i]*ki[i]))
		im[i] = T(T(re[i]*ki[i]) + T(im[i]*kr[i]))
		re[i] = v
	}
}

// waveformCheck checks the measured samples and the fixed spectral model and
// gives the scratch length 6 n.
func waveformCheck[T Float](data, response, noise, signal []T) (int, error) {
	n := len(data)
	if err := filterLength("data", n, 1, false); err != nil {
		return 0, err
	}
	if int64(n) > math.MaxUint32 {
		return 0, &OverflowError{Function: "wiener_deconvolve"}
	}
	if err := filterFinite("data", data); err != nil {
		return 0, err
	}
	named := []struct {
		name   string
		values []T
	}{{"response", response}, {"noise_power", noise}, {"signal_power", signal}}
	for _, nv := range named {
		if err := filterLength(nv.name, len(nv.values), n, true); err != nil {
			return 0, err
		}
		if err := filterFinite(nv.name, nv.values); err != nil {
			return 0, err
		}
	}
	for _, v := range noise {
		if v < 0 {
			return 0, filterBad("noise_power", "must not be negative")
		}
	}
	for _, v := range signal {
		if v <= 0 {
			return 0, filterBad("signal_power", "must be positive")
		}
	}
	return 6 * n, nil
}

// waveformGain turns kr, ki (the spectrum of the response) into the Wiener
// gain conj(H) / (|H|^2 + noise / signal).
func waveformGain[T Float](kr, ki, noise, signal []T) error {
	for i := range kr {
		d, err := filterComputed(T(T(T(kr[i]*kr[i])+T(ki[i]*ki[i]))+T(noise[i]/signal[i])), "wiener_deconvolve")
		if err != nil {
			return err
		}
		if d <= 0 {
			return filterBad("response", "filter denominator must be positive")
		}
		kr[i] = kr[i] / d
		ki[i] = -ki[i] / d
	}
	return nil
}

// WienerDeconvolve deconvolves a real waveform with a circular Wiener filter
// (Rust wiener_deconvolve).
//
// With the unscaled forward DFT H of response, the gain is
// conj(H) / (|H|^2 + noise_power / signal_power). The result is the real part
// of the inverse DFT of the filtered data. All four inputs have length
// n > 0, in the unit of the samples. Powers use DFT order. out needs n
// entries and scratch needs 6 n; extra entries are unchanged. Radix-two
// lengths use an FFT; other lengths use the direct DFT.
//
// Errors: *InvalidInputError naming non-finite samples, noise_power
// (negative), signal_power (not positive) or response (a gain denominator is
// not positive); *LengthError naming data (empty), unequal inputs or short
// out or scratch; *OverflowError on arithmetic overflow. out is unchanged on
// error.
func WienerDeconvolve[T Float](data []T, response []T, noisePower []T, signalPower []T, out []T, scratch []T) error {
	need, err := waveformCheck(data, response, noisePower, signalPower)
	if err != nil {
		return err
	}
	n := len(data)
	if err := filterLength("out", len(out), n, false); err != nil {
		return err
	}
	if err := filterLength("scratch", len(scratch), need, false); err != nil {
		return err
	}
	re, im, kr, ki, tr, ti := waveformSplit(scratch, n)
	copy(kr, response)
	clear(ki)
	waveformTransform(kr, ki, tr, ti, false)
	if err := waveformGain(kr, ki, noisePower, signalPower); err != nil {
		return err
	}
	copy(re, data)
	clear(im)
	waveformTransform(re, im, tr, ti, false)
	waveformMultiply(re, im, kr, ki)
	waveformTransform(re, im, tr, ti, true)
	for _, v := range re {
		if _, err := filterComputed(v, "wiener_deconvolve"); err != nil {
			return err
		}
	}
	copy(out, re)
	return nil
}

// waveformSplit cuts scratch into six buffers of n values.
func waveformSplit[T Float](scratch []T, n int) (re, im, kr, ki, tr, ti []T) {
	return scratch[:n], scratch[n : 2*n], scratch[2*n : 3*n], scratch[3*n : 4*n], scratch[4*n : 5*n], scratch[5*n : 6*n]
}

// waveformVariance writes the standard uncertainty of each output: the
// square root of the circular convolution of g*g with std_dev^2, with g the
// impulse response of the filter (the gain is in kr, ki).
func waveformVariance[T Float](scratch, stdDev, outStd []T, n int) error {
	re, im, kr, ki, tr, ti := waveformSplit(scratch, n)
	waveformTransform(kr, ki, tr, ti, true)
	for i := range kr {
		v, err := filterComputed(T(kr[i]*kr[i]), "wiener_deconvolve_u")
		if err != nil {
			return err
		}
		kr[i], ki[i] = v, 0
	}
	waveformTransform(kr, ki, tr, ti, false)
	for j := 0; j < n; j++ {
		s := stdDev[0]
		if len(stdDev) != 1 {
			s = stdDev[j]
		}
		v, err := filterComputed(T(s*s), "wiener_deconvolve_u")
		if err != nil {
			return err
		}
		re[j] = v
	}
	clear(im)
	waveformTransform(re, im, tr, ti, false)
	waveformMultiply(re, im, kr, ki)
	waveformTransform(re, im, tr, ti, true)
	for _, v := range re {
		if _, err := filterComputed(v, "wiener_deconvolve_u"); err != nil {
			return err
		}
	}
	for i := 0; i < n && i < len(outStd); i++ {
		if re[i] > 0 {
			outStd[i] = sqrt(re[i])
		} else {
			outStd[i] = 0
		}
	}
	return nil
}

// WienerDeconvolveU is WienerDeconvolve with exact independent sample
// uncertainties (Rust wiener_deconvolve_u).
//
// stdDev has one finite nonnegative value, or one per sample. For the real
// impulse response g, the output variance is the circular convolution of g*g
// and stdDev^2. outStdDev gets its square root and needs len(data) entries.
// The values have the same bits as WienerDeconvolve.
//
// Errors: those of WienerDeconvolve, *InvalidInputError or *LengthError naming
// std_dev, and *LengthError naming out_std_dev (too short). Input errors leave
// both outputs unchanged; an *OverflowError can occur after out is written,
// and outStdDev stays unchanged then.
func WienerDeconvolveU[T Float](data []T, response []T, noisePower []T, signalPower []T, stdDev []T, out []T, outStdDev []T, scratch []T) error {
	n := len(data)
	if _, err := waveformCheck(data, response, noisePower, signalPower); err != nil {
		return err
	}
	if err := filterDeviations(stdDev, n); err != nil {
		return err
	}
	if err := filterLength("out_std_dev", len(outStdDev), n, false); err != nil {
		return err
	}
	if err := WienerDeconvolve(data, response, noisePower, signalPower, out, scratch); err != nil {
		return err
	}
	allZero := true
	for _, v := range stdDev {
		allZero = allZero && v == 0
	}
	if allZero {
		clear(outStdDev[:n])
		return nil
	}
	return waveformVariance(scratch, stdDev, outStdDev, n)
}
