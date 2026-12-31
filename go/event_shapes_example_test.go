package hepspectral_test

import (
	"fmt"

	hepspectral "ricemath.com/hep-spectral"
)

func ExampleComputeThrust() {
	momenta := [][3]float64{{0, 0, 45}, {0, 0, -45}, {1, 2, 3}}
	t, err := hepspectral.ComputeThrust(momenta)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("thrust %.4f major %.4f minor %.4f\n", t.Thrust, t.Major, t.Minor)
	// Output: thrust 0.9924 major 0.0462 minor 0.0000
}
