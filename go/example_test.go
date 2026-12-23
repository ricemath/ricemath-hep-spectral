package hepspectral_test

import (
	"errors"
	"fmt"

	hepspectral "github.com/ricemath/ricemath-hep-spectral/go"
)

func ExampleLangausPdf() {
	// docs:start
	parameters := hepspectral.Langaus[float64]{Location: 0, Width: 1, Sigma: 0}
	density, err := hepspectral.LangausPdf(-3.0, parameters)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("density at -3: %.10g\n", density)
	// docs:end
	// Output:
	// density at -3: 0.0006737286139
}

func ExampleCompoundPoissonScratchLen() {
	length, err := hepspectral.CompoundPoissonScratchLen(40, 4)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("scratch length: %d\n", length)
	// Output:
	// scratch length: 512
}

func ExampleSmearScratchLen() {
	length, err := hepspectral.SmearScratchLen(129, 0.25, 0.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("scratch length: %d\n", length)
	// Output:
	// scratch length: 1024
}

func Example_errors() {
	// docs:start
	parameters := hepspectral.Langaus[float64]{Location: 0, Width: 0, Sigma: 0}
	_, err := hepspectral.LangausPdf(1.0, parameters)
	var bad *hepspectral.InvalidInputError
	if errors.Is(err, hepspectral.ErrInvalidInput) && errors.As(err, &bad) {
		fmt.Printf("argument %q: %s\n", bad.Name, bad.Reason)
		fmt.Println("text:", err)
	}
	// docs:end
	// Output:
	// argument "width": must be finite and positive
	// text: width: must be finite and positive
}
