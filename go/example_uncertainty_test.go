package hepspectral_test

import (
	"fmt"

	hep "ricemath.com/hep-spectral"
)

// The example of docs/guide/numbers-with-an-uncertainty.md.
func Example_uncertainty() {
	density := []float64{1, 1, 1, 1, 1, 1, 1, 1}
	stdDev := []float64{0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5}
	scratch := make([]float64, 0)
	n, _ := hep.SmearScratchLen(8, 1.0, 1.0)
	scratch = make([]float64, n)

	plain := make([]float64, 8)
	_ = hep.Smear(density, 1.0, 1.0, plain, scratch)
	fmt.Printf("plain     %.4f\n", plain[4])

	value := make([]float64, 8)
	spread := make([]float64, 8)
	_ = hep.SmearU(density, stdDev, 1.0, 1.0, value, spread, scratch)
	fmt.Printf("uncertain %.4f +- %.4f\n", value[4], spread[4])

	_ = hep.SmearU(density, []float64{0}, 1.0, 1.0, value, spread, scratch)
	fmt.Printf("exact     %.4f +- %.4f\n", value[4], spread[4])
	// Output:
	// plain     0.9999
	// uncertain 0.9999 +- 0.2656
	// exact     0.9999 +- 0.0000
}
