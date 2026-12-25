//! The Python extension module `pyrmathdynamics._native_pyo3` over the crate `ricemath-dynamics`.
//!
//! It holds the exception classes and, in the module `functions`, the public functions of the
//! ctypes package. The exception classes have the names, base classes, fields and status
//! numbers of the classes of the ctypes layer (`python/pyrmathdynamics/_native.py`, described in
//! `python/pyrmathdynamics/_errors.py`), and a core error raises the class that the ctypes layer
//! raises for the same C status.

mod functions;
mod keep;

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyNone};
use ricemath_dynamics::{Error, Sdof};

/// The status number of an unknown error (the C constant `RM_DYNAMICS_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 7;

/// The class name, kind name and second base class of each status number from 1.
const KINDS: [(&str, &str, &str); 7] = [
    ("InvalidInputError", "invalid_input", "ValueError"),
    ("UnstableError", "unstable", "ArithmeticError"),
    (
        "NotPositiveDefiniteError",
        "not_positive_definite",
        "ArithmeticError",
    ),
    ("NotConvergedError", "not_converged", "ArithmeticError"),
    ("NullPointerError", "null_pointer", "ValueError"),
    ("PanicError", "panic", "ArithmeticError"),
    ("UnknownError", "unknown_error", "ArithmeticError"),
];

/// The kind name of a status, as the C function `rm_dynamics_error_kind_name` gives it.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        kind => usize::try_from(kind - 1)
            .ok()
            .and_then(|index| KINDS.get(index))
            .map_or("unknown", |entry| entry.1),
    }
}

/// An optional numeric field of an error, as the ctypes layer copies it from the C detail.
enum Extra {
    /// No optional field.
    None,
    /// `expected_value`, a float.
    ExpectedValue(f64),
    /// `index`, an unsigned integer.
    Index(u64),
    /// `found`, an unsigned integer.
    Found(u64),
}

/// Makes the exception of `status` with the fields that the ctypes layer sets, in its order.
fn make_error(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
    extra: &Extra,
) -> PyResult<PyErr> {
    let py = module.py();
    let errors = module.getattr("ERRORS")?;
    let class = match errors.get_item(status & 255) {
        Ok(class) => class,
        Err(_) => errors.get_item(UNKNOWN_ERROR)?,
    };
    let kind_name = kind_name(status);
    let error = class.call1((format!("{kind_name}: {name}: {reason}"),))?;
    error.setattr("status", status)?;
    error.setattr("kind", status & 255)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    if status >> 8 == 0 {
        error.setattr("position", PyNone::get(py))?;
    } else {
        error.setattr("position", (status >> 8) - 1)?;
    }
    match *extra {
        Extra::None => {}
        Extra::ExpectedValue(value) => error.setattr("expected_value", value)?,
        Extra::Index(value) => error.setattr("index", value)?,
        Extra::Found(value) => error.setattr("found", value)?,
    }
    Ok(PyErr::from_value(error))
}

/// Maps a core error to the exception that the ctypes layer raises for its C status and detail.
fn core_error<T: Copy + Into<f64>>(
    module: &Bound<'_, PyModule>,
    error: &Error<T>,
) -> PyResult<PyErr> {
    match *error {
        Error::InvalidInput { name, reason } => make_error(module, 1, name, reason, &Extra::None),
        Error::Unstable { limit } => {
            make_error(module, 2, "", "", &Extra::ExpectedValue(limit.into()))
        }
        Error::NotPositiveDefinite { column } => {
            let extra = u64::try_from(column).map_or(Extra::None, Extra::Index);
            make_error(module, 3, "", "", &extra)
        }
        Error::NotConverged { sweeps } => {
            make_error(module, 4, "", "", &Extra::Found(u64::from(sweeps)))
        }
        _ => make_error(module, UNKNOWN_ERROR, "", "", &Extra::None),
    }
}

/// Raises the exception of a C `status` with the detail strings `name` and `reason`.
#[pyfunction(pass_module)]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<()> {
    Err(make_error(module, status, name, reason, &Extra::None)?)
}

/// Raises the exception of a core error of `kind` (1 to 4): kind 1 is the error of
/// `Sdof::new(number, 0.05)`, kinds 2 to 4 carry `number` or `count` as their field.
#[pyfunction(pass_module)]
fn raise_core(module: &Bound<'_, PyModule>, kind: i32, number: f64, count: u32) -> PyResult<()> {
    let error = match kind {
        1 => match Sdof::new(number, 0.05) {
            Ok(_) => return Ok(()),
            Err(error) => error,
        },
        2 => Error::Unstable { limit: number },
        3 => Error::NotPositiveDefinite {
            column: usize::try_from(count).unwrap_or(usize::MAX),
        },
        4 => Error::NotConverged { sweeps: count },
        _ => return Err(make_error(module, UNKNOWN_ERROR, "", "", &Extra::None)?),
    };
    Err(core_error(module, &error)?)
}

/// Adds the exception classes, the table `ERRORS` (status number to class) and the raise helpers.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let builtins = py.import("builtins")?;
    let make_type = builtins.getattr("type")?;
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", "pyrmathdynamics")?;
    namespace.set_item(
        "__doc__",
        "A native failure with copied, call-local diagnostic fields.",
    )?;
    let base = make_type.call1((
        "DynamicsError",
        (builtins.getattr("Exception")?,),
        namespace,
    ))?;
    module.add("DynamicsError", &base)?;
    let errors = PyDict::new(py);
    for (kind, (name, _, parent)) in (1_i32..).zip(KINDS) {
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", "pyrmathdynamics")?;
        namespace.set_item("__doc__", format!("Native {name} failure."))?;
        let bases = (&base, builtins.getattr(parent)?);
        let class = make_type.call1((name, bases, namespace))?;
        module.add(name, &class)?;
        errors.set_item(kind, class)?;
    }
    module.add("ERRORS", errors)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core, module)?)?;
    functions::add(module)?;
    Ok(())
}
