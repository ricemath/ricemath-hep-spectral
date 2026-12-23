package hepspectral

// This file ports src/pulse.rs: minimum-variance linear amplitude and time
// filters for detector pulses.

func filterBad(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// filterLength fails with a *LengthError when found is below expected, or
// differs from it when exact is true.
func filterLength(name string, found, expected int, exact bool) error {
	if found < expected || (exact && found != expected) {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// filterFinite fails with a *InvalidInputError when a value is not finite.
func filterFinite[T Float](name string, values []T) error {
	for _, v := range values {
		if !isFinite(v) {
			return filterBad(name, "must be finite")
		}
	}
	return nil
}

// filterDeviations checks standard uncertainties: n values or one value, each
// finite and not negative.
func filterDeviations[T Float](values []T, n int) error {
	if len(values) != 1 {
		if err := filterLength("std_dev", len(values), n, true); err != nil {
			return err
		}
	}
	for _, v := range values {
		if !isFinite(v) || v < 0 {
			return filterBad("std_dev", "must be finite and not negative")
		}
	}
	return nil
}

// filterDot is the sum of a[i] * b[i] over the shorter length.
func filterDot[T Float](a, b []T) T {
	var s T
	for i := 0; i < len(a) && i < len(b); i++ {
		s += T(a[i] * b[i])
	}
	return s
}

// filterComputed fails with a *OverflowError when value is not finite.
func filterComputed[T Float](value T, function string) (T, error) {
	if !isFinite(value) {
		return value, &OverflowError{Function: function}
	}
	return value, nil
}

// filterCholesky writes the lower factor of the n x n covariance.
func filterCholesky[T Float](covariance, lower []T, n int) error {
	clear(lower)
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			if covariance[i*n+j] != covariance[j*n+i] {
				return filterBad("covariance", "must be symmetric")
			}
			value := covariance[i*n+j]
			for k := 0; k < j; k++ {
				value -= T(lower[i*n+k] * lower[j*n+k])
			}
			if i == j {
				if !isFinite(value) || value <= 0 {
					return filterBad("covariance", "must be positive definite")
				}
				lower[i*n+j] = sqrt(value)
				continue
			}
			v, err := filterComputed(value/lower[j*n+j], "optimal_filter")
			if err != nil {
				return err
			}
			lower[i*n+j] = v
		}
	}
	return nil
}

// filterSolve solves (L L^T) x = values in place.
func filterSolve[T Float](lower, values []T, n int) error {
	for i := 0; i < n; i++ {
		value := values[i]
		for j := 0; j < i; j++ {
			value -= T(lower[i*n+j] * values[j])
		}
		v, err := filterComputed(value/lower[i*n+i], "optimal_filter")
		if err != nil {
			return err
		}
		values[i] = v
	}
	for i := n - 1; i >= 0; i-- {
		value := values[i]
		for j := i + 1; j < n; j++ {
			value -= T(lower[j*n+i] * values[j])
		}
		v, err := filterComputed(value/lower[i*n+i], "optimal_filter")
		if err != nil {
			return err
		}
		values[i] = v
	}
	return nil
}

// filterOptimalCheck checks the arguments of OptimalFilter in the order of the
// Rust code and gives n*n.
func filterOptimalCheck[T Float](pulse, slope, covariance, amplitudeWeights, timeWeights, work []T) (int, error) {
	n := len(pulse)
	if err := filterLength("pulse", n, 2, false); err != nil {
		return 0, err
	}
	if err := filterFinite("pulse", pulse); err != nil {
		return 0, err
	}
	if err := filterLength("slope", len(slope), n, true); err != nil {
		return 0, err
	}
	if err := filterFinite("slope", slope); err != nil {
		return 0, err
	}
	if n > 1<<30 {
		return 0, &OverflowError{Function: "optimal_filter"}
	}
	square := n * n
	if err := filterLength("covariance", len(covariance), square, true); err != nil {
		return 0, err
	}
	if err := filterFinite("covariance", covariance); err != nil {
		return 0, err
	}
	if err := filterLength("amplitude_weights", len(amplitudeWeights), n, false); err != nil {
		return 0, err
	}
	if err := filterLength("time_weights", len(timeWeights), n, false); err != nil {
		return 0, err
	}
	return square, filterLength("work", len(work), square+2*n, false)
}

// OptimalFilter is the Rust function optimal_filter. It writes the weights of
// the two linear filters of minimum variance for a pulse model
// x = A (pulse - t slope) + noise, with noise covariance covariance (n x n,
// row-major, symmetric positive definite): the amplitude filter has
// sum(a_i pulse_i) = 1 and sum(a_i slope_i) = 0; the time filter has
// sum(b_i pulse_i) = 0 and sum(b_i slope_i) = 1. It gives the variances
// (a^T C a, b^T C b) in the squared unit of the samples per squared unit of
// the estimate. work holds n*n + 2n items.
//
// Errors: *LengthError or *InvalidInputError named "pulse", "slope",
// "covariance", "amplitude_weights", "time_weights" or "work" (the covariance
// is also named when it is not symmetric or not positive definite; "slope"
// when the templates are not independent); *OverflowError when a value is
// not finite.
func OptimalFilter[T Float](pulse []T, slope []T, covariance []T, amplitudeWeights []T, timeWeights []T, work []T) (T, T, error) {
	var zero T
	square, err := filterOptimalCheck(pulse, slope, covariance, amplitudeWeights, timeWeights, work)
	if err != nil {
		return zero, zero, err
	}
	n := len(pulse)
	lower, u, v := work[:square], work[square:square+n], work[square+n:square+2*n]
	if err := filterCholesky(covariance, lower, n); err != nil {
		return zero, zero, err
	}
	copy(u, pulse)
	copy(v, slope)
	if err := filterSolve(lower, u, n); err != nil {
		return zero, zero, err
	}
	if err := filterSolve(lower, v, n); err != nil {
		return zero, zero, err
	}
	return filterWeights(pulse, slope, u, v, amplitudeWeights, timeWeights)
}

// filterWeights forms the weights and variances from u = C^-1 pulse and v = C^-1 slope.
func filterWeights[T Float](pulse, slope, u, v, amplitudeWeights, timeWeights []T) (T, T, error) {
	var zero T
	pp, err := filterComputed(filterDot(pulse, u), "optimal_filter")
	if err != nil {
		return zero, zero, err
	}
	ss, err := filterComputed(filterDot(slope, v), "optimal_filter")
	if err != nil {
		return zero, zero, err
	}
	ps, err := filterComputed(filterDot(pulse, v), "optimal_filter")
	if err != nil {
		return zero, zero, err
	}
	if pp <= 0 || ss <= 0 {
		return zero, zero, filterBad("slope", "templates must be independent")
	}
	np, ns := sqrt(pp), sqrt(ss)
	correlation := (ps / np) / ns
	determinant := 1 - T(correlation*correlation)
	if !isFinite(determinant) || determinant <= epsilon[T]() {
		return zero, zero, filterBad("slope", "templates must be independent")
	}
	va, err := filterComputed((1/pp)/determinant, "optimal_filter")
	if err != nil {
		return zero, zero, err
	}
	vb, err := filterComputed((1/ss)/determinant, "optimal_filter")
	if err != nil {
		return zero, zero, err
	}
	cross, err := filterComputed(((correlation/np)/ns)/determinant, "optimal_filter")
	if err != nil {
		return zero, zero, err
	}
	for i := range u {
		if _, err := filterComputed(T(va*u[i])-T(cross*v[i]), "optimal_filter"); err != nil {
			return zero, zero, err
		}
		if _, err := filterComputed(T(cross*u[i])-T(vb*v[i]), "optimal_filter"); err != nil {
			return zero, zero, err
		}
	}
	for i := range u {
		amplitudeWeights[i] = T(va*u[i]) - T(cross*v[i])
		timeWeights[i] = T(cross*u[i]) - T(vb*v[i])
	}
	return va, vb, nil
}

// filterApplyCheck checks the arguments of ApplyFilter.
func filterApplyCheck[T Float](samples, a, b []T) error {
	if err := filterLength("samples", len(samples), 1, false); err != nil {
		return err
	}
	if err := filterFinite("samples", samples); err != nil {
		return err
	}
	if err := filterLength("amplitude_weights", len(a), len(samples), true); err != nil {
		return err
	}
	if err := filterFinite("amplitude_weights", a); err != nil {
		return err
	}
	if err := filterLength("time_weights", len(b), len(samples), true); err != nil {
		return err
	}
	return filterFinite("time_weights", b)
}

// ApplyFilter is the Rust function apply_filter. It gives the amplitude
// sum(samples_i a_i) and the time shift sum(samples_i b_i), in the unit of the
// samples and of the time unit of the slope.
//
// Errors: *LengthError or *InvalidInputError named "samples",
// "amplitude_weights" or "time_weights"; *OverflowError when a result is not
// finite.
func ApplyFilter[T Float](samples []T, amplitudeWeights []T, timeWeights []T) (T, T, error) {
	var zero T
	if err := filterApplyCheck(samples, amplitudeWeights, timeWeights); err != nil {
		return zero, zero, err
	}
	amp, err := filterComputed(filterDot(samples, amplitudeWeights), "apply_filter")
	if err != nil {
		return zero, zero, err
	}
	tm, err := filterComputed(filterDot(samples, timeWeights), "apply_filter")
	return amp, tm, err
}

// ApplyFilterU is the Rust function apply_filter_u. It gives the values of
// ApplyFilter (the same bits) and their standard uncertainties:
// sqrt(sum((a_i s_i)^2)) and sqrt(sum((b_i s_i)^2)) for independent errors
// s_i. stdDev has one value for each sample, or one value for all. The result
// is (amplitude, time, amplitude uncertainty, time uncertainty).
//
// Errors: as ApplyFilter, and *LengthError or *InvalidInputError named
// "std_dev"; *OverflowError when an uncertainty is not finite.
func ApplyFilterU[T Float](samples []T, amplitudeWeights []T, timeWeights []T, stdDev []T) (amp, tm, ampStd, tmStd T, err error) {
	if err = filterApplyCheck(samples, amplitudeWeights, timeWeights); err != nil {
		return
	}
	if err = filterDeviations(stdDev, len(samples)); err != nil {
		return
	}
	if amp, tm, err = ApplyFilter(samples, amplitudeWeights, timeWeights); err != nil {
		return
	}
	for j := range amplitudeWeights {
		s := stdDev[0]
		if len(stdDev) != 1 {
			s = stdDev[j]
		}
		ampStd = hypot(ampStd, T(amplitudeWeights[j]*s))
		tmStd = hypot(tmStd, T(timeWeights[j]*s))
	}
	if ampStd, err = filterComputed(ampStd, "apply_filter_u"); err != nil {
		return
	}
	tmStd, err = filterComputed(tmStd, "apply_filter_u")
	return
}
