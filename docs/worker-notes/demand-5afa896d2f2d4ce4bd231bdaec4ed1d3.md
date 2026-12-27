Added event-shape wrappers (f64 and F32) to go/cgo/hepspectralcgo.go over the capi functions; un-ignored the F2 test; updated docs/go.md.
`go build ./cgo/` compiles; `cargo test --offline --test sverif go_cgo` passes. Full gate and the cgo fixture replay were not run.
