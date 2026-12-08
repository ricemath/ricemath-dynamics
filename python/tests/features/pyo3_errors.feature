Feature: pyo3 package and exception classes
  The tests are in python/tests/test_bdd_pyo3_errors.py, one test function per scenario.
  The test environment has no pytest-bdd, so each test function names its scenario and states its
  steps in its docstring.

  Scenario: workspace excludes pyo3
    Given the root Cargo.toml
    When the [workspace] table is read
    Then its exclude list contains "python/pyo3" and no other workspace key changed

  Scenario: pyo3 manifest
    Given python/pyo3/Cargo.toml
    When it is parsed
    Then crate-type is ["cdylib"], pyo3 is pinned to one exact version with features abi3-py311 and extension-module, and the lint tables equal the root lint tables

  Scenario: pyo3 module imports
    Given the pyo3 module built in development mode
    When pyrmathdynamics._native_pyo3 is imported
    Then the import succeeds

  Scenario: exception classes match
    Given python/pyrmathdynamics/_errors.py and the pyo3 module
    When each exception class is compared
    Then the name, base classes, field names and status number are the same

  Scenario: status raises the ctypes class
    Given each C status that the ctypes layer maps to an exception class
    When the pyo3 module raises the error for that status
    Then the raised class is the same class name with the same status number and message

  Scenario: core error raises the ctypes class
    Given each core error kind
    When the pyo3 module raises it
    Then the class, fields and message equal those of the ctypes layer for the same C status and detail
