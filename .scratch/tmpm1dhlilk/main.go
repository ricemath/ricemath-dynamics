package main

import (
	"errors"
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func main() {
	sys, err := dynamics.NewSdof(2.0, 0.05)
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
}
