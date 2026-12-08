# Install pyrmathdynamics

```sh
pip install pyrmathdynamics
```

## Python versions

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels have the tag `cp311-abi3`.
One wheel for each platform serves CPython 3.11 and later.
See [the wheel list](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathdynamics
```

On Windows, in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathdynamics
```

## Check the installation

Run this command:

```sh
python -c "import pyrmathdynamics as d; print(d.srss([3.0, 4.0]))"
```

The command prints `5.0`.
This Python code does the same check:

```python
import pyrmathdynamics as dynamics

print(f"srss: {dynamics.srss([3.0, 4.0]):.6g}")
```

## Build from source

Use this procedure when no wheel matches your platform.
The wheels workflow builds no source distribution.
Thus, you build from a copy of the repository.

You need these tools:

- Python 3.11 or later.
- Rust. The file `rust-toolchain.toml` selects the `stable` channel.
- maturin, version 1.9 or later and less than 2.

These commands are for Linux.
Run them from the repository root.

1. Install maturin.
2. Build the C library.
3. Copy the C library into the package.
4. Build the wheel.
5. Install the wheel.

```sh
python -m pip install "maturin>=1.9,<2"
cargo build --locked --release -p ricemath-dynamics-capi
mkdir -p python/pyrmathdynamics/_lib
cp target/release/libricemath_dynamics_capi.so python/pyrmathdynamics/_lib/
(cd python && maturin build --quiet --release --offline --locked --compatibility linux --target-dir ../target/pyo3 -o ../target/wheels)
python -m pip install target/wheels/pyrmathdynamics-*.whl
```

The `maturin build` line is the command of the repository check script `tools/gate.sh`.
The option `--offline` needs Rust packages that cargo downloaded before.
Remove `--offline` if cargo does not have these packages.

On macOS, copy `libricemath_dynamics_capi.dylib` in step 3.
On Windows, copy `ricemath_dynamics_capi.dll` in step 3.
The option `--compatibility linux` is for Linux only.
Remove it on macOS and Windows.

## Use your own C library

Set the environment variable `RICEMATH_DYNAMICS_LIB` to the full path of your C library.
The package then loads only this file.
Without the variable, the package first looks in its `_lib/` folder.
It also looks in `target/release/` of a repository copy.

```sh
export RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so"
```

## Library not found

The import raises `LibraryNotFoundError` when no C library loads.
This error is a subclass of `OSError`.
The message has this form:

```text
RICEMATH_DYNAMICS_LIB=<value>; wheel library: <path>; repository library: <path>: <load errors>
```

Make sure that the library is for your operating system and CPU.

## Uninstall

```sh
python -m pip uninstall pyrmathdynamics
```
