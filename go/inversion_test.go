package hepspectral

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

// invPhi is the characteristic function of a law, as a pair (real, imaginary).
func invPhi[T Float](name string, tv T) (T, T) {
	t := float64(tv)
	var re, im float64
	switch name {
	case "normal":
		re = math.Exp(-0.5 * t * t)
	case "cauchy":
		re = math.Exp(-t)
	case "laplace":
		re = 1.0 / (1.0 + t*t)
	default: // (1 - i t)^-3 = (1 + i t)^3 / (1 + t^2)^3
		q := 1.0 + t*t
		d := q * q * q
		re, im = (1.0-3.0*t*t)/d, (3.0*t-t*t*t)/d
	}
	return fromF64[T](re), fromF64[T](im)
}

// invTolerance is the limit of the tail for a law (float64).
func invTolerance(name string) float64 {
	if name == "normal" || name == "cauchy" {
		return 1e-10
	}
	return 1e-7
}

func invLimits[T Float](name string) InversionLimits[T] {
	floor := 16.0 * float64(epsilon[T]())
	return InversionLimits[T]{
		Tolerance: fromF64[T](math.Max(invTolerance(name), floor)),
		TMax:      fromF64[T](1e8),
		MaxPanels: 200000,
	}
}

func inversionReplay[T Float](t *testing.T) {
	t.Helper()
	limit := func(r fixtureRow) float64 {
		scale, err := strconv.ParseFloat(r.scale, 64)
		if err != nil {
			t.Fatalf("scale: %v", err)
		}
		return math.Max(invTolerance(r.args[0]), 256.0*float64(epsilon[T]())) * scale
	}
	rep := replayRows(t, "characteristic_inversion", limit, func(r fixtureRow) ([]T, error) {
		name := r.args[0]
		x, err := strconv.ParseFloat(r.args[1], 64)
		if err != nil {
			t.Fatalf("x: %v", err)
		}
		lim := invLimits[T](name)
		phi := func(tv T) (T, T) { return invPhi(name, tv) }
		d, err := DensityAt(phi, fromF64[T](x), &lim)
		if err != nil {
			return nil, err
		}
		c, err := DistributionAt(phi, fromF64[T](x), &lim)
		if err != nil {
			return nil, err
		}
		if d.Error < 0 || !isFinite(d.Error) || c.Error < 0 || !isFinite(c.Error) {
			t.Errorf("%s %g: error value %v %v", name, x, d.Error, c.Error)
		}
		return []T{d.Value, c.Value}, nil
	})
	rep.check(t)
}

func TestInversionReplaysTheFixtures(t *testing.T) {
	inversionReplay[float64](t)
	inversionReplay[float32](t)
}

// invTruth is the density and the distribution from the closed form.
func invTruth(name string, x float64) (density, distribution float64) {
	switch name {
	case "normal":
		return math.Exp(-0.5*x*x) / math.Sqrt(2.0*math.Pi), 0.5 * math.Erfc(-x/math.Sqrt2)
	case "cauchy":
		return 1.0 / (math.Pi * (1.0 + x*x)), math.Atan(x)/math.Pi + 0.5
	case "laplace":
		side := 0.5 * math.Exp(-math.Abs(x))
		if x < 0 {
			return side, side
		}
		return side, 1.0 - side
	}
	u := math.Max(x, 0)
	return 0.5 * u * u * math.Exp(-u), 1.0 - math.Exp(-u)*(1.0+u+0.5*u*u)
}

func TestDensityAtErrorValueIsNotBelowTheTrueError(t *testing.T) {
	xs := []float64{-7.5, -3.0, -1.0, -0.25, 0.0, 0.01, 0.3, 1.0, 2.5, 6.0, 12.0}
	for _, name := range []string{"normal", "cauchy", "gamma3", "laplace"} {
		lim := invLimits[float64](name)
		phi := func(tv float64) (float64, float64) { return invPhi(name, tv) }
		for _, x := range xs {
			td, tc := invTruth(name, x)
			d, err1 := DensityAt(phi, x, &lim)
			c, err2 := DistributionAt(phi, x, &lim)
			if err1 != nil || err2 != nil {
				t.Fatalf("%s %g: %v %v", name, x, err1, err2)
			}
			if math.Abs(d.Value-td) > d.Error {
				t.Errorf("%s density %g: %g vs %g, error %g", name, x, d.Value, td, d.Error)
			}
			if math.Abs(c.Value-tc) > c.Error {
				t.Errorf("%s cdf %g: %g vs %g, error %g", name, x, c.Value, tc, c.Error)
			}
			if d.Error > 1e-5 || c.Error > 1e-5 {
				t.Errorf("%s %g: errors too large %v %v", name, x, d, c)
			}
		}
	}
}

func TestInversionLimitsAHardLimitStillGivesAnErrorValue(t *testing.T) {
	lim := InversionLimits[float64]{Tolerance: 1e-10, TMax: 1e8, MaxPanels: 3}
	r, err := DensityAt(func(tv float64) (float64, float64) { return invPhi("laplace", tv) }, 0.5, &lim)
	if err != nil {
		t.Fatal(err)
	}
	want, _ := invTruth("laplace", 0.5)
	if math.Abs(r.Value-want) > r.Error || !(r.Error > 1e-6) {
		t.Errorf("value %g, truth %g, error %g", r.Value, want, r.Error)
	}
}

func invalidName(err error) string {
	var inv *InvalidInputError
	if errors.As(err, &inv) {
		return inv.Name
	}
	return "other"
}

func TestInversionLimitsBadInputsNameTheArgument(t *testing.T) {
	good := invLimits[float64]("normal")
	f := func(tv float64) (float64, float64) { return invPhi("normal", tv) }
	with := func(edit func(*InversionLimits[float64])) InversionLimits[float64] {
		l := good
		edit(&l)
		return l
	}
	cases := []struct {
		x    float64
		lim  InversionLimits[float64]
		want string
	}{
		{math.NaN(), good, "x"},
		{math.Inf(1), good, "x"},
		{0, with(func(l *InversionLimits[float64]) { l.Tolerance = 0 }), "limits"},
		{0, with(func(l *InversionLimits[float64]) { l.Tolerance = math.NaN() }), "limits"},
		{0, with(func(l *InversionLimits[float64]) { l.TMax = -1 }), "limits"},
		{0, with(func(l *InversionLimits[float64]) { l.TMax = math.Inf(1) }), "limits"},
		{0, with(func(l *InversionLimits[float64]) { l.MaxPanels = 0 }), "limits"},
	}
	for i, c := range cases {
		_, e1 := DensityAt(f, c.x, &c.lim)
		_, e2 := DistributionAt(f, c.x, &c.lim)
		if invalidName(e1) != c.want || invalidName(e2) != c.want {
			t.Errorf("case %d: %v %v, want %s", i, e1, e2, c.want)
		}
	}
	nan := func(float64) (float64, float64) { return math.NaN(), 0 }
	_, e1 := DensityAt(nan, 0, &good)
	_, e2 := DistributionAt(nan, 0, &good)
	if invalidName(e1) != "phi" || invalidName(e2) != "phi" {
		t.Errorf("phi: %v %v", e1, e2)
	}
}

func TestDistributionAtExtremeArgumentsDoNotPanic(_ *testing.T) {
	lim := InversionLimits[float64]{Tolerance: 1e-6, TMax: 50, MaxPanels: 500}
	for _, x := range []float64{1e300, -1e300, 1e-300, 1e15} {
		_, _ = DensityAt(func(tv float64) (float64, float64) { return invPhi("normal", tv) }, x, &lim)
		_, _ = DistributionAt(func(tv float64) (float64, float64) { return invPhi("cauchy", tv) }, x, &lim)
	}
	small := InversionLimits[float32]{Tolerance: 1e-4, TMax: 10, MaxPanels: 100}
	_, _ = DensityAt(func(tv float32) (float32, float32) { return invPhi("normal", tv) }, 1e30, &small)
}

func TestInvertedHoldsValueAndError(t *testing.T) {
	r := Inverted[float32]{Value: 1, Error: 2}
	if r.Value != 1 || r.Error != 2 {
		t.Error("fields")
	}
}
