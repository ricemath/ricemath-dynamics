//! The public functions of the ctypes package (`python/pyrmathdynamics/_functions.py`), grouped by
//! the source module of the crate. Each function has the name and the parameter names of the
//! ctypes function, an f64 form and an f32 form (name suffix `_f32`). A slice argument is read
//! through the Python buffer protocol when its item format is the item format of the form, and
//! else as a sequence of numbers, as the ctypes layer reads it. The math runs with the GIL
//! released.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt, PyTuple};
use ricemath_dynamics::{Error, Float, Sdof, damping, free, harmonic, modal, piecewise, pulse};

use crate::core_error;

/// A float type of the crate that crosses the Python boundary.
pub(crate) trait Real: Float + Element + Into<f64> + Send + Sync + 'static {
    /// Reads a Python number in this precision (an f32 rounds to nearest, as `ctypes.c_float`).
    fn number(value: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// Reads a Python sequence of numbers in this precision.
    fn sequence(value: &Bound<'_, PyAny>) -> PyResult<Vec<Self>>;
}

impl Real for f64 {
    fn number(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract()
    }
    fn sequence(value: &Bound<'_, PyAny>) -> PyResult<Vec<Self>> {
        value.extract()
    }
}

impl Real for f32 {
    fn number(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract()
    }
    fn sequence(value: &Bound<'_, PyAny>) -> PyResult<Vec<Self>> {
        value.extract()
    }
}

/// Reads the `omega` and `zeta` attributes of a system object.
fn system<T: Real>(sys: &Bound<'_, PyAny>) -> PyResult<(T, T)> {
    Ok((
        T::number(&sys.getattr("omega")?)?,
        T::number(&sys.getattr("zeta")?)?,
    ))
}

/// Checks a count as the ctypes layer does: a Python `int` that fits `bits` unsigned bits.
fn count(value: &Bound<'_, PyAny>, field: &str, bits: u32) -> PyResult<u64> {
    let fits = if value.is_instance_of::<PyInt>() {
        value
            .extract::<u64>()
            .ok()
            .filter(|number| bits >= 64 || *number < (1_u64 << bits))
    } else {
        None
    };
    fits.ok_or_else(|| {
        PyValueError::new_err(format!("{field} must fit its unsigned C integer type"))
    })
}

/// Checks a size (`size_t`) and gives it as `usize`.
fn size(value: &Bound<'_, PyAny>, field: &str) -> PyResult<usize> {
    let number = count(value, field, usize::BITS)?;
    usize::try_from(number)
        .map_err(|_| PyValueError::new_err(format!("{field} must fit its unsigned C integer type")))
}

/// Reads all items of a slice argument: a buffer of the item format of `T` without a sequence
/// pass, any other object as a sequence of numbers.
fn items<T: Real>(value: &Bound<'_, PyAny>, field: &str) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(value) {
        return buffer.to_vec(value.py());
    }
    T::sequence(value).map_err(|error| PyTypeError::new_err(format!("{field}: {error}")))
}

/// Reads the first `wanted` items of a slice argument, as the ctypes layer does.
fn slice<T: Real>(value: &Bound<'_, PyAny>, field: &str, wanted: usize) -> PyResult<Vec<T>> {
    let mut data = items::<T>(value, field)?;
    if data.len() < wanted {
        return Err(PyValueError::new_err(format!(
            "{field} requires at least {wanted} scalar elements"
        )));
    }
    data.truncate(wanted);
    Ok(data)
}

/// The square `n * n`, or the ctypes length error of `field`.
fn square(n: usize, field: &str) -> PyResult<usize> {
    n.checked_mul(n).ok_or_else(|| {
        PyValueError::new_err(format!("{field} requires at least n*n scalar elements"))
    })
}

/// Gives a result as the ctypes layer does: one value as a float, more values as a tuple.
fn values<T: Real>(module: &Bound<'_, PyModule>, result: &[T]) -> PyResult<Py<PyAny>> {
    let py = module.py();
    if let [one] = result {
        return Ok(PyFloat::new(py, (*one).into()).into_any().unbind());
    }
    let floats = result.iter().map(|value| Into::<f64>::into(*value));
    Ok(PyTuple::new(py, floats)?.into_any().unbind())
}

/// Runs `math` with the GIL released and gives its result or the exception of its core error.
fn run<T: Real, const N: usize>(
    module: &Bound<'_, PyModule>,
    math: impl FnOnce() -> Result<[T; N], Error<T>> + Send,
) -> PyResult<Py<PyAny>> {
    match module.py().detach(math) {
        Ok(result) => values(module, &result),
        Err(error) => Err(core_error(module, &error)?),
    }
}

/// Builds the system of a function.
fn sdof<T: Real>(omega: T, zeta: T) -> Result<Sdof<T>, Error<T>> {
    Sdof::new(omega, zeta)
}

// Source module `free`.

/// `free_response(sys, u0, v0, t)`: free vibration `(u, v, a)` at time `t`.
fn free_response<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    u0: &Bound<'_, PyAny>,
    v0: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (omega, zeta) = system::<T>(sys)?;
    let (u0, v0, t) = (T::number(u0)?, T::number(v0)?, T::number(t)?);
    run(module, move || {
        free::free_response(&sdof(omega, zeta)?, u0, v0, t)
    })
}

// Source module `harmonic`.

/// `harmonic_response(zeta, r)`: the five harmonic response values.
fn harmonic_response<T: Real>(
    module: &Bound<'_, PyModule>,
    zeta: &Bound<'_, PyAny>,
    r: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (zeta, r) = (T::number(zeta)?, T::number(r)?);
    run(module, move || harmonic::harmonic_response(zeta, r))
}

/// `resonance_peak(zeta)`: the resonance peak pair.
fn resonance_peak<T: Real>(
    module: &Bound<'_, PyModule>,
    zeta: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let zeta = T::number(zeta)?;
    run(module, move || harmonic::resonance_peak(zeta))
}

// Source module `damping`.

/// `rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)`: `(a0, a1)`.
fn rayleigh_coefficients<T: Real>(
    module: &Bound<'_, PyModule>,
    omega_i: &Bound<'_, PyAny>,
    omega_j: &Bound<'_, PyAny>,
    zeta_i: &Bound<'_, PyAny>,
    zeta_j: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (omega_i, omega_j) = (T::number(omega_i)?, T::number(omega_j)?);
    let (zeta_i, zeta_j) = (T::number(zeta_i)?, T::number(zeta_j)?);
    run(module, move || {
        damping::rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)
    })
}

/// `rayleigh_ratio(a0, a1, omega)`: the damping ratio at `omega`.
fn rayleigh_ratio<T: Real>(
    module: &Bound<'_, PyModule>,
    a0: &Bound<'_, PyAny>,
    a1: &Bound<'_, PyAny>,
    omega: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a0, a1, omega) = (T::number(a0)?, T::number(a1)?, T::number(omega)?);
    run(module, move || {
        damping::rayleigh_ratio(a0, a1, omega).map(|value| [value])
    })
}

/// `zeta_from_decay(u_first, u_last, cycles)`: the damping ratio of a free decay.
fn zeta_from_decay<T: Real>(
    module: &Bound<'_, PyModule>,
    u_first: &Bound<'_, PyAny>,
    u_last: &Bound<'_, PyAny>,
    cycles: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (u_first, u_last) = (T::number(u_first)?, T::number(u_last)?);
    let cycles = u32::try_from(count(cycles, "cycles", 32)?)
        .map_err(|_| PyValueError::new_err("cycles must fit its unsigned C integer type"))?;
    run(module, move || {
        damping::zeta_from_decay(u_first, u_last, cycles).map(|value| [value])
    })
}

/// `zeta_from_half_power(f1, f2)`: the damping ratio of a half-power band.
fn zeta_from_half_power<T: Real>(
    module: &Bound<'_, PyModule>,
    f1: &Bound<'_, PyAny>,
    f2: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (f1, f2) = (T::number(f1)?, T::number(f2)?);
    run(module, move || {
        damping::zeta_from_half_power(f1, f2).map(|value| [value])
    })
}

// Source module `pulse`.

/// `step_response(sys, t)`: `(u, v)` per unit static deflection.
fn step_response<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (omega, zeta) = system::<T>(sys)?;
    let t = T::number(t)?;
    run(module, move || pulse::step_response(&sdof(omega, zeta)?, t))
}

/// The pulse functions with one duration argument and the time: `f(sys, duration, t)`.
type Pulse<T> = fn(&Sdof<T>, T, T) -> Result<[T; 2], Error<T>>;

/// Calls a pulse function of the form `f(sys, duration, t)`.
fn pulse_of<T: Real>(
    module: &Bound<'_, PyModule>,
    function: Pulse<T>,
    sys: &Bound<'_, PyAny>,
    duration: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (omega, zeta) = system::<T>(sys)?;
    let (duration, t) = (T::number(duration)?, T::number(t)?);
    run(module, move || function(&sdof(omega, zeta)?, duration, t))
}

/// `rectangular_pulse_response(sys, td, t)`.
fn rectangular_pulse_response<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    td: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    pulse_of(module, pulse::rectangular_pulse_response::<T>, sys, td, t)
}

/// `ramp_step_response(sys, tr, t)`.
fn ramp_step_response<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    tr: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    pulse_of(module, pulse::ramp_step_response::<T>, sys, tr, t)
}

/// `half_sine_pulse_response(sys, td, t)`.
fn half_sine_pulse_response<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    td: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    pulse_of(module, pulse::half_sine_pulse_response::<T>, sys, td, t)
}

/// `triangular_pulse_response(sys, td, t)`.
fn triangular_pulse_response<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    td: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    pulse_of(module, pulse::triangular_pulse_response::<T>, sys, td, t)
}

// Source module `modal` (the scalar and short-slice functions).

/// `participation(m, n, phi, iota)`: `(gamma, effective mass)`.
fn participation<T: Real>(
    module: &Bound<'_, PyModule>,
    m: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    phi: &Bound<'_, PyAny>,
    iota: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let n = size(n, "n")?;
    let m = slice::<T>(m, "m", square(n, "m")?)?;
    let phi = slice::<T>(phi, "phi", n)?;
    let iota = slice::<T>(iota, "iota", n)?;
    run(module, move || modal::participation(&m, n, &phi, &iota))
}

/// `srss(r)`: the square root of the sum of squares.
fn srss<T: Real>(module: &Bound<'_, PyModule>, r: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let r = items::<T>(r, "r")?;
    run(module, move || modal::srss(&r).map(|value| [value]))
}

/// `cqc_correlation(beta, zeta)`: the CQC correlation coefficient.
fn cqc_correlation<T: Real>(
    module: &Bound<'_, PyModule>,
    beta: &Bound<'_, PyAny>,
    zeta: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (beta, zeta) = (T::number(beta)?, T::number(zeta)?);
    run(module, move || {
        modal::cqc_correlation(beta, zeta).map(|value| [value])
    })
}

/// `cqc(r, omega, zeta)`: the complete quadratic combination.
fn cqc<T: Real>(
    module: &Bound<'_, PyModule>,
    r: &Bound<'_, PyAny>,
    omega: &Bound<'_, PyAny>,
    zeta: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let r = items::<T>(r, "r")?;
    let omega = items::<T>(omega, "omega")?;
    let zeta = T::number(zeta)?;
    run(module, move || {
        modal::cqc(&r, &omega, zeta).map(|value| [value])
    })
}

// Source module `piecewise` (the peak function).

/// `piecewise_peak(sys, dt, p)`: the peak displacement of the exact piecewise-linear method.
fn piecewise_peak<T: Real>(
    module: &Bound<'_, PyModule>,
    sys: &Bound<'_, PyAny>,
    dt: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (omega, zeta) = system::<T>(sys)?;
    let dt = T::number(dt)?;
    let p = items::<T>(p, "p")?;
    run(module, move || {
        piecewise::piecewise_peak(&sdof(omega, zeta)?, dt, &p).map(|value| [value])
    })
}

/// Makes the f64 form and the f32 form of a function with its ctypes parameter names.
macro_rules! forms {
    ($($inner:ident, $double:ident, $single:ident, $name64:literal, $name32:literal, ($($arg:ident),+);)+) => {
        $(
            #[doc = concat!("The f64 form of `", stringify!($inner), "`.")]
            #[pyfunction(pass_module, name = $name64)]
            #[pyo3(signature = ($($arg),+))]
            fn $double(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
                $inner::<f64>(module, $($arg),+)
            }

            #[doc = concat!("The f32 form of `", stringify!($inner), "`.")]
            #[pyfunction(pass_module, name = $name32)]
            #[pyo3(signature = ($($arg),+))]
            fn $single(module: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
                $inner::<f32>(module, $($arg),+)
            }
        )+

        /// Adds the f64 and f32 form of each function to the module.
        pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                module.add_function(wrap_pyfunction!($double, module)?)?;
                module.add_function(wrap_pyfunction!($single, module)?)?;
            )+
            Ok(())
        }
    };
}

forms! {
    free_response, free_response_f64, free_response_f32, "free_response", "free_response_f32", (sys, u0, v0, t);
    harmonic_response, harmonic_response_f64, harmonic_response_f32, "harmonic_response", "harmonic_response_f32", (zeta, r);
    resonance_peak, resonance_peak_f64, resonance_peak_f32, "resonance_peak", "resonance_peak_f32", (zeta);
    rayleigh_coefficients, rayleigh_coefficients_f64, rayleigh_coefficients_f32, "rayleigh_coefficients", "rayleigh_coefficients_f32", (omega_i, omega_j, zeta_i, zeta_j);
    rayleigh_ratio, rayleigh_ratio_f64, rayleigh_ratio_f32, "rayleigh_ratio", "rayleigh_ratio_f32", (a0, a1, omega);
    zeta_from_decay, zeta_from_decay_f64, zeta_from_decay_f32, "zeta_from_decay", "zeta_from_decay_f32", (u_first, u_last, cycles);
    zeta_from_half_power, zeta_from_half_power_f64, zeta_from_half_power_f32, "zeta_from_half_power", "zeta_from_half_power_f32", (f1, f2);
    step_response, step_response_f64, step_response_f32, "step_response", "step_response_f32", (sys, t);
    rectangular_pulse_response, rectangular_pulse_response_f64, rectangular_pulse_response_f32, "rectangular_pulse_response", "rectangular_pulse_response_f32", (sys, td, t);
    ramp_step_response, ramp_step_response_f64, ramp_step_response_f32, "ramp_step_response", "ramp_step_response_f32", (sys, tr, t);
    half_sine_pulse_response, half_sine_pulse_response_f64, half_sine_pulse_response_f32, "half_sine_pulse_response", "half_sine_pulse_response_f32", (sys, td, t);
    triangular_pulse_response, triangular_pulse_response_f64, triangular_pulse_response_f32, "triangular_pulse_response", "triangular_pulse_response_f32", (sys, td, t);
    participation, participation_f64, participation_f32, "participation", "participation_f32", (m, n, phi, iota);
    srss, srss_f64, srss_f32, "srss", "srss_f32", (r);
    cqc_correlation, cqc_correlation_f64, cqc_correlation_f32, "cqc_correlation", "cqc_correlation_f32", (beta, zeta);
    cqc, cqc_f64, cqc_f32, "cqc", "cqc_f32", (r, omega, zeta);
    piecewise_peak, piecewise_peak_f64, piecewise_peak_f32, "piecewise_peak", "piecewise_peak_f32", (sys, dt, p);
}
