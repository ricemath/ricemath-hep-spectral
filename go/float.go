package hepspectral

// This file holds the float helpers that the functions use. They are the
// methods of the Rust Float trait (src/float.rs).
//
// The wrappers round, sqrt and fromF64 give the bits of libm: the square root
// and the conversion are correctly rounded, and rounding to the nearest
// integer is exact, also for float32 (the float64 result of a float32 input is
// exact or correctly rounded back to float32). The wrappers cos, ln, exp,
// sinCos, atan2 and hypot are other algorithms than libm. For float32 they are
// computed in float64 and rounded once to float32, so they differ from the
// Rust bits by at most one unit in the last place and agree with the Rust
// within the fixture tolerances.

import "math"

// is32 reports whether T has the precision of float32.
func is32[T Float]() bool {
	big := float64(1 << 24)
	one := float64(1)
	return T(big+one) == T(big)
}

// epsilon is the machine epsilon of T (Rust Float::EPSILON).
func epsilon[T Float]() T {
	if is32[T]() {
		v := math.Ldexp(1, -23)
		return T(v)
	}
	v := math.Ldexp(1, -52)
	return T(v)
}

// fromF64 is the value of T nearest to v (Rust Float::from_f64).
func fromF64[T Float](v float64) T { return T(v) }

// isFinite reports that x is neither infinite nor NaN (Rust Float::is_finite).
func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsInf(f, 0) && !math.IsNaN(f)
}

// round is the nearest integer, a tie away from 0 (Rust Float::round).
func round[T Float](x T) T { return T(math.Round(float64(x))) }

// sqrt is the square root (Rust Float::sqrt).
func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }

// cos is the cosine of an angle in radians (Rust Float::cos).
func cos[T Float](x T) T { return T(math.Cos(float64(x))) }

// ln is the natural logarithm (Rust Float::ln).
func ln[T Float](x T) T { return T(math.Log(float64(x))) }

// exp is the exponential function (Rust Float::exp).
func exp[T Float](x T) T { return T(math.Exp(float64(x))) }

// sinCos is the sine and the cosine (Rust Float::sin_cos).
func sinCos[T Float](x T) (sin, cosine T) {
	s, c := math.Sincos(float64(x))
	return T(s), T(c)
}

// atan2 is the angle of the point (x, y) (Rust Float::atan2, y.atan2(x)).
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }

// hypot is the square root of x*x + y*y (Rust Float::hypot).
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
