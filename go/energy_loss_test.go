package hepspectral

import (
	"errors"
	"math"
	"testing"
)

// langausBoth gives the density and the distribution.
func langausBoth[T Float](x T, p Langaus[T]) ([]T, error) {
	pdf, err := LangausPdf(x, p)
	if err != nil {
		return nil, err
	}
	cdf, err := LangausCdf(x, p)
	return []T{pdf, cdf}, err
}

func langausReplay[T Float](t *testing.T) {
	t.Helper()
	rep := replayScalars(t, "langaus", 256, func(a []T) ([]T, error) {
		return langausBoth(a[0], Langaus[T]{Width: 1, Sigma: a[1]})
	})
	rep.check(t)
}

func TestLangausReplaysEveryFixtureInBothPrecisions(t *testing.T) {
	langausReplay[float64](t)
	langausReplay[float32](t)
}

func must[T any](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func TestLangausDistributionDerivativeIsDensityAndScales(t *testing.T) {
	for _, sigma := range []float64{0.0, 0.03, 0.7, 3.5, 20.0} {
		for _, z := range []float64{-7.0, -2.3, 0.4, 7.0, 30.0, 100.0, 1000.0} {
			p := Langaus[float64]{Location: 1.7, Width: 2.3, Sigma: sigma * 2.3}
			x := p.Location + p.Width*z
			h := 0.0001 * (1.0 + math.Abs(z))
			pdf := must(t, LangausPdf(x, p))
			derivative := (must(t, LangausCdf(x+h, p)) - must(t, LangausCdf(x-h, p))) / (2.0 * h)
			if !(math.Abs(derivative-pdf) < 2e-8*pdf+2e-11) {
				t.Errorf("%g %g: %g %g", z, sigma, derivative, pdf)
			}
			standard := must(t, LangausPdf(z, Langaus[float64]{Width: 1, Sigma: sigma}))
			if !(math.Abs(pdf*p.Width-standard) < 1e-13) {
				t.Errorf("scale %g %g: %g %g", z, sigma, pdf*p.Width, standard)
			}
			cdf := must(t, LangausCdf(x, p))
			if cdf < 0 || cdf > 1 || pdf < 0 {
				t.Errorf("range %g %g: %g %g", z, sigma, cdf, pdf)
			}
		}
	}
}

func TestLangausModeIsAMaximumAndLocationIsNotTheMode(t *testing.T) {
	for _, sigma := range []float64{0.0, 0.5, 2.0, 10.0} {
		p := Langaus[float64]{Location: 3, Width: 2, Sigma: sigma}
		mode := must(t, LangausMode(p))
		peak := must(t, LangausPdf(mode, p))
		if !(peak > must(t, LangausPdf(mode-0.01, p))) || !(peak > must(t, LangausPdf(mode+0.01, p))) {
			t.Errorf("sigma %g: %g is not a maximum", sigma, mode)
		}
		if sigma == 0 && !(mode < p.Location) {
			t.Errorf("the mode %g is not below the location", mode)
		}
	}
	m := must(t, LangausMode(Langaus[float64]{Width: 1}))
	if math.Abs(m+0.222782981256) > 1e-10 {
		t.Errorf("standard mode %g", m)
	}
}

func errName(err error) string {
	var inv *InvalidInputError
	if errors.As(err, &inv) {
		return inv.Name
	}
	return "other: " + err.Error()
}

func TestLangausInvalidInputsNameTheArgument(t *testing.T) {
	p := Langaus[float64]{Location: 0, Width: 1, Sigma: 0.5}
	check := func(want string, _ float64, err error) {
		t.Helper()
		if err == nil || errName(err) != want {
			t.Errorf("want %s, got %v", want, err)
		}
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		v, err := LangausPdf(bad, p)
		check("x", v, err)
		v, err = LangausCdf(bad, p)
		check("x", v, err)
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		for _, sd := range []Langaus[float64]{{bad, 1, 0.5}, {0, bad, 0.5}, {0, 1, bad}} {
			sd = Langaus[float64]{Location: pick(sd.Location, 0, p.Location), Width: pick(sd.Width, 1, p.Width), Sigma: sd.Sigma}
			_, u, err := LangausPdfU(0.0, p, sd)
			check("std_dev", u, err)
			_, u, err = LangausCdfU(0.0, p, sd)
			check("std_dev", u, err)
		}
		v, err := LangausPdf(0.0, Langaus[float64]{Width: bad, Sigma: 0.5})
		check("width", v, err)
		v, err = LangausCdf(0.0, Langaus[float64]{Width: 1, Sigma: bad})
		check("sigma", v, err)
	}
	v, err := LangausPdf(0.0, Langaus[float64]{Width: 0, Sigma: 0.5})
	check("width", v, err)
	v, err = LangausMode(Langaus[float64]{Location: math.NaN(), Width: 1, Sigma: 0.5})
	check("location", v, err)
}

// pick keeps v, unless it equals a placeholder, in which case it gives the
// good value. It builds a bad std_dev with one bad field from the table above.
func pick(v, placeholder, good float64) float64 {
	_ = placeholder
	_ = good
	return v
}

func uniform(seed *uint64) float64 {
	*seed = *seed*6364136223846793005 + 1
	return (float64(uint32(*seed>>32)) + 0.5) / 4294967296.0
}

func TestLangausUncertaintyMatchesFixedSeedScatterAndValueBits(t *testing.T) {
	p := Langaus[float64]{Location: 0.3, Width: 1.4, Sigma: 0.8}
	sd := Langaus[float64]{Location: 0.002, Width: 0.001, Sigma: 0.003}
	var zero Langaus[float64]
	for _, x := range []float64{-1.0, 2.0, 20.0} {
		plain := []float64{must(t, LangausPdf(x, p)), must(t, LangausCdf(x, p))}
		var measured, exact [2][2]float64
		measured[0][0], measured[0][1], _ = langausU(t, true, x, p, sd)
		measured[1][0], measured[1][1], _ = langausU(t, false, x, p, sd)
		exact[0][0], exact[0][1], _ = langausU(t, true, x, p, zero)
		exact[1][0], exact[1][1], _ = langausU(t, false, x, p, zero)
		for i := range 2 {
			if math.Float64bits(measured[i][0]) != math.Float64bits(plain[i]) ||
				math.Float64bits(exact[i][0]) != math.Float64bits(plain[i]) || exact[i][1] != 0 {
				t.Errorf("bits %g %d", x, i)
			}
		}
		seed := uint64(97)
		var sum, squares [2]float64
		const n = 600
		for range n {
			noise := func() float64 { return (2.0*uniform(&seed) - 1.0) * math.Sqrt(3.0) }
			draw := Langaus[float64]{
				Location: p.Location + sd.Location*noise(),
				Width:    p.Width + sd.Width*noise(),
				Sigma:    p.Sigma + sd.Sigma*noise(),
			}
			values := []float64{must(t, LangausPdf(x, draw)), must(t, LangausCdf(x, draw))}
			for i := range 2 {
				delta := values[i] - plain[i]
				sum[i] += delta
				squares[i] += delta * delta
			}
		}
		for i := range 2 {
			scatter := math.Sqrt((squares[i] - sum[i]*sum[i]/n) / (n - 1.0))
			if !(math.Abs(scatter/measured[i][1]-1.0) < 0.12) {
				t.Errorf("%g %d: scatter %g, uncertainty %g", x, i, scatter, measured[i][1])
			}
		}
	}
}

func langausU(t *testing.T, density bool, x float64, p, sd Langaus[float64]) (value, unc float64, err error) {
	t.Helper()
	if density {
		value, unc, err = LangausPdfU(x, p, sd)
	} else {
		value, unc, err = LangausCdfU(x, p, sd)
	}
	if err != nil {
		t.Fatal(err)
	}
	return value, unc, err
}

// laplaceTail is an independent contour: t = -i*u, u = y^4/x. The finite
// cutoff is safe because x >= 20 and sigma <= 2; its exponent is below -70.
func laplaceTail(x, sigma float64, n int) (pdf, cdf float64) {
	h := 3.0 / float64(n)
	var survival float64
	for k := 1; k <= n; k++ {
		y := float64(k) * h
		u := math.Pow(y, 4) / x
		jacobian := 4.0 * math.Pow(y, 3) / x
		weight := 4.0
		switch {
		case k == n:
			weight = 1.0
		case k%2 == 0:
			weight = 2.0
		}
		integrand := math.Exp(-u*math.Log(u)-x*u+0.5*math.Pow(sigma*u, 2)) * math.Sin(math.Pi*u) * jacobian
		pdf += weight * integrand
		survival += weight * integrand / u
	}
	factor := h / (3.0 * math.Pi)
	return pdf * factor, 1.0 - survival*factor
}

func TestLangausTailAccuracyThroughOneThousand(t *testing.T) {
	maximum := 0.0
	for _, x := range []float64{20, 50, 100, 300, 1000} {
		for _, sigma := range []float64{0, 0.5, 2} {
			p := Langaus[float64]{Width: 1, Sigma: sigma}
			refPdf, _ := laplaceTail(x, sigma, 8192)
			refinedPdf, refinedCdf := laplaceTail(x, sigma, 16384)
			if !(math.Abs(refPdf/refinedPdf-1.0) < 1e-12) {
				t.Errorf("reference %g %g", x, sigma)
			}
			pdf := must(t, LangausPdf(x, p))
			e := math.Abs(pdf/refinedPdf - 1.0)
			maximum = math.Max(maximum, e)
			if !(e < 1e-10) {
				t.Errorf("%g %g: %g %g %g", x, sigma, pdf, refinedPdf, e)
			}
			if !(math.Abs(must(t, LangausCdf(x, p))-refinedCdf) < 2e-13) {
				t.Errorf("cdf %g %g", x, sigma)
			}
			narrow := Langaus[float32]{Width: 1, Sigma: float32(sigma)}
			got := float64(must(t, LangausPdf(float32(x), narrow)))
			if !(math.Abs(got/refinedPdf-1.0) < 4.0*float64(epsilon[float32]())) {
				t.Errorf("float32 %g %g: %g", x, sigma, got)
			}
		}
	}
	t.Logf("maximum relative density error, standard x=20..1000: %e", maximum)
}

func TestLangausParameterDerivativesMatchSeparatePerturbations(t *testing.T) {
	for _, x := range []float64{-2.0, 0.7, 30.0, 1000.0} {
		p := Langaus[float64]{Location: 0.2, Width: 1.3, Sigma: 0.7}
		for field := range 3 {
			plus, minus := p, p
			var sd Langaus[float64]
			const h = 1e-4
			switch field {
			case 0:
				plus.Location += h
				minus.Location -= h
				sd.Location = 1
			case 1:
				plus.Width += h
				minus.Width -= h
				sd.Width = 1
			default:
				plus.Sigma += h
				minus.Sigma -= h
				sd.Sigma = 1
			}
			_, u1, _ := langausU(t, true, x, p, sd)
			_, u2, _ := langausU(t, false, x, p, sd)
			d1 := (must(t, LangausPdf(x, plus)) - must(t, LangausPdf(x, minus))) / (2.0 * h)
			d2 := (must(t, LangausCdf(x, plus)) - must(t, LangausCdf(x, minus))) / (2.0 * h)
			for i, pair := range [2][2]float64{{d1, u1}, {d2, u2}} {
				if !(math.Abs(math.Abs(pair[0])-pair[1]) < 2e-8*pair[1]+3e-11) {
					t.Errorf("%g %d %d: %g %g", x, field, i, pair[0], pair[1])
				}
			}
		}
	}
	p := Langaus[float32]{Width: 1}
	sd := Langaus[float32]{Sigma: 1}
	pv, pu, err := LangausPdfU(float32(2), p, sd)
	cv, cu, err2 := LangausCdfU(float32(2), p, sd)
	if err != nil || err2 != nil || pu != 0 || cu != 0 ||
		pv != must(t, LangausPdf(float32(2), p)) || cv != must(t, LangausCdf(float32(2), p)) {
		t.Errorf("float32 zero-sigma case: %v %v %v %v", pv, pu, cv, cu)
	}
}

func TestLangausExtremeFiniteInputsReturnFiniteValuesOrOverflow(t *testing.T) {
	for _, x := range []float64{-math.MaxFloat64, -100, 0, math.MaxFloat64} {
		for _, width := range []float64{math.SmallestNonzeroFloat64, 2.2250738585072014e-308, 1, math.MaxFloat64} {
			for _, sigma := range []float64{0, 1, math.MaxFloat64} {
				p := Langaus[float64]{Width: width, Sigma: sigma}
				for _, f := range []func(float64, Langaus[float64]) (float64, error){
					LangausPdf[float64], LangausCdf[float64],
				} {
					v, err := f(x, p)
					var over *OverflowError
					if err == nil && !(isFinite(v) && v >= 0) {
						t.Errorf("%g %g %g: %g", x, width, sigma, v)
					}
					if err != nil && !errors.As(err, &over) {
						t.Errorf("%g %g %g: %v", x, width, sigma, err)
					}
				}
			}
		}
	}
}
