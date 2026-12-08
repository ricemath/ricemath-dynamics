# pyrmathdynamics wheels

The workflow `.github/workflows/wheels.yml` builds these wheels with maturin.

| Operating system | CPU | Wheel platform tag | Python tag |
| --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `manylinux_2_28_x86_64` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `manylinux_2_28_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | x86_64 (AMD64) | `win_amd64` | `cp311-abi3` |

The workflow builds no musllinux wheel.

## Minimum system versions

- Linux wheels use `manylinux_2_28`. This tag needs glibc 2.28 or later.
- macOS wheels use `MACOSX_DEPLOYMENT_TARGET=11.0`. They need macOS 11.0 or later.

## Contents of a wheel

- The compiled pyo3 module `pyrmathdynamics._native_pyo3`.
- The C library of the Rust crate, in `pyrmathdynamics/_lib/`.
- The Python files of the package, which include the ctypes layer.
- The type stub `__init__.pyi` and the marker file `py.typed`.

The package does not compile Rust at import time.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The wheels workflow builds no source distribution.
See [Build from source](python-install.md#build-from-source).

## How the wheels are built

1. The workflow starts for a tag `v*`, or when a person starts it by hand.
2. It builds the C library and then the wheel for each platform.
3. It installs each wheel and runs the replay tests with the pyo3 module.
4. It keeps each wheel as a workflow artifact.

The workflow uploads nothing to PyPI.
