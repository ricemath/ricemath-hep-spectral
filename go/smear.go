package hepspectral

// This file ports src/smear.rs: resolution smearing of a density on a grid.
// The smearing is linear: y = A x, a circular convolution on a zero-padded
// grid. The variance is exact: var(y_k) = sum_j (A_kj std_dev_j)^2.

import "math"

const (
	smearMaxLen   = 1 << 30
	smearTwiddles = 64
)

// smearFFT is the in-place FFT of a power-of-two length. The inverse is not
// scaled.
func smearFFT[T Float](re, im []T, inverse bool) {
	m := min(len(re), len(im))
	pileupBitReverse(re[:m], im[:m], m)
	sign := -1.0
	if inverse {
		sign = 1.0
	}
	for length := 2; length <= m; length *= 2 {
		smearStage(re[:m], im[:m], length, sign)
	}
}

// smearStage runs the butterflies of one stage of width length.
func smearStage[T Float](re, im []T, length int, sign float64) {
	half := length / 2
	var cs, sn [smearTwiddles]T
	for first := 0; first < half; {
		count := min(half-first, smearTwiddles)
		for q := 0; q < count; q++ {
			angle := sign * (2 * math.Pi) * float64(first+q) / float64(length)
			cs[q], sn[q] = sinCosSwap(fromF64[T](angle))
		}
		for b := 0; b+length <= len(re); b += length {
			for q := 0; q < count; q++ {
				x, y := b+first+q, b+half+first+q
				c, s := cs[q], sn[q]
				tr := T(T(re[y]*c) - T(im[y]*s))
				ti := T(T(re[y]*s) + T(im[y]*c))
				re[y] = re[x] - tr
				im[y] = im[x] - ti
				re[x] += tr
				im[x] += ti
			}
		}
		first += count
	}
}

// sinCosSwap gives the cosine and the sine of x as (cos, sin).
func sinCosSwap[T Float](x T) (c, s T) {
	s, c = sinCos(x)
	return c, s
}

func smearBad(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// smearSamples checks a list of samples: not empty and finite.
func smearSamples[T Float](name string, v []T) error {
	if len(v) == 0 {
		return &LengthError{Name: name, Expected: 1, Found: 0}
	}
	return filterFinite(name, v)
}

// smearCheckStd checks std_dev: one value or one per sample, finite, not
// negative.
func smearCheckStd[T Float](stdDev []T, n int) error {
	if len(stdDev) != n && len(stdDev) != 1 {
		return &LengthError{Name: "std_dev", Expected: n, Found: len(stdDev)}
	}
	for _, s := range stdDev {
		if !isFinite(s) || s < 0 {
			return smearBad("std_dev", "must be finite and not negative")
		}
	}
	return nil
}

// smearPadded is the padded length: a power of two with at least need points.
func smearPadded(need float64) (int, error) {
	m := 2
	for float64(m) < need {
		m *= 2
		if m > smearMaxLen {
			return 0, &OverflowError{Function: "smear"}
		}
	}
	return m, nil
}

// smearGaussLen is the padded length for a Gauss kernel: room for 8 sigma on
// each side.
func smearGaussLen[T Float](n int, step, resolution T) (int, error) {
	if !isFinite(step) || step <= 0 {
		return 0, smearBad("step", "must be finite and positive")
	}
	if !isFinite(resolution) || resolution < 0 {
		return 0, smearBad("resolution", "must be finite and not negative")
	}
	pad := 16.0 * float64(resolution) / float64(step)
	return smearPadded(float64(n) + pad)
}

// SmearScratchLen is the length of scratch that Smear and SmearU need for n
// samples (Rust smear_scratch_len): 4 times the padded grid.
//
// Errors: *InvalidInputError naming step (not positive and finite) or
// resolution (negative or not finite); *OverflowError when the padded grid has
// more than 2^30 points.
func SmearScratchLen[T Float](n int, step T, resolution T) (int, error) {
	m, err := smearGaussLen(n, step, resolution)
	if err != nil {
		return 0, err
	}
	return 4 * m, nil
}

// SmearKernelScratchLen is the length of scratch that SmearKernel and
// SmearKernelU need (Rust smear_kernel_scratch_len): 4 times the padded grid
// of n + kernelLen points.
//
// Errors: *OverflowError when the padded grid has more than 2^30 points.
func SmearKernelScratchLen(n int, kernelLen int) (int, error) {
	m, err := smearPadded(float64(n) + float64(kernelLen))
	if err != nil {
		return 0, err
	}
	return 4 * m, nil
}

// smearKernel is the kernel of a job: a Gauss kernel when table is nil.
type smearKernel[T Float] struct {
	step, sigma T
	table       []T
}

// smearJob holds the arguments of the whole job.
type smearJob[T Float] struct {
	density, stdDev []T
	kernel          smearKernel[T]
	out, outStd     []T
	scratch         []T
	withStd         bool
}

// smearWidth checks the density and the kernel and gives the padded length.
func smearWidth[T Float](j *smearJob[T]) (int, error) {
	n := len(j.density)
	if err := smearSamples("density", j.density); err != nil {
		return 0, err
	}
	k := j.kernel
	if k.table == nil {
		return smearGaussLen(n, k.step, k.sigma)
	}
	if err := smearSamples("kernel", k.table); err != nil {
		return 0, err
	}
	if len(k.table)%2 == 0 {
		return 0, smearBad("kernel", "must have an odd length")
	}
	return smearPadded(float64(n) + float64(len(k.table)))
}

// smearRun is the whole job; every check is done before any write to out or
// outStd.
func smearRun[T Float](j *smearJob[T]) error {
	n := len(j.density)
	m, err := smearWidth(j)
	if err != nil {
		return err
	}
	if j.withStd {
		if err := smearCheckStd(j.stdDev, n); err != nil {
			return err
		}
	}
	if len(j.out) < n {
		return &LengthError{Name: "out", Expected: n, Found: len(j.out)}
	}
	if j.withStd && len(j.outStd) < n {
		return &LengthError{Name: "out_std_dev", Expected: n, Found: len(j.outStd)}
	}
	if len(j.scratch) < 4*m {
		return &LengthError{Name: "scratch", Expected: 4 * m, Found: len(j.scratch)}
	}
	dre, dim := j.scratch[:m], j.scratch[m:2*m]
	kre, kim := j.scratch[2*m:3*m], j.scratch[3*m:4*m]
	clear(kre)
	clear(kim)
	if j.kernel.table == nil {
		smearGaussSpectrum(kre, j.kernel.step, j.kernel.sigma)
	} else {
		c := len(j.kernel.table) / 2
		for i, v := range j.kernel.table {
			at := i - c
			if i < c {
				at = m + i - c
			}
			if at < m {
				kre[at] = v
			}
		}
		smearFFT(kre, kim, false)
	}
	scale := T(1) / fromF64[T](float64(m))
	clear(dim)
	clear(dre)
	copy(dre, j.density)
	smearFFT(dre, dim, false)
	smearMultiply(dre, dim, kre, kim)
	smearFFT(dre, dim, true)
	for i := 0; i < n; i++ {
		j.out[i] = T(dre[i] * scale)
	}
	if j.withStd {
		smearVariance(dre, dim, kre, kim, j.stdDev, j.outStd[:n], scale)
		for _, v := range j.outStd[:n] {
			if !isFinite(v) {
				return &OverflowError{Function: "smear"}
			}
		}
	}
	for _, v := range j.out[:n] {
		if !isFinite(v) {
			return &OverflowError{Function: "smear"}
		}
	}
	return nil
}

// smearGaussSpectrum writes exp(-(k sigma)^2 / 2) at each frequency of the
// padded grid.
func smearGaussSpectrum[T Float](spectrum []T, step, sigma T) {
	m := len(spectrum)
	w := T(fromF64[T](2*math.Pi) / T(fromF64[T](float64(m))*step))
	for q := range spectrum {
		signed := q
		if q > m/2 {
			signed = m - q
		}
		k := T(T(w*fromF64[T](float64(signed))) * sigma)
		spectrum[q] = exp(T(-T(k*k)) / fromF64[T](2))
	}
}

// smearVariance gives the standard uncertainty of each output: the square
// root of the convolution of the squared kernel with the squared std_dev.
func smearVariance[T Float](dre, dim, kre, kim, s, out []T, scale T) {
	copy(dre, kre)
	copy(dim, kim)
	smearFFT(dre, dim, true)
	for i := range dre {
		dre[i] = T(T(T(dre[i]*dre[i])*scale) * scale)
		dim[i] = 0
	}
	smearFFT(dre, dim, false)
	clear(kre)
	clear(kim)
	for j := 0; j < len(out) && j < len(kre); j++ {
		v := s[0]
		if j < len(s) {
			v = s[j]
		}
		kre[j] = T(v * v)
	}
	smearFFT(kre, kim, false)
	smearMultiply(kre, kim, dre, dim)
	smearFFT(kre, kim, true)
	for i := range out {
		v := T(kre[i] * scale)
		if v > 0 {
			out[i] = sqrt(v)
		} else {
			out[i] = 0
		}
	}
}

// smearMultiply sets a = a * b for complex spectra.
func smearMultiply[T Float](are, aim, bre, bim []T) {
	for i := range are {
		r := T(T(are[i]*bre[i]) - T(aim[i]*bim[i]))
		aim[i] = T(T(are[i]*bim[i]) + T(aim[i]*bre[i]))
		are[i] = r
	}
}

// Smear smears a density with a Gaussian resolution (Rust smear).
//
// density holds samples on a grid with spacing step; resolution is the Gauss
// width in the unit of the grid. The spectrum is multiplied by
// exp(-(k sigma)^2 / 2) after zero padding of at least 8 sigma on each side.
// out[:len(density)] gets the result. Weight that leaves the grid is lost.
// Use a resolution of at least 2 steps to avoid a small ripple. Use
// SmearScratchLen for the length of scratch.
//
// Errors: *InvalidInputError naming density (not finite), step or resolution;
// *LengthError naming density (empty), out or scratch (too short);
// *OverflowError for a padded grid above 2^30 points. out is then unchanged.
func Smear[T Float](density []T, step T, resolution T, out []T, scratch []T) error {
	return smearRun(&smearJob[T]{
		density: density, kernel: smearKernel[T]{step: step, sigma: resolution},
		out: out, scratch: scratch,
	})
}

// SmearKernel smears a density with any kernel on the same grid (Rust
// smear_kernel).
//
// kernel has an odd length; its middle item is the weight at distance 0.
// out[i] = sum over j of kernel[c + i - j] density[j], with c the middle
// index. Weight beyond the grid is lost.
//
// Errors: *InvalidInputError naming density or kernel (not finite, or kernel
// of even length); *LengthError naming density, kernel (empty), out or
// scratch; *OverflowError above 2^30 padded points. out is then unchanged.
func SmearKernel[T Float](density []T, kernel []T, out []T, scratch []T) error {
	return smearRun(&smearJob[T]{
		density: density, kernel: smearKernel[T]{table: nonNil(kernel)},
		out: out, scratch: scratch,
	})
}

// SmearU is Smear with uncertainties (Rust smear_u).
//
// stdDev holds one standard uncertainty per sample, or one value for all; the
// errors of the samples are independent. outStdDev[k] is the square root of
// the convolution of the squared kernel with stdDev squared. The values in
// out have the same bits as those of Smear.
//
// Errors: as Smear, and *LengthError or *InvalidInputError naming std_dev
// (wrong length, negative or not finite) or out_std_dev (too short).
func SmearU[T Float](density []T, stdDev []T, step T, resolution T, out []T, outStdDev []T, scratch []T) error {
	return smearRun(&smearJob[T]{
		density: density, stdDev: stdDev,
		kernel: smearKernel[T]{step: step, sigma: resolution},
		out:    out, outStd: outStdDev, scratch: scratch, withStd: true,
	})
}

// SmearKernelU is SmearKernel with uncertainties (Rust smear_kernel_u); the
// rules of SmearU apply.
//
// Errors: as SmearKernel and SmearU.
func SmearKernelU[T Float](density []T, stdDev []T, kernel []T, out []T, outStdDev []T, scratch []T) error {
	return smearRun(&smearJob[T]{
		density: density, stdDev: stdDev, kernel: smearKernel[T]{table: nonNil(kernel)},
		out: out, outStd: outStdDev, scratch: scratch, withStd: true,
	})
}

// nonNil gives an empty non-nil slice for a nil slice, so that a nil kernel
// is a table (and not a Gauss kernel).
func nonNil[T Float](v []T) []T {
	if v == nil {
		return []T{}
	}
	return v
}
