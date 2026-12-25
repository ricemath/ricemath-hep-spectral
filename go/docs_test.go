package hepspectral

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

// dedent removes the common tab indentation of the lines.
func dedent(lines []string) string {
	out := make([]string, len(lines))
	for i, l := range lines {
		out[i] = strings.TrimPrefix(l, "\t")
	}
	return strings.Join(out, "\n")
}

// scanExample returns the marked code parts and the Output lines of the source.
func scanExample(src string) (marked, wantOut []string) {
	inMark, inOut := false, false
	cur := make([]string, 0, 16)
	for _, l := range strings.Split(src, "\n") {
		s := strings.TrimSpace(l)
		switch {
		case s == "// docs:start":
			inMark, cur = true, cur[:0]
		case s == "// docs:end":
			inMark = false
			marked = append(marked, dedent(cur))
		case inMark:
			cur = append(cur, l)
		}
		if strings.HasPrefix(l, "func ") {
			inOut = false
		}
		if s == "// Output:" {
			inOut = true
			continue
		}
		if inOut && strings.HasPrefix(s, "//") {
			wantOut = append(wantOut, strings.TrimPrefix(strings.TrimPrefix(s, "//"), " "))
		}
	}
	return marked, wantOut
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	src, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	blocks := regexp.MustCompile("(?s)```go\n(.*?)```").FindAllStringSubmatch(string(doc), -1)
	var goText strings.Builder
	for _, b := range blocks {
		goText.WriteString(b[1])
	}
	marked, wantOut := scanExample(string(src))
	if len(marked) != 2 {
		t.Fatalf("marked parts: %d, want 2", len(marked))
	}
	for _, m := range marked {
		if !strings.Contains(goText.String(), m) {
			t.Errorf("docs/go.md has no go block holding:\n%s", m)
		}
	}
	// Only the marked examples (ExampleLangausPdf, Example_errors) are in the doc.
	var outLines []string
	for _, l := range wantOut {
		if strings.HasPrefix(l, "scratch length") {
			continue
		}
		outLines = append(outLines, l)
	}
	const marker = "<!-- expected output of go/example_test.go -->"
	_, rest, ok := strings.Cut(string(doc), marker)
	if !ok {
		t.Fatal("marker line missing in docs/go.md")
	}
	m := regexp.MustCompile("(?s)```text\n(.*?)```").FindStringSubmatch(rest)
	if m == nil {
		t.Fatal("no text block after the marker")
	}
	got := strings.Split(strings.TrimRight(m[1], "\n"), "\n")
	for i, w := range outLines {
		if i >= len(got) || got[i] != w {
			g := "(missing)"
			if i < len(got) {
				g = got[i]
			}
			t.Errorf("output line %d: doc has %q, example has %q", i+1, g, w)
		}
	}
	if len(got) != len(outLines) {
		t.Errorf("doc output has %d lines, example has %d", len(got), len(outLines))
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	names := []string{
		"LangausPdf", "LangausCdf", "LangausPdfU", "LangausCdfU", "LangausMode",
		"FoxWolfram", "FoxWolframU", "JetImageFilter", "JetImageFilterU", "DensityAt", "DistributionAt",
		"CompoundPoisson", "CompoundPoissonPanjer", "CompoundPoissonScratchLen", "CompoundPoissonU",
		"Smear", "SmearKernel", "SmearKernelScratchLen", "SmearKernelU", "SmearScratchLen", "SmearU",
		"ApplyFilter", "ApplyFilterU", "OptimalFilter", "WienerDeconvolve", "WienerDeconvolveU",
		"TransverseMomentum", "BeamTune", "BeamTuneU",
		"ComputeThrust", "ComputeThrustU", "ComputeSphericity", "ComputeSphericityU", "ComputeLinearTensor", "ComputeLinearTensorU", "EventIsotropyWorkLen", "EventIsotropy",
	}
	if len(names) != 37 {
		t.Fatalf("%d names, want 37", len(names))
	}
	for _, n := range names {
		if !strings.Contains(string(doc), "### `"+n+"`") {
			t.Errorf("docs/go.md has no section for %s", n)
		}
	}
}
