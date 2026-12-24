//! probe
use ricemath_dynamics::harmonic::{resonance_peak_u, harmonic_response_propagate};
use ricemath_dynamics::uncertain::Measured;
use ricemath_dynamics::resonance_peak;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [ratio, amp] = resonance_peak(0.05_f64)?;
    println!("plain {ratio} {amp}");
    let r = resonance_peak_u(Measured::new(0.05_f64, 0.002)?)?;
    match r.ratio { Ok(x)=>println!("ratio {:.4} +/- {:.4}", x.value, x.std_dev), Err(e)=>println!("{e}") }
    match r.amplification { Ok(x)=>println!("amp {:.3} +/- {:.3}", x.value, x.std_dev), Err(e)=>println!("{e}") }
    for (z,s) in [(0.05,0.03),(0.7071,0.01),(0.7,0.005)] {
        let r = resonance_peak_u(Measured::new(z, s)?)?;
        match r.ratio { Ok(x)=>println!("{z} ratio {}", x), Err(e)=>println!("{z} ratio {e}") }
        match r.amplification { Ok(x)=>println!("{z} amp {}", x), Err(e)=>println!("{z} amp {e}") }
    }
    let p = harmonic_response_propagate([0.05_f64,0.9],[0.005,0.05],None)?;
    println!("{:?}", p.outputs[0]);
    let c = [[1.0,0.8],[0.8,1.0]];
    let p2 = harmonic_response_propagate([0.05_f64,0.9],[0.005,0.05],Some(&c))?;
    println!("{:?}", p2.outputs[0]);
    println!("{:?}", p2.gradients[0]);
    Ok(())
}
