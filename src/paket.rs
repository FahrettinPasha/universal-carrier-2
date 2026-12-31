//! Köprüden gelen sahne dökümü ve alt kare değişimleri.
use crate::mat::{self, M4};
use anyhow::{bail, ensure, Context, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Oz { pub yer: u64, pub k: u32, pub n: u32 }
pub struct Geo { pub n: u32, pub oz: HashMap<String, Oz>, pub ix: Option<(u64, u32)>, pub kure: [f64; 4], pub canli: HashMap<String, Arc<Vec<f32>>> }
pub struct Parca { pub mal: usize, pub bas: u32, pub n: i64 }
pub struct Ornek { pub yer: u64, pub n: u32, pub renk: Option<u64>, pub canli: Option<Arc<Vec<f32>>>, pub canli_renk: Option<Arc<Vec<f32>>> }
pub struct Nes { pub ad: String, pub geo: usize, pub parca: Vec<Parca>, pub efekt: bool, /// köşe hesabı kameraya bağlı değil (gökyüzü): kadraj elemesine girmez
    pub tam: bool, pub golge_at: bool, pub golge_al: bool, pub sira: i32, pub isk: Option<usize>, pub bag: M4, pub ayri: bool, pub ornek: Option<Ornek>, pub dev: bool, pub m: M4, pub gor: bool, pub kac: i64, pub ds: u32, pub dc: i64 }
pub struct Mal { pub prog: usize, pub deger: Vec<f32>, pub yuz: u8, pub golge_yuz: Option<u8>, pub saydam: bool, pub karis: [i64; 4], pub dt: bool, pub dy: bool, pub df: i64, pub po: Option<[f32; 2]>, pub at: f32, pub kim: i32, pub harita: i32, pub hd: Option<[f32; 9]>, pub goster: bool, pub tip: String, /// iki yüzlü saydam: önce arka, sonra ön yüz
    pub cift: bool }
#[derive(Clone, Copy, Default)]
pub struct Nokta { pub p: [f32; 3], pub r: [f32; 3], pub uz: f32, pub az: f32 }
#[derive(Clone)]
pub struct Bakis { pub dunya: M4, pub gor: M4, pub izd: M4, pub fov: f64, pub en: f64, pub gunes: bool, pub gp: [f64; 3], pub kay: [f64; 2], pub gr: [f32; 3], pub nokta: Vec<Nokta> }
pub struct Gunes { pub sinir: [f64; 4], pub boy: f64, pub bias: f64, pub yar: f32, pub guc: f32 }
pub struct Yol { pub m: M4, pub fov: f64, pub en: f64 }
pub struct Sahne { pub w: u32, pub h: u32, pub geo: Vec<Geo>, pub mal: Vec<Mal>, pub isk: Vec<Vec<f32>>, pub nes: Vec<Nes>, pub gunes: Option<Gunes>, pub nokta: usize, pub veri: Vec<u8>, pub veri_bas: usize, pub yol: Vec<Yol>, pub baslik: Value }

fn f(v: &Value) -> f64 { v.as_f64().unwrap_or(0.) }
fn dizi<const N: usize>(v: &Value) -> [f64; N] { std::array::from_fn(|i| f(&v[i])) }
impl Sahne {
    pub fn veri(&self) -> &[u8] { &self.veri[self.veri_bas..] }
    pub fn floatlar(&self, yer: u64, n: usize) -> Vec<f32> { self.veri()[yer as usize..yer as usize + n * 4].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() }
    pub fn sayilar(&self, yer: u64, n: usize) -> Vec<u32> { self.veri()[yer as usize..yer as usize + n * 4].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect() }
    pub fn oku(govde: Vec<u8>) -> Result<Self> {
        let n = u32::from_le_bytes(govde[..4].try_into()?) as usize; let j: Value = serde_json::from_slice(&govde[4..4 + n])?; let l = |k: &str| j[k].as_array().cloned().with_context(|| k.to_string());
        let geo = l("geo")?.iter().map(|g| { let oz: HashMap<String, Oz> = g["oz"].as_object().unwrap().iter().map(|(k, q)| (k.clone(), Oz { yer: q["yer"].as_u64().unwrap(), k: f(&q["k"]) as u32, n: f(&q["n"]) as u32 })).collect(); Geo { n: f(&g["n"]) as u32, oz, ix: g["ix"].as_object().map(|q| (q["yer"].as_u64().unwrap(), f(&q["n"]) as u32)), kure: [0.; 4], canli: HashMap::new() } }).collect();
        let mal = l("mal")?.iter().map(|m| Mal { prog: f(&m["prog"]) as usize, deger: m["deger"].as_array().unwrap().iter().map(|x| f(x) as f32).collect(), yuz: f(&m["yuz"]) as u8, golge_yuz: m["golgeYuz"].as_u64().map(|x| x as u8), saydam: f(&m["saydam"]) != 0., karis: ["karis", "bs", "bd", "be"].map(|k| m[k].as_i64().unwrap_or(0)), dt: f(&m["dt"]) != 0., dy: f(&m["dy"]) != 0., df: m["df"].as_i64().unwrap_or(3), po: m["po"].as_array().map(|p| [f(&p[0]) as f32, f(&p[1]) as f32]), at: f(&m["at"]) as f32, kim: m["kim"].as_i64().unwrap_or(-1) as i32, harita: m["harita"].as_i64().unwrap_or(-1) as i32, hd: m["hd"].is_array().then(|| dizi::<9>(&m["hd"]).map(|x| x as f32)), goster: f(&m["goster"]) != 0., cift: f(&m["cift"]) != 0., tip: m["tip"].as_str().unwrap_or("").into() }).collect();
        let nes = l("nes")?.iter().map(|q| Nes { ad: q["ad"].as_str().unwrap_or("").into(), geo: f(&q["geo"]) as usize, parca: q["parca"].as_array().unwrap().iter().map(|p| Parca { mal: f(&p["mal"]) as usize, bas: f(&p["bas"]) as u32, n: p["n"].as_i64().unwrap() }).collect(), efekt: f(&q["efekt"]) != 0., tam: f(&q["tam"]) != 0., golge_at: f(&q["golgeAt"]) != 0., golge_al: f(&q["golgeAl"]) != 0., sira: f(&q["sira"]) as i32, isk: q["isk"].as_u64().map(|x| x as usize), bag: if q["bag"].is_array() { dizi::<16>(&q["bag"]) } else { mat::BIR }, ayri: f(&q["ayri"]) != 0., ornek: q["ornek"].as_object().map(|o| Ornek { yer: o["m"].as_u64().unwrap(), n: f(&o["n"]) as u32, renk: o["renk"].as_u64(), canli: None, canli_renk: None }), dev: false, m: mat::BIR, gor: false, kac: -1, ds: f(&q["aralik"][0]) as u32, dc: q["aralik"][1].as_i64().unwrap_or(-1) }).collect();
        let gunes = j["gunes"].is_object().then(|| { let g = &j["gunes"]; Gunes { sinir: dizi::<4>(&g["sinir"]), boy: f(&g["boy"]), bias: f(&g["bias"]), yar: f(&g["yar"]) as f32, guc: f(&g["guc"]) as f32 } });
        let mut s = Sahne { w: f(&j["W"]) as u32, h: f(&j["H"]) as u32, geo, mal, isk: l("isk")?.iter().map(|x| vec![0.; f(x) as usize * 12]).collect(), nes, gunes, nokta: f(&j["nokta"]) as usize, veri: govde, veri_bas: 4 + n, yol: vec![], baslik: j };
        for i in 0..s.geo.len() { let Some(p) = s.geo[i].oz.get("position").cloned() else { continue }; if p.k < 3 { continue; } let v = s.floatlar(p.yer, (p.n * p.k) as usize); s.geo[i].kure = kure(v.chunks_exact(p.k as usize).map(|c| [c[0], c[1], c[2]])); }
        Ok(s) }
    pub fn yol_oku(&mut self, b: &[u8]) -> Result<()> { let mut o = Okur::yeni(b); let n = o.u()?; for _ in 0..n { let m = mat::f64ye(&o.a(16)?); let (fov, en) = (o.f()? as f64, o.f()? as f64); o.f()?; self.yol.push(Yol { m, fov, en }); } let k = o.u()?; for _ in 0..k { let i = o.u()? as usize; self.nes[i].dev = true; } Ok(()) }
    /// bir alt karenin değişimlerini uygular; bakış bilgisini döndürür
    pub fn alt_oku(&mut self, o: &mut Okur, degisen: &mut Degisen) -> Result<Option<(u32, Bakis)>> {
        let e = o.u()?; if e == 0x5050AAAA { return Ok(None); } ensure!(e == 0xA17A17A1, "alt kare imi bozuk {e:x}"); let i = o.u()?; let (dunya, gor, izd) = (mat::f64ye(&o.a(16)?), mat::f64ye(&o.a(16)?), mat::f64ye(&o.a(16)?)); let (fov, en) = (o.f()? as f64, o.f()? as f64); let gunes = o.u()? != 0; let g = o.a(8)?; o.f()?;
        let nokta = (0..self.nokta).map(|_| o.a(8).map(|v| Nokta { p: [v[0], v[1], v[2]], r: [v[3], v[4], v[5]], uz: v[6], az: v[7] })).collect::<Result<_>>()?;
        let b = Bakis { dunya, gor, izd, fov, en, gunes, gp: [g[0] as f64, g[1] as f64, g[2] as f64], kay: [g[3] as f64, g[4] as f64], gr: [g[5], g[6], g[7]], nokta };
        while !o.bitti() && o.bak()? & 0xFFFF0000 == 0xFA4C0000 { let ef = (o.u()? & 1) as usize; let k = o.u()?; degisen.sira[ef] = (0..k).map(|_| o.u().map(|x| x as usize)).collect::<Result<_>>()?; self.fark_oku(o, degisen)?; } Ok(Some((i, b))) }
    fn fark_oku(&mut self, o: &mut Okur, dg: &mut Degisen) -> Result<()> {
        for _ in 0..o.u()? { let i = o.u()? as usize; let g = o.u()? != 0; if g { self.nes[i].m = mat::f64ye(&o.a(16)?); } if !self.nes[i].dev && self.nes[i].gor != g && dg.ilk_bitti { dg.surpriz.push(i); } self.nes[i].gor = g; }
        for _ in 0..o.u()? { let s = o.u()? as usize; let n = o.u()? as usize; self.isk[s] = o.a(n * 12)?; }
        for _ in 0..o.u()? { match o.u()? { 1 => { let i = o.u()? as usize; self.nes[i].kac = o.u()? as i32 as i64; self.nes[i].ds = o.u()?; self.nes[i].dc = o.u()? as i32 as i64; } 2 => { let i = o.u()? as usize; let n = o.u()? as usize; let v = Arc::new(o.a(n)?); self.nes[i].ornek.as_mut().context("örnek")?.canli = Some(v); } 3 => { let i = o.u()? as usize; let n = o.u()? as usize; let v = Arc::new(o.a(n)?); self.nes[i].ornek.as_mut().context("örnek")?.canli_renk = Some(v); } 4 => { let g = o.u()? as usize; let j = o.u()? as usize; let n = o.u()? as usize; let v = Arc::new(o.a(n)?); let ad = dg.oz_ad(&self.baslik, g, j); self.geo[g].canli.insert(ad, v); } t => bail!("bilinmeyen değişim {t}") } }
        for _ in 0..o.u()? { let i = o.u()? as usize; let n = o.u()? as usize; let v = o.a(n)?; if self.mal[i].deger != v { self.mal[i].deger = v; dg.mal.push(i); } } Ok(()) }
}
#[derive(Default)]
pub struct Degisen { /// saydamların çizim sırası: sahne, efekt
    pub sira: [Vec<usize>; 2], pub mal: Vec<usize>, pub surpriz: Vec<usize>, pub ilk_bitti: bool, adlar: HashMap<usize, Vec<String>> }
impl Degisen { fn oz_ad(&mut self, b: &Value, g: usize, j: usize) -> String { self.adlar.entry(g).or_insert_with(|| b["geo"][g]["sira"].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_default())[j].clone() } }

pub fn kure(p: impl Iterator<Item = [f32; 3]> + Clone) -> [f64; 4] { let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]); for q in p.clone() { for k in 0..3 { a[k] = a[k].min(q[k]); b[k] = b[k].max(q[k]); } } if a[0] > b[0] { return [0.; 4]; } let c: [f64; 3] = std::array::from_fn(|k| (a[k] as f64 + b[k] as f64) * 0.5); let r = p.map(|q| (0..3).map(|k| (q[k] as f64 - c[k]).powi(2)).sum::<f64>()).fold(0., f64::max).sqrt(); [c[0], c[1], c[2], r] }
pub fn kure_tasi(m: &M4, k: &[f64; 4]) -> [f64; 4] { let c = mat::nokta(m, [k[0], k[1], k[2]]); [c[0], c[1], c[2], k[3] * mat::olcek(m)] }

pub struct Okur<'a> { b: &'a [u8], i: usize }
impl<'a> Okur<'a> {
    pub fn yeni(b: &'a [u8]) -> Self { Self { b, i: 0 } }
    pub fn bitti(&self) -> bool { self.i + 4 > self.b.len() }
    pub fn bak(&self) -> Result<u32> { Ok(u32::from_le_bytes(self.b.get(self.i..self.i + 4).context("paket kısa")?.try_into()?)) }
    pub fn u(&mut self) -> Result<u32> { let v = self.bak()?; self.i += 4; Ok(v) }
    pub fn f(&mut self) -> Result<f32> { Ok(f32::from_bits(self.u()?)) }
    pub fn a(&mut self, n: usize) -> Result<Vec<f32>> { let v = self.b.get(self.i..self.i + n * 4).context("paket kısa")?.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(); self.i += n * 4; Ok(v) }
}
