package hepspectral

// FoxWolfram is the Rust function fox_wolfram. It writes the normalised
// Fox-Wolfram moments H_0, H_1, ... of the momenta of an event:
// H_l = sum over i and j of |p_i| |p_j| P_l(cos angle(i, j)) / (sum of |p_i|)^2.
//
// momenta are [px, py, pz] in one unit, for example GeV; the result has no
// unit. H_0 is 1. H_1 is 0 when the momenta have the sum 0.
//
// Errors: *LengthError named "momenta" or "out" when momenta or out is empty
// or out has more than 65535 items; *InvalidInputError named "momenta" when a
// momentum is not finite or all are 0. out is then unchanged.
func FoxWolfram[T Float](momenta [][3]T, out []T) error {
	if len(momenta) == 0 {
		return &LengthError{Name: "momenta", Expected: 1, Found: 0}
	}
	if len(out) == 0 || len(out) > 65535 {
		return &LengthError{Name: "out", Expected: 1, Found: len(out)}
	}
	var total T
	for i := range momenta {
		total += foxLength(momenta[i])
	}
	if !(isFinite(total) && total > 0) {
		return &InvalidInputError{Name: "momenta", Reason: "must be finite and not all zero"}
	}
	clear(out)
	two := fromF64[T](2.0)
	for i := range momenta {
		p := momenta[i]
		size := foxLength(p) / total
		if size <= 0 {
			continue
		}
		foxAddMoments(out, T(size*size), 1)
		for j := i + 1; j < len(momenta); j++ {
			q := momenta[j]
			other := foxLength(q) / total
			if other > 0 {
				foxAddMoments(out, T(T(two*size)*other), foxCosine(p, q))
			}
		}
	}
	return nil
}

// foxLength is the size of a vector, with no overflow on the way.
func foxLength[T Float](v [3]T) T { return hypot(hypot(v[0], v[1]), v[2]) }

// foxCosine is the cosine of the angle between two vectors that are not zero.
func foxCosine[T Float](p, q [3]T) T {
	a, b := foxLength(p), foxLength(q)
	var sum T
	for i := range p {
		sum += T((p[i] / a) * (q[i] / b))
	}
	if sum > 1 {
		return 1
	}
	if sum < -1 {
		return -1
	}
	return sum
}

// foxAddMoments adds weight * P_l(x) to each out[l].
func foxAddMoments[T Float](out []T, weight, x T) {
	var before T
	p := T(1)
	for i := range out {
		out[i] += T(weight * p)
		l := fromF64[T](float64(i))
		next := (T(T(T((l+l)+1)*x)*p) - T(l*before)) / (l + 1)
		before = p
		p = next
	}
}
