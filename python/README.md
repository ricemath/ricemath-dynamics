# pyrmathdynamics

Python package of the Rust crate `ricemath-dynamics`: linear structural dynamics (SDOF
vibration, Newmark-beta time histories, elastic response spectra, Rayleigh damping, modal
analysis and SRSS/CQC) in f64 and f32. The platform wheel holds the C library of the crate
and calls it with standard-library `ctypes`; it has no runtime dependency.

```sh
pip install pyrmathdynamics
```

```python
import pyrmathdynamics
```

Documentation: [docs/python.md](https://github.com/ricemath/ricemath-dynamics-rust/blob/dev-001/docs/python.md).
Licence: MIT or Apache-2.0, at your option.
