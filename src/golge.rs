//! Güneş gölgesi: basamak hesabı eski motorla (ortak.js gunesYap) aynı; duran her şey bir kez pişer, kutu taşınca yenilenir.
use crate::mat::{self, M4};
use crate::paket::{Bakis, Gunes, Yol};

/// ışık uzayında bir basamağın kutusu
#[derive(Clone, Copy, Debug)]
pub struct Kutu { pub l: M4, pub c: [f64; 3], pub r: f64, pub ust: f64, pub uzak: f64, pub tx: f64, pub k: [f32; 4] }
/// güneş yönünden ışık dönüşü (three.js lookAt)
pub fn isik_don(gp: [f64; 3]) -> M4 { let z = mat::birim(gp); let u = if z[1].abs() > 0.98 { [0., 0., 1.] } else { [0., 1., 0.] }; let x = mat::birim(mat::capraz(u, z)); let y = mat::capraz(z, x); [x[0], x[1], x[2], 0., y[0], y[1], y[2], 0., z[0], z[1], z[2], 0., 0., 0., 0., 1.] }
pub fn devrik(l: &M4) -> M4 { std::array::from_fn(|i| l[(i % 4) * 4 + i / 4]) }
pub fn basamaklar(g: &Gunes, dunya: &M4, fov: f64, en: f64, l: &M4, kay: [f64; 2]) -> [Kutu; 4] {
    let ileri = mat::birim(mat::yon(dunya, [0., 0., -1.])); let poz = [dunya[12], dunya[13], dunya[14]]; let th = (fov * std::f64::consts::PI / 360.).tan() * (1f64).hypot(en); let li = devrik(l); let mut on = 0.;
    std::array::from_fn(|i| { let uz = g.sinir[i]; let a = if i > 0 { on * 0.9 } else { 0. }; let (ra, rb) = (a * th, uz * th); let m = (((uz * uz + rb * rb) - (a * a + ra * ra)) / (2. * (uz - a))).max(a).min(uz); let r = (uz - m).hypot(rb).max((m - a).hypot(ra)); let tx = 2. * r / g.boy;
        let mut c = mat::nokta(&li, std::array::from_fn(|k| poz[k] + ileri[k] * m)); let ham = c; c[0] = (c[0] / tx).round() * tx + kay[0] * tx; c[1] = (c[1] / tx).round() * tx + kay[1] * tx; let der = r + if i < 2 { 220. } else { 2600. }; let _ = ham;
        let k = [if i > 0 { (on * 0.9) as f32 } else { -1e10 }, uz as f32, (uz * 0.9) as f32, (tx * 1.6) as f32]; on = uz; Kutu { l: *l, c, r, ust: c[2] + der - 0.1, uzak: c[2] + der - (der + r + if i < 2 { 60. } else { 1500. }), tx, k } }) }
/// dünya -> gölge kırpma uzayı (-1..1)
pub fn izdusum(l: &M4, cx: f64, cy: f64, r: f64, ust: f64, alt: f64) -> M4 { let li = devrik(l); let d = ust - alt; mat::carp(&[1. / r, 0., 0., 0., 0., 1. / r, 0., 0., 0., 0., -2. / d, 0., -cx / r, -cy / r, 2. * ust / d - 1., 1.], &li) }
/// kırpma -> doku (0..1), derinlik payı dünya metresi olarak eklenir
pub fn dokuya(p: &M4, pay: f64) -> M4 { mat::carp(&[0.5, 0., 0., 0., 0., 0.5, 0., 0., 0., 0., 0.5, 0., 0.5, 0.5, 0.5 + pay, 1.], p) }

#[derive(Clone, Copy, PartialEq)]
pub struct Pismis { pub cx: f64, pub cy: f64, pub r: f64, pub ust: f64, pub alt: f64, pub boy: u32, pub l: M4 }
impl Pismis {
    pub fn kapsar(&self, k: &Kutu) -> bool { let e = k.tx * 0.75; (k.c[0] - self.cx).abs() + k.r <= self.r + e && (k.c[1] - self.cy).abs() + k.r <= self.r + e && k.ust <= self.ust + 5. && k.uzak >= self.alt - 5. && 2. * self.r / self.boy as f64 <= k.tx * 1.06 && self.l.iter().zip(&k.l).all(|(a, b)| (a - b).abs() < 1e-9) }
    /// ileriye bakar: kutuyu, boyu %50'den fazla büyümeden kaç kareyi kapsayabiliyorsa o kadar açar
    pub fn planla(g: &Gunes, k: &Kutu, i: usize, kay: [f64; 2], ileri: &[Yol], azami: u32) -> Self {
        let (mut x0, mut x1, mut y0, mut y1, mut z0, mut z1) = (k.c[0] - k.r, k.c[0] + k.r, k.c[1] - k.r, k.c[1] + k.r, k.uzak, k.ust);
        for q in ileri { let b = basamaklar(g, &q.m, q.fov, q.en, &k.l, kay)[i]; let p = 2. * b.tx; if b.tx < k.tx * 0.95 { break; } let (a0, a1, b0, b1) = (x0.min(b.c[0] - b.r - p), x1.max(b.c[0] + b.r + p), y0.min(b.c[1] - b.r - p), y1.max(b.c[1] + b.r + p)); if (a1 - a0).max(b1 - b0) > azami as f64 * k.tx { break; } (x0, x1, y0, y1) = (a0, a1, b0, b1); z0 = z0.min(b.uzak); z1 = z1.max(b.ust); }
        let genis = (x1 - x0).max(y1 - y0); let boy = ((genis / k.tx / 128. - 1e-6).ceil() as u32 * 128).clamp(256, 4096); let r = (boy as f64 * k.tx / 2.).max(genis / 2.); Pismis { cx: (x0 + x1) / 2., cy: (y0 + y1) / 2., r, ust: z1 + 1., alt: z0 - 1., boy, l: k.l } }
    /// planın bütün gölge pencereleri, hep 0. kareden başlayarak: hangi kare istenirse istensin pencere (ve resim) aynı çıkar. (son kare + 1, pencere)
    pub fn pencereler(g: &Gunes, yol: &[Yol], l: &M4, kay: [f64; 2], i: usize) -> Vec<(usize, Self)> {
        let ku = |q: &Yol| basamaklar(g, &q.m, q.fov, q.en, l, kay)[i]; let (mut v, mut f): (Vec<(usize, Self, f64)>, usize) = (vec![], 0);
        while f < yol.len() { let k = ku(&yol[f]); let p = Self::planla(g, &k, i, kay, &yol[f..], 3072); let mut s = f + 1; while s < yol.len() && p.kapsar(&ku(&yol[s])) { s += 1; } v.push((s, p, k.tx)); f = s; }
        // hepsi aynı boyda: plan içinde ekran belleği yeniden ayrılmaz
        let boy = v.iter().map(|x| x.1.boy).max().unwrap_or(0); v.into_iter().map(|(s, p, tx)| (s, Self { boy, r: p.r.max(boy as f64 * tx / 2.), ..p })).collect() }
    pub fn izd(&self) -> M4 { izdusum(&self.l, self.cx, self.cy, self.r, self.ust, self.alt) }
}
pub fn pay(g: &Gunes, k: &Kutu, aralik: f64) -> f64 { g.bias * (k.ust - k.uzak) / aralik }
pub fn isik_yonleri(b: &Bakis) -> ([f64; 3], [f64; 3]) { let d = mat::birim(b.gp); (d, mat::birim(mat::yon(&b.gor, d))) }
#[cfg(test)]
mod sina { use super::*;
    fn g() -> Gunes { Gunes { sinir: [9., 45., 260., 4200.], boy: 2048., bias: -4e-5, yar: 1., guc: 1. } }
    #[test] fn izdusum_kutu_kenari() { let l = isik_don([300., 700., 200.]); let p = izdusum(&l, 3., -2., 10., 50., -20.); for (q, bek) in [([13., 8., 50.], [1., 1., -1.]), ([-7., -12., -20.], [-1., -1., 1.])] { let w = mat::nokta(&l, q); let n = mat::nokta(&p, w); for k in 0..3 { assert!((n[k] - bek[k]).abs() < 1e-9, "{n:?}"); } } }
    #[test] fn pencere_baslangictan_bagimsiz() { let l = isik_don([300., 700., 200.]); let g = g(); let yol: Vec<Yol> = (0..160).map(|i| { let mut m = mat::BIR; m[12] = i as f64 * 1.7; m[13] = 1200.; m[14] = -(i as f64) * 0.6; Yol { m, fov: 30., en: 16. / 9. } }).collect(); for i in 0..4 { let v = Pismis::pencereler(&g, &yol, &l, [0.2, -0.3], i); assert_eq!(v.last().unwrap().0, 160); let mut b = 0; for (s, p) in &v { for q in &yol[b..*s] { assert!(p.kapsar(&basamaklar(&g, &q.m, q.fov, q.en, &l, [0.2, -0.3])[i])); } b = *s; } } }
    #[test] fn duran_kamera_tek_pisirme() { let l = isik_don([300., 700., 200.]); let mut m = mat::BIR; m[12] = 100.; m[13] = 1200.; let g = g(); let yol: Vec<Yol> = (0..100).map(|i| { let mut q = m; q[12] += (i as f64 * 0.1).sin() * 0.02; Yol { m: q, fov: 30., en: 16. / 9. } }).collect(); for i in 0..4 { let k = basamaklar(&g, &m, 30., 16. / 9., &l, [0.2, -0.3])[i]; let p = Pismis::planla(&g, &k, i, [0.2, -0.3], &yol, 3072); assert!(p.boy <= 2304, "boy {}", p.boy); for q in &yol { assert!(p.kapsar(&basamaklar(&g, &q.m, 30., 16. / 9., &l, [0.2, -0.3])[i])); } } }
}
