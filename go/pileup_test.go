package hepspectral

import (
	"errors"
	"math"
	"testing"
)

// pileupReplay replays the rows of compound_poisson with both methods.
func pileupReplay[T Float](t *testing.T) {
	t.Helper()
	var fft, panjer replayReport
	for _, which := range []string{"fft", "panjer"} {
		rep := replayRows(t, "compound_poisson", scaledLimit[T](t, 256), func(r fixtureRow) ([]T, error) {
			mean := list[T](t, r.args[0])[0]
			single := list[T](t, r.args[1])
			size := len(list[float64](t, r.value))
			if r.errKind != "" {
				size = 4 // an error row has no value; its length is a free choice
			}
			out := make([]T, size)
			if which == "panjer" {
				return out, CompoundPoissonPanjer(mean, single, out)
			}
			n, err := CompoundPoissonScratchLen(len(out), len(single))
			if err != nil {
				return nil, err
			}
			return out, CompoundPoisson(mean, single, out, make([]T, n))
		})
		if which == "fft" {
			fft = rep
		} else {
			panjer = rep
		}
	}
	fft.check(t)
	panjer.Function = "compound_poisson (panjer)"
	panjer.check(t)
}

func TestCompoundPoissonReplaysTheFixtures(t *testing.T) {
	pileupReplay[float64](t)
	pileupReplay[float32](t)
}

// pileupPseudo is the generator of tests/pileup.rs.
func pileupPseudo(n int, seed uint64) []float64 {
	s := seed
	out := make([]float64, n)
	for i := range out {
		s = s*6364136223846793005 + 1442695040888963407
		out[i] = (float64(uint32(s>>40)) + 0.5) / 16777216.0
	}
	return out
}

func pileupLaw(n int, seed uint64) []float64 {
	v := pileupPseudo(n, seed)
	var sum float64
	for _, x := range v {
		sum += x
	}
	for i := range v {
		v[i] /= sum
	}
	return v
}

func TestCompoundPoissonTheTwoMethodsAgreeAndTheMeanIsRight(t *testing.T) {
	cases := []struct {
		n, s int
		mean float64
	}{{7, 3, 0.4}, {64, 5, 3.0}, {200, 9, 6.0}, {333, 2, 20.0}}
	for i, c := range cases {
		single := pileupLaw(c.s, uint64(11+i))
		a, b := make([]float64, c.n), make([]float64, c.n)
		size, err := CompoundPoissonScratchLen(c.n, c.s)
		if err != nil {
			t.Fatal(err)
		}
		if err := CompoundPoisson(c.mean, single, a, make([]float64, size)); err != nil {
			t.Fatal(err)
		}
		if err := CompoundPoissonPanjer(c.mean, single, b); err != nil {
			t.Fatal(err)
		}
		var deposit, total, got float64
		for j, p := range single {
			deposit += float64(j) * p
		}
		for k := range a {
			if math.Abs(a[k]-b[k]) > 1e-13 {
				t.Errorf("case %d k %d: %g %g", i, k, a[k], b[k])
			}
			total += a[k]
			got += float64(k) * a[k]
		}
		if c.mean*deposit*4 < float64(c.n) && c.n >= 64 {
			if math.Abs(total-1) > 1e-9 || math.Abs(got-c.mean*deposit) > 1e-8*(1+got) {
				t.Errorf("case %d: total %g mean %g", i, total, got)
			}
		}
	}
}

func TestCompoundPoissonBadInputsNameTheArgument(t *testing.T) {
	out := make([]float64, 4)
	sc := make([]float64, 64)
	cases := []struct {
		mean   float64
		single []float64
		want   string
	}{
		{-1, []float64{1}, "mean"},
		{math.NaN(), []float64{1}, "mean"},
		{1, nil, "single"},
		{1, []float64{math.Inf(1)}, "single"},
		{1, []float64{-0.5, 1}, "single"},
	}
	for _, c := range cases {
		if got := errorKind(CompoundPoisson(c.mean, c.single, out, sc)); got != "invalid_input:"+c.want && got != "length:"+c.want {
			t.Errorf("fft %v: %s", c, got)
		}
		if got := errorKind(CompoundPoissonPanjer(c.mean, c.single, out)); got != "invalid_input:"+c.want && got != "length:"+c.want {
			t.Errorf("panjer %v: %s", c, got)
		}
	}
	if got := errorKind(CompoundPoisson(1, []float64{1}, nil, sc)); got != "length:out" {
		t.Errorf("out: %s", got)
	}
	if got := errorKind(CompoundPoisson(1, []float64{1}, out, sc[:3])); got != "length:scratch" {
		t.Errorf("scratch: %s", got)
	}
}

func TestCompoundPoissonScratchLenErrorsMatchTheRust(t *testing.T) {
	var length *LengthError
	var over *OverflowError
	if n, err := CompoundPoissonScratchLen(40, 4); err != nil || n != 2*256 {
		t.Errorf("40, 4: %d %v", n, err)
	}
	if _, err := CompoundPoissonScratchLen(0, 4); !errors.As(err, &length) || length.Name != "out" || length.Expected != 1 || length.Found != 0 {
		t.Errorf("n 0: %v", err)
	}
	if _, err := CompoundPoissonScratchLen(4, 0); !errors.As(err, &length) || length.Name != "single" {
		t.Errorf("single 0: %v", err)
	}
	if _, err := CompoundPoissonScratchLen(1<<29, 1); !errors.As(err, &over) || over.Function != "compound_poisson" {
		t.Errorf("too large: %v", err)
	}
	if _, err := CompoundPoissonScratchLen(math.MaxInt, 1); !errors.Is(err, ErrOverflow) {
		t.Errorf("huge: %v", err)
	}
	if n, err := CompoundPoissonScratchLen(1<<28, 1); err != nil || n != 2<<30 {
		t.Errorf("largest: %d %v", n, err)
	}
}

func TestCompoundPoissonUStdDevErrorsNameStdDev(t *testing.T) {
	single := []float64{0.2, 0.5, 0.3}
	out, sd, sc := make([]float64, 6), make([]float64, 6), make([]float64, 64)
	run := func(m float64, s []float64) error {
		return CompoundPoissonU(1, single, m, s, out, sd, sc)
	}
	for i, err := range []error{
		run(-1, []float64{0.1}), run(math.NaN(), []float64{0.1}), run(0.1, []float64{-0.1}),
		run(0.1, []float64{math.Inf(1)}), run(0.1, []float64{0.1, 0.1}),
	} {
		var inv *InvalidInputError
		var length *LengthError
		named := (errors.As(err, &inv) && inv.Name == "std_dev") || (errors.As(err, &length) && length.Name == "std_dev")
		if !named {
			t.Errorf("case %d: %v", i, err)
		}
	}
	short := CompoundPoissonU(1, single, 0.1, []float64{0.1}, out, sd[:5], sc)
	if got := errorKind(short); got != "length:out_std_dev" {
		t.Errorf("out_std_dev: %s", got)
	}
}

func TestCompoundPoissonUUncertaintiesMatchMonteCarloAndValuesKeepTheirBits(t *testing.T) {
	mean, single := 2.0, []float64{0.1, 0.5, 0.3, 0.1}
	sm, ss := 0.01, []float64{0.002, 0.004, 0.003, 0.002}
	n := 12
	size, err := CompoundPoissonScratchLen(n, 4)
	if err != nil {
		t.Fatal(err)
	}
	sc := make([]float64, size)
	plain, out, sd := make([]float64, n), make([]float64, n), make([]float64, n)
	if err := CompoundPoisson(mean, single, plain, sc); err != nil {
		t.Fatal(err)
	}
	if err := CompoundPoissonU(mean, single, sm, ss, out, sd, sc); err != nil {
		t.Fatal(err)
	}
	for k := range plain {
		if math.Float64bits(plain[k]) != math.Float64bits(out[k]) {
			t.Errorf("bits differ at %d", k)
		}
	}
	if err := CompoundPoissonU(mean, single, 0, []float64{0}, out, sd, sc); err != nil {
		t.Fatal(err)
	}
	for k, s := range sd {
		if s != 0 {
			t.Errorf("zero input gives sd[%d] = %g", k, s)
		}
	}
	if err := CompoundPoissonU(mean, single, sm, ss, out, sd, sc); err != nil {
		t.Fatal(err)
	}
	pileupMonteCarlo(t, mean, single, sm, ss, sd)
}

// pileupMonteCarlo compares sd with the scatter of the Panjer law over Gauss
// deviates (sums of 12 uniforms).
func pileupMonteCarlo(t *testing.T, mean float64, single []float64, sm float64, ss, sd []float64) {
	t.Helper()
	runs, n := 600, len(sd)
	noise := pileupPseudo(runs*5*12, 99)
	gauss := func(i int) float64 {
		var s float64
		for _, v := range noise[i*12 : (i+1)*12] {
			s += v
		}
		return s - 6
	}
	sum, sum2, g := make([]float64, n), make([]float64, n), make([]float64, n)
	for r := 0; r < runs; r++ {
		m := mean + sm*gauss(r*5)
		s := make([]float64, 4)
		for j := range s {
			s[j] = single[j] + ss[j]*gauss(r*5+1+j)
		}
		if err := CompoundPoissonPanjer(m, s, g); err != nil {
			t.Fatal(err)
		}
		for k := range g {
			sum[k] += g[k]
			sum2[k] += g[k] * g[k]
		}
	}
	nr := float64(runs)
	for k := range sd {
		scatter := math.Sqrt((sum2[k] - sum[k]*sum[k]/nr) / (nr - 1))
		if math.Abs(scatter-sd[k]) > 0.18*sd[k]+1e-12 {
			t.Errorf("k %d: mc %g u %g", k, scatter, sd[k])
		}
	}
}
