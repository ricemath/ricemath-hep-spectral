package hepspectral

import (
	"math"
	"strconv"
	"testing"
)

func transverseReplay[T Float](t *testing.T) {
	rep := replayRows(t, "transverse_momentum", func(r fixtureRow) float64 {
		scale, _ := strconv.ParseFloat(r.scale, 64)
		return math.Max(512*float64(epsilon[T]()), 1e-10) * scale
	}, func(r fixtureRow) ([]T, error) {
		q := list[T](t, r.args[1])[0]
		gauss := r.args[0] == "gauss"
		got, err := TransverseMomentum(func(b T) T {
			x := float64(b)
			if gauss {
				return fromF64[T](math.Exp(-x * x / 2))
			}
			return fromF64[T](1 / ((1 + x*x) * math.Sqrt(1+x*x)))
		}, q, fromF64[T](0.001), 4096)
		if err == nil && (!isFinite(got.Error) || got.Error < 0) {
			t.Errorf("error estimate %v", got.Error)
		}
		return []T{got.Value}, err
	})
	rep.check(t)
}

func TestTransverseFixturesInBothPrecisions(t *testing.T) {
	transverseReplay[float64](t)
	transverseReplay[float32](t)
}

func TestTransverseOtherScalesAndTermCounts(t *testing.T) {
	for _, c := range []struct {
		a, q  float64
		terms int
	}{{0.7, 0.3, 2048}, {1.9, 2.3, 3072}, {0.3, 0.9, 4096}} {
		f := func(b float64) float64 { return math.Exp(-c.a * b * b / 2) }
		got, err := TransverseMomentum(f, c.q, 0.001, c.terms)
		if err != nil {
			t.Fatal(err)
		}
		want := math.Exp(-c.q*c.q/(2*c.a)) / c.a
		if math.Abs(got.Value-want) > 1e-9 {
			t.Errorf("%v %g", got, want)
		}
		sc, _ := TransverseMomentum(func(b float64) float64 { return -3 * f(b) }, c.q, 0.001, c.terms)
		if math.Abs(sc.Value+3*got.Value) > 1e-12 {
			t.Errorf("scaled %v", sc)
		}
	}
}

func TestTransverseInvalidArgumentsAndExtremesDoNotPanic(t *testing.T) {
	one := func(b float64) float64 { return 1 }
	cases := []struct {
		q, step float64
		terms   int
		f       func(float64) float64
		kind    string
	}{
		{0, 0.1, 10, one, "invalid_input:q"},
		{math.NaN(), 0.1, 10, one, "invalid_input:q"},
		{1, -1, 10, one, "invalid_input:step"},
		{1, math.Inf(1), 10, one, "invalid_input:step"},
		{1, 0.1, 0, one, "invalid_input:terms"},
		{1, 0.1, -3, one, "invalid_input:terms"},
		{1, 0.1, 10, func(float64) float64 { return math.NaN() }, "invalid_input:f"},
	}
	for i, c := range cases {
		_, err := TransverseMomentum(c.f, c.q, c.step, c.terms)
		if got := errorKind(err); got != c.kind {
			t.Errorf("case %d: %q, want %q (%v)", i, got, c.kind, err)
		}
	}
	for _, q := range []float64{1e-300, 1e300, 1e-8} {
		_, _ = TransverseMomentum(one, q, 1e-3, 64)
	}
	_, _ = TransverseMomentum(one, 1, 1e300, 5)
}
