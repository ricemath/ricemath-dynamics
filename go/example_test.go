package dynamics_test

import (
	"errors"
	"fmt"

	"github.com/ricemath/ricemath-dynamics-rust/go"
)

func ExampleFreeResponse() {
	// docs:start
	sys, err := dynamics.NewSdof(6.283185307179586, 0.0)
	if err != nil {
		panic(err)
	}
	state, err := dynamics.FreeResponse(sys, 1.0, 0.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u=%.10g v=%.10g a=%.10g\n", state[0], state[1], state[2])
	// docs:end
	// Output:
}

func ExampleRayleighCoefficients() {
	coeff, err := dynamics.RayleighCoefficients(6.283185307179586, 18.84955592153876, 0.05, 0.05)
	if err != nil {
		panic(err)
	}
	fmt.Printf("a0=%.10g a1=%.10g\n", coeff[0], coeff[1])
	// Output:
}

func ExampleNewmark() {
	sys, err := dynamics.NewSdof(6.283185307179586, 0.0)
	if err != nil {
		panic(err)
	}
	p := make([]float64, 401) // The zero record from cases.tsv, case free0.
	out := make([][3]float64, len(p))
	if err := dynamics.Newmark(sys, 0.5, 0.25, 0.01, p, [2]float64{1, 0}, out); err != nil {
		panic(err)
	}
	last := out[len(out)-1]
	fmt.Printf("u=%.10g v=%.10g a=%.10g\n", last[0], last[1], last[2])
	// Output:
}

func ExamplePiecewiseExact() {
	sys, err := dynamics.NewSdof(6.283185307179586, 0.0)
	if err != nil {
		panic(err)
	}
	p := make([]float64, 401) // The zero record from cases.tsv, case free0.
	out := make([][3]float64, len(p))
	if err := dynamics.PiecewiseExact(sys, 0.01, p, [2]float64{1, 0}, out); err != nil {
		panic(err)
	}
	last := out[len(out)-1]
	fmt.Printf("u=%.10g v=%.10g a=%.10g\n", last[0], last[1], last[2])
	// Output:
}

func Example_errors() {
	// docs:start
	sys, err := dynamics.NewSdof(6.283185307179586, 0.05)
	if err != nil {
		panic(err)
	}
	_, err = dynamics.FreeResponse(sys, 1.0, 0.0, -1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, dynamics.ErrInvalidInput))
	var detail *dynamics.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("%s: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end
	// Output:
}
