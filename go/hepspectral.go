// Package hepspectral is a pure Go port of the Rust crate
// ricemath-hep-spectral of this repository. It uses the Go standard library
// only. The units are the units of src/lib.rs.
package hepspectral

// Version is the version of the port. It equals the crate version.
const Version = "0.0.0"

// Float is the set of float types that the functions accept, as the Float
// trait of the Rust crate.
type Float interface{ ~float32 | ~float64 }
