# Methods of `uncertain`

What each public function of `src/uncertain.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## Measured::*

The type is shared: it is `ricemath_core::measured::Measured`, re-exported here. Definition: `Measured::new(value, std_dev)` stores a value and its standard deviation (error when the deviation is negative, infinite or NaN); `Measured::exact(value)` is the same with deviation 0; `value()` and `std_dev()` return the two stored numbers. No other calculation.
