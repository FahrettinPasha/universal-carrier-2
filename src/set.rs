//! Film seti: sahnedeki her şey küçük parçalara (örnek ya da üçgen kümesi) ayrılır; kameranın ya da gölgenin görmediği hiç çizilmez.
use crate::mat;
use crate::paket::{kure_tasi, Sahne};
use rayon::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tur { Ornek, Kume, Oyuncu, Efekt }
/// tek çizim birimi: nesne × malzeme parçası
pub struct Cz { pub nes: usize, pub mal: usize, pub tur: Tur, pub bas: usize, pub n: usize, pub ek_ix: bool, pub ix: u32, pub kac: u32 }
#[derive(Default)]
pub struct Set { pub x: Vec<f32>, pub y: Vec<f32>, pub z: Vec<f32>, pub r: Vec<f32>, pub kume: Vec<[u32; 2]>, pub ek_ix: Vec<u32>, pub cz: Vec<Cz> }

fn yay(v: u32) -> u32 { let mut x = v & 0x3ff; x = (x | (x << 16)) & 0x30000ff; x = (x | (x << 8)) & 0x300f00f; x = (x | (x << 4)) & 0x30c30c3; (x | (x << 2)) & 0x9249249 }
pub const KUME: usize = 768;
impl Set {
    fn ekle(&mut self, k: [f64; 4]) { self.x.push(k[0] as f32); self.y.push(k[1] as f32); self.z.push(k[2] as f32); self.r.push((k[3] * 1.02 + 0.05) as f32); }
    pub fn kur(s: &Sahne) -> Self {
        let mut t = Set::default();
        for (ni, q) in s.nes.iter().enumerate() { let g = &s.geo[q.geo]; let Some(poz) = g.oz.get("position") else { continue }; let tam = g.ix.map(|i| i.1).unwrap_or(g.n);
            for p in &q.parca { let duran = !(q.dev || q.efekt); /* büyüyen hat, uzayan iz: çizilen aralık her alt karede ayrıca gelir, burada bütünü alınır */ let bas = if duran { p.bas.max(q.ds) } else { p.bas }; let mut son = if p.n >= 0 { p.bas + p.n as u32 } else { tam }.min(tam); if duran && q.dc >= 0 { son = son.min(q.ds + q.dc as u32); } if son <= bas { continue; } let kac = son - bas; let cz = |tur, b, n, ek_ix, ix| Cz { nes: ni, mal: p.mal, tur, bas: b, n, ek_ix, ix, kac };
                if q.efekt { t.cz.push(cz(Tur::Efekt, 0, 1, false, bas)); continue; }
                if q.dev { t.cz.push(cz(Tur::Oyuncu, 0, q.ornek.as_ref().map(|o| o.n as usize).unwrap_or(1), false, bas)); continue; }
                if let Some(o) = &q.ornek { let b = t.x.len(); let m = s.floatlar(o.yer, o.n as usize * 16); let n = if q.kac >= 0 { q.kac as usize } else { o.n as usize }.min(o.n as usize); for i in 0..n { let w = mat::carp(&q.m, &mat::f64ye(&m[i * 16..i * 16 + 16])); t.ekle(kure_tasi(&w, &g.kure)); } t.cz.push(cz(Tur::Ornek, b, n, false, bas)); continue; }
                let b = t.x.len(); if (kac as usize) < KUME * 3 * 2 || g.ix.is_none() { t.ekle(if q.tam { [0., 0., 0., 1e9] } else { kure_tasi(&q.m, &g.kure) }); t.kume.resize(t.x.len(), [0, 0]); t.kume[b] = [bas, kac]; t.cz.push(cz(Tur::Kume, b, 1, false, bas)); continue; }
                // büyük ağ: üçgenler uzayda yan yana gelecek biçimde sıralanıp kümelenir
                let v = s.floatlar(poz.yer, (poz.n * poz.k) as usize); let k = poz.k as usize; let ix = s.sayilar(g.ix.unwrap().0 + bas as u64 * 4, kac as usize); let pt = |i: u32| { let j = i as usize * k; [v[j], v[j + 1], v[j + 2]] };
                let kr = g.kure; let ol = 1023. / (2. * kr[3].max(1e-6)); let mut u: Vec<(u32, u32)> = (0..ix.len() / 3).into_par_iter().map(|i| { let q = [pt(ix[i * 3]), pt(ix[i * 3 + 1]), pt(ix[i * 3 + 2])]; let c: [u32; 3] = std::array::from_fn(|a| (((q[0][a] + q[1][a] + q[2][a]) as f64 / 3. - kr[a] + kr[3]) * ol).clamp(0., 1023.) as u32); (yay(c[0]) | yay(c[1]) << 1 | yay(c[2]) << 2, i as u32) }).collect(); u.par_sort_unstable();
                let ebas = t.ek_ix.len(); t.ek_ix.extend(u.iter().flat_map(|&(_, i)| { let i = i as usize * 3; [ix[i], ix[i + 1], ix[i + 2]] }));
                let ks: Vec<[f64; 4]> = t.ek_ix[ebas..].par_chunks(KUME * 3).map(|c| kure_tasi(&q.m, &crate::paket::kure(c.iter().map(|&i| pt(i))))).collect(); t.kume.resize(t.x.len(), [0, 0]); let mut o = ebas as u32; for (i, k) in ks.iter().enumerate() { t.ekle(if q.tam { [0., 0., 0., 1e9] } else { *k }); let n = ((KUME * 3) as u32).min(kac / 3 * 3 - (i * KUME * 3) as u32); t.kume.push([o, n]); o += n; } t.cz.push(cz(Tur::Kume, b, ks.len(), true, ebas as u32)); } }
        t.kume.resize(t.x.len(), [0, 0]); t }
    /// görünenleri işaretler: 6 düzlemin içinde ve enaz yarıçaptan büyük olanlar
    pub fn ele(&self, d: &[[f32; 4]; 6], enaz: f32, o: &mut [u8]) { const P: usize = 4096; o.par_chunks_mut(P).enumerate().for_each(|(k, o)| { let a = k * P; let n = o.len(); let (x, y, z, r) = (&self.x[a..a + n], &self.y[a..a + n], &self.z[a..a + n], &self.r[a..a + n]); crate::asm::ele(x, y, z, r, d, enaz, o); }); }
}
pub fn gorur(d: &[[f32; 4]; 6], k: &[f64; 4]) -> bool { d.iter().all(|q| q[0] as f64 * k[0] + q[1] as f64 * k[1] + q[2] as f64 * k[2] + q[3] as f64 >= -k[3]) }
