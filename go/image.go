package hepspectral

import "math"

// This file ports src/image.rs: linear filters for jet images and
// uncertainties of event shapes. An image has shape [nEta, nPhi] and is stored
// by rows: image[i*nPhi+j]. Phi is periodic; eta is not (pixels outside are 0).

// imageCheck checks the image and the kernel and gives rows, cols, a, b.
func imageCheck[T Float](image []T, shape [2]int, kernel []T, kernelShape [2]int) (rows, cols, a, b int, err error) {
	rows, cols = shape[0], shape[1]
	a, b = kernelShape[0], kernelShape[1]
	if rows <= 0 || cols <= 0 {
		return 0, 0, 0, 0, filterBad("shape", "must not be 0")
	}
	if a <= 0 || b <= 0 || a%2 == 0 || b%2 == 0 {
		return 0, 0, 0, 0, filterBad("kernel_shape", "must be odd in both sizes")
	}
	if rows > math.MaxInt/cols {
		return 0, 0, 0, 0, filterBad("shape", "is too large")
	}
	if a > math.MaxInt/b {
		return 0, 0, 0, 0, filterBad("kernel_shape", "is too large")
	}
	for _, c := range []struct {
		name     string
		got, len int
	}{{"image", len(image), rows * cols}, {"kernel", len(kernel), a * b}} {
		if err = filterLength(c.name, c.got, c.len, true); err != nil {
			return 0, 0, 0, 0, err
		}
	}
	if err = filterFinite("image", image); err != nil {
		return 0, 0, 0, 0, err
	}
	if err = filterFinite("kernel", kernel); err != nil {
		return 0, 0, 0, 0, err
	}
	return rows, cols, a, b, nil
}

// imageApply writes out[i,j] = sum over p, q of weight[p,q] * src[i-(p-a/2), j-(q-b/2)],
// with zeros outside in eta and a wrap in phi. row holds one output row at a time.
func imageApply[T Float](rows, cols, a, b int, src, weight func(int) T, out, row []T) {
	h, w := a/2, b/2
	for i := 0; i < rows; i++ {
		for j := 0; j < cols; j++ {
			var sum T
			for p := 0; p < a; p++ {
				r := i + h - p
				if r < 0 || r >= rows {
					continue
				}
				for q := 0; q < b; q++ {
					c := ((j+w)%cols + cols - q%cols) % cols
					sum += T(weight(p*b+q) * src(r*cols+c))
				}
			}
			row[j] = sum
		}
		copy(out[i*cols:(i+1)*cols], row[:cols])
	}
}

// imageAllFinite fails with a *OverflowError when a value is not finite.
func imageAllFinite[T Float](values []T, function string) error {
	for _, v := range values {
		if _, err := filterComputed(v, function); err != nil {
			return err
		}
	}
	return nil
}

// JetImageFilter is the Rust function jet_image_filter. It filters an image
// with a kernel (a convolution):
// out[i,j] = sum over p, q of kernel[p,q] * image[i-(p-a/2), j-(q-b/2)],
// with [a, b] = kernelShape. The kernel centre is the middle entry. Phi (the
// second index) is periodic; eta (the first) is not. The unit of out is the
// unit of image times the unit of kernel. scratch holds one row: at least
// shape[1] items.
//
// Errors: *InvalidInputError named "shape" (a size is 0), "kernel_shape" (a
// size is even or 0), "image" or "kernel" (not finite); *LengthError named
// "image", "kernel" (not the product of its shape), "out" or "scratch" (too
// short); *OverflowError when a result is not finite. out is then unchanged,
// except for the overflow case.
func JetImageFilter[T Float](image []T, shape [2]int, kernel []T, kernelShape [2]int, out []T, scratch []T) error {
	rows, cols, a, b, err := imageCheck(image, shape, kernel, kernelShape)
	if err != nil {
		return err
	}
	if err = filterLength("out", len(out), rows*cols, false); err != nil {
		return err
	}
	if err = filterLength("scratch", len(scratch), cols, false); err != nil {
		return err
	}
	at := func(k int) T { return image[k] }
	tap := func(k int) T { return kernel[k] }
	imageApply(rows, cols, a, b, at, tap, out, scratch)
	return imageAllFinite(out[:rows*cols], "jet_image_filter")
}

// JetImageFilterU is the Rust function jet_image_filter_u. It filters like
// JetImageFilter (the same bits for out) and gives the standard uncertainty of
// each pixel: the square root of the sum of (kernel[p,q] * stdDev)^2 over the
// pixels that the filter reads. stdDev has one value for each pixel, or one
// value for all; the errors are independent; the kernel has no uncertainty.
// The unit of outStdDev is the unit of out.
//
// Errors: as JetImageFilter, and *LengthError or *InvalidInputError named
// "std_dev" (wrong length, negative or not finite) or "out_std_dev" (too
// short). out and outStdDev are then unchanged, except for the overflow case.
func JetImageFilterU[T Float](image []T, stdDev []T, shape [2]int, kernel []T, kernelShape [2]int, out []T, outStdDev []T, scratch []T) error {
	rows, cols, a, b, err := imageCheck(image, shape, kernel, kernelShape)
	if err != nil {
		return err
	}
	n := rows * cols
	if err = filterDeviations(stdDev, n); err != nil {
		return err
	}
	for _, c := range []struct {
		name     string
		got, len int
	}{{"out", len(out), n}, {"out_std_dev", len(outStdDev), n}, {"scratch", len(scratch), cols}} {
		if err = filterLength(c.name, c.got, c.len, false); err != nil {
			return err
		}
	}
	at := func(k int) T { return image[k] }
	tap := func(k int) T { return kernel[k] }
	sd := func(k int) T {
		if len(stdDev) == 1 {
			return stdDev[0]
		}
		return stdDev[k]
	}
	variance := func(k int) T { return T(sd(k) * sd(k)) }
	square := func(k int) T { return T(kernel[k] * kernel[k]) }
	// The variance first: an overflow leaves out unchanged.
	imageApply(rows, cols, a, b, variance, square, outStdDev, scratch)
	overflow := false
	for k := range outStdDev[:n] {
		overflow = overflow || !isFinite(outStdDev[k])
		outStdDev[k] = sqrt(outStdDev[k])
	}
	if overflow {
		return &OverflowError{Function: "jet_image_filter_u"}
	}
	imageApply(rows, cols, a, b, at, tap, out, scratch)
	return imageAllFinite(out[:n], "jet_image_filter_u")
}

// FoxWolframU is the Rust function fox_wolfram_u. It gives the values of
// FoxWolfram (the same bits) and the first-order standard uncertainty of each
// moment: sqrt(sum of (dH_l/dp_ia * stdDev_ia)^2). stdDev holds the standard
// uncertainty of each component [px, py, pz] of each momentum, in the unit of
// the momenta, or has one item for all. The errors of the components are
// independent. A momentum that is 0 has the derivative 0. outStdDev has no
// unit. The cost is O(n^2 l^2).
//
// Errors: as FoxWolfram, and *LengthError or *InvalidInputError named
// "std_dev" (wrong length, negative or not finite) or "out_std_dev" (shorter
// than out); *OverflowError when an uncertainty is not finite. Nothing is
// written before the checks pass.
func FoxWolframU[T Float](momenta [][3]T, stdDev [][3]T, out []T, outStdDev []T) error {
	if len(stdDev) != 1 && len(stdDev) != len(momenta) {
		return &LengthError{Name: "std_dev", Expected: len(momenta), Found: len(stdDev)}
	}
	for _, s := range stdDev {
		for _, v := range s {
			if !isFinite(v) || v < 0 {
				return filterBad("std_dev", "must be finite and not negative")
			}
		}
	}
	if len(outStdDev) < len(out) {
		return &LengthError{Name: "out_std_dev", Expected: len(out), Found: len(outStdDev)}
	}
	if err := FoxWolfram(momenta, out); err != nil {
		return err
	}
	var total T
	for _, p := range momenta {
		total += foxLength(p)
	}
	overflow := false
	for l := range out {
		var sum T
		for i := range momenta {
			g := foxGradient(momenta, i, l, out[l], total)
			s := stdDev[0]
			if len(stdDev) != 1 {
				s = stdDev[i]
			}
			for c := range g {
				d := T(g[c] * s[c])
				sum += T(d * d)
			}
		}
		overflow = overflow || !isFinite(sum)
		outStdDev[l] = sqrt(sum)
	}
	if overflow {
		return &OverflowError{Function: "fox_wolfram_u"}
	}
	return nil
}

// foxGradient is the derivative of H_l with respect to the components of momentum i.
func foxGradient[T Float](momenta [][3]T, i, l int, h, total T) [3]T {
	p := momenta[i]
	m := foxLength(p)
	if m <= 0 {
		return [3]T{}
	}
	u := [3]T{p[0] / m, p[1] / m, p[2] / m}
	two := fromF64[T](2.0)
	// dN/dp_i: the diagonal term gives 2 m_i u_i; each pair (i, j) gives two equal terms.
	var d [3]T
	for c := range d {
		d[c] = T(T(two*m) * u[c])
	}
	for j, q := range momenta {
		mj := foxLength(q)
		if j == i || mj <= 0 {
			continue
		}
		cs := foxCosine(p, q)
		value, slope := foxLegendre(l, cs)
		for c := range d {
			v := q[c] / mj
			d[c] += T(T(two*mj) * (T(u[c]*value) + T(slope*(v-T(cs*u[c])))))
		}
	}
	// dH/dp = (dN - 2 H S u) / S^2
	s2 := T(total * total)
	var g [3]T
	for c := range g {
		g[c] = (d[c] - T(T(T(two*h)*total)*u[c])) / s2
	}
	return g
}

// foxLegendre is P_l(x) and its derivative.
func foxLegendre[T Float](l int, x T) (T, T) {
	var before, dBefore, d T
	p := T(1)
	for i := 0; i < l; i++ {
		k := fromF64[T](float64(i))
		next := (T(T(T((k+k)+1)*x)*p) - T(k*before)) / (k + 1)
		dNext := dBefore + T(T((k+k)+1)*p)
		before = p
		p = next
		dBefore = d
		d = dNext
	}
	return p, d
}
