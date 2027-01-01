package hepspectral

import (
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"sort"
	"strings"
	"testing"
)

func waveformReplay[T Float](t *testing.T) {
	rep := replayRows(t, "wiener_deconvolve", scaledLimit[T](t, 256), func(r fixtureRow) ([]T, error) {
		a := make([][]T, 4)
		for i := range a {
			a[i] = list[T](t, r.args[i])
		}
		n := len(a[0])
		out := make([]T, n)
		err := WienerDeconvolve(a[0], a[1], a[2], a[3], out, make([]T, 6*n))
		return out, err
	})
	rep.check(t)
}

func TestWaveformFixtures(t *testing.T) {
	waveformReplay[float64](t)
	waveformReplay[float32](t)
}

func ones(n int) []float64 {
	o := make([]float64, n)
	for i := range o {
		o[i] = 1
	}
	return o
}

func TestWaveformIdentityResponseAtOtherSizes(t *testing.T) {
	for _, n := range []int{1, 2, 4, 6, 11, 16, 19, 32} {
		data := make([]float64, n)
		for i := range data {
			data[i] = math.Sin(float64(i))
		}
		resp := make([]float64, n)
		resp[0] = 1
		zero := make([]float64, n)
		out := make([]float64, n)
		if err := WienerDeconvolve(data, resp, zero, ones(n), out, make([]float64, 6*n)); err != nil {
			t.Fatal(err)
		}
		for i := range out {
			if math.Abs(out[i]-data[i]) > 1e-12 {
				t.Errorf("n=%d i=%d: %g %g", n, i, out[i], data[i])
			}
		}
	}
}

func TestWaveformUncertaintiesAreExactAndValuesKeepBits(t *testing.T) {
	out := make([]float64, 2)
	sd := make([]float64, 2)
	err := WienerDeconvolveU([]float64{2, 4}, []float64{1, 0}, ones(2), ones(2), []float64{0.2}, out, sd, make([]float64, 12))
	if err != nil || out[0] != 1 || out[1] != 2 || math.Abs(sd[0]-0.1) > 1e-14 {
		t.Errorf("%v %v %v", out, sd, err)
	}
	for _, n := range []int{8, 7} {
		data, resp := smearSeries(n, 9), smearSeries(n, 10)
		s := smearSeries(n, 11)
		plain, o, o2 := make([]float64, n), make([]float64, n), make([]float64, n)
		sc := make([]float64, 6*n)
		if err := WienerDeconvolve(data, resp, ones(n), ones(n), plain, sc); err != nil {
			t.Fatal(err)
		}
		if err := WienerDeconvolveU(data, resp, ones(n), ones(n), s, o, o2, sc); err != nil {
			t.Fatal(err)
		}
		for i := range o {
			if o[i] != plain[i] || !(o2[i] > 0) {
				t.Errorf("n=%d i=%d", n, i)
			}
		}
	}
}

func TestWaveformErrorsNameArguments(t *testing.T) {
	d, r, p := []float64{1, 2}, []float64{1, 0}, ones(2)
	out, sc := make([]float64, 2), make([]float64, 12)
	call := func(d, r, nz, sg []float64) error { return WienerDeconvolve(d, r, nz, sg, out, sc) }
	wantKind(t, call(nil, r, p, p), "length:data")
	wantKind(t, call([]float64{math.NaN(), 1}, r, p, p), "invalid_input:data")
	wantKind(t, call(d, r[:1], p, p), "length:response")
	wantKind(t, call(d, []float64{math.Inf(1), 0}, p, p), "invalid_input:response")
	wantKind(t, call(d, r, p[:1], p), "length:noise_power")
	wantKind(t, call(d, r, []float64{-1, 1}, p), "invalid_input:noise_power")
	wantKind(t, call(d, r, p, []float64{0, 1}), "invalid_input:signal_power")
	wantKind(t, call(d, []float64{0, 0}, []float64{0, 0}, p), "invalid_input:response")
}

func TestWaveformStdDevErrors(t *testing.T) {
	d, r, p := []float64{1, 2}, []float64{1, 0}, ones(2)
	out, sd, sc := make([]float64, 2), make([]float64, 2), make([]float64, 12)
	wantKind(t, WienerDeconvolveU(d, r, p, p, []float64{1, 2, 3}, out, sd, sc), "length:std_dev")
	wantKind(t, WienerDeconvolveU(d, r, p, p, []float64{-1}, out, sd, sc), "invalid_input:std_dev")
	wantKind(t, WienerDeconvolveU(d, r, p, p, []float64{math.Inf(1)}, out, sd, sc), "invalid_input:std_dev")
}

func TestWaveformBufferErrors(t *testing.T) {
	d, r, p := []float64{1, 2}, []float64{1, 0}, ones(2)
	out, sd, sc := make([]float64, 2), make([]float64, 2), make([]float64, 12)
	wantKind(t, WienerDeconvolve(d, r, p, p, out[:1], sc), "length:out")
	wantKind(t, WienerDeconvolve(d, r, p, p, out, sc[:11]), "length:scratch")
	wantKind(t, WienerDeconvolveU(d, r, p, p, []float64{1}, out, sd[:1], sc), "length:out_std_dev")
	out[0], out[1] = 5, 6
	_ = WienerDeconvolve(d, []float64{0, 0}, []float64{0, 0}, p, out, sc)
	if out[0] != 5 || out[1] != 6 {
		t.Error("out changes on error")
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	src, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	generated := map[string]bool{}
	generatedFS := os.DirFS("../src/generated")
	// Generated forms follow their plain function in each language port.
	err = fs.WalkDir(generatedFS, ".", func(path string, entry fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		if entry.IsDir() || !strings.HasSuffix(path, ".rs") {
			return nil
		}
		text, readErr := fs.ReadFile(generatedFS, path)
		if readErr != nil {
			return readErr
		}
		for _, match := range regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`).FindAllStringSubmatch(string(text), -1) {
			generated[match[1]] = true
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	skip := map[string]bool{"BatchError": true, "Error": true, "ExactNumber": true, "Fraction": true, "Float": true, "InversionLimits": true, "Inverted": true, "Langaus": true, "PulseEstimate": true}
	// The event shapes have no Go port yet; a later task adds them.
	for _, n := range []string{"LinearTensor", "MAX_RING_POINTS", "MAX_THRUST_PARTICLES", "RingMetric", "Sphericity", "Thrust", "event_isotropy", "event_isotropy_work_len", "linear_tensor", "linear_tensor_u", "sphericity", "sphericity_u", "thrust", "thrust_u"} {
		skip[n] = true
	}
	use := regexp.MustCompile(`(?s)pub use [a-z_]+::(\{[^}]*\}|[A-Za-z_]+);`)
	names := map[string]bool{}
	for _, m := range use.FindAllStringSubmatch(string(src), -1) {
		for _, n := range strings.Split(strings.Trim(m[1], "{}"), ",") {
			if n = strings.TrimSpace(n); n != "" && !skip[n] && !generated[n] {
				names[n] = true
			}
		}
	}
	ports := map[string]any{
		"langaus_pdf": LangausPdf[float64], "langaus_cdf": LangausCdf[float64],
		"langaus_pdf_u": LangausPdfU[float64], "langaus_cdf_u": LangausCdfU[float64],
		"langaus_mode": LangausMode[float64], "fox_wolfram": FoxWolfram[float64],
		"fox_wolfram_u": FoxWolframU[float64], "jet_image_filter": JetImageFilter[float64],
		"jet_image_filter_u": JetImageFilterU[float64], "density_at": DensityAt[float64],
		"distribution_at": DistributionAt[float64], "compound_poisson": CompoundPoisson[float64],
		"compound_poisson_panjer":      CompoundPoissonPanjer[float64],
		"compound_poisson_scratch_len": CompoundPoissonScratchLen, "compound_poisson_u": CompoundPoissonU[float64],
		"smear": Smear[float64], "smear_kernel": SmearKernel[float64],
		"smear_kernel_scratch_len": SmearKernelScratchLen, "smear_kernel_u": SmearKernelU[float64],
		"smear_scratch_len": SmearScratchLen[float64], "smear_u": SmearU[float64],
		"apply_filter": ApplyFilter[float64], "apply_filter_u": ApplyFilterU[float64],
		"optimal_filter": OptimalFilter[float64], "wiener_deconvolve": WienerDeconvolve[float64],
		"wiener_deconvolve_u": WienerDeconvolveU[float64], "transverse_momentum": TransverseMomentum[float64],
		"beam_tune": BeamTune[float64], "beam_tune_u": BeamTuneU[float64],
	}
	checkBatchDeferrals(t, names)
	checkUncertaintyDeferrals(t, names, ports)
	want, got := make([]string, 0, len(names)), make([]string, 0, len(ports))
	for n := range names {
		want = append(want, n)
	}
	for n, f := range ports {
		got = append(got, n)
		if reflect.TypeOf(f).Kind() != reflect.Func {
			t.Errorf("%s is not a function", n)
		}
	}
	sort.Strings(want)
	sort.Strings(got)
	if len(got) != 29 || !reflect.DeepEqual(want, got) {
		t.Errorf("Rust functions %v\nGo ports %v", want, got)
	}
}

// checkBatchDeferrals permits only the two batch calls with a documented reason.
func checkBatchDeferrals(t *testing.T, names map[string]bool) {
	t.Helper()
	page, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	for name, method := range map[string]string{
		"langaus_pdf_batch": "LangausPdfBatch",
		"langaus_cdf_batch": "LangausCdfBatch",
	} {
		row := "| `" + method + "` (`" + name + "`) | The other languages get the batch calls with a later task. |"
		if !strings.Contains(string(page), row) {
			t.Errorf("%s: no batch deferral reason in go/README.md", name)
			continue
		}
		delete(names, name)
	}
}

// checkUncertaintyDeferrals permits only documented uncertainty forms with a plain Go port.
func checkUncertaintyDeferrals(t *testing.T, names map[string]bool, ports map[string]any) {
	t.Helper()
	page, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	_, section, found := strings.Cut(string(page), "## Forms with uncertainty that are not in this language yet\n")
	if !found {
		t.Fatal("uncertainty deferral table is absent")
	}
	section, _, _ = strings.Cut(section, "\n## ")
	deferred := map[string]bool{}
	for _, match := range regexp.MustCompile("(?m)^\\| `([a-z_0-9]+)` \\| ([^|]+) \\|$").FindAllStringSubmatch(section, -1) {
		name := match[1]
		plain := strings.TrimSuffix(strings.TrimSuffix(name, "_u"), "_propagate")
		if plain == name || ports[plain] == nil || ports[name] != nil || !names[name] || deferred[name] || strings.TrimSpace(match[2]) == "" {
			t.Fatalf("invalid uncertainty deferral: %s", name)
		}
		deferred[name] = true
	}
	for name := range deferred {
		delete(names, name)
	}
}
