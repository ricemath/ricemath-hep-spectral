package hepspectral

import (
	"errors"
	"math"
	"testing"
)

func foxReplay[T Float](t *testing.T) {
	t.Helper()
	limit := func(fixtureRow) float64 { return 64 * float64(epsilon[T]()) }
	rep := replayList(t, "fox_wolfram", limit, func(items []T) ([]T, error) {
		momenta := make([][3]T, 0, len(items)/3)
		for i := 0; i+2 < len(items); i += 3 {
			momenta = append(momenta, [3]T{items[i], items[i+1], items[i+2]})
		}
		out := make([]T, 7)
		err := FoxWolfram(momenta, out)
		return out, err
	})
	rep.check(t)
}

func TestFoxWolframReplaysTheFixtures(t *testing.T) {
	foxReplay[float64](t)
	foxReplay[float32](t)
}

func TestFoxWolframInputRules(t *testing.T) {
	out := []float64{7, 7}
	same := func() bool { return out[0] == 7 && out[1] == 7 }
	var length *LengthError
	var invalid *InvalidInputError
	if err := FoxWolfram[float64](nil, out); !errors.As(err, &length) || length.Name != "momenta" || !errors.Is(err, ErrLength) {
		t.Errorf("empty momenta: %v", err)
	}
	if err := FoxWolfram([][3]float64{{}}, out); !errors.As(err, &invalid) || invalid.Name != "momenta" {
		t.Errorf("zero momenta: %v", err)
	}
	if err := FoxWolfram([][3]float64{{math.NaN(), 0, 0}}, out); !errors.As(err, &invalid) {
		t.Errorf("NaN momentum: %v", err)
	}
	if !same() {
		t.Errorf("out must be unchanged: %v", out)
	}
	if err := FoxWolfram([][3]float64{{1, 1, 1}}, nil); !errors.As(err, &length) || length.Name != "out" {
		t.Errorf("empty out: %v", err)
	}
	if err := FoxWolfram([][3]float64{{1, 1, 1}}, make([]float64, 65536)); !errors.As(err, &length) || length.Found != 65536 {
		t.Errorf("long out: %v", err)
	}
	h := make([]float64, 3)
	if err := FoxWolfram([][3]float64{{0, 0, 45}, {0, 0, -45}}, h); err != nil || h[0] != 1 || h[1] != 0 || h[2] != 1 {
		t.Errorf("back to back: %v %v", h, err)
	}
}
