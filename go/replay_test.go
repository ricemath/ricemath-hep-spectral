package hepspectral

// The replay helper: the Go port of tests/common/mod.rs and of the replay
// functions of the Rust tests. Later rows add one replay call per function.

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-hep-spectral/go/internal/fixture"
)

const valuesPath = "../tests/fixtures/values.tsv"

// fixtureRow is one row of tests/fixtures/values.tsv.
type fixtureRow struct {
	// args are the arguments, split at ';'.
	args []string
	// errKind is empty, or the kind of the error.
	errKind string
	// value is the expected value.
	value string
	// scale is the size for an error limit, or empty.
	scale string
}

// rows gives the rows of one function. It fails the test when the function
// has no row, or a row is not whole: it has no argument, has both an error and
// a value, or has a ';' in the scale.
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
	for _, r := range found {
		whole := len(r.args) > 0 && (r.errKind == "" || r.value == "")
		if !whole || strings.Contains(r.scale, ";") {
			t.Fatalf("the row of %s is not whole: %+v", function, r)
		}
	}
	return found
}

// list gives the items of a list with commas. An empty item is skipped.
func list[T Float](t testing.TB, text string) []T {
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
		out = append(out, fromF64[T](v))
	}
	return out
}

// errorKind gives "invalid_input:name", "length:name" or "overflow" for an
// error of this package.
func errorKind(err error) string {
	var inv *InvalidInputError
	var length *LengthError
	var over *OverflowError
	switch {
	case errors.As(err, &inv):
		return "invalid_input:" + inv.Name
	case errors.As(err, &length):
		return "length:" + length.Name
	case errors.As(err, &over):
		return "overflow"
	}
	return "other"
}

// replayReport is the result of one replay.
type replayReport struct {
	Function  string
	Rows      int
	ErrorRows int
	Worst     float64
	Failed    []string
}

// message is empty when no row failed. Otherwise it starts with "failed rows".
func (r replayReport) message() string {
	if len(r.Failed) == 0 {
		return ""
	}
	return fmt.Sprintf("failed rows of %s (%d of %d): %s", r.Function, len(r.Failed), r.Rows,
		strings.Join(r.Failed, "; "))
}

// check logs the report and reports all failures in one t.Errorf.
func (r replayReport) check(t *testing.T) {
	t.Helper()
	t.Logf("replay %s: rows %d, error rows %d, worst error %g", r.Function, r.Rows, r.ErrorRows, r.Worst)
	if len(r.Failed) > 0 {
		t.Errorf("failed rows of %s (%d of %d): %s", r.Function, len(r.Failed), r.Rows,
			strings.Join(r.Failed, "; "))
	}
}

// replayRows runs call on each row of a function. A row with an error kind
// must give that error kind (as errorKind, or its part before ':'). Any other
// row must give a value list that is within limit(row) of the expected list.
func replayRows[T Float](t testing.TB, function string, limit func(fixtureRow) float64,
	call func(fixtureRow) ([]T, error),
) replayReport {
	t.Helper()
	rep := replayReport{Function: function}
	for i, r := range rows(t, function) {
		rep.Rows++
		got, err := call(r)
		tag := fmt.Sprintf("row %d %v", i, r.args)
		if r.errKind != "" {
			rep.ErrorRows++
			kind := errorKind(err)
			if err == nil || (kind != r.errKind && !strings.HasPrefix(kind, r.errKind+":")) {
				rep.Failed = append(rep.Failed, fmt.Sprintf("%s: error %q, got %v", tag, r.errKind, err))
			}
			continue
		}
		if err != nil {
			rep.Failed = append(rep.Failed, fmt.Sprintf("%s: %v", tag, err))
			continue
		}
		want := list[float64](t, r.value)
		if len(got) != len(want) {
			rep.Failed = append(rep.Failed, fmt.Sprintf("%s: %d values, expected %d", tag, len(got), len(want)))
			continue
		}
		lim := limit(r)
		for k := range want {
			diff := math.Abs(float64(got[k]) - want[k])
			if !(diff <= lim) {
				rep.Failed = append(rep.Failed, fmt.Sprintf("%s: value %d is %g, expected %g", tag, k, got[k], want[k]))
			} else if diff > rep.Worst {
				rep.Worst = diff
			}
		}
	}
	return rep
}

// scaledLimit gives factor * epsilon * scale, the limit of the Rust replays.
func scaledLimit[T Float](t testing.TB, factor float64) func(fixtureRow) float64 {
	return func(r fixtureRow) float64 {
		scale, err := strconv.ParseFloat(r.scale, 64)
		if err != nil {
			t.Fatalf("scale %q: %v", r.scale, err)
		}
		return factor * float64(epsilon[T]()) * scale
	}
}

// replayScalars replays a function whose arguments are numbers.
func replayScalars[T Float](t testing.TB, function string, factor float64,
	f func(args []T) ([]T, error),
) replayReport {
	t.Helper()
	return replayRows(t, function, scaledLimit[T](t, factor), func(r fixtureRow) ([]T, error) {
		args := make([]T, len(r.args))
		for i, a := range r.args {
			v, err := strconv.ParseFloat(a, 64)
			if err != nil {
				t.Fatalf("argument %q: %v", a, err)
			}
			args[i] = fromF64[T](v)
		}
		return f(args)
	})
}

// replayList replays a function whose first argument is a list of numbers.
func replayList[T Float](t testing.TB, function string, limit func(fixtureRow) float64,
	f func(items []T) ([]T, error),
) replayReport {
	t.Helper()
	return replayRows(t, function, limit, func(r fixtureRow) ([]T, error) {
		return f(list[T](t, r.args[0]))
	})
}

func TestReplayRowsRules(t *testing.T) {
	if got := list[float64](t, "1.5,,2"); len(got) != 2 || got[1] != 2 {
		t.Errorf("list skips empty items: %v", got)
	}
	if got := rows(t, "fox_wolfram"); len(got) != 6 {
		t.Errorf("fox_wolfram has 6 rows, got %d", len(got))
	}
	table, err := fixture.Read(valuesPath)
	if err != nil || table.Col("scale") != 4 {
		t.Errorf("columns: %v %v", table, err)
	}
}

func TestReplayFailsOnAWrongValue(t *testing.T) {
	wrong := replayScalars(t, "langaus", 256, func(a []float64) ([]float64, error) {
		p := Langaus[float64]{Width: 1, Sigma: a[1]}
		pdf, err := LangausPdf(a[0], p)
		if err != nil {
			return nil, err
		}
		cdf, err := LangausCdf(a[0], p)
		return []float64{pdf * (1 + 1e-6), cdf}, err
	})
	if !strings.HasPrefix(wrong.message(), "failed rows") || len(wrong.Failed) == 0 {
		t.Errorf("a value off by 1e-6 must fail: %q", wrong.message())
	}
	right := replayScalars(t, "langaus", 256, func(a []float64) ([]float64, error) {
		return langausBoth(a[0], Langaus[float64]{Width: 1, Sigma: a[1]})
	})
	if right.message() != "" {
		t.Errorf("exact values must pass: %q", right.message())
	}
}

func TestReplayErrorRowsCompareTheKind(t *testing.T) {
	kinds := map[string]error{
		"invalid_input:x": &InvalidInputError{Name: "x"},
		"length:out":      &LengthError{Name: "out"},
		"overflow":        &OverflowError{},
		"other":           errors.New("other"),
	}
	for want, err := range kinds {
		if got := errorKind(err); got != want {
			t.Errorf("errorKind %v = %q, want %q", err, got, want)
		}
	}
}

func TestFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() {
		t.Error("is32")
	}
	if epsilon[float32]() != float32(math.Ldexp(1, -23)) || epsilon[float64]() != math.Ldexp(1, -52) {
		t.Error("epsilon")
	}
	if round(2.5) != 3 || round(-2.5) != -3 || sqrt(float32(4)) != 2 || ln(float64(1)) != 0 ||
		exp(float64(0)) != 1 || cos(float64(0)) != 1 || atan2(float64(0), 1) != 0 || hypot(3.0, 4.0) != 5 {
		t.Error("wrappers")
	}
	if s, c := sinCos(float64(0)); s != 0 || c != 1 {
		t.Error("sinCos")
	}
	if isFinite(math.Inf(1)) || isFinite(math.NaN()) || !isFinite(1.0) || fromF64[float32](0.1) != float32(0.1) {
		t.Error("isFinite or fromF64")
	}
}
