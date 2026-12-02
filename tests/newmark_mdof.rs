//! MDOF Newmark oracle replays and independent mechanical properties.
mod common;
use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof, newmark_mdof_work_len};
use ricemath_dynamics::{Error, Float, Sdof, newmark};

#[test]
fn scalar_matches_average_acceleration() {
    fn run<T: Float>(c: &common::Case) -> Result<Vec<T>, Error<T>> {
        let sys = Sdof::new(c.arg(0), c.arg(1))?;
        let mut out = vec![[T::ZERO; 3]; c.count(7) - usize::from(c.short())];
        newmark(&sys, c.arg(2), c.arg(3), c.arg(4), &c.record(c.count(7)), [c.arg(5), c.arg(6)], &mut out)?;
        Ok(out.into_iter().flatten().collect())
    }
    common::replay::<f64, _>("newmark", "average", run::<f64>);
    for dt in [0.01, 0.5] {
        let p: Vec<f64> = (0..200).map(|i| (f64::from(i) * dt).sin()).collect();
        let mut scalar = vec![[0.0; 3]; p.len()];
        newmark(&Sdof::new(2.0, 0.05).unwrap(), 0.5, 0.25, dt, &p, [0.1, -0.2], &mut scalar).unwrap();
        let mut out = vec![0.0; p.len() * 3];
        newmark_mdof(MdofMatrices { m: &[2.0], c: &[0.4], k: &[8.0] }, 1, dt, &p, [&[0.1], &[-0.2]], &mut vec![0.0; newmark_mdof_work_len(1)], &mut out).unwrap();
        for (a, b) in out.iter().zip(scalar.iter().flatten()) { assert!((a-b).abs() < 1e-10, "dt {dt} mdof {a} scalar {b}"); }
    }
}
