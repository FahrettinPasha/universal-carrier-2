//! Küçük matris takımı (sütun öncelikli, three.js ile aynı düzen).
pub type M4 = [f64; 16];
pub const BIR: M4 = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
pub fn carp(a: &M4, b: &M4) -> M4 { let mut o = [0.; 16]; for c in 0..4 { for r in 0..4 { o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum(); } } o }
pub fn nokta(m: &M4, p: [f64; 3]) -> [f64; 3] { let mut o = [0.; 3]; for (r, q) in o.iter_mut().enumerate() { *q = m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]; } o }
pub fn yon(m: &M4, p: [f64; 3]) -> [f64; 3] { let mut o = [0.; 3]; for (r, q) in o.iter_mut().enumerate() { *q = m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2]; } o }
pub fn birim(a: [f64; 3]) -> [f64; 3] { let l = nok(a, a).sqrt().max(1e-300); [a[0] / l, a[1] / l, a[2] / l] }
pub fn nok(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn capraz(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn det3(m: &M4) -> f64 { nok([m[0], m[1], m[2]], capraz([m[4], m[5], m[6]], [m[8], m[9], m[10]])) }
pub fn ters(m: &M4) -> M4 { // genel 4x4 ters
    let mut a = *m; let mut o = BIR; for c in 0..4 { let p = (c..4).max_by(|&x, &y| a[c * 4 + x].abs().total_cmp(&a[c * 4 + y].abs())).unwrap(); if p != c { for k in 0..4 { a.swap(k * 4 + c, k * 4 + p); o.swap(k * 4 + c, k * 4 + p); } } let d = a[c * 4 + c]; if d == 0. { return BIR; } for k in 0..4 { a[k * 4 + c] /= d; o[k * 4 + c] /= d; } for r in 0..4 { if r != c { let f = a[c * 4 + r]; if f != 0. { for k in 0..4 { a[k * 4 + r] -= f * a[k * 4 + c]; o[k * 4 + r] -= f * o[k * 4 + c]; } } } } } o }
/// normal matrisi: ters-devrik 3x3 (dünya)
pub fn normal(m: &M4) -> [f32; 9] { let (a, b, c) = ([m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]); let d = det3(m); let k = if d == 0. { 0. } else { 1. / d }; let (x, y, z) = (capraz(b, c), capraz(c, a), capraz(a, b)); [x[0] * k, x[1] * k, x[2] * k, y[0] * k, y[1] * k, y[2] * k, z[0] * k, z[1] * k, z[2] * k].map(|v| v as f32) }
pub fn f32ye(m: &M4) -> [f32; 16] { m.map(|x| x as f32) }
pub fn f64ye(m: &[f32]) -> M4 { std::array::from_fn(|i| m[i] as f64) }
pub fn olcek(m: &M4) -> f64 { (0..3).map(|c| nok([m[c * 4], m[c * 4 + 1], m[c * 4 + 2]], [m[c * 4], m[c * 4 + 1], m[c * 4 + 2]])).fold(0., f64::max).sqrt() }
/// görüş matrisinden 6 düzlem (içeri bakan, birim normal): xyz·n + d >= 0 içeride
pub fn duzlemler(vp: &M4) -> [[f32; 4]; 6] { let s = |r: usize| [vp[r], vp[4 + r], vp[8 + r], vp[12 + r]]; let w = s(3); let mut o = [[0f32; 4]; 6]; for (i, q) in o.iter_mut().enumerate() { let a = s(i / 2); let k = if i % 2 == 0 { 1. } else { -1. }; let p: [f64; 4] = std::array::from_fn(|j| w[j] + k * a[j]); let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt().max(1e-30); *q = p.map(|x| (x / l) as f32); } o }
#[cfg(test)]
mod sina { use super::*;
    #[test] fn ters_carpim_birim() { let m = [2., 1., 0., 0., -1., 3., 0.5, 0., 0., 0.2, 1.5, 0., 10., -4., 7., 1.]; let b = carp(&m, &ters(&m)); for i in 0..16 { assert!((b[i] - BIR[i]).abs() < 1e-12); } }
    #[test] fn dondurulmus_kosegen() { let p = [0., 0., 0., 1., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.]; let b = carp(&p, &ters(&p)); for i in 0..16 { assert!((b[i] - BIR[i]).abs() < 1e-12); } }
}
