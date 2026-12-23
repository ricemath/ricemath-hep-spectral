// Package hepspectralcgo is an optional cgo package over the C library of the
// capi directory of this repository. It gives the results of the Rust crate
// ricemath-hep-spectral itself to a Go program. The pure Go package
// hepspectral (the parent directory) is the default: it needs no C compiler
// and no library, and it builds for every target. Choose this package only
// when you need the exact Rust results.
//
// The package needs cgo, a C compiler, and the static library. Build the
// library first, from the root of the repository:
//
//	cargo build --release -p ricemath-hep-spectral-capi
//
// With CGO_ENABLED=0 only this comment is built: the package then has no
// function.
//
// The package covers all 29 functions that the C header declares. Each
// function has the name and the arguments of the function of package
// hepspectral for float64. The name with the suffix F32 is the float32 form,
// as in the functions of the header with the suffix _f32. The types of package
// hepspectral are used for the Langaus parameters, the Inverted result, the
// InversionLimits and the errors. A status of the C library gives an error of
// package hepspectral with the name and the reason of the error record. A
// length error has no expected and found counts, as the C library does not
// give them.
//
// A callback (DensityAt, DistributionAt, TransverseMomentum) is a Go function.
// When it panics, the Rust code is stopped with a NaN value and the call
// panics again with the same value after the C call returns.
//
// Every public function of the crate has a C function, so no Rust function
// stays in the pure Go package only. The Float trait and the error types of
// the crate have no C export.
package hepspectralcgo
