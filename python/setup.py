#!/usr/bin/env python3
# Copyright (C) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of pyrmdynamics."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
LIBRARY = {
    "darwin": "libricemath_dynamics_capi.dylib",
    "win32": "ricemath_dynamics_capi.dll",
}.get(sys.platform, "libricemath_dynamics_capi.so")


class BuildWithLibrary(build_py):
    """Copy the release C library into the build copy of `pyrmdynamics/_lib/`."""

    def run(self) -> None:
        """Run cargo in the repository root, then copy the library for this platform."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmdynamics wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        package = ["-p", "ricemath-dynamics-capi"]
        self.spawn([cargo, "build", "--release", "--locked", "--manifest-path", manifest, *package])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        destination = Path(self.build_lib) / "pyrmdynamics" / "_lib"
        shutil.rmtree(destination, ignore_errors=True)
        destination.mkdir(parents=True)
        shutil.copy2(release / LIBRARY, destination / LIBRARY)


class PlatformDistribution(Distribution):
    """A distribution with a native part, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report the C library as a native part."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; any Python 3 and no ABI."""
        return ("py3", "none", super().get_tag()[2])


setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
