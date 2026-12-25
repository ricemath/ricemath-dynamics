# Copyright (C) 2026 Kevin J. Rice
"""Scenarios of python/tests/features/pyo3_errors.feature, one test per scenario.

The gate builds the pyo3 module and gives its path in RICEMATH_DYNAMICS_PYO3. No step
definition existed to reuse; each test states its Given / When / Then in its docstring.
"""

import importlib
import os
import re
import shutil
import tomllib
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pyrmathdynamics as dynamics
import pytest
from pyrmathdynamics import _errors
from pyrmathdynamics._native import ERRORS, Detail

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> ModuleType:
    """Import the built pyo3 module as pyrmathdynamics._native_pyo3 (development mode)."""
    built = os.environ.get("RICEMATH_DYNAMICS_PYO3")
    if not built:
        pytest.fail("RICEMATH_DYNAMICS_PYO3 names no built pyo3 module")
    folder = tmp_path_factory.mktemp("pyo3") / "pyrmathdynamics"
    folder.mkdir()
    shutil.copy(built, folder / "_native_pyo3.abi3.so")
    dynamics.__path__.append(str(folder))
    try:
        return importlib.import_module("pyrmathdynamics._native_pyo3")
    finally:
        dynamics.__path__.remove(str(folder))


def caught(function: Callable[..., object], *arguments: object) -> BaseException:
    """Return the exception that a call raises."""
    with pytest.raises(Exception, match=r"^\w+: ") as info:
        function(*arguments)
    return info.value


def test_workspace_excludes_pyo3() -> None:
    """Scenario 'workspace excludes pyo3'.

    Given the root Cargo.toml, when the [workspace] table is read, then its exclude list
    contains "python/pyo3" and no other workspace key changed.
    """
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    require(workspace["exclude"] == ["python/pyo3"], 'workspace["exclude"] == ["python/pyo3"]')
    require(
        sorted(workspace) == ["exclude", "lints", "members"],
        'sorted(workspace) == ["exclude", "lints", "members"]',
    )
    require(workspace["members"] == ["capi", "wasm"], 'workspace["members"] == ["capi", "wasm"]')


def test_pyo3_manifest() -> None:
    """Scenario 'pyo3 manifest'.

    Given python/pyo3/Cargo.toml, when it is parsed, then crate-type is ["cdylib"], pyo3 is
    pinned to one exact version with the feature extension-module (abi3-py311 comes from the
    default feature abi3; free-threaded turns it off), and the lint tables equal the root lint
    tables.
    """
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    package = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    require(
        package["lib"]["crate-type"] == ["cdylib"],
        'package["lib"]["crate-type"] == ["cdylib"]',
    )
    pyo3 = package["dependencies"]["pyo3"]
    require(
        re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]),
        're.fullmatch(r"=\\d+\\.\\d+\\.\\d+", pyo3["version"])',
    )
    require(
        pyo3["features"] == ["extension-module"]
        and package["features"]["default"] == ["abi3"]
        and package["features"]["abi3"] == ["pyo3/abi3-py311"]
        and package["features"]["free-threaded"] == [],
        "pyo3 features: extension-module; default abi3; free-threaded",
    )
    require(
        package["dependencies"]["ricemath-dynamics-capi"] == {"path": "../../capi"},
        'package["dependencies"]["ricemath-dynamics-capi"] == {"path": "../../capi"}',
    )
    require(
        package["dependencies"]["ricemath-dynamics"] == {"path": "../.."},
        'package["dependencies"]["ricemath-dynamics"] == {"path": "../.."}',
    )
    require(
        package["workspace"]["lints"] == root["workspace"]["lints"],
        'package["workspace"]["lints"] == root["workspace"]["lints"]',
    )
    require(package["lints"] == {"workspace": True}, 'package["lints"] == {"workspace": True}')
    require(
        (ROOT / "python/pyo3/Cargo.lock").is_file(),
        '(ROOT / "python/pyo3/Cargo.lock").is_file()',
    )


def test_pyo3_module_imports(native: ModuleType) -> None:
    """Scenario 'pyo3 module imports'.

    Given the pyo3 module built in development mode, when pyrmathdynamics._native_pyo3 is
    imported, then the import succeeds.
    """
    require(
        native.__name__ == "pyrmathdynamics._native_pyo3",
        'native.__name__ == "pyrmathdynamics._native_pyo3"',
    )
    require(
        importlib.import_module("pyrmathdynamics._native_pyo3") is native,
        'importlib.import_module("pyrmathdynamics._native_pyo3") is native',
    )


def test_exception_classes_match(native: ModuleType) -> None:
    """Scenario 'exception classes match'.

    Given python/pyrmathdynamics/_errors.py and the pyo3 module, when each exception class is
    compared, then the name, base classes, field names and status number are the same.
    """
    name, bases = _errors.BASE
    require(native.DynamicsError.__name__ == name, "native.DynamicsError.__name__ == name")
    require(
        tuple(base.__name__ for base in native.DynamicsError.__bases__) == bases,
        "tuple(base.__name__ for base in native.DynamicsError.__bases__) == bases",
    )
    require(
        sorted(native.ERRORS) == sorted(_errors.KINDS) == sorted(ERRORS),
        "sorted(native.ERRORS) == sorted(_errors.KINDS) == sorted(ERRORS)",
    )
    for status, (name, bases) in _errors.KINDS.items():
        for table in (native.ERRORS, ERRORS):
            require(table[status].__name__ == name, "table[status].__name__ == name")
            require(
                tuple(base.__name__ for base in table[status].__bases__) == bases,
                "tuple(base.__name__ for base in table[status].__bases__) == bases",
            )
        require(
            getattr(native, name) is native.ERRORS[status],
            "getattr(native, name) is native.ERRORS[status]",
        )
        error = caught(native.raise_status, status, "", "")
        reference = ERRORS[status](status, Detail())
        require(
            tuple(vars(error)) == tuple(vars(reference)) == _errors.FIELDS,
            "tuple(vars(error)) == tuple(vars(reference)) == _errors.FIELDS",
        )


def test_status_raises_ctypes_class(native: ModuleType) -> None:
    """Scenario 'status raises the ctypes class'.

    Given each C status that the ctypes layer maps to an exception class, when the pyo3 module
    raises the error for that status, then the raised class is the same class name with the same
    status number and message.
    """
    statuses = [*ERRORS, 1 + (3 << 8), 5 + (2 << 8), 99]
    for status in statuses:
        detail = Detail(field=b"omega", reason=b"must be finite")
        reference = ERRORS.get(status & 255, ERRORS[7])(status, detail)
        error = caught(native.raise_status, status, "omega", "must be finite")
        require(
            type(error).__name__ == type(reference).__name__,
            "type(error).__name__ == type(reference).__name__",
        )
        require(vars(error) == vars(reference), "vars(error) == vars(reference)")
        require(str(error) == str(reference), "str(error) == str(reference)")
        require(isinstance(error, native.DynamicsError), "isinstance(error, native.DynamicsError)")


def test_core_error_raises_ctypes_class(native: ModuleType) -> None:
    """Scenario 'core error raises the ctypes class'.

    Given each core error kind, when the pyo3 module raises it, then the class, fields and
    message equal those of the ctypes layer for the same C status and detail.
    """
    invalid = caught(native.raise_core, 1, float("nan"), 0)
    require(invalid.name == "omega", 'invalid.name == "omega"')
    require(invalid.reason, "invalid.reason")
    cases = [
        (invalid, 1, Detail(field=b"omega", reason=invalid.reason.encode())),
        (caught(native.raise_core, 2, 0.25, 0), 2, Detail(set=8, expected_value=0.25)),
        (caught(native.raise_core, 3, 0.0, 4), 3, Detail(set=4, index=4)),
        (caught(native.raise_core, 4, 0.0, 9), 4, Detail(set=2, found=9)),
    ]
    for error, status, detail in cases:
        reference = ERRORS[status](status, detail)
        require(
            type(error).__name__ == type(reference).__name__,
            "type(error).__name__ == type(reference).__name__",
        )
        require(vars(error) == vars(reference), "vars(error) == vars(reference)")
        require(str(error) == str(reference), "str(error) == str(reference)")
