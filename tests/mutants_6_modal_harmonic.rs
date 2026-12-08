//! search
use ricemath_dynamics::newmark::newmark_bilinear;
use ricemath_dynamics::Sdof;

#[test]
fn search() {
    let mut found = 0;
    let mut s: u64 = 12345;
    let mut rnd = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 11) as f64) / ((1u64 << 53) as f64) };
    for _ in 0..200000 {
        let omega = 0.3 + 5.0 * rnd();
        let zeta = 0.2 * rnd();
        let h = if rnd() < 0.3 { 0.0 } else { rnd() };
        let dt = 0.01 + 0.5 * rnd();
        let p = [2.0 * rnd() - 1.0, 4.0 * rnd() - 2.0];
        let sys = Sdof::new(omega, zeta).unwrap();
        let mut el = [[0.0; 4]; 2];
        newmark_bilinear(&sys, 1e300, h, dt, &p, &mut el).unwrap();
        let fy = ((omega * omega) * el[1][0]).abs();
        if fy == 0.0 { continue; }
        let mut out = [[0.0; 4]; 2];
        newmark_bilinear(&sys, fy, h, dt, &p, &mut out).unwrap();
        if out[1].iter().zip(el[1].iter()).any(|(a, b)| a.to_bits() != b.to_bits()) {
            found += 1;
            if found < 4 { println!("omega={omega:e} zeta={zeta:e} h={h:e} dt={dt:e} p={p:?} el={:?} out={:?}", el[1], out[1]); }
        }
    }
    println!("found {found}");
}
