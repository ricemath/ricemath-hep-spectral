package hepspectral

import (
	"math"
	"testing"
)

// pulseName gives the argument name of a *LengthError or *InvalidInputError.
func pulseName(err error) string {
	kind := errorKind(err)
	for i := 0; i < len(kind); i++ {
		if kind[i] == ':' {
			return kind[i+1:]
		}
	}
	return kind
}

func pulseReplay[T Float](t *testing.T) {
	t.Helper()
	var variances [][2]T
	rep := replayRows(t, "optimal_filter", scaledLimit[T](t, 512), func(r fixtureRow) ([]T, error) {
		pulse, slope, cov := list[T](t, r.args[0]), list[T](t, r.args[1]), list[T](t, r.args[2])
		n := len(pulse)
		a, b := make([]T, n, 2*n), make([]T, n)
		va, vb, err := OptimalFilter(pulse, slope, cov, a, b, make([]T, n*n+2*n))
		if err != nil {
			return nil, err
		}
		for _, w := range [][]T{a, b} {
			var direct T
			for i := 0; i < n; i++ {
				for j := 0; j < n; j++ {
					direct += T(T(w[i]*cov[i*n+j]) * w[j])
				}
			}
			variances = append(variances, [2]T{direct, 0})
		}
		variances = append(variances, [2]T{va, vb})
		return append(a, b...), nil
	})
	rep.check(t)
	for i := 0; i+2 < len(variances); i += 3 {
		lim := 512 * float64(epsilon[T]()) * 10
		if math.Abs(float64(variances[i][0])-float64(variances[i+2][0])) > lim ||
			math.Abs(float64(variances[i+1][0])-float64(variances[i+2][1])) > lim {
			t.Errorf("variance of row %d differs from the direct sum", i/3)
		}
	}
}

func TestApplyFilterPulseFixtures(t *testing.T) {
	pulseReplay[float64](t)
	pulseReplay[float32](t)
}

func TestApplyFilterShiftedPulseAndMinimumVarianceAtOtherSizes(t *testing.T) {
	for _, n := range []int{2, 4, 6, 8, 13} {
		p, s, c := make([]float64, n), make([]float64, n), make([]float64, n*n)
		for i := range p {
			p[i] = 1 + float64(i)
			s[i] = 1 - 2*float64(i%2)
			c[i*n+i] = 1
		}
		a, b := make([]float64, n), make([]float64, n)
		va, vb, err := OptimalFilter(p, s, c, a, b, make([]float64, n*n+2*n))
		if err != nil {
			t.Fatal(err)
		}
		for _, amplitude := range []float64{-2, 0, 3} {
			for _, tm := range []float64{-0.01, 0, 0.02} {
				samples := make([]float64, n)
				for i := range samples {
					samples[i] = amplitude * (p[i] - tm*s[i])
				}
				x, y, err := ApplyFilter(samples, a, b)
				if err != nil || math.Abs(x-amplitude) > 1e-12 || math.Abs(y-amplitude*tm) > 1e-12 {
					t.Errorf("n %d: %g %g %v", n, x, y, err)
				}
			}
		}
		if n > 2 {
			v := make([]float64, n)
			v[0] = 1
			for i := range v {
				v[i] = v[i] - p[0]*a[i] + s[0]*b[i]
			}
			var ca, cb float64
			for i := range v {
				ca += (a[i] + v[i]) * (a[i] + v[i])
				cb += (b[i] + v[i]) * (b[i] + v[i])
			}
			if ca < va-1e-12 || cb < vb-1e-12 {
				t.Errorf("n %d: a perturbation lowers a variance", n)
			}
		}
	}
}

func TestApplyFilterUncertaintyDirectSumAndBits(t *testing.T) {
	x, a, b := []float64{2, -3, 1}, []float64{0.2, 0.3, 0.5}, []float64{-1, 2, 0}
	pa, pb, err := ApplyFilter(x, a, b)
	if err != nil {
		t.Fatal(err)
	}
	for _, sd := range [][]float64{{0}, {0.2}, {0.1, 0.2, 0.3}} {
		va, vb, ua, ub, err := ApplyFilterU(x, a, b, sd)
		if err != nil || math.Float64bits(pa) != math.Float64bits(va) || math.Float64bits(pb) != math.Float64bits(vb) {
			t.Fatalf("values: %v", err)
		}
		for idx, c := range []struct {
			w   []float64
			got float64
		}{{a, ua}, {b, ub}} {
			var want float64
			for i, w := range c.w {
				want += math.Pow(w*sd[i%len(sd)], 2)
			}
			if math.Abs(c.got*c.got-want) > 1e-14 {
				t.Errorf("sd %v filter %d: %g vs %g", sd, idx, c.got*c.got, want)
			}
		}
	}
}

func TestApplyFilterPulseErrorsNameArguments(t *testing.T) {
	a, b, work := make([]float64, 2), make([]float64, 2), make([]float64, 8)
	id := []float64{1, 0, 0, 1}
	cases := []struct {
		p, s, c []float64
		want    string
	}{
		{nil, []float64{0, 1}, id, "pulse"},
		{[]float64{1, 0}, []float64{1}, id, "slope"},
		{[]float64{math.NaN(), 0}, []float64{0, 1}, id, "pulse"},
		{[]float64{1, 0}, []float64{0, 1}, []float64{1, 1, 0, 1}, "covariance"},
		{[]float64{1, 0}, []float64{0, 1}, []float64{-1, 0, 0, 1}, "covariance"},
		{[]float64{1, 0}, []float64{2, 0}, id, "slope"},
	}
	for i, c := range cases {
		if _, _, err := OptimalFilter(c.p, c.s, c.c, a, b, work); pulseName(err) != c.want {
			t.Errorf("case %d: %v", i, err)
		}
	}
}

func TestApplyFilterPulseBufferErrors(t *testing.T) {
	p, s, c := []float64{1, 0}, []float64{0, 1}, []float64{1, 0, 0, 1}
	a, b, work := make([]float64, 2), make([]float64, 2), make([]float64, 8)
	if _, _, err := OptimalFilter(p, s, c, nil, b, work); pulseName(err) != "amplitude_weights" {
		t.Errorf("amplitude_weights: %v", err)
	}
	if _, _, err := OptimalFilter(p, s, c, a, nil, work); pulseName(err) != "time_weights" {
		t.Errorf("time_weights: %v", err)
	}
	if _, _, err := OptimalFilter(p, s, c, a, b, nil); pulseName(err) != "work" {
		t.Errorf("work: %v", err)
	}
}

func TestApplyFilterInputErrors(t *testing.T) {
	a, b := make([]float64, 2), make([]float64, 2)
	if _, _, err := ApplyFilter([]float64{1}, nil, []float64{1}); pulseName(err) != "amplitude_weights" {
		t.Errorf("amplitude_weights: %v", err)
	}
	if _, _, err := ApplyFilter([]float64{1}, []float64{1}, nil); pulseName(err) != "time_weights" {
		t.Errorf("time_weights: %v", err)
	}
	if _, _, err := ApplyFilter([]float64{math.NaN()}, []float64{1}, []float64{1}); pulseName(err) != "samples" {
		t.Errorf("samples: %v", err)
	}
	if _, _, err := ApplyFilter[float64](nil, nil, nil); pulseName(err) != "samples" {
		t.Errorf("empty samples: %v", err)
	}
	for _, sd := range [][]float64{nil, make([]float64, 3), {-0.1}, {math.NaN()}, {math.Inf(1)}} {
		if _, _, _, _, err := ApplyFilterU([]float64{1, 1}, a, b, sd); pulseName(err) != "std_dev" {
			t.Errorf("std_dev %v: %v", sd, err)
		}
	}
}

func TestApplyFilterRealPulseShiftErrorIsSecondOrder(t *testing.T) {
	for _, n := range []int{4, 9, 12} {
		x, p, s := make([]float64, n), make([]float64, n), make([]float64, n)
		cov := make([]float64, n*n)
		for i := range x {
			x[i] = (float64(i) - float64(n)/2) * 0.4
			p[i] = math.Exp(-x[i] * x[i] / 2)
			s[i] = -x[i] * p[i]
		}
		for i := range cov {
			cov[i] = 0.1
			if i/n == i%n {
				cov[i] = 1
			}
		}
		a, b := make([]float64, n), make([]float64, n)
		if _, _, err := OptimalFilter(p, s, cov, a, b, make([]float64, n*n+2*n)); err != nil {
			t.Fatal(err)
		}
		previous := math.NaN()
		for _, tm := range []float64{0.02, 0.01, 0.005} {
			samples := make([]float64, n)
			for i := range samples {
				samples[i] = 3 * math.Exp(-(x[i]-tm)*(x[i]-tm)/2)
			}
			amp, got, err := ApplyFilter(samples, a, b)
			if err != nil {
				t.Fatal(err)
			}
			e := math.Abs(amp-3) + math.Abs(got-3*tm)
			if e >= 10*tm*tm || (!math.IsNaN(previous) && e >= 0.3*previous) {
				t.Errorf("n %d time %g: error %g (before %g)", n, tm, e, previous)
			}
			previous = e
		}
	}
}

func TestApplyFilterTruncatedAndNonfiniteArgumentsDoNotPanic(t *testing.T) {
	p, s, c := []float64{1, 0}, []float64{0, 1}, []float64{1, 0, 0, 1}
	for n := 0; n < 4; n++ {
		a, b := []float64{9, 9, 9}, []float64{9, 9, 9}
		_, _, err := OptimalFilter(p, s, c[:n], a, b, make([]float64, 8))
		if pulseName(err) != "covariance" || a[0] != 9 || b[0] != 9 {
			t.Errorf("len %d: %v", n, err)
		}
	}
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		a, b, w := make([]float64, 2), make([]float64, 2), make([]float64, 8)
		if _, _, err := OptimalFilter(p, []float64{v, 1}, c, a, b, w); pulseName(err) != "slope" {
			t.Errorf("slope %g: %v", v, err)
		}
		if _, _, err := OptimalFilter(p, s, []float64{v, 0, 0, 1}, a, b, w); pulseName(err) != "covariance" {
			t.Errorf("covariance %g: %v", v, err)
		}
		if _, _, err := ApplyFilter(p, []float64{v, 0}, s); pulseName(err) != "amplitude_weights" {
			t.Errorf("amplitude_weights %g: %v", v, err)
		}
		if _, _, err := ApplyFilter(p, s, []float64{v, 0}); pulseName(err) != "time_weights" {
			t.Errorf("time_weights %g: %v", v, err)
		}
	}
}
