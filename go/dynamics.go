package dynamics

// Version is the library version shared with the Rust crate.
const Version = "0.1.2"

// Float admits the two floating-point types and types with the same underlying type.
type Float interface{ ~float32 | ~float64 }
