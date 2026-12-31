# Worked examples

These examples show daily calculations for vibration, damping, and earthquake response.

## Check a spring's free decay

A 2 kg mass sits on a spring with stiffness 800 N/m and damping 4 N·s/m. It starts 0.01 m from rest and moves for 0.5 s.

```rust
use ricemath_dynamics::{Error, Sdof, free_response};

fn main() -> Result<(), Error<f64>> {
    let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
    let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?;
    println!("u = {:.5} m, v = {:.5} m/s, a = {:.5} m/s2", u, v, a);
    Ok(())
}
```

```python
from ricemath_dynamics import Sdof, free_response

system = Sdof.from_mass_stiffness(2.0, 800.0, 4.0)
u, v, a = free_response(system, 0.01, 0.0, 0.5)
print(f"u = {u:.5f} m, v = {v:.5f} m/s, a = {a:.5f} m/s2")
```

```text
u = -0.00529 m, v = 0.06480 m/s, a = 1.98724 m/s2
```

The negative displacement means the mass has crossed its rest position while its speed remains positive.

## Estimate damping from decay peaks

A vibration test records a first displacement peak of 1.0 mm and another peak 0.5 mm after three cycles. The peak ratio gives the damping ratio.

```rust
use ricemath_dynamics::{Error, zeta_from_decay};

fn main() -> Result<(), Error<f64>> {
    let zeta = zeta_from_decay(1.0_f64, 0.5, 3)?;
    println!("zeta = {:.5} ({:.1}%)", zeta, zeta * 100.0);
    Ok(())
}
```

```python
from ricemath_dynamics import zeta_from_decay

zeta = zeta_from_decay(1.0, 0.5, 3)
print(f"zeta = {zeta:.5f} ({zeta * 100.0:.1f}%)")
```

```text
zeta = 0.03675 (3.7%)
```

The measured free vibration loses about 3.7 percent of critical damping per cycle.

## Compare peak response at two periods

A ground acceleration record has five samples at 0.1 s spacing: 0, 0.5, 0, -0.5, and 0 m/s². The spectrum uses 5 percent damping and periods of 0.5 s and 1.0 s.

```rust
use ricemath_dynamics::{Error, response_spectrum};

fn main() -> Result<(), Error<f64>> {
    let ag = [0.0_f64, 0.5, 0.0, -0.5, 0.0];
    let periods = [0.5_f64, 1.0];
    let mut out = [[0.0; 3]; 2];
    response_spectrum(&ag, 0.1, 0.05, &periods, &mut out)?;
    for (period, row) in periods.iter().zip(out.iter()) {
        println!("T = {:.1} s: SD = {:.6} m, PSV = {:.6} m/s, PSA = {:.6} m/s2", period, row[0], row[1], row[2]);
    }
    Ok(())
}
```

```python
from ricemath_dynamics import response_spectrum

ag = [0.0, 0.5, 0.0, -0.5, 0.0]
periods = [0.5, 1.0]
rows = response_spectrum(ag, 0.1, 0.05, periods)
for period, row in zip(periods, rows):
    print(f"T = {period:.1f} s: SD = {row[0]:.6f} m, PSV = {row[1]:.6f} m/s, PSA = {row[2]:.6f} m/s2")
```

```text
T = 0.5 s: SD = 0.004756 m, PSV = 0.059765 m/s, PSA = 0.751030 m/s2
T = 1.0 s: SD = 0.006071 m, PSV = 0.038145 m/s, PSA = 0.239670 m/s2
```

The shorter-period system has the larger pseudo acceleration for this record.
