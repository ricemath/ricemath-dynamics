# Release of the Python package pyrmathdynamics

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## One-time setup: the trusted publisher

The PyPI project `pyrmathdynamics` must have a trusted publisher with these fields:

- PyPI project: `pyrmathdynamics`
- owner: `ricemath`
- repository: `ricemath-dynamics`
- workflow: `wheels.yml`
- environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must match it exactly).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1` for version `0.1.1`.
4. The `publish` job checks that the version equals the tag and that every file in `dist` starts
   with `pyrmathdynamics-`, then uploads the wheels to PyPI.

A tag `v*` is the Rust release and does not start this workflow.
The gate also fails when a file under `.github/workflows/` names a macOS runner that GitHub retired.
