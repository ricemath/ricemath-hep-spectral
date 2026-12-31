// Package hepspectral calculates detector and spectral functions for high
// energy physics. It smears a curve with the resolution of a detector, gives
// the Landau energy-loss density with Gaussian blur, counts pileup as a
// compound Poisson sum, reads pulse amplitude and time with optimal filters,
// removes a detector response with a Wiener filter, finds a beam tune, and
// computes Fox-Wolfram moments and jet image filters. Most functions also give
// the uncertainty of the result.
//
// It is a pure Go port of the Rust crate ricemath-hep-spectral of this
// repository. It uses the Go standard library only. The units are the units of
// src/lib.rs. Each error is a returned value, not a panic.
//
// Example: the density of a Langaus (Landau convolved with Gaussian) curve at
// x = -3:
//
//	parameters := hepspectral.Langaus[float64]{Location: 0, Width: 1, Sigma: 0}
//	density, err := hepspectral.LangausPdf(-3.0, parameters)
//	if err != nil {
//		fmt.Println("error:", err)
//		return
//	}
//	fmt.Printf("density at -3: %.10g\n", density)
//
// The functions are listed in the function guide, docs/pages/functions.md, and
// the Go guide is docs/go.md. Import the package with
// import hepspectral "ricemath.com/hep-spectral".
package hepspectral
