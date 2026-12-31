# Worker notes: HEPSPECTRAL-GO-MODULE-NAME-AND-ADA-PACKAGE-DATA fix

- Failing gate: go/example_uncertainty_test.go imports ricemath.com/hep-spectral; go.mod says ricemath.com/hepspectral.
- Plan: change the import path to ricemath.com/hepspectral, run go vet/test in go/, check tests/go_ada_package_names.rs.
- Status: import path fixed; running Go tests next.
