//! Gerçek / hile kıyası: iki kare arasındaki ortalama fark ve en kötü 8x8 blok. Ortalama tek başına yetmez, küçük lekeyi saklar.
use crate::cizim::Cizer;
use anyhow::Result;
use serde_json::{json, Value};
#[derive(Clone, Copy)]
pub struct Fark { pub ort: f32, pub leke: f32, pub yer: [u32; 2] }
/// a ve b: RGBA, ilk satır en altta. Yer üstten sayılır.
pub fn fark(a: &[u8], b: &[u8], w: u32, h: u32) -> Fark {
    let (w, h) = (w as usize, h as usize); let mut top = 0u64; let (mut leke, mut yer) = (0u32, [0; 2]);
    for by in 0..h / 8 { for bx in 0..w / 8 { let mut t = [0u32; 3]; for y in by * 8..by * 8 + 8 { let s = (y * w + bx * 8) * 4; for (p, q) in a[s..s + 32].as_chunks::<4>().0.iter().zip(b[s..s + 32].as_chunks::<4>().0) { for k in 0..3 { t[k] += p[k].abs_diff(q[k]) as u32; } } }
        top += (t[0] + t[1] + t[2]) as u64; let m = t.into_iter().max().unwrap(); if m > leke { leke = m; yer = [bx as u32 * 8, (h - by * 8 - 8) as u32]; } } }
    Fark { ort: top as f32 / ((w / 8 * 8) * (h / 8 * 8) * 3) as f32, leke: leke as f32 / 64., yer }
}

/// Plan başına otomatik hile seçimi: aynı kare hilesiz de çizilir, sınırı aşan hile o planda kendiliğinden gevşetilir ya da kapanır
pub const LEKE: f32 = 40.; pub const ORT: f32 = 2.;
pub struct Sinav { duzey: Vec<usize>, olcum: Vec<(u32, String, Fark)> }
impl Sinav {
    pub fn yeni(desen: usize) -> Self { let mut duzey = vec![desen]; duzey.extend([4, 6].into_iter().filter(|d| *d > desen)); Self { duzey, olcum: vec![] } }
    pub fn kare(&mut self, c: &mut Cizer, b: &[u8], f: u32, w: u32, h: u32, yaz: impl Fn(&[u8], &str) -> Result<()>) -> Result<()> {
        let ger = c.tek(b, 0, false, false)?; let mut ilk = true; for (ad, dm, ao) in [("duman", true, false), ("ao", false, true)] { let d = fark(&ger, &c.tek(b, 0, dm, ao)?, w, h); self.olcum.push((f, ad.into(), d)); }
        for &k in &self.duzey { let r = c.tek(b, k, false, false)?; let d = fark(&ger, &r, w, h); self.olcum.push((f, format!("boya{k}"), d)); if ilk { yaz(&ger, "_gercek")?; yaz(&r, "_hileli")?; ilk = false; } } Ok(())
    }
    pub fn karar(&self) -> Value {
        let iyi = |ad: &str| self.olcum.iter().filter(|o| o.1 == ad).all(|o| o.2.leke <= LEKE && o.2.ort <= ORT); let desen = self.duzey.iter().copied().find(|k| iyi(&format!("boya{k}"))).unwrap_or(0);
        json!({ "desen": desen, "duman": iyi("duman"), "ao": iyi("ao"), "olcum": self.olcum.iter().map(|(f, ad, d)| json!([f, ad, (d.ort as f64 * 100.).round() / 100., d.leke.round(), d.yer])).collect::<Vec<_>>() })
    }
}
#[cfg(test)]
mod sina { use super::*;
    #[test] fn tek_blok_bulunur() { let (w, h) = (64u32, 32u32); let a = vec![10u8; (w * h * 4) as usize]; let mut b = a.clone(); for y in 0..8 { for x in 16..24 { b[((y * w + x) * 4 + 1) as usize] = 74; } } let f = fark(&a, &b, w, h); assert_eq!(f.leke, 64.); assert_eq!(f.yer, [16, 24]); assert!((f.ort - 64. * 64. / (64. * 32. * 3.)).abs() < 1e-4); }
}
