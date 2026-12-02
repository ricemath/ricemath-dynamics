// Package dynamics provides linear structural dynamics for float32 and float64.
// It ports the Rust crate ricemath-dynamics in this repository. Values use one
// consistent unit system; angles are in radians and omega in radians per unit time.
package dynamics

// Version is the library version shared with the Rust crate.
const Version = "0.1.0"

// Float admits the two floating-point types and types with the same underlying type.
type Float interface{ ~float32 | ~float64 }
