package hepspectral

// Version is the version of the port. It equals the crate version.
const Version = "0.1.0"

// Float is the set of float types that the functions accept, as the Float
// trait of the Rust crate.
type Float interface{ ~float32 | ~float64 }
