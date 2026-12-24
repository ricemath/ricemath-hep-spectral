package hepspectral

import (
	"io/fs"
	"os"
	"strings"
	"testing"
)

// Given the go directory, when the licence files are read, then they equal the files of the root.
func TestLicenceFilesEqualTheRootFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		here, err := fs.ReadFile(os.DirFS(".."), "go/"+name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		root, err := fs.ReadFile(os.DirFS(".."), name)
		if err != nil {
			t.Fatalf("../%s: %v", name, err)
		}
		if len(here) == 0 || string(here) != string(root) {
			t.Fatalf("%s differs from ../%s", name, name)
		}
	}
}

// Given go.mod, when read, then the module path is ricemath.com/hep-spectral.
func TestModulePath(t *testing.T) {
	mod, err := fs.ReadFile(os.DirFS("."), "go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(mod), "module ricemath.com/hep-spectral\n") {
		t.Fatalf("go.mod starts with %q", string(mod))
	}
}
