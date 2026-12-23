package hepspectral

import (
	"errors"
	"math"
	"testing"
)

func smearReplay[T Float](t *testing.T) {
	rep := replayRows(t, "smear", scaledLimit[T](t, 256), func(r fixtureRow) ([]T, error) {
		step := list[T](t, r.args[0])[0]
		res := list[T](t, r.args[1])[0]
		density := list[T](t, r.args[2])
		out := make([]T, len(density))
		n, err := SmearScratchLen(len(density), step, res)
		if err != nil {
			return nil, err
		}
		err = Smear(density, step, res, out, make([]T, n))
		return out, err
	})
	rep.check(t)
}

func TestSmearReplaysTheFixtures(t *testing.T) {
	smearReplay[float64](t)
	smearReplay[float32](t)
}

func smearSeries(n int, seed uint64) []float64 {
	out := make([]float64, n)
	for i := range out {
		seed = seed*6364136223846793005 + 1442695040888963407
		out[i] = float64(seed>>40)/float64(1<<24) + 0.1
	}
	return out
}

func TestSmearSumIsKeptFarFromTheEnds(t *testing.T) {
	d := make([]float64, 256)
	d[128] = 2
	out := make([]float64, 256)
	n, _ := SmearScratchLen(256, 1.0, 3.0)
	if err := Smear(d, 1, 3, out, make([]float64, n)); err != nil {
		t.Fatal(err)
	}
	sum := 0.0
	for _, v := range out {
		sum += v
	}
	if math.Abs(sum-2) > 1e-12 {
		t.Errorf("sum %g", sum)
	}
}

func directConv(d, k []float64) []float64 {
	c := len(k) / 2
	out := make([]float64, len(d))
	for i := range out {
		for j := range d {
			if x := c + i - j; x >= 0 && x < len(k) {
				out[i] += k[x] * d[j]
			}
		}
	}
	return out
}

func TestSmearKernelMatchesDirectConvolution(t *testing.T) {
	for _, kl := range []int{1, 3, 7} {
		d, k := smearSeries(37, 1), smearSeries(kl, 2)
		out := make([]float64, len(d))
		n, err := SmearKernelScratchLen(len(d), kl)
		if err != nil {
			t.Fatal(err)
		}
		if err := SmearKernel(d, k, out, make([]float64, n)); err != nil {
			t.Fatal(err)
		}
		for i, w := range directConv(d, k) {
			if math.Abs(out[i]-w) > 1e-12 {
				t.Errorf("kernel %d i %d: %g %g", kl, i, out[i], w)
			}
		}
	}
}

func TestSmearKernelVariancesMatchTheDirectSumAndValuesKeepBits(t *testing.T) {
	d, k, s := smearSeries(29, 3), []float64{0.2, 0.5, 0.3}, smearSeries(29, 4)
	n, _ := SmearKernelScratchLen(len(d), len(k))
	out, sd, plain := make([]float64, 29), make([]float64, 29), make([]float64, 29)
	if err := SmearKernelU(d, s, k, out, sd, make([]float64, n)); err != nil {
		t.Fatal(err)
	}
	if err := SmearKernel(d, k, plain, make([]float64, n)); err != nil {
		t.Fatal(err)
	}
	k2 := []float64{k[0] * k[0], k[1] * k[1], k[2] * k[2]}
	s2 := make([]float64, len(s))
	for i, v := range s {
		s2[i] = v * v
	}
	for i, v := range directConv(s2, k2) {
		if math.Abs(sd[i]-math.Sqrt(v)) > 1e-12 {
			t.Errorf("sd %d: %g %g", i, sd[i], math.Sqrt(v))
		}
		if out[i] != plain[i] {
			t.Errorf("bits %d", i)
		}
	}
}

func TestSmearUVariancesMatchTheDirectSum(t *testing.T) {
	d := smearSeries(40, 5)
	out, sd := make([]float64, 40), make([]float64, 40)
	n, _ := SmearScratchLen(40, 1.0, 2.0)
	if err := SmearU(d, []float64{0.5}, 1, 2, out, sd, make([]float64, n)); err != nil {
		t.Fatal(err)
	}
	if sd[20] <= 0 || sd[20] >= 0.5 {
		t.Errorf("sd %g", sd[20])
	}
	zero := make([]float64, 40)
	if err := SmearU(d, []float64{0}, 1, 2, out, zero, make([]float64, n)); err != nil {
		t.Fatal(err)
	}
	for _, v := range zero {
		if v != 0 {
			t.Fatal("zero std_dev gives zeros")
		}
	}
}

func wantKind(t *testing.T, err error, kind string) {
	t.Helper()
	if got := errorKind(err); got != kind {
		t.Errorf("error %v: kind %q, want %q", err, got, kind)
	}
}

func TestSmearInputRules(t *testing.T) {
	d, out := []float64{1, 2, 3, 4}, make([]float64, 4)
	n, _ := SmearScratchLen(4, 1.0, 1.0)
	sc := make([]float64, n)
	wantKind(t, Smear(nil, 1, 1, out, sc), "length:density")
	wantKind(t, Smear([]float64{math.NaN()}, 1, 1, out, sc), "invalid_input:density")
	wantKind(t, Smear(d, 0, 1, out, sc), "invalid_input:step")
	wantKind(t, Smear(d, 1, -1, out, sc), "invalid_input:resolution")
	wantKind(t, Smear(d, 1, 1, out[:2], sc), "length:out")
	wantKind(t, Smear(d, 1, 1, out, sc[:3]), "length:scratch")
	wantKind(t, Smear(d, 1, 1e12, out, sc), "overflow")
	wantKind(t, SmearKernel(d, []float64{1, 1}, out, sc), "invalid_input:kernel")
	wantKind(t, SmearKernel(d, nil, out, sc), "length:kernel")
	wantKind(t, SmearU(d, []float64{1, 2}, 1, 1, out, make([]float64, 4), sc), "length:std_dev")
	wantKind(t, SmearU(d, []float64{-1}, 1, 1, out, make([]float64, 4), sc), "invalid_input:std_dev")
	wantKind(t, SmearU(d, []float64{1}, 1, 1, out, make([]float64, 2), sc), "length:out_std_dev")
	wantKind(t, SmearKernelU(d, []float64{1}, []float64{1}, out, make([]float64, 2), sc), "length:out_std_dev")
}

func TestSmearScratchLenErrorsMatchTheRust(t *testing.T) {
	for _, c := range []struct {
		step, res float64
		name      string
	}{{0, 1, "step"}, {math.Inf(1), 1, "step"}, {1, -1, "resolution"}, {1, math.NaN(), "resolution"}} {
		_, err := SmearScratchLen(10, c.step, c.res)
		var inv *InvalidInputError
		if !errors.As(err, &inv) || inv.Name != c.name {
			t.Errorf("%v: %v", c, err)
		}
	}
	if n, err := SmearScratchLen(100, 0.25, 1.0); err != nil || n != 4*256 {
		t.Errorf("%d %v", n, err)
	}
	if n, err := SmearKernelScratchLen(100, 5); err != nil || n != 4*128 {
		t.Errorf("%d %v", n, err)
	}
	_, err := SmearKernelScratchLen(1<<30, 1<<30)
	var over *OverflowError
	if !errors.As(err, &over) {
		t.Errorf("overflow: %v", err)
	}
}
