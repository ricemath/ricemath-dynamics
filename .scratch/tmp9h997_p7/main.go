package main

import (
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func main() {
	sys, err := dynamics.NewSdof(2.0, 0.05)
	if err != nil {
		panic(err)
	}
	state, err := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u=%.6f v=%.6f a=%.6f\n", state[0], state[1], state[2])
}
