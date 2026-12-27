package hepspectral

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// shapeRows reads the rows of one function of tests/fixtures/event_shapes.tsv.
func shapeRows(t *testing.T, function string) [][]string {
	t.Helper()
	data, err := os.ReadFile("../tests/fixtures/event_shapes.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var out [][]string
	for i, line := range strings.Split(string(data), "\n") {
		c := strings.Split(line, "\t")
		if i >= 2 && len(c) >= 4 && c[0] == function {
			out = append(out, c)
		}
	}
	if len(out) < 2 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return out
}

func shapeVectors[T Float](t *testing.T, text string) [][3]T {
	t.Helper()
	v := list[T](t, text)
	out := make([][3]T, 0, len(v)/3)
	for i := 0; i+2 < len(v); i += 3 {
		out = append(out, [3]T{v[i], v[i+1], v[i+2]})
	}
	return out
}

// shapeError checks each rejection in an error row before value comparisons.
func shapeError(t *testing.T, kind string, failures ...error) bool {
	t.Helper()
	if kind == "" {
		return false
	}
	for _, err := range failures {
		if errorKind(err) != kind {
			t.Fatalf("shape error row: got %v, want %s", err, kind)
		}
	}
	return true
}

func shapeReplay[T Float](t *testing.T) {
	near := func(got T, want, scale float64) {
		t.Helper()
		if d := math.Abs(float64(got) - want); !(d <= scale*256*float64(epsilon[T]())) {
			t.Errorf("got %g, want %g", got, want)
		}
	}
	for _, r := range shapeRows(t, "thrust") {
		v := list[float64](t, r[3])
		s, err := ComputeThrust(shapeVectors[T](t, r[1]))
		if shapeError(t, r[2], err) {
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		near(s.Thrust, v[0], 1)
		near(s.Major, v[1], 1)
		near(s.Minor, v[2], 1)
	}
	for _, r := range shapeRows(t, "tensors") {
		v := list[float64](t, r[3])
		m := shapeVectors[T](t, r[1])
		s, err1 := ComputeSphericity(m)
		l, err2 := ComputeLinearTensor(m)
		if shapeError(t, r[2], err1, err2) {
			continue
		}
		if err1 != nil || err2 != nil {
			t.Fatal(err1, err2)
		}
		near(s.Sphericity, v[0], 1)
		near(s.Aplanarity, v[1], 1)
		near(l.C, v[2], 1)
		near(l.D, v[3], 1)
		for k := 0; k < 3; k++ {
			near(s.Eigenvalues[k], v[4+k], 1)
			near(l.Eigenvalues[k], v[7+k], 1)
		}
	}
	for _, r := range shapeRows(t, "event_isotropy") {
		args := strings.Split(r[1], ";")
		m := shapeVectors[T](t, args[0])
		ring, _ := strconv.Atoi(args[1])
		d, err := EventIsotropy(m, ring, RingMetricArc, make([]T, EventIsotropyWorkLen(len(m))))
		if shapeError(t, r[2], err) {
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		near(d, list[float64](t, r[3])[0], 4)
	}
}

func TestEventShapesReplayTheFixtures(t *testing.T) {
	shapeReplay[float64](t)
	shapeReplay[float32](t)
}

func TestEventShapesInputRules(t *testing.T) {
	var length *LengthError
	var invalid *InvalidInputError
	if _, err := ComputeThrust[float64](nil); !errors.As(err, &length) || length.Name != "momenta" {
		t.Errorf("empty: %v", err)
	}
	if _, err := ComputeSphericity([][3]float64{{}}); !errors.As(err, &invalid) {
		t.Errorf("zero: %v", err)
	}
	many := make([][3]float64, 25)
	for i := range many {
		many[i] = [3]float64{1, float64(i), 2}
	}
	if _, err := ComputeThrust(many); !errors.As(err, &invalid) || invalid.Name != "momenta" {
		t.Errorf("25 particles: %v", err)
	}
	m := [][3]float64{{1, 2, 3}, {-2, 1, 0.5}}
	if _, err := EventIsotropy(m, 0, RingMetricArc, make([]float64, 4)); !errors.As(err, &invalid) || invalid.Name != "ring_points" {
		t.Errorf("ring 0: %v", err)
	}
	if _, err := EventIsotropy(m, 4, RingMetricArc, make([]float64, 3)); !errors.As(err, &length) || length.Name != "work" {
		t.Errorf("short work: %v", err)
	}
	if _, _, err := ComputeThrustU(m, m[:1]); !errors.As(err, &length) || length.Name != "std_dev" {
		t.Errorf("std_dev length: %v", err)
	}
}

func TestEventShapesTwoOppositeParticles(t *testing.T) {
	m := [][3]float64{{0, 0, 45}, {0, 0, -45}}
	s, err := ComputeThrust(m)
	if err != nil || s.Thrust != 1 || s.Major != 0 || s.Minor != 0 {
		t.Errorf("thrust %+v %v", s, err)
	}
	sp, _ := ComputeSphericity(m)
	if sp.Sphericity != 0 {
		t.Errorf("sphericity %v", sp)
	}
	dev := [][3]float64{{1, 1, 1}, {1, 1, 1}}
	if _, u, err := ComputeThrustU(m, dev); err != nil || math.IsNaN(u) {
		t.Errorf("thrust_u %v %v", u, err)
	}
	if _, u, err := ComputeSphericityU(m, dev); err != nil || math.IsNaN(u[0]) {
		t.Errorf("sphericity_u %v %v", u, err)
	}
	if _, u, err := ComputeLinearTensorU(m, dev); err != nil || math.IsNaN(u[0]) {
		t.Errorf("linear_tensor_u %v %v", u, err)
	}
}

func TestEventIsotropyWorkLenSaturates(t *testing.T) {
	maxInt := int(^uint(0) >> 1)
	for _, tc := range []struct{ particles, want int }{
		{0, 0},
		{1, 2},
		{maxInt / 2, maxInt - 1},
		{maxInt/2 + 1, maxInt},
		{maxInt, maxInt},
	} {
		if got := EventIsotropyWorkLen(tc.particles); got != tc.want {
			t.Errorf("EventIsotropyWorkLen(%d) = %d, want %d", tc.particles, got, tc.want)
		}
	}
}
