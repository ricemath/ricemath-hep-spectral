package hepspectral

import (
	"math"
	"strconv"
	"testing"
)

func tuneSignal[T Float](n int, tune, phase float64) []T {
	out := make([]T, n)
	for j := range out {
		out[j] = fromF64[T](math.Cos(2 * math.Pi * (tune*float64(j) + phase)))
	}
	return out
}

func tuneReplay[T Float](t *testing.T) {
	for _, row := range rows(t, "beam_tune") {
		n, _ := strconv.Atoi(row.args[0])
		phase, _ := strconv.ParseFloat(row.args[1], 64)
		if row.errKind != "" {
			x := tuneSignal[T](n, 0, phase)
			_, err := BeamTune(x, make([]T, n))
			if errorKind(err) != row.errKind {
				t.Fatalf("beam_tune: got %v, want %s", err, row.errKind)
			}
			continue
		}
		want, _ := strconv.ParseFloat(row.value, 64)
		scale, _ := strconv.ParseFloat(row.scale, 64)
		x := tuneSignal[T](n, want, phase)
		got, err := BeamTune(x, make([]T, n))
		if err != nil {
			t.Fatal(err)
		}
		e := math.Abs(float64(got) - want)
		if e > math.Max(32*float64(epsilon[T]()), 1e-6)*scale {
			t.Errorf("n=%d: %g %g", n, got, want)
		}
		t.Logf("replay beam_tune: turns=%d, tune=%g, absolute error=%.3e", n, want, e)
	}
}

func TestBeamTuneFixturesInBothPrecisions(t *testing.T) {
	tuneReplay[float64](t)
	tuneReplay[float32](t)
}

func TestBeamTuneScaledSignalsHaveTheSameTune(t *testing.T) {
	for _, n := range []int{33, 79, 137} {
		x := tuneSignal[float64](n, 0.2317, 0.37)
		w := make([]float64, n)
		base, err := BeamTune(x, w)
		if err != nil || math.Abs(base-0.2317) > 1e-3 {
			t.Fatalf("%g %v", base, err)
		}
		for _, s := range []float64{-7, 0.001, 1e150, 1e-150} {
			y := make([]float64, n)
			for i, v := range x {
				y[i] = v * s
			}
			got, err := BeamTune(y, w)
			if err != nil || math.Abs(got-base) > 1e-9 {
				t.Errorf("scale %g: %g %v", s, got, err)
			}
		}
	}
}

func TestBeamTuneInvalidSamplesAndShortWorkNameTheArgument(t *testing.T) {
	w := make([]float64, 8)
	x := tuneSignal[float64](8, 0.2, 0)
	wantKind(t, errOf(BeamTune(x[:3], w)), "invalid_input:turns")
	bad := append([]float64{}, x...)
	bad[2] = math.Inf(1)
	wantKind(t, errOf(BeamTune(bad, w)), "invalid_input:turns")
	wantKind(t, errOf(BeamTune(make([]float64, 8), w)), "invalid_input:turns")
	wantKind(t, errOf(BeamTune(x, w[:4])), "length:work")
}

func errOf[T any](_ T, err error) error { return err }

func TestBeamTuneInvalidStandardDeviationsNameStdDev(t *testing.T) {
	x := tuneSignal[float64](64, 0.2317, 0.1)
	w := make([]float64, 64)
	_, _, err := BeamTuneU(x, []float64{1, 2}, w)
	wantKind(t, err, "length:std_dev")
	_, _, err = BeamTuneU(x, []float64{-1}, w)
	wantKind(t, err, "invalid_input:std_dev")
	_, _, err = BeamTuneU(x, []float64{math.NaN()}, w)
	wantKind(t, err, "invalid_input:std_dev")
	v, u, err := BeamTuneU(x, []float64{0}, w)
	if err != nil || u != 0 || v == 0 {
		t.Errorf("zeros: %g %g %v", v, u, err)
	}
}

func TestBeamTuneUncertaintyMatchesMonteCarloAndValueBits(t *testing.T) {
	n, sd := 128, 0.01
	x := tuneSignal[float64](n, 0.2317, 0.2)
	w := make([]float64, n)
	plain, _ := BeamTune(x, w)
	val, u, err := BeamTuneU(x, []float64{sd}, w)
	if err != nil || val != plain || u <= 0 {
		t.Fatalf("%g %g %g %v", val, plain, u, err)
	}
	seed := uint64(7)
	var s, s2 float64
	const runs = 400
	for r := 0; r < runs; r++ {
		y := make([]float64, n)
		for i := range y {
			y[i] = x[i] + sd*gaussian(&seed)
		}
		v, _ := BeamTune(y, w)
		s += v
		s2 += v * v
	}
	mean := s / runs
	std := math.Sqrt(s2/runs - mean*mean)
	if math.Abs(std/u-1) > 0.25 {
		t.Errorf("monte carlo %g, formula %g", std, u)
	}
}

func TestBeamTuneSampleDerivativesMatchFiniteDifferences(t *testing.T) {
	n := 64
	x := tuneSignal[float64](n, 0.2317, 0.2)
	w := make([]float64, n)
	_, u, err := BeamTuneU(x, []float64{0.01}, w)
	if err != nil {
		t.Fatal(err)
	}
	h := 1e-6
	sum := 0.0
	for j := 0; j < n; j++ {
		y := append([]float64{}, x...)
		y[j] += h
		a, _ := BeamTune(y, w)
		y[j] -= 2 * h
		b, _ := BeamTune(y, w)
		d := (a - b) / (2 * h) * 0.01
		sum += d * d
	}
	if math.Abs(math.Sqrt(sum)/u-1) > 1e-3 {
		t.Errorf("finite differences %g, formula %g", math.Sqrt(sum), u)
	}
}

func TestBeamTuneUNeedsAnInteriorPeak(t *testing.T) {
	x := make([]float64, 16)
	for i := range x {
		x[i] = 1
	}
	_, _, err := BeamTuneU(x, []float64{0.1}, make([]float64, 16))
	wantKind(t, err, "invalid_input:turns")
}

// gaussian gives an approximate standard normal value: the sum of 12 uniform
// values of a fixed-seed generator minus 6.
func gaussian(seed *uint64) float64 {
	sum := -6.0
	for i := 0; i < 12; i++ {
		*seed = *seed*6364136223846793005 + 1442695040888963407
		sum += float64(*seed>>11) / float64(1<<53)
	}
	return sum
}
