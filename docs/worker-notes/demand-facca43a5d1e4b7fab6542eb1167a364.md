# Worker notes: HEPSPECTRAL-GO-MODULE-NAME-AND-ADA-PACKAGE-DATA fix

- Failing gate: go/example_uncertainty_test.go imports ricemath.com/hep-spectral; go.mod says ricemath.com/hepspectral.
- Plan: change the import path to ricemath.com/hepspectral, run go vet/test in go/, check tests/go_ada_package_names.rs.
- Status: import path fixed. Built capi (cargo build --release --manifest-path capi/Cargo.toml) so cgo links.
- Result: go vet ./... ok; go test ./... ok (root and cgo); cargo test --test go_ada_package_names 4 passed.
- Left alone: docs/sverif/report.md line 168 mentions the old path in a historical report.
- Last line: done, committing.
