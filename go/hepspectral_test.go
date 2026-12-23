package hepspectral

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-hep-spectral/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if m == nil {
		t.Fatal("no version line")
	}
	if string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m[1])
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err  error
		self error
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "must be positive"}, ErrInvalidInput, "n: must be positive"},
		{&LengthError{Name: "out", Expected: 4, Found: 3}, ErrLength, "out: length 3, expected 4"},
		{&OverflowError{Function: "f"}, ErrOverflow, "f: the value does not fit"},
		{&WriteError{}, ErrWrite, "the writer reported an error"},
	}
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	for _, c := range cases {
		wrapped := fmt.Errorf("wrap: %w", c.err)
		for _, s := range sentinels {
			if got, want := errors.Is(wrapped, s), errors.Is(s, c.self); got != want {
				t.Errorf("%v Is %v = %v", c.err, s, got)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
	var ie *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", cases[0].err), &ie) || ie.Name != "n" || ie.Reason != "must be positive" {
		t.Error("As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", cases[1].err), &le) || le.Expected != 4 || le.Found != 3 {
		t.Error("As LengthError")
	}
	var oe *OverflowError
	if !errors.As(fmt.Errorf("w: %w", cases[2].err), &oe) || oe.Function != "f" {
		t.Error("As OverflowError")
	}
	var we *WriteError
	if !errors.As(fmt.Errorf("w: %w", cases[3].err), &we) {
		t.Error("As WriteError")
	}
}

func TestFixtureReader(t *testing.T) {
	tb, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(tb.Rows) != 78 {
		t.Fatalf("rows %d, want 78", len(tb.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tb.Columns) != fmt.Sprint(want) {
		t.Fatalf("columns %v", tb.Columns)
	}
	if tb.Col("value") != 3 || tb.Col("nope") != -1 {
		t.Error("Col")
	}
	bad := filepath.Join(t.TempDir(), "bad.tsv")
	if err := os.WriteFile(bad, []byte("# c\na\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(bad); err == nil {
		t.Error("missing field accepted")
	}
	ok := filepath.Join(t.TempDir(), "ok.tsv")
	if err := os.WriteFile(ok, []byte("# c\nx\ty\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tb2, err := fixture.Read(ok)
	if err != nil || fmt.Sprint(tb2.Columns) != "[x y]" {
		t.Errorf("columns %v %v", tb2, err)
	}
}

func TestFixtureFloats(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Error("dash")
	}
	for _, s := range []string{"nan", "inf", "-inf", "1.5"} {
		if _, ok, err := fixture.Float(s); !ok || err != nil {
			t.Errorf("%s", s)
		}
	}
	if v, err := fixture.Floats("1,2.5", ","); err != nil || len(v) != 2 || v[1] != 2.5 {
		t.Error("list")
	}
	if v, err := fixture.Floats("-", ","); err != nil || len(v) != 0 {
		t.Error("none")
	}
}
