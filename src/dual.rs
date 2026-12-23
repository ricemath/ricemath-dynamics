//! Private forward-mode derivatives for the free vibration and the pulse responses.
//!
//! `D` is a value with its exact partial derivatives. The functions here repeat the formulas of
//! `free.rs` and `pulse.rs` in `f64`; a comparison reads the value and picks one branch, and the
//! derivative of that branch is carried. The seam driver `run` evaluates both sides of a seam.

use crate::float::Float;
use crate::uncertain::{
    Field, PropagatedMany, Unavailable, UncertainError, Warning, field, first, near, variance,
};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value and its derivatives with respect to `N` inputs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct D<const N: usize> {
    pub v: f64,
    pub g: [f64; N],
}

fn lin<const N: usize>(a: f64, x: &[f64; N], b: f64, y: &[f64; N]) -> [f64; N] {
    let mut o = [0.0; N];
    for ((o, p), q) in o.iter_mut().zip(x).zip(y) {
        *o = a * p + b * q;
    }
    o
}

impl<const N: usize> D<N> {
    pub(crate) fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    fn unary(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: lin(slope, &self.g, 0.0, &self.g),
        }
    }
    pub(crate) fn exp(self) -> Self {
        let e = Float::exp(self.v);
        self.unary(e, e)
    }
    pub(crate) fn sin(self) -> Self {
        self.unary(Float::sin(self.v), Float::cos(self.v))
    }
    pub(crate) fn cos(self) -> Self {
        self.unary(Float::cos(self.v), -Float::sin(self.v))
    }
    pub(crate) fn sqrt(self) -> Self {
        let s = Float::sqrt(self.v);
        self.unary(s, 0.5 / s)
    }
    pub(crate) fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    /// `atan2(self, x)`.
    pub(crate) fn atan2(self, x: Self) -> Self {
        let den = x.v * x.v + self.v * self.v;
        Self {
            v: Float::atan2(self.v, x.v),
            g: lin(x.v / den, &self.g, -self.v / den, &x.g),
        }
    }
}

impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            g: lin(1.0, &self.g, 1.0, &o.g),
        }
    }
}
impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            g: lin(1.0, &self.g, -1.0, &o.g),
        }
    }
}
impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            g: lin(o.v, &self.g, self.v, &o.g),
        }
    }
}
impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let v = self.v / o.v;
        Self {
            v,
            g: lin(1.0 / o.v, &self.g, -v / o.v, &o.g),
        }
    }
}
impl<const N: usize> Neg for D<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            g: lin(-1.0, &self.g, 0.0, &self.g),
        }
    }
}

/// The inputs as variables: input `i` has the derivative 1 with respect to itself.
pub(crate) fn inputs<const N: usize>(vals: [f64; N]) -> [D<N>; N] {
    let mut out = [D::<N>::c(0.0); N];
    for (i, (o, v)) in out.iter_mut().zip(vals).enumerate() {
        o.v = v;
        for (j, g) in o.g.iter_mut().enumerate() {
            *g = if i == j { 1.0 } else { 0.0 };
        }
    }
    out
}

/// Which side of each seam a formula takes: -1 below, +1 above, 0 as the value decides.
#[derive(Clone, Copy)]
pub(crate) struct Sides {
    pub a: i8,
    pub b: i8,
}

/// The branch `x <= y`, or the side that is forced.
fn le(side: i8, x: f64, y: f64) -> bool {
    match side {
        0 => x <= y,
        s => s < 0,
    }
}

const C_SERIES: [f64; 7] = [2.0, 12.0, 30.0, 56.0, 90.0, 132.0, 182.0];
const S_SERIES: [f64; 7] = [6.0, 20.0, 42.0, 72.0, 110.0, 156.0, 210.0];

/// The free vibration `[u, v, a]` (`free.rs`). `side` -1 forces the series, +1 the closed form.
pub(crate) fn free_d<const N: usize>(
    w: D<N>,
    z: D<N>,
    u0: D<N>,
    v0: D<N>,
    t: D<N>,
    side: i8,
) -> [D<N>; 3] {
    let c = D::<N>::c;
    let s = z * w;
    let b2 = w * w * ((c(1.0) - z) * (c(1.0) + z));
    let series = match side {
        0 => b2.v.abs() * t.v * t.v < 0.0625,
        m if m < 0 => true,
        _ => b2.v == 0.0,
    };
    let (ec, es) = if series {
        let e = (-(s * t)).exp();
        let y = -(b2 * t * t);
        let cs = C_SERIES
            .iter()
            .rev()
            .fold(c(1.0), |acc, d| c(1.0) + y / c(*d) * acc);
        let ss = S_SERIES
            .iter()
            .rev()
            .fold(c(1.0), |acc, d| c(1.0) + y / c(*d) * acc);
        (e * cs, e * (t * ss))
    } else if b2.v > 0.0 {
        let b = b2.sqrt();
        let e = (-(s * t)).exp();
        (e * (b * t).cos(), e * ((b * t).sin() / b))
    } else {
        let b = w * ((z - c(1.0)) * (z + c(1.0))).sqrt();
        let slow = w * w / (s + b);
        let es = (-(slow * t)).exp();
        let ef = (-((s + b) * t)).exp();
        ((es + ef) / c(2.0), (es - ef) / (c(2.0) * b))
    };
    let u = ec * u0 + es * (v0 + s * u0);
    let v = ec * v0 - es * (s * v0 + w * w * u0);
    let a = -(c(2.0) * s * v) - w * w * u;
    [u, v, a]
}

/// `[u, v]` of the unit step from rest.
pub(crate) fn step_d<const N: usize>(w: D<N>, z: D<N>, t: D<N>) -> [D<N>; 2] {
    let c = D::<N>::c;
    let [u, v, _] = free_d(w, z, c(-1.0), c(0.0), t, 0);
    [c(1.0) + u, v]
}

/// The kind of pulse of a four-input response (`omega`, `zeta`, shape time, `t`).
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Rectangular,
    Ramp,
    HalfSine,
    Triangular,
}

pub(crate) fn rect_d<const N: usize>(w: D<N>, z: D<N>, td: D<N>, t: D<N>, sd: Sides) -> [D<N>; 2] {
    if le(sd.a, t.v, td.v) {
        return step_d(w, z, t);
    }
    let [u1, v1] = step_d(w, z, td);
    let [u, v, _] = free_d(w, z, u1, v1, t - td, 0);
    [u, v]
}

pub(crate) fn ramp_d<const N: usize>(w: D<N>, z: D<N>, tr: D<N>, t: D<N>, a: i8) -> [D<N>; 2] {
    let c = D::<N>::c;
    if le(a, t.v, tr.v) {
        let [u, v, _] = free_d(w, z, c(2.0) * z / (w * tr), -(c(1.0) / tr), t, 0);
        return [(t - c(2.0) * z / w) / tr + u, c(1.0) / tr + v];
    }
    let [u1, v1] = ramp_d(w, z, tr, tr, -1);
    let [u, v, _] = free_d(w, z, u1 - c(1.0), v1, t - tr, 0);
    [c(1.0) + u, v]
}

fn half_sine_forced_d<const N: usize>(w: D<N>, z: D<N>, td: D<N>, t: D<N>) -> [D<N>; 2] {
    let c = D::<N>::c;
    let wd = c(core::f64::consts::PI) / td;
    let r = wd / w;
    let d = (c(1.0) - r) * (c(1.0) + r);
    let q = c(2.0) * z * r;
    let rd = c(1.0) / (d * d + q * q).sqrt();
    let phase = q.atan2(d);
    let [uf, vf, _] = free_d(w, z, rd * phase.sin(), -(rd * wd * phase.cos()), t, 0);
    let arg = wd * t - phase;
    [rd * arg.sin() + uf, rd * wd * arg.cos() + vf]
}

pub(crate) fn half_sine_d<const N: usize>(
    w: D<N>,
    z: D<N>,
    td: D<N>,
    t: D<N>,
    sd: Sides,
) -> [D<N>; 2] {
    let below = le(sd.a, t.v, td.v);
    let [u1, v1] = half_sine_forced_d(w, z, td, if below { t } else { td });
    if below {
        return [u1, v1];
    }
    let [u, v, _] = free_d(w, z, u1, v1, t - td, 0);
    [u, v]
}

pub(crate) fn triangular_d<const N: usize>(
    w: D<N>,
    z: D<N>,
    td: D<N>,
    t: D<N>,
    sd: Sides,
) -> [D<N>; 2] {
    let c = D::<N>::c;
    let h = td * c(0.5);
    if le(sd.a, t.v, h.v) {
        return ramp_d(w, z, h, t, -1);
    }
    let b = -(c(1.0) / h);
    let k = c(2.0) * z * b / w;
    let [u1, v1] = ramp_d(w, z, h, h, -1);
    let below = le(sd.b, t.v, td.v);
    let s = if below { t } else { td } - h;
    let [uf, vf, _] = free_d(w, z, u1 - (c(1.0) - k), v1 - b, s, 0);
    let (u2, v2) = (c(1.0) + b * s - k + uf, b + vf);
    if below {
        return [u2, v2];
    }
    let [u, v, _] = free_d(w, z, u2, v2, t - td, 0);
    [u, v]
}

/// A seam: the decision quantity `q` (the seam is at `q = 0`), the value of the variable
/// `t` at the seam, and the name for the warning.
#[derive(Clone, Copy)]
pub(crate) struct Seam<const N: usize> {
    pub q: D<N>,
    pub thr: f64,
    pub name: &'static str,
}

type Corr<const N: usize> = Option<[[f64; N]; N]>;

fn std_of<const N: usize>(d: &D<N>, u: &[f64; N], r: Option<&[[f64; N]; N]>) -> f64 {
    variance(&d.g, u, r).max(0.0).sqrt()
}

/// The point `x` moved by 2 standard deviations of each input, by a sign pattern.
fn shift_box<const N: usize>(x: &[D<N>; N], u: &[f64; N], pattern: usize) -> [D<N>; N] {
    let mut xs = *x;
    for (i, (xi, ui)) in xs.iter_mut().zip(u).enumerate() {
        let even = i % 2 == 0;
        let alt = if even { 1.0 } else { -1.0 };
        let sign = match pattern {
            0 => 0.0,
            1 => 1.0,
            2 => -1.0,
            3 => alt,
            _ => -alt,
        };
        xi.v += sign * 2.0 * ui;
    }
    xs
}

/// The step of each output across the near seams, at the seam position of `t_idx`.
fn seam_steps<const N: usize, const K: usize, F>(
    x: &[D<N>; N],
    t_idx: usize,
    seams: [(Option<Seam<N>>, bool); 2],
    eval: &F,
) -> [f64; K]
where
    F: Fn(&[D<N>; N], Sides) -> [D<N>; K],
{
    let mut steps = [0.0_f64; K];
    for (k, (s, n)) in seams.into_iter().enumerate() {
        let Some(s) = s.filter(|_| n) else { continue };
        let mut x2 = *x;
        if let Some(tt) = x2.get_mut(t_idx) {
            tt.v = s.thr;
        }
        let side = |m: i8| {
            if k == 0 {
                Sides { a: m, b: 0 }
            } else {
                Sides { a: 0, b: m }
            }
        };
        let (lo, hi) = (eval(&x2, side(-1)), eval(&x2, side(1)));
        for ((st, l), h) in steps.iter_mut().zip(lo).zip(hi) {
            *st += (l.v - h.v).abs();
        }
    }
    steps
}

type FieldCtx<'a, const N: usize> = (&'a [f64; N], Option<&'a [[f64; N]; N]>, Option<Warning>);

/// The outputs away from every seam: the full gradient of the one formula.
fn plain_fields<T: Float, const N: usize, const K: usize>(
    outputs: &mut [Field<T>; K],
    gradients: &mut [[T; N]; K],
    plain: [T; K],
    auto: &[D<N>; K],
    (u, r, warn): FieldCtx<'_, N>,
) {
    for (((out, gr), p), a) in outputs
        .iter_mut()
        .zip(gradients.iter_mut())
        .zip(plain)
        .zip(auto)
    {
        match field(p, &a.g, u, r, warn) {
            Ok((o, g)) => {
                *out = Ok(o);
                *gr = g;
            }
            Err(e) => *out = Err(e),
        }
    }
}

/// Calculates the outputs with the seam rules: a corner gives `u + s` with the warning, a jump
/// makes the output unavailable. `t_idx` is the input that moves to the seam for the step.
pub(crate) fn run<T: Float, const N: usize, const K: usize, F>(
    x: [D<N>; N],
    plain: [T; K],
    ur: (&[f64; N], &Corr<N>),
    t_idx: usize,
    seams: [Option<Seam<N>>; 2],
    warn: Option<Warning>,
    eval: F,
) -> Result<PropagatedMany<T, N, K>, UncertainError<T>>
where
    F: Fn(&[D<N>; N], Sides) -> [D<N>; K],
{
    let (u, rm) = ur;
    let r = rm.as_ref();
    let is_near = |s: &Option<Seam<N>>| {
        s.as_ref().is_some_and(|s| {
            let sd = std_of(&s.q, u, r);
            sd > 0.0 && s.q.v.abs() <= 2.0 * sd
        })
    };
    let [s0, s1] = seams;
    let (n0, n1) = (is_near(&s0), is_near(&s1));
    let auto = eval(&x, Sides { a: 0, b: 0 });
    let mut outputs: [Field<T>; K] = [Err(Unavailable { reason: "" }); K];
    let mut gradients = [[T::ZERO; N]; K];
    if !n0 && !n1 {
        plain_fields(&mut outputs, &mut gradients, plain, &auto, (u, r, warn));
    } else {
        let opt = |n: bool| if n { [-1_i8, 1] } else { [0, 0] };
        let ([a0, a1], [b0, b1]) = (opt(n0), opt(n1));
        let combos = [(a0, b0), (a0, b1), (a1, b0), (a1, b1)];
        let steps = seam_steps(&x, t_idx, [(s0, n0), (s1, n1)], &eval);
        let name = s0
            .filter(|_| n0)
            .or(s1.filter(|_| n1))
            .map_or("t", |s| s.name);
        // The slope of a side can change fast near a seam (a kink of second order), so the
        // gradient of each side is also taken at points of the 2 std_dev box.
        let shifted = |pattern: usize| shift_box(&x, u, pattern);
        let all: [[D<N>; K]; 20] = core::array::from_fn(|i| {
            let (a, b) = combos.get(i / 5).copied().unwrap_or((0, 0));
            eval(&shifted(i % 5), Sides { a, b })
        });
        for (j, ((out, gr), p)) in outputs
            .iter_mut()
            .zip(gradients.iter_mut())
            .zip(plain)
            .enumerate()
        {
            let mut best: Option<D<N>> = None;
            let mut big = -1.0_f64;
            for combo in &all {
                if let Some(d) = combo.get(j) {
                    let sd = std_of(d, u, r);
                    if sd > big {
                        big = sd;
                        best = Some(*d);
                    }
                }
            }
            let (Some(d), Some(st)) = (best, steps.get(j)) else {
                continue;
            };
            let floor = 1e-12 * (1.0 + auto.get(j).map_or(0.0, |a| a.v.abs()));
            let step = if *st <= floor { 0.0 } else { *st };
            if step > 0.01 * big {
                *out = Err(Unavailable {
                    reason: "the output jumps across a seam within 2 std_dev of the nominal point",
                });
                continue;
            }
            let scale = if big > 0.0 { (big + step) / big } else { 1.0 };
            let g = lin(scale, &d.g, 0.0, &d.g);
            match field(p, &g, u, r, first([warn, Some(near(name))])) {
                Ok((o, gx)) => {
                    *out = Ok(o);
                    *gr = gx;
                }
                Err(e) => *out = Err(e),
            }
        }
    }
    if outputs.iter().all(Result::is_err) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no output is available at this point",
        }));
    }
    Ok(PropagatedMany { outputs, gradients })
}
