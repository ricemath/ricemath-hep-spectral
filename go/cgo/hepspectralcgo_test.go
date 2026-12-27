//go:build cgo

package hepspectralcgo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	hepspectral "ricemath.com/hep-spectral"
	"ricemath.com/hep-spectral/internal/fixture"
)

const valuesPath = "../../tests/fixtures/values.tsv"

// fixtureRow is one row of tests/fixtures/values.tsv (a short copy of the row
// type of replay_test.go of package hepspectral, which a test package cannot import).
type fixtureRow struct {
	args    []string
	errKind string
	value   string
	scale   string
}

// rows gives the rows of one function. It fails the test when there is none.
func rows(t testing.TB, function string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(valuesPath)
	if err != nil {
		t.Fatalf("read the fixtures: %v", err)
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] == function {
			found = append(found, fixtureRow{args: strings.Split(c[1], ";"), errKind: c[2], value: c[3], scale: c[4]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// list gives the items of a list with commas.
func list[T hepspectral.Float](t testing.TB, text string) []T {
	t.Helper()
	var out []T
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			t.Fatalf("list item %q: %v", item, err)
		}
		out = append(out, T(v))
	}
	return out
}

func number(t testing.TB, text string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(text, 64)
	if err != nil {
		t.Fatalf("number %q: %v", text, err)
	}
	return v
}

// errorKind gives "invalid_input:name", "length:name" or "overflow".
func errorKind(err error) string {
	var inv *hepspectral.InvalidInputError
	var length *hepspectral.LengthError
	var over *hepspectral.OverflowError
	switch {
	case err == nil:
		return "ok"
	case errors.As(err, &inv):
		return "invalid_input:" + inv.Name
	case errors.As(err, &length):
		return "length:" + length.Name
	case errors.As(err, &over):
		return "overflow"
	}
	return "other"
}

func epsilon[T hepspectral.Float]() float64 {
	var z T
	if _, ok := any(z).(float32); ok {
		return math.Ldexp(1, -23)
	}
	return math.Ldexp(1, -52)
}

// sel gives the pure Go function, or the cgo function of the precision of T.
func sel[T hepspectral.Float, F any](useC bool, pure F, c64, c32 any) F {
	if !useC {
		return pure
	}
	var z T
	if _, ok := any(z).(float32); ok {
		return c32.(F)
	}
	return c64.(F)
}

// fixtureCase replays one function of values.tsv with the pure Go or the cgo code.
type fixtureCase[T hepspectral.Float] struct {
	function string
	limit    func(t testing.TB, r fixtureRow) float64
	call     func(t testing.TB, r fixtureRow, useC bool) ([]T, error)
}

func scaled[T hepspectral.Float](factor float64) func(testing.TB, fixtureRow) float64 {
	return func(t testing.TB, r fixtureRow) float64 { return factor * epsilon[T]() * number(t, r.scale) }
}

func invPhi[T hepspectral.Float](name string, tv T) (T, T) {
	t := float64(tv)
	var re, im float64
	switch name {
	case "normal":
		re = math.Exp(-0.5 * t * t)
	case "cauchy":
		re = math.Exp(-t)
	case "laplace":
		re = 1.0 / (1.0 + t*t)
	default:
		q := 1.0 + t*t
		d := q * q * q
		re, im = (1.0-3.0*t*t)/d, (3.0*t-t*t*t)/d
	}
	return T(re), T(im)
}

func invTolerance(name string) float64 {
	if name == "normal" || name == "cauchy" {
		return 1e-10
	}
	return 1e-7
}

func tuneSignal[T hepspectral.Float](n int, tune, phase float64) []T {
	out := make([]T, n)
	for j := range out {
		out[j] = T(math.Cos(2 * math.Pi * (tune*float64(j) + phase)))
	}
	return out
}

func triples[T hepspectral.Float](items []T) [][3]T {
	var out [][3]T
	for i := 0; i+2 < len(items); i += 3 {
		out = append(out, [3]T{items[i], items[i+1], items[i+2]})
	}
	return out
}

// fixtureCases has one case for each function of values.tsv that the C library has.
func fixtureCases[T hepspectral.Float]() []fixtureCase[T] {
	all := append(fixtureCasesA[T](), fixtureCasesB[T]()...)
	return append(all, fixtureCasesC[T]()...)
}

func fixtureCasesA[T hepspectral.Float]() []fixtureCase[T] {
	return []fixtureCase[T]{
		{"langaus", scaled[T](256), func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			pdf := sel[T](useC, hepspectral.LangausPdf[T], LangausPdf, LangausPdfF32)
			cdf := sel[T](useC, hepspectral.LangausCdf[T], LangausCdf, LangausCdfF32)
			x, sigma := list[T](t, r.args[0])[0], list[T](t, r.args[1])[0]
			p := hepspectral.Langaus[T]{Width: 1, Sigma: sigma}
			a, err := pdf(x, p)
			if err != nil {
				return nil, err
			}
			b, err := cdf(x, p)
			return []T{a, b}, err
		}},
		{"characteristic_inversion", func(t testing.TB, r fixtureRow) float64 {
			return math.Max(invTolerance(r.args[0]), 256*epsilon[T]()) * number(t, r.scale)
		}, func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			dens := sel[T](useC, hepspectral.DensityAt[T], DensityAt, DensityAtF32)
			dist := sel[T](useC, hepspectral.DistributionAt[T], DistributionAt, DistributionAtF32)
			name := r.args[0]
			lim := hepspectral.InversionLimits[T]{
				Tolerance: T(math.Max(invTolerance(name), 16*epsilon[T]())), TMax: 1e8, MaxPanels: 200000,
			}
			phi := func(tv T) (T, T) { return invPhi(name, tv) }
			x := T(number(t, r.args[1]))
			d, err := dens(phi, x, &lim)
			if err != nil {
				return nil, err
			}
			c, err := dist(phi, x, &lim)
			return []T{d.Value, c.Value}, err
		}},
		{"transverse_momentum", func(t testing.TB, r fixtureRow) float64 {
			return math.Max(512*epsilon[T](), 1e-10) * number(t, r.scale)
		}, func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			tm := sel[T](useC, hepspectral.TransverseMomentum[T], TransverseMomentum, TransverseMomentumF32)
			gauss := r.args[0] == "gauss"
			got, err := tm(func(b T) T {
				x := float64(b)
				if gauss {
					return T(math.Exp(-x * x / 2))
				}
				return T(1 / ((1 + x*x) * math.Sqrt(1+x*x)))
			}, list[T](t, r.args[1])[0], T(0.001), 4096)
			return []T{got.Value}, err
		}},
	}
}

func fixtureCasesB[T hepspectral.Float]() []fixtureCase[T] {
	return []fixtureCase[T]{
		{
			"fox_wolfram", func(testing.TB, fixtureRow) float64 { return 64 * epsilon[T]() },
			func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
				fw := sel[T](useC, hepspectral.FoxWolfram[T], FoxWolfram, FoxWolframF32)
				out := make([]T, 7)
				err := fw(triples(list[T](t, r.args[0])), out)
				return out, err
			},
		},
		{"jet_image_filter", scaled[T](64), func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			jf := sel[T](useC, hepspectral.JetImageFilter[T], JetImageFilter, JetImageFilterF32)
			n := func(k int) int { return int(number(t, r.args[k])) }
			shape, ks := [2]int{n(0), n(1)}, [2]int{n(3), n(4)}
			out := make([]T, shape[0]*shape[1])
			err := jf(list[T](t, r.args[2]), shape, list[T](t, r.args[5]), ks, out, make([]T, shape[1]))
			return out, err
		}},
		{"compound_poisson", scaled[T](256), func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			sl := sel[T](useC, hepspectral.CompoundPoissonScratchLen, CompoundPoissonScratchLen, CompoundPoissonScratchLenF32)
			cp := sel[T](useC, hepspectral.CompoundPoisson[T], CompoundPoisson, CompoundPoissonF32)
			pj := sel[T](useC, hepspectral.CompoundPoissonPanjer[T], CompoundPoissonPanjer, CompoundPoissonPanjerF32)
			mean, single := list[T](t, r.args[0])[0], list[T](t, r.args[1])
			size := len(list[float64](t, r.value))
			if r.errKind != "" {
				size = 4 // an error row has no value; its length is a free choice
			}
			out := make([]T, size)
			n, err := sl(len(out), len(single))
			if err != nil {
				return nil, err
			}
			if err = cp(mean, single, out, make([]T, n)); err != nil {
				return nil, err
			}
			panjer := make([]T, len(out))
			if err = pj(mean, single, panjer); err != nil {
				return nil, err
			}
			for i := range out { // both methods must give the row value
				if math.Abs(float64(out[i])-float64(panjer[i])) > 4*scaled[T](256)(t, r) {
					return nil, fmt.Errorf("the two methods differ at %d", i)
				}
			}
			return out, nil
		}},
	}
}

func fixtureCasesC[T hepspectral.Float]() []fixtureCase[T] {
	return []fixtureCase[T]{
		{"optimal_filter", scaled[T](512), func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			of := sel[T](useC, hepspectral.OptimalFilter[T], OptimalFilter, OptimalFilterF32)
			pulse, slope, cov := list[T](t, r.args[0]), list[T](t, r.args[1]), list[T](t, r.args[2])
			n := len(pulse)
			a, b := make([]T, n, 2*n), make([]T, n)
			if _, _, err := of(pulse, slope, cov, a, b, make([]T, n*n+2*n)); err != nil {
				return nil, err
			}
			return append(a, b...), nil
		}},
		{"smear", scaled[T](256), func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			sl := sel[T](useC, hepspectral.SmearScratchLen[T], SmearScratchLen, SmearScratchLenF32)
			sm := sel[T](useC, hepspectral.Smear[T], Smear, SmearF32)
			step, res, density := list[T](t, r.args[0])[0], list[T](t, r.args[1])[0], list[T](t, r.args[2])
			out := make([]T, len(density))
			n, err := sl(len(density), step, res)
			if err != nil {
				return nil, err
			}
			return out, sm(density, step, res, out, make([]T, n))
		}},
		{"wiener_deconvolve", scaled[T](256), func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			wd := sel[T](useC, hepspectral.WienerDeconvolve[T], WienerDeconvolve, WienerDeconvolveF32)
			a := make([][]T, 4)
			for i := range a {
				a[i] = list[T](t, r.args[i])
			}
			out := make([]T, len(a[0]))
			return out, wd(a[0], a[1], a[2], a[3], out, make([]T, 6*len(a[0])))
		}},
		{"beam_tune", func(t testing.TB, r fixtureRow) float64 {
			return math.Max(32*epsilon[T](), 1e-6) * number(t, r.scale)
		}, func(t testing.TB, r fixtureRow, useC bool) ([]T, error) {
			bt := sel[T](useC, hepspectral.BeamTune[T], BeamTune, BeamTuneF32)
			n := int(number(t, r.args[0]))
			tune := 0.0
			if r.errKind == "" {
				tune = number(t, r.value)
			}
			got, err := bt(tuneSignal[T](n, tune, number(t, r.args[1])), make([]T, n))
			return []T{got}, err
		}},
	}
}

// replayBoth replays the rows of one case with both implementations. It
// returns the number of rows and the number of rows with equal bits.
func replayBoth[T hepspectral.Float](t *testing.T, c fixtureCase[T]) (total, equal int) {
	t.Helper()
	for i, r := range rows(t, c.function) {
		total++
		tag := fmt.Sprintf("%s row %d %v", c.function, i, r.args)
		gv, gerr := c.call(t, r, false)
		cv, cerr := c.call(t, r, true)
		if r.errKind != "" {
			gk, ck := errorKind(gerr), errorKind(cerr)
			if gk != ck || (gk != r.errKind && !strings.HasPrefix(gk, r.errKind+":")) {
				t.Errorf("%s: want error %q, pure Go %q (%v), cgo %q (%v)", tag, r.errKind, gk, gerr, ck, cerr)
			}
			continue
		}
		if gerr != nil || cerr != nil {
			t.Errorf("%s: pure Go error %v, cgo error %v", tag, gerr, cerr)
			continue
		}
		want := list[float64](t, r.value)
		if len(gv) != len(want) || len(cv) != len(want) {
			t.Errorf("%s: %d and %d values, want %d", tag, len(gv), len(cv), len(want))
			continue
		}
		limit, same := c.limit(t, r), true
		for k, w := range want {
			dg, dc, dd := math.Abs(float64(gv[k])-w), math.Abs(float64(cv[k])-w), math.Abs(float64(gv[k])-float64(cv[k]))
			if !(dg <= limit) || !(dc <= limit) || !(dd <= 2*limit) {
				t.Errorf("%s value %d: want %g, pure Go %g, cgo %g, limit %g", tag, k, w, gv[k], cv[k], limit)
			}
			same = same && gv[k] == cv[k]
		}
		if same {
			equal++
		}
	}
	return total, equal
}

func TestCgoAndPureGoAgreeOnEveryFixtureRow(t *testing.T) {
	var total, equal int
	for _, c := range fixtureCases[float64]() {
		a, b := replayBoth(t, c)
		total, equal = total+a, equal+b
	}
	for _, c := range fixtureCases[float32]() {
		a, b := replayBoth(t, c)
		total, equal = total+a, equal+b
	}
	t.Logf("rows with equal bits (cgo and pure Go): %d of %d value rows and error rows", equal, total)
}

// series gives a positive deterministic series.
func series[T hepspectral.Float](n int, seed uint64) []T {
	out := make([]T, n)
	for i := range out {
		seed = seed*6364136223846793005 + 1442695040888963407
		out[i] = T(float64(seed>>40)/float64(1<<24) + 0.1)
	}
	return out
}

func scaledBy[T hepspectral.Float](s []T, f float64) []T {
	out := make([]T, len(s))
	for i, v := range s {
		out[i] = T(float64(v) * f)
	}
	return out
}

// others calls the functions that values.tsv does not cover, with the pure Go
// or the cgo code, and gives all results in one list.
func others[T hepspectral.Float](useC bool) ([]float64, []string) {
	var vals []float64
	var kinds []string
	put := func(err error, items ...[]T) {
		kinds = append(kinds, errorKind(err))
		for _, s := range items {
			for _, v := range s {
				vals = append(vals, float64(v))
			}
		}
	}
	othersA[T](useC, put)
	othersB[T](useC, put)
	return vals, kinds
}

func othersA[T hepspectral.Float](useC bool, put func(error, ...[]T)) {
	one := func(v ...T) []T { return v }
	p := hepspectral.Langaus[T]{Location: 1, Width: 0.5, Sigma: 0.3}
	sd := hepspectral.Langaus[T]{Location: 0.01, Width: 0.01, Sigma: 0.01}
	v1, u1, err := sel[T](useC, hepspectral.LangausPdfU[T], LangausPdfU, LangausPdfUF32)(2.5, p, sd)
	put(err, one(v1, u1))
	v1, u1, err = sel[T](useC, hepspectral.LangausCdfU[T], LangausCdfU, LangausCdfUF32)(2.5, p, sd)
	put(err, one(v1, u1))
	m, err := sel[T](useC, hepspectral.LangausMode[T], LangausMode, LangausModeF32)(p)
	put(err, one(m))

	mom := triples(series[T](15, 1))
	std := triples(scaledBy(series[T](15, 2), 0.01))
	out, outSd := make([]T, 7), make([]T, 7)
	put(sel[T](useC, hepspectral.FoxWolframU[T], FoxWolframU, FoxWolframUF32)(mom, std, out, outSd), out, outSd)

	image, imageSd, kernel := series[T](24, 3), scaledBy(series[T](24, 4), 0.01), series[T](9, 5)
	jo, jsd := make([]T, 24), make([]T, 24)
	put(sel[T](useC, hepspectral.JetImageFilterU[T], JetImageFilterU, JetImageFilterUF32)(
		image, imageSd, [2]int{4, 6}, kernel, [2]int{3, 3}, jo, jsd, make([]T, 6)), jo, jsd)

	single, singleSd := scaledBy(series[T](4, 6), 0.2), scaledBy(series[T](4, 7), 0.001)
	cn, err := sel[T](useC, hepspectral.CompoundPoissonScratchLen, CompoundPoissonScratchLen, CompoundPoissonScratchLenF32)(8, 4)
	put(err)
	co, csd := make([]T, 8), make([]T, 8)
	put(sel[T](useC, hepspectral.CompoundPoissonU[T], CompoundPoissonU, CompoundPoissonUF32)(
		0.7, single, 0.01, singleSd, co, csd, make([]T, cn)), co, csd)
}

func othersB[T hepspectral.Float](useC bool, put func(error, ...[]T)) {
	one := func(v ...T) []T { return v }
	pulse, slope, cov := series[T](4, 8), series[T](4, 9), make([]T, 16)
	for i := 0; i < 4; i++ {
		cov[i*4+i] = 1 + T(i)
	}
	aw, tw := make([]T, 4, 8), make([]T, 4)
	_, _, err := sel[T](useC, hepspectral.OptimalFilter[T], OptimalFilter, OptimalFilterF32)(pulse, slope, cov, aw, tw, make([]T, 24))
	put(err, aw, tw)
	samples, samplesSd := series[T](4, 10), scaledBy(series[T](4, 11), 0.01)
	a1, a2, err := sel[T](useC, hepspectral.ApplyFilter[T], ApplyFilter, ApplyFilterF32)(samples, aw, tw)
	put(err, one(a1, a2))
	b1, b2, b3, b4, err := sel[T](useC, hepspectral.ApplyFilterU[T], ApplyFilterU, ApplyFilterUF32)(samples, aw, tw, samplesSd)
	put(err, one(b1, b2, b3, b4))

	density, densitySd, ker := series[T](32, 12), scaledBy(series[T](32, 13), 0.01), []T{0.25, 0.5, 0.25}
	sn, err := sel[T](useC, hepspectral.SmearScratchLen[T], SmearScratchLen, SmearScratchLenF32)(32, 0.1, 0.3)
	put(err)
	so, ssd := make([]T, 32), make([]T, 32)
	put(sel[T](useC, hepspectral.SmearU[T], SmearU, SmearUF32)(density, densitySd, 0.1, 0.3, so, ssd, make([]T, sn)), so, ssd)
	kn, err := sel[T](useC, hepspectral.SmearKernelScratchLen, SmearKernelScratchLen, SmearKernelScratchLenF32)(32, 3)
	put(err)
	ko, ksd := make([]T, 32), make([]T, 32)
	put(sel[T](useC, hepspectral.SmearKernel[T], SmearKernel, SmearKernelF32)(density, ker, ko, make([]T, kn)), ko)
	put(sel[T](useC, hepspectral.SmearKernelU[T], SmearKernelU, SmearKernelUF32)(density, densitySd, ker, ko, ksd, make([]T, kn)), ko, ksd)

	turns, turnsSd := tuneSignal[T](64, 0.2, 0.1), scaledBy(series[T](64, 14), 0.01)
	t1, t2, err := sel[T](useC, hepspectral.BeamTuneU[T], BeamTuneU, BeamTuneUF32)(turns, turnsSd, make([]T, 64))
	put(err, one(t1, t2))

	data, resp := series[T](8, 15), append(one(1), make([]T, 7)...)
	noise, signal, dataSd := scaledBy(series[T](8, 16), 0.1), series[T](8, 17), scaledBy(series[T](8, 18), 0.01)
	wo, wsd := make([]T, 8), make([]T, 8)
	put(sel[T](useC, hepspectral.WienerDeconvolveU[T], WienerDeconvolveU, WienerDeconvolveUF32)(
		data, resp, noise, signal, dataSd, wo, wsd, make([]T, 64)), wo, wsd)
}

func agreeOthers[T hepspectral.Float](t *testing.T) {
	t.Helper()
	gv, gk := others[T](false)
	cv, ck := others[T](true)
	if fmt.Sprint(gk) != fmt.Sprint(ck) {
		t.Fatalf("error kinds differ: pure Go %v, cgo %v", gk, ck)
	}
	for _, k := range gk {
		if k != "ok" {
			t.Fatalf("a call failed: %v", gk)
		}
	}
	if len(gv) != len(cv) || len(gv) == 0 {
		t.Fatalf("%d and %d values", len(gv), len(cv))
	}
	for i := range gv {
		limit := 4096 * epsilon[T]() * math.Max(1, math.Abs(gv[i]))
		if !(math.Abs(gv[i]-cv[i]) <= limit) {
			t.Errorf("value %d: pure Go %g, cgo %g", i, gv[i], cv[i])
		}
	}
}

func TestCgoAndPureGoAgreeOnTheFunctionsWithoutFixtureRows(t *testing.T) {
	agreeOthers[float64](t)
	agreeOthers[float32](t)
}

func TestCgoInvalidInputsGiveTheErrorTypeAndNameOfPackageHepspectral(t *testing.T) {
	bad := hepspectral.Langaus[float64]{Width: -1, Sigma: 1}
	_, goErr := hepspectral.LangausPdf(1, bad)
	_, cErr := LangausPdf(1, bad)
	var goInv, cInv *hepspectral.InvalidInputError
	if !errors.As(goErr, &goInv) || !errors.As(cErr, &cInv) || goInv.Name != cInv.Name {
		t.Fatalf("pure Go %v, cgo %v", goErr, cErr)
	}
	if !errors.Is(cErr, hepspectral.ErrInvalidInput) {
		t.Errorf("cgo error does not match ErrInvalidInput: %v", cErr)
	}
	var goLen, cLen *hepspectral.LengthError
	goErr = hepspectral.FoxWolfram[float64](nil, make([]float64, 7))
	cErr = FoxWolfram(nil, make([]float64, 7))
	if !errors.As(goErr, &goLen) || !errors.As(cErr, &cLen) || goLen.Name != cLen.Name {
		t.Errorf("length: pure Go %v, cgo %v", goErr, cErr)
	}
	_, goErr = hepspectral.SmearScratchLen(1<<31, 1.0, 1.0)
	_, cErr = SmearScratchLen(1<<31, 1.0, 1.0)
	if errorKind(goErr) != errorKind(cErr) || errorKind(cErr) == "ok" {
		t.Errorf("overflow: pure Go %v, cgo %v", goErr, cErr)
	}
	_, cErr = DensityAt(nil, 0, &hepspectral.InversionLimits[float64]{Tolerance: 1, TMax: 1, MaxPanels: 1})
	if errorKind(cErr) != "invalid_input:phi" {
		t.Errorf("nil callback: %v", cErr)
	}
	if _, cErr = TransverseMomentum(nil, 1, 0.1, 4); errorKind(cErr) != "invalid_input:f" {
		t.Errorf("nil integrand: %v", cErr)
	}
}

func TestCgoCallbackPanicStopsTheCallAndPanicsAgain(t *testing.T) {
	defer func() {
		if v := recover(); v != "boom" {
			t.Errorf("want the panic value boom, got %v", v)
		}
	}()
	calls := 0
	_, _ = TransverseMomentum(func(float64) float64 {
		calls++
		panic("boom")
	}, 1, 0.01, 100)
	t.Errorf("no panic after %d calls", calls)
}

func TestCgoEightGoroutinesEachGetTheirOwnResult(t *testing.T) {
	const workers, rounds = 8, 200
	var wg sync.WaitGroup
	failures := make(chan string, workers*rounds)
	for w := 0; w < workers; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			lim := &hepspectral.InversionLimits[float64]{Tolerance: 1e-8, TMax: 1e3, MaxPanels: 2000}
			for i := 0; i < rounds; i++ {
				x := float64(w) + float64(i)/50
				p := hepspectral.Langaus[float64]{Width: 1, Sigma: 0.5}
				if (w+i)%3 == 0 {
					p.Width = -float64(w + 1) // invalid: the error must name the same argument
				}
				wantV, wantErr := hepspectral.LangausPdf(x, p)
				gotV, gotErr := LangausPdf(x, p)
				if errorKind(wantErr) != errorKind(gotErr) || (wantErr == nil && math.Abs(wantV-gotV) > 1e-12) {
					failures <- fmt.Sprintf("worker %d round %d: want %v %v, got %v %v", w, i, wantV, wantErr, gotV, gotErr)
				}
				if i%20 == 0 { // a callback with its own scale: the handle must lead to its own function
					scale := float64(w + 1)
					phi := func(t float64) (float64, float64) { return math.Exp(-0.5 * scale * scale * t * t), 0 }
					got, err := DensityAt(phi, 0, lim)
					want := 1 / (scale * math.Sqrt(2*math.Pi))
					if err != nil || math.Abs(got.Value-want) > 1e-6 {
						failures <- fmt.Sprintf("worker %d round %d: density %v %v, want %g", w, i, got, err, want)
					}
				}
			}
		}()
	}
	wg.Wait()
	close(failures)
	for f := range failures {
		t.Error(f)
	}
}

// firstGoodRow gives the arguments of the first row of a function without an error.
func firstGoodRow(b *testing.B, function string) fixtureRow {
	b.Helper()
	for _, r := range rows(b, function) {
		if r.errKind == "" {
			return r
		}
	}
	b.Fatalf("%s has no good row", function)
	return fixtureRow{}
}

func benchLangaus(b *testing.B, pdf func(float64, hepspectral.Langaus[float64]) (float64, error)) {
	r := firstGoodRow(b, "langaus")
	x, sigma := list[float64](b, r.args[0])[0], list[float64](b, r.args[1])[0]
	p := hepspectral.Langaus[float64]{Width: 1, Sigma: sigma}
	b.ResetTimer()
	for range b.N {
		if _, err := pdf(x, p); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkLangausPdfGo(b *testing.B)  { benchLangaus(b, hepspectral.LangausPdf[float64]) }
func BenchmarkLangausPdfCgo(b *testing.B) { benchLangaus(b, LangausPdf) }

func benchSmearScratchLen(b *testing.B, f func(int, float64, float64) (int, error)) {
	r := firstGoodRow(b, "smear")
	step, res := list[float64](b, r.args[0])[0], list[float64](b, r.args[1])[0]
	n := len(list[float64](b, r.args[2]))
	b.ResetTimer()
	for range b.N {
		if _, err := f(n, step, res); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkSmearScratchLenGo(b *testing.B) {
	benchSmearScratchLen(b, hepspectral.SmearScratchLen[float64])
}
func BenchmarkSmearScratchLenCgo(b *testing.B) { benchSmearScratchLen(b, SmearScratchLen) }

func TestEventIsotropyWorkLenSaturates(t *testing.T) {
	maxInt := int(^uint(0) >> 1)
	for _, length := range []func(int) (int, error){EventIsotropyWorkLen, EventIsotropyWorkLenF32} {
		for _, tc := range []struct{ particles, want int }{
			{0, 0},
			{1, 2},
			{maxInt / 2, maxInt - 1},
			{maxInt/2 + 1, maxInt},
			{maxInt, maxInt},
		} {
			got, err := length(tc.particles)
			if err != nil || got != tc.want {
				t.Errorf("length(%d) = %d, %v; want %d", tc.particles, got, err, tc.want)
			}
		}
	}
}
