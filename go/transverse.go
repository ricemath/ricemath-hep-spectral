package hepspectral

// This file ports src/transverse.rs: Ogata's double exponential rule for the
// order-zero Hankel integral.

import "math"

// transverseBessel is the Bessel function J_order(x) for order 0 or 1.
func transverseBessel(x float64, order uint32) float64 {
	if x < 12 {
		return transverseBesselSeries(x, order)
	}
	mu := 4 * float64(order*order)
	p, q, term := 1.0, 0.0, 1.0
	for k := uint32(1); k < 80; k++ {
		odd := float64(2*k - 1)
		next := term * (mu - odd*odd) / (8 * float64(k) * x)
		if math.Abs(next) > math.Abs(term) {
			break
		}
		term = next
		switch k % 4 {
		case 0:
			p += term
		case 1:
			q += term
		case 2:
			p -= term
		default:
			q -= term
		}
		if math.Abs(term) < epsilon[float64]() {
			break
		}
	}
	s, c := math.Sincos(x - (float64(order)/2+0.25)*math.Pi)
	return math.Sqrt(2/(math.Pi*x)) * (p*c - q*s)
}

// transverseBesselSeries is the power series with a compensated sum.
func transverseBesselSeries(x float64, order uint32) float64 {
	term := 1.0
	if order != 0 {
		term = x / 2
	}
	sum, correction := term, 0.0
	for k := uint32(1); k < 80; k++ {
		term *= -0.25 * x * x / (float64(k) * float64(k+order))
		y := term - correction
		next := sum + y
		correction = (next - sum) - y
		sum = next
		if math.Abs(term) < epsilon[float64]()*math.Abs(sum) {
			break
		}
	}
	return sum
}

// transverseZero is the k-th zero of J_0.
func transverseZero(k uint32) float64 {
	beta := (float64(k) - 0.25) * math.Pi
	z := beta + 1/(8*beta) - 31/(384*beta*beta*beta)
	for i := 0; i < 5; i++ {
		z += transverseBessel(z, 0) / transverseBessel(z, 1)
	}
	return z
}

// transverseSum is one sum of the rule with the spacing h: the value, the
// sum of the absolute parts and the sum of the last 8 parts.
func transverseSum[T Float](f func(T) T, q, h float64, terms uint32) (value, absolute, tail float64, err error) {
	for k := uint32(1); k <= terms; k++ {
		z := transverseZero(k)
		t := h * z / math.Pi
		if t > 3.2 {
			break
		}
		sh := 0.5 * (math.Exp(t) - math.Exp(-t))
		ch := (math.Exp(t) + math.Exp(-t)) / 2
		e := math.Exp(-math.Pi * sh)
		th := (1 - e) / (1 + e)
		derivative := th + t*2*math.Pi*ch*e/((1+e)*(1+e))
		x := z * th
		b := fromF64[T](x / q)
		if !isFinite(b) {
			return 0, 0, 0, filterBad("q", "nodes must fit the sample type")
		}
		if x <= 0 {
			return 0, 0, 0, filterBad("step", "nodes must be above zero")
		}
		sample := f(b)
		if !isFinite(sample) {
			return 0, 0, 0, filterBad("f", "must return finite values")
		}
		j1 := transverseBessel(z, 1)
		part := 2 * derivative / (z * j1 * j1) * transverseBessel(x, 0) * (x / q) * float64(sample) / q
		value += part
		absolute += math.Abs(part)
		if k > transverseTailStart(terms) {
			tail += math.Abs(part)
		}
	}
	return value, absolute, tail, nil
}

// TransverseMomentum is the order-zero Hankel integral of f at q (Rust
// transverse_momentum): the integral over b of f(b) J_0(q b) b, by Ogata's
// double exponential rule with terms zeros of J_0 and the spacing step. The
// result has the value and an error estimate from the difference of the rule
// with step and with step/2, the last 8 terms and rounding.
//
// Errors: *InvalidInputError naming q (not finite or not above zero), step
// (not finite or not above zero), terms (zero or above the u32 range), q (a
// node does not fit the sample type), step (a node is not above zero) or f
// (not finite); *OverflowError when value or error is not finite.
func TransverseMomentum[T Float](f func(T) T, q T, step T, terms int) (Inverted[T], error) {
	if !isFinite(q) || q <= 0 {
		return Inverted[T]{}, filterBad("q", "must be finite and above zero")
	}
	if !isFinite(step) || step <= 0 {
		return Inverted[T]{}, filterBad("step", "must be finite and above zero")
	}
	if terms <= 0 || int64(terms) > math.MaxUint32 {
		return Inverted[T]{}, filterBad("terms", "must be positive and fit u32")
	}
	count := uint32(terms)
	coarse, _, _, err := transverseSum(f, float64(q), float64(step), count)
	if err != nil {
		return Inverted[T]{}, err
	}
	fine, absolute, tail, err := transverseSum(f, float64(q), float64(step)/2, count)
	if err != nil {
		return Inverted[T]{}, err
	}
	value := fromF64[T](fine)
	errv := fromF64[T](math.Abs(fine-coarse) + tail + 64*float64(epsilon[T]())*absolute)
	if !isFinite(value) || !isFinite(errv) {
		return Inverted[T]{}, &OverflowError{Function: "transverse_momentum"}
	}
	return Inverted[T]{Value: value, Error: errv}, nil
}

// transverseTailStart is terms - 8, or 0 for fewer than 8 terms.
func transverseTailStart(terms uint32) uint32 {
	if terms < 8 {
		return 0
	}
	return terms - 8
}
