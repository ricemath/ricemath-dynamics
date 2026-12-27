# Copyright (C) 2026 Kevin J. Rice
"""The import switch of pyrmathdynamics, the maturin wheel configuration, the workflow and the docs.

Plain pytest (this project has no pytest-bdd). Each test states its Given / When / Then in its
docstring. RICEMATH_DYNAMICS_BACKEND names the backend that the run expects (the gate sets
"ctypes" for the source tree and "pyo3" for the installed wheel).
"""

import ast
import importlib
import importlib.util
import inspect
import json
import os
import shutil
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathdynamics as dynamics
import pytest

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
PLATFORMS = (
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-15-intel", "x86_64"),
    ("macos-15", "arm64"),
    ("windows-2025", "AMD64"),
)
# Run in a child process on a copy of the package with the pyo3 module beside it.
PROBE = """
import inspect, json, pyrmathdynamics as d
from pyrmathdynamics import _native_pyo3 as n
errors = all(n.ERRORS[k] is d.ERRORS[k] for k in d.ERRORS) and n.DynamicsError is d.DynamicsError
try:
    d.srss([])
except d.InvalidInputError as error:
    raised = [type(error).__name__, error.status, error.position, error.name]
print(json.dumps({
    "backend": d.BACKEND,
    "file": n.__file__,
    "all": sorted(d.__all__),
    "signatures": {
        k: str(inspect.signature(getattr(d, k)))
        for k in d.__all__
        if inspect.isfunction(getattr(d, k))
    },
    "pyo3": sorted(
        k for k in d.__all__ if getattr(getattr(d, k), "__wrapped__", None) is getattr(n, k, 0)
    ),
    "errors": errors,
    "raised": raised,
}))
"""


def signatures() -> dict[str, str]:
    """Return the signature text of each public function of this process's package."""
    return {
        name: str(inspect.signature(getattr(dynamics, name)))
        for name in vars(dynamics)["__all__"]
        if inspect.isfunction(getattr(dynamics, name))
    }


def test_backend() -> None:
    """Given RICEMATH_DYNAMICS_BACKEND, when pyrmathdynamics is imported, then it uses that backend.

    For "pyo3" the compiled module pyrmathdynamics._native_pyo3 serves each function it has.
    """
    expected = os.environ.get("RICEMATH_DYNAMICS_BACKEND")
    if expected is None:
        pytest.fail("RICEMATH_DYNAMICS_BACKEND names no expected backend")
    require(expected == dynamics.BACKEND, f"backend {dynamics.BACKEND}, expected {expected}")
    if expected == "pyo3":
        _native_pyo3 = importlib.import_module("pyrmathdynamics._native_pyo3")

        require(Path(_native_pyo3.__file__).suffix in {".so", ".pyd"}, "compiled module")
        served = [
            n
            for n in vars(dynamics)["__all__"]
            if callable(getattr(_native_pyo3, n, None))
            and not isinstance(getattr(_native_pyo3, n), type)
        ]
        require(len(served) > 1, "pyo3 serves no function")
        for name in served:
            require(getattr(dynamics, name).__wrapped__ is getattr(_native_pyo3, name), name)


def test_switch_keeps_names_signatures_and_errors(tmp_path: Path) -> None:
    """Given the package with and without the pyo3 module, when imported, then the public.

    names and signatures are equal, and the pyo3 functions raise the package exception classes
    with the C status and position of the ctypes layer.
    """
    built = os.environ.get("RICEMATH_DYNAMICS_PYO3")
    if not built:
        pytest.fail("RICEMATH_DYNAMICS_PYO3 names no built pyo3 module")
    require(dynamics.BACKEND == "ctypes", "the source tree has no pyo3 module")
    package = tmp_path / "pyrmathdynamics"
    shutil.copytree(ROOT / "python" / "pyrmathdynamics", package)
    shutil.copy(built, package / "_native_pyo3.abi3.so")
    environment = os.environ | {"PYTHONPATH": str(tmp_path)}
    (tmp_path / "probe.py").write_text(PROBE, "utf-8")
    output = subprocess.run(
        [sys.executable, "probe.py"],
        capture_output=True,
        check=True,
        cwd=tmp_path,
        env=environment,
        text=True,
        timeout=50,
    ).stdout
    found = json.loads(output)
    require(found["backend"] == "pyo3", "backend with the pyo3 module")
    require(found["all"] == sorted(vars(dynamics)["__all__"]), "public names")
    require(found["signatures"] == signatures(), "signatures")
    require({"srss", "srss_f32", "free_response", "cqc"} <= set(found["pyo3"]), "pyo3 functions")
    require(found["errors"], "exception classes")
    expected = None
    try:
        dynamics.srss([])
    except dynamics.InvalidInputError as error:
        expected = [type(error).__name__, error.status, error.position, error.name]
    require(found["raised"] == expected, f"{found['raised']} != {expected}")


def test_stub_names() -> None:
    """Given __init__.pyi, when its public names are read, then they equal __all__."""
    tree = ast.parse((ROOT / "python" / "pyrmathdynamics" / "__init__.pyi").read_text("utf-8"))
    names: set[str] = set()
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            names.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            names.add(node.target.id)
        elif isinstance(node, ast.Assign):
            names.update(t.id for t in node.targets if isinstance(t, ast.Name))
        elif isinstance(node, ast.ImportFrom):
            names.update(alias.asname or alias.name for alias in node.names if alias.asname)
    stub_only = {"Measured", "MeasuredSdof"}  # typing protocols: no runtime object
    public = {name for name in names if not name.startswith("_")} | {"__version__"} & names
    public -= stub_only
    exported = set(vars(dynamics)["__all__"])
    require(public == exported, f"stub differs: {public ^ exported}")


def test_pyproject_maturin() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text("utf-8"))
    require(data["build-system"]["build-backend"] == "maturin", "build backend")
    maturin = data["tool"]["maturin"]
    require(maturin["bindings"] == "pyo3", "bindings")
    require(maturin["module-name"] == "pyrmathdynamics._native_pyo3", "module-name")
    require("features" not in maturin, "features come from the default feature abi3")
    manifest = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text("utf-8")
    require('abi3 = ["pyo3/abi3-py311"]' in manifest, "abi3 in the pyo3 manifest")
    require('default = ["abi3"]' in manifest, "abi3 is the default feature")


def test_wheels_workflow() -> None:
    """Given wheels.yml, when read, then the template builds the same platforms.

    and only a py-v tag publishes, by trusted publishing, with no secret.
    """
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text("utf-8")
    require("maturin build --release --locked" in text, "maturin build")
    require("cibuildwheel" not in text, "cibuildwheel is gone")
    require('tags: ["py-v*"]' in text, "py-v tag trigger")
    require("\n  publish:\n" in text, "publish job")
    require("uses: pypa/gh-action-pypi-publish@" in text, "pypi publish action")
    require(text.count("id-token: write") == 1, "id-token in one job only")
    for word in ("secrets", "twine", "gh release", "command: upload"):
        require(word not in text.lower(), word)
    for os_name, _arch in PLATFORMS:
        require(f"os: {os_name}," in text, os_name)
    require("uses: ricemath/" not in text, "no workflow of another repository")


def test_workflow_stages_and_checks_wheels() -> None:
    """Given wheel workflows, when read, then each build stages and upload checks licences."""
    for workflow in ("wheels.yml", "platform-wheels.yml"):
        path = ROOT / ".github" / "workflows" / workflow
        if not path.is_file():
            continue
        text = path.read_text("utf-8")
        steps = workflow_steps(text)
        builds = [step for step in steps if "maturin build" in step]
        require(bool(builds), f"{workflow}: maturin build step")
        require(
            all("tools/python/stage_licences.sh" in step for step in builds),
            f"{workflow}: every build stages licences",
        )
        uploads = [
            index
            for index, step in enumerate(steps)
            if "actions/upload-artifact@" in step and "wheelhouse" in step
        ]
        require(bool(uploads), f"{workflow}: wheel upload step")
        require(
            all(
                any("check_wheel_licences.py" in step for step in steps[max(0, i - 2) : i])
                for i in uploads
            ),
            f"{workflow}: every upload checks wheel licences",
        )

    original = (ROOT / ".github" / "workflows" / "wheels.yml").read_text("utf-8")
    altered = original.replace(
        "bash tools/python/stage_licences.sh", "bash tools/python/skip_staging.sh", 1
    )
    require(altered != original, "test mutation setup")
    changed_builds = [step for step in workflow_steps(altered) if "maturin build" in step]
    require(
        not all("tools/python/stage_licences.sh" in step for step in changed_builds),
        "changed workflow copy is refused",
    )


def workflow_steps(text: str) -> list[str]:
    """Split a workflow into step blocks at the job indentation."""
    steps: list[str] = []
    current: list[str] = []
    for line in text.splitlines():
        if line.startswith("      - ") and current:
            steps.append("\n".join(current))
            current = []
        if line.startswith("      - ") or current:
            current.append(line)
    if current:
        steps.append("\n".join(current))
    return steps


def test_wheel_licence_checker_rejects_changed_copy(tmp_path: Path) -> None:
    """Given a wheel with a changed licence, when the checker runs, then it refuses the wheel."""
    folder = tmp_path / "wheelhouse"
    folder.mkdir()
    licence_names = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
    members = {}
    for name in licence_names:
        expected = (ROOT / name).read_bytes()
        members[f"sample-1.dist-info/licenses/{name}"] = expected.replace(b"\n", b"\r\n")
    changed = "sample-1.dist-info/licenses/NOTICE"
    members[changed] = members[changed] + b"altered\n"
    wheel_path = folder / "sample.whl"
    with zipfile.ZipFile(wheel_path, "w") as wheel:
        for name, data in members.items():
            wheel.writestr(name, data)
    spec = importlib.util.spec_from_file_location(
        "check_wheel_licences", ROOT / "tools/python/check_wheel_licences.py"
    )
    require(spec is not None and spec.loader is not None, "checker module can be loaded")
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    errors = checker.check_folder(folder)
    require(any("NOTICE differs" in error for error in errors), "changed wheel licence is refused")


def test_stage_licences_requires_all_root_files(tmp_path: Path) -> None:
    """Given a missing root licence file, when staging runs, then it stops before copying."""
    stage_root = tmp_path / "checkout"
    tools = stage_root / "tools" / "python"
    tools.mkdir(parents=True)
    package = stage_root / "python"
    package.mkdir()
    for name in ("LICENSE-MIT", "NOTICE"):
        shutil.copyfile(ROOT / name, stage_root / name)
    script = tools / "stage_licences.sh"
    shutil.copyfile(ROOT / "tools/python/stage_licences.sh", script)
    result = subprocess.run(
        ["bash", str(script)], cwd=stage_root, capture_output=True, text=True, check=False
    )
    require(result.returncode != 0, "missing root licence is refused")
    require(not (package / "LICENSE-MIT").exists(), "staging stops before partial copies")


def test_docs() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the overhead."""
    text = (ROOT / "docs" / "python.md").read_text("utf-8")
    require("wheel uses the compiled pyo3 module `pyrmathdynamics._native_pyo3`" in text, "wheel")
    require("Call overhead: ctypes and pyo3" in text, "overhead note")
