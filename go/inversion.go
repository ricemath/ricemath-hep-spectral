package hepspectral

import "math"

// Inverted is the result of an inversion (Rust Inverted).
type Inverted[T Float] struct {
	// Value is the result.
	Value T
	// Error is an estimate of the largest absolute error of Value. It is never
	// negative.
	Error T
}

// InversionLimits are the limits of an inversion (Rust InversionLimits).
type InversionLimits[T Float] struct {
	// Tolerance is the tail estimate at which the integration stops. It must
	// be finite and above 0.
	Tolerance T
	// TMax is the largest t of the integral. It must be finite and above 0.
	TMax T
	// MaxPanels is the largest number of panels. It must be at least 1.
	MaxPanels int
}

type nodePair struct{ z, w float64 }

// inversionRule gives the positive nodes and the weights of the 16-point
// Gauss-Legendre rule on [-1, 1].
func inversionRule() [8]nodePair {
	var out [8]nodePair
	for i := range out {
		k := float64(i)
		z := math.Cos(math.Pi * (k + 0.75) / 16.5)
		dp := 1.0
		for range 8 {
			p0, p1 := 1.0, z
			for jj := 2; jj <= 16; jj++ {
				j := float64(jj)
				p2 := (float64((2.0*j-1.0)*z)*p1 - (j-1.0)*p0) / j
				p0 = p1
				p1 = p2
			}
			dp = 16.0 * (float64(z*p1) - p0) / (z*z - 1.0)
			z -= p1 / dp
		}
		out[i] = nodePair{z, 2.0 / (float64((1.0-z*z)*dp) * dp)}
	}
	return out
}

type inversionKind int

const (
	kindDensity inversionKind = iota
	kindDistribution
)

// inversionPanel is the sum of a rule on [a, b], and the rounding term.
func inversionPanel[T Float](phi func(T) (T, T), kind inversionKind, x T,
	nodes *[8]nodePair, a, b float64,
) (sum, rounding float64, err error) {
	mid, half := (a+b)/2, 0.5*(b-a)
	for _, nd := range nodes {
		for _, side := range [2]float64{-1.0, 1.0} {
			t := fromF64[T](float64(side*half)*nd.z + mid)
			re, im := phi(t)
			if !isFinite(re) || !isFinite(im) {
				return 0, 0, &InvalidInputError{Name: "phi", Reason: "returned a value that is not finite"}
			}
			s32, c32 := sinCos(T(t * x))
			ref, imf, s, c, tt := float64(re), float64(im), float64(s32), float64(c32), float64(t)
			var f, size float64
			if kind == kindDensity {
				f = float64(c*ref) + float64(s*imf)
				size = math.Hypot(ref, imf)
			} else {
				f = (float64(c*imf) - float64(s*ref)) / tt
				size = math.Hypot(ref, imf) / tt
			}
			weight := nd.w * half
			sum += float64(weight * f)
			rounding += float64(weight*size) * (4.0 + float64(tt*math.Abs(float64(x))))
		}
	}
	return sum, rounding, nil
}

// inversionTail is the estimate of the tail beyond a.
func inversionTail[T Float](phi func(T) (T, T), kind inversionKind, x, a float64) float64 {
	size := func(t float64) float64 {
		re, im := phi(fromF64[T](t))
		return math.Hypot(float64(re), float64(im))
	}
	top, half := size(a), size(0.5*a)
	if math.IsNaN(top) {
		return math.Inf(1)
	}
	if top <= 0.0 {
		return 0.0
	}
	power := 1.01
	if half > top {
		power = math.Max(math.Log(half/top)/math.Ln2, 1.01)
	}
	var slow, fast float64
	if kind == kindDensity {
		slow = a / (power - 1.0)
		fast = 1.0 / math.Abs(x)
	} else {
		slow = 1.0 / power
		fast = 1.0 / float64(a*math.Abs(x))
	}
	if fast < slow {
		return 2.0 * top * fast
	}
	return 2.0 * top * slow
}

// inversionCheck checks the arguments of an inversion in the order of the
// Rust code: x, tolerance, t_max, max_panels.
func inversionCheck[T Float](x T, limits *InversionLimits[T]) error {
	if !isFinite(x) {
		return &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	positive := func(v T) bool { return isFinite(v) && v > 0 }
	if !positive(limits.Tolerance) {
		return &InvalidInputError{Name: "limits", Reason: "tolerance must be finite and above 0"}
	}
	if !positive(limits.TMax) {
		return &InvalidInputError{Name: "limits", Reason: "t_max must be finite and above 0"}
	}
	if limits.MaxPanels <= 0 {
		return &InvalidInputError{Name: "limits", Reason: "max_panels must be at least 1"}
	}
	return nil
}

// inversionIntegrate is the Gil-Pelaez integral: its value and its error value.
func inversionIntegrate[T Float](phi func(T) (T, T), kind inversionKind, x T,
	limits *InversionLimits[T],
) (Inverted[T], error) {
	if err := inversionCheck(x, limits); err != nil {
		return Inverted[T]{}, err
	}
	nodes := inversionRule()
	xf, tMax := float64(x), float64(limits.TMax)
	tolerance := float64(limits.Tolerance) * math.Pi
	var a, sum, gap, rounding float64
	tailValue := math.Inf(1)
	for range limits.MaxPanels {
		width := 0.25 * a
		if a < 4.0 {
			width = 1.0
		}
		if xf != 0.0 {
			width = math.Min(width, 6.0/math.Abs(xf))
		}
		b := math.Min(a+width, tMax)
		m := (a + b) / 2
		whole, r0, err := inversionPanel(phi, kind, x, &nodes, a, b)
		if err != nil {
			return Inverted[T]{}, err
		}
		left, r1, err := inversionPanel(phi, kind, x, &nodes, a, m)
		if err != nil {
			return Inverted[T]{}, err
		}
		right, r2, err := inversionPanel(phi, kind, x, &nodes, m, b)
		if err != nil {
			return Inverted[T]{}, err
		}
		sum += left + right
		gap += math.Abs(whole - left - right)
		rounding += r1 + r2 + r0
		a = b
		tailValue = inversionTail(phi, kind, xf, a)
		if a >= tMax || (tailValue <= tolerance && a >= 1.0) {
			break
		}
	}
	if a < tMax && tailValue > tolerance {
		tailValue = math.Max(tailValue, tolerance)
	}
	result := inversionResult[T](kind, sum, gap+tailValue, rounding)
	if !isFinite(result.Value) || !isFinite(result.Error) {
		return Inverted[T]{}, &OverflowError{Function: "density_at"}
	}
	return result, nil
}

// inversionResult makes the result from the sums of the panels.
func inversionResult[T Float](kind inversionKind, sum, gapAndTail, rounding float64) Inverted[T] {
	eps := float64(epsilon[T]())
	errv := (gapAndTail + float64(eps*rounding)) / math.Pi
	value := sum / math.Pi
	if kind == kindDistribution {
		value = 0.5 - value
	}
	errv += float64(eps * math.Abs(value))
	return Inverted[T]{Value: fromF64[T](value), Error: fromF64[T](errv)}
}

// DensityAt is the Rust function density_at. It gives the density at x of the
// law with the characteristic function phi, and an error value:
// f(x) = 1/pi * integral from 0 to infinity of Re(exp(-i t x) phi(t)) dt, by
// Gauss-Legendre panels. phi(t) gives (Re, Im) for t >= 0. The unit of the
// density is the inverse of the unit of x. Error is the estimate of the
// largest absolute error.
//
// Errors: *InvalidInputError named "x" when x is not finite, named "limits"
// when a limit breaks its rule, and named "phi" when phi gives a value that is
// not finite.
func DensityAt[T Float](phi func(T) (T, T), x T, limits *InversionLimits[T]) (Inverted[T], error) {
	return inversionIntegrate(phi, kindDensity, x, limits)
}

// DistributionAt is the Rust function distribution_at. It gives the
// probability below x of the law with the characteristic function phi, and an
// error value: F(x) = 1/2 - 1/pi * integral from 0 to infinity of
// Im(exp(-i t x) phi(t)) / t dt. The value has no unit. The arguments, the
// error value and the errors are as for DensityAt.
func DistributionAt[T Float](phi func(T) (T, T), x T, limits *InversionLimits[T]) (Inverted[T], error) {
	return inversionIntegrate(phi, kindDistribution, x, limits)
}
