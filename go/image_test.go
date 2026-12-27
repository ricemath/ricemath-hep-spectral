package hepspectral

import (
	"math"
	"strconv"
	"testing"
)

// imageNext is the xorshift generator of tests/image.rs, in [0, 1).
func imageNext(state *uint64) float64 {
	*state ^= *state << 13
	*state ^= *state >> 7
	*state ^= *state << 17
	return float64(uint32(*state>>40)) / 16777216.0
}

func imageRandom(n int, state *uint64, shift float64) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = imageNext(state) - shift
	}
	return out
}

// imageDirect is the definition, summed from the source pixels.
func imageDirect(image []float64, shape [2]int, kernel []float64, ks [2]int) []float64 {
	rows, cols := shape[0], shape[1]
	out := make([]float64, rows*cols)
	for r := 0; r < rows; r++ {
		for c := 0; c < cols; c++ {
			for p := 0; p < ks[0]; p++ {
				i := r + p - ks[0]/2
				if i < 0 || i >= rows {
					continue
				}
				for q := 0; q < ks[1]; q++ {
					j := (c + q + cols*ks[1] - ks[1]/2) % cols
					out[i*cols+j] += kernel[p*ks[1]+q] * image[r*cols+c]
				}
			}
		}
	}
	return out
}

func imageReplay[T Float](t *testing.T) {
	t.Helper()
	rep := replayRows(t, "jet_image_filter", scaledLimit[T](t, 64), func(r fixtureRow) ([]T, error) {
		n := func(k int) int {
			v, err := strconv.Atoi(r.args[k])
			if err != nil {
				t.Fatalf("size %q: %v", r.args[k], err)
			}
			return v
		}
		shape, ks := [2]int{n(0), n(1)}, [2]int{n(3), n(4)}
		out := make([]T, shape[0]*shape[1])
		err := JetImageFilter(list[T](t, r.args[2]), shape, list[T](t, r.args[5]), ks, out, make([]T, shape[1]))
		return out, err
	})
	rep.check(t)
}

func TestJetImageFilterReplaysTheFixtures(t *testing.T) {
	imageReplay[float64](t)
	imageReplay[float32](t)
}

func imageMomenta(t *testing.T, flat []float64) [][3]float64 {
	t.Helper()
	m := make([][3]float64, 0, len(flat)/3)
	for i := 0; i+2 < len(flat); i += 3 {
		m = append(m, [3]float64{flat[i], flat[i+1], flat[i+2]})
	}
	return m
}

func TestFoxWolframUFixturesStillAgreeWithTheUValues(t *testing.T) {
	for i, r := range rows(t, "fox_wolfram") {
		momenta := imageMomenta(t, list[float64](t, r.args[0]))
		a, b, sd := make([]float64, 7), make([]float64, 7), make([]float64, 7)
		if r.errKind != "" {
			err := FoxWolframU(momenta, [][3]float64{{0.1, 0.1, 0.1}}, b, sd)
			if errorKind(err) != r.errKind {
				t.Fatalf("fox_wolfram_u: %v", err)
			}
			continue
		}
		if err := FoxWolfram(momenta, a); err != nil {
			t.Fatal(err)
		}
		if err := FoxWolframU(momenta, [][3]float64{{0.1, 0.1, 0.1}}, b, sd); err != nil {
			t.Fatal(err)
		}
		for k := range a {
			if math.Float64bits(a[k]) != math.Float64bits(b[k]) {
				t.Errorf("row %d moment %d: bits differ", i, k)
			}
		}
		if err := FoxWolframU(momenta, make([][3]float64, len(momenta)), b, sd); err != nil {
			t.Fatal(err)
		}
		for k, v := range sd {
			if v != 0 {
				t.Errorf("row %d: zero std_dev gives sd[%d] = %g", i, k, v)
			}
		}
	}
}

func TestJetImageFilterMatchesTheDefinitionForOtherSizes(t *testing.T) {
	state := uint64(99)
	for _, c := range [][4]int{{1, 1, 1, 1}, {2, 3, 3, 5}, {4, 2, 5, 3}, {3, 7, 1, 7}, {6, 5, 7, 1}} {
		rows, cols, a, b := c[0], c[1], c[2], c[3]
		image := imageRandom(rows*cols, &state, 0)
		kernel := imageRandom(a*b, &state, 0.5)
		out := make([]float64, rows*cols)
		if err := JetImageFilter(image, [2]int{rows, cols}, kernel, [2]int{a, b}, out, make([]float64, cols)); err != nil {
			t.Fatal(err)
		}
		want := imageDirect(image, [2]int{rows, cols}, kernel, [2]int{a, b})
		for k := range out {
			if math.Abs(out[k]-want[k]) >= 1e-12 {
				t.Errorf("case %v pixel %d: %g vs %g", c, k, out[k], want[k])
			}
		}
	}
}

func TestJetImageFilterAShiftAlongPhiShiftsTheResult(t *testing.T) {
	rows, cols := 5, 6
	state := uint64(5)
	image := imageRandom(rows*cols, &state, 0)
	kernel := imageRandom(15, &state, 0)
	run := func(im []float64) []float64 {
		out := make([]float64, rows*cols)
		if err := JetImageFilter(im, [2]int{rows, cols}, kernel, [2]int{3, 5}, out, make([]float64, cols)); err != nil {
			t.Fatal(err)
		}
		return out
	}
	base := run(image)
	for shift := 1; shift < cols; shift++ {
		moved := make([]float64, rows*cols)
		for k := range moved {
			moved[k] = image[(k/cols)*cols+(k%cols+cols-shift)%cols]
		}
		got := run(moved)
		for k, g := range got {
			from := (k/cols)*cols + (k%cols+cols-shift)%cols
			if math.Abs(g-base[from]) >= 1e-12 {
				t.Errorf("shift %d pixel %d", shift, k)
			}
		}
	}
	edge := make([]float64, rows*cols)
	edge[(rows-1)*cols] = 1
	for _, v := range run(edge)[:cols] {
		if v != 0 {
			t.Errorf("eta is not periodic: %g", v)
		}
	}
}

func TestFoxWolframUTheMomentsDoNotChangeWhenTheEventTurns(t *testing.T) {
	state := uint64(17)
	momenta := make([][3]float64, 9)
	for i := range momenta {
		for c := range momenta[i] {
			momenta[i][c] = 40*imageNext(&state) - 20
		}
	}
	s, c := math.Sincos(0.7)
	turned := make([][3]float64, len(momenta))
	for i, p := range momenta {
		turned[i] = [3]float64{c*p[0] - s*p[1], s*p[0] + c*p[1], p[2]}
	}
	a, b, sa, sb := make([]float64, 8), make([]float64, 8), make([]float64, 8), make([]float64, 8)
	if err := FoxWolfram(momenta, a); err != nil {
		t.Fatal(err)
	}
	if err := FoxWolfram(turned, b); err != nil {
		t.Fatal(err)
	}
	for k := range a {
		if math.Abs(a[k]-b[k]) >= 1e-12 {
			t.Errorf("moment %d: %g vs %g", k, a[k], b[k])
		}
	}
	equal := [][3]float64{{0.25, 0.25, 0.25}}
	if err := FoxWolframU(momenta, equal, a, sa); err != nil {
		t.Fatal(err)
	}
	if err := FoxWolframU(turned, equal, b, sb); err != nil {
		t.Fatal(err)
	}
	for k := range sa {
		if math.Abs(sa[k]-sb[k]) >= 1e-10 {
			t.Errorf("uncertainty %d: %g vs %g", k, sa[k], sb[k])
		}
	}
	if err := FoxWolframU(momenta, [][3]float64{{0.3, 0.2, 0.1}}, a, sa); err != nil {
		t.Error(err)
	}
}

func TestJetImageFilterErrorsNameTheArgument(t *testing.T) {
	img, k := make([]float64, 6), make([]float64, 9)
	for i := range img {
		img[i] = 1
	}
	for i := range k {
		k[i] = 1
	}
	out, s := make([]float64, 6), make([]float64, 3)
	for i := range out {
		out[i] = 7
	}
	nan := append([]float64(nil), img...)
	nan[2] = math.NaN()
	cases := []struct {
		name  string
		image []float64
		shape [2]int
		ker   []float64
		ks    [2]int
		out   []float64
		sc    []float64
	}{
		{"out", img, [2]int{2, 3}, k, [2]int{3, 3}, out[:5], s},
		{"scratch", img, [2]int{2, 3}, k, [2]int{3, 3}, out, s[:2]},
		{"kernel_shape", img, [2]int{2, 3}, k, [2]int{2, 3}, out, s},
		{"kernel_shape", img, [2]int{2, 3}, k, [2]int{3, 0}, out, s},
		{"shape", img, [2]int{0, 3}, k, [2]int{3, 3}, out, s},
		{"shape", img, [2]int{math.MaxInt, 2}, k, [2]int{3, 3}, out, s},
		{"image", img[:5], [2]int{2, 3}, k, [2]int{3, 3}, out, s},
		{"kernel", img, [2]int{2, 3}, k[:8], [2]int{3, 3}, out, s},
		{"image", nan, [2]int{2, 3}, k, [2]int{3, 3}, out, s},
		{"image", nil, [2]int{2, 3}, k, [2]int{3, 3}, out, s},
	}
	for i, c := range cases {
		err := JetImageFilter(c.image, c.shape, c.ker, c.ks, c.out, c.sc)
		if pulseName(err) != c.name {
			t.Errorf("case %d: want %s, got %v", i, c.name, err)
		}
	}
	for _, v := range out {
		if v != 7 {
			t.Fatalf("out changed: %v", out)
		}
	}
}

func TestJetImageFilterUVariancesEqualTheDirectSumAndValuesHaveTheSameBits(t *testing.T) {
	state := uint64(321)
	rows, cols, a, b := 4, 5, 3, 3
	n := rows * cols
	image := imageRandom(n, &state, 0)
	kernel := imageRandom(a*b, &state, 0.5)
	sd := imageRandom(n, &state, 0)
	o1, o2, v, s := make([]float64, n), make([]float64, n), make([]float64, n), make([]float64, cols)
	shape, ks := [2]int{rows, cols}, [2]int{a, b}
	if err := JetImageFilter(image, shape, kernel, ks, o1, s); err != nil {
		t.Fatal(err)
	}
	if err := JetImageFilterU(image, sd, shape, kernel, ks, o2, v, s); err != nil {
		t.Fatal(err)
	}
	squares, sd2 := make([]float64, len(kernel)), make([]float64, n)
	for i := range kernel {
		squares[i] = kernel[i] * kernel[i]
	}
	for i := range sd {
		sd2[i] = sd[i] * sd[i]
	}
	want := imageDirect(sd2, shape, squares, ks)
	for i := range o1 {
		if math.Float64bits(o1[i]) != math.Float64bits(o2[i]) || math.Abs(v[i]*v[i]-want[i]) >= 1e-12 {
			t.Errorf("pixel %d", i)
		}
	}
	quarter := make([]float64, n)
	for i := range quarter {
		quarter[i] = 0.25
	}
	all := imageDirect(quarter, shape, squares, ks)
	if err := JetImageFilterU(image, []float64{0.5}, shape, kernel, ks, o2, v, s); err != nil {
		t.Fatal(err)
	}
	for i := range v {
		if math.Abs(v[i]*v[i]-all[i]) >= 1e-12 {
			t.Errorf("one value, pixel %d", i)
		}
	}
	if err := JetImageFilterU(image, make([]float64, n), shape, kernel, ks, o2, v, s); err != nil {
		t.Fatal(err)
	}
	for i, x := range v {
		if x != 0 {
			t.Errorf("zeros, pixel %d: %g", i, x)
		}
	}
}

func TestJetImageFilterUBadStdDevIsNamed(t *testing.T) {
	img, k := make([]float64, 6), make([]float64, 9)
	out, sd, s := make([]float64, 6), []float64{9, 9, 9, 9, 9, 9}, make([]float64, 3)
	for _, std := range [][]float64{{-1}, {math.NaN()}, {math.Inf(1)}, {1, 1}, nil} {
		err := JetImageFilterU(img, std, [2]int{2, 3}, k, [2]int{3, 3}, out, sd, s)
		if pulseName(err) != "std_dev" {
			t.Errorf("std_dev %v: %v", std, err)
		}
	}
	for _, v := range sd {
		if v != 9 {
			t.Fatalf("out_std_dev changed: %v", sd)
		}
	}
	err := JetImageFilterU(img, []float64{1}, [2]int{2, 3}, k, [2]int{3, 3}, out, sd[:5], s)
	if pulseName(err) != "out_std_dev" {
		t.Errorf("out_std_dev: %v", err)
	}
}

func TestFoxWolframUBadStdDevIsNamed(t *testing.T) {
	p := [][3]float64{{1, 2, 3}, {-3, 1, 0.5}}
	h, v := make([]float64, 3), make([]float64, 3)
	cases := [][][3]float64{
		{{0.1, -0.1, 0.1}},
		{{0.1, math.NaN(), 0.1}},
		{{math.Inf(1), math.Inf(1), math.Inf(1)}},
		{{0.1, 0.1, 0.1}, {0.1, 0.1, 0.1}, {0.1, 0.1, 0.1}},
		nil,
	}
	for i, std := range cases {
		if err := FoxWolframU(p, std, h, v); pulseName(err) != "std_dev" {
			t.Errorf("case %d: %v", i, err)
		}
	}
	one := [][3]float64{{0.1, 0.1, 0.1}}
	if err := FoxWolframU(p, one, h, v[:2]); pulseName(err) != "out_std_dev" {
		t.Errorf("out_std_dev: %v", err)
	}
	if err := FoxWolframU(nil, one, h, v); pulseName(err) != "momenta" {
		t.Errorf("momenta: %v", err)
	}
	for _, x := range h {
		if x != 0 {
			t.Errorf("h changed: %v", h)
		}
	}
}

func TestFoxWolframUAgreesWithAMonteCarloRun(t *testing.T) {
	base := [][3]float64{
		{-23.3125, 7.3125, 37.25},
		{20.625, 34.3125, -31.625},
		{12, -15.5, 8.25},
		{-4, -30, -12.5},
		{18.5, 3, 21},
		{-9, 14, -27},
	}
	sigma := [3]float64{0.1, 0.2, 0.15}
	h, analytic := make([]float64, 5), make([]float64, 5)
	if err := FoxWolframU(base, [][3]float64{sigma}, h, analytic); err != nil {
		t.Fatal(err)
	}
	const samples = 20000
	state := uint64(20261222)
	sum, square, moments := make([]float64, 5), make([]float64, 5), make([]float64, 5)
	for n := 0; n < samples; n++ {
		event := append([][3]float64(nil), base...)
		for i := range event {
			for c := range event[i] {
				u, w := math.Max(imageNext(&state), 1e-12), imageNext(&state)
				event[i][c] += sigma[c] * math.Sqrt(-2*math.Log(u)) * math.Cos(2*math.Pi*w)
			}
		}
		if err := FoxWolfram(event, moments); err != nil {
			t.Fatal(err)
		}
		for l, m := range moments {
			sum[l] += m
			square[l] += m * m
		}
	}
	count := float64(samples)
	for l := range sum {
		mean := sum[l] / count
		mc := math.Sqrt((square[l]/count - mean*mean) * count / (count - 1))
		limit := 6*mc/math.Sqrt(2*count) + 1e-9 + 0.01*mc
		if math.Abs(mc-analytic[l]) > limit {
			t.Errorf("moment %d: mc %g analytic %g", l, mc, analytic[l])
		}
	}
	if analytic[2] <= 0 {
		t.Errorf("analytic[2] = %g", analytic[2])
	}
}
