//! Film çıkışı: her plan birer saniyelik kapalı parçalar hâlinde saklanır. Parçanın girdisinin parmak izi değişmediyse
//! o saniye çizilmez, eski dosyası olduğu gibi kullanılır; en sonda parçalar yeniden sıkıştırılmadan birleştirilir.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::thread::JoinHandle;

static PRC: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
/// parça boyu (kare): 24; 100 kare/sn üstünde 72 (her parça ayrı kodlayıcı süreci açar). kopru/kayit.js PRC ile aynı kalmalı
pub fn parca() -> u32 { *PRC.get().unwrap_or(&24) }
/// bu kare bir parçanın ilk karesi mi
pub fn parca_basi(kare: u32) -> bool { kare.is_multiple_of(parca()) }
pub fn parca_kur(fps: u32) { let _ = PRC.set(if fps > 100 { 72 } else { 24 }); }

/// 128 bitlik hızlı parmak izi (güvenlik için değil, "aynı mı" sorusu için)
#[derive(Clone, Copy)]
pub struct Iz(u64, u64);
impl Iz {
    pub fn yeni() -> Self { Self(0x9E37_79B9_7F4A_7C15, 0xD1B5_4A32_D192_ED03) }
    pub fn kat(&mut self, b: &[u8]) {
        let kar = |a: u64, k: u64| { let m = (a as u128).wrapping_mul(k as u128); (m as u64) ^ (m >> 64) as u64 };
        let mut ver = |x: u64| { self.0 = kar(self.0 ^ x, 0xA076_1D64_78BD_642F).wrapping_add(0x2D35_8DCC_AA6C_78A5); self.1 = kar(self.1.rotate_left(29) ^ x, 0xE703_7ED1_A0B4_28DB).wrapping_add(x); };
        let (p, kalan) = b.as_chunks::<8>(); for q in p { ver(u64::from_le_bytes(*q)); }
        let mut s = [0u8; 8]; s[..kalan.len()].copy_from_slice(kalan); ver(u64::from_le_bytes(s)); ver(b.len() as u64);
    }
    pub fn yazi(&self) -> String { format!("{:016x}{:016x}", self.0, self.1) }
}

/// bir saniyenin kodlayıcısı: her saniye kendi süreciyle sıkışır, böylece tek başına yeniden çekilen saniye baştan çekilmişle bit bit aynıdır
struct Kod { p: u32, gonder: SyncSender<Vec<u8>>, yazan: JoinHandle<std::io::Result<()>>, c: Child }
struct Kapanan { p: u32, yazan: JoinHandle<std::io::Result<()>>, c: Child }
pub struct Cikis { pub fps: u32, kl: PathBuf, film: PathBuf, w: u32, h: u32, eski: Vec<String>, izler: Vec<String>, kod: Option<Kod>, biten: Vec<Kapanan>, pub cizilen: u32, pub atlanan: u32 }
impl Cikis {
    pub fn yeni(hedef: &Path, isim: &str, w: u32, h: u32) -> Result<Self> {
        let (kl, film) = (hedef.join("parca").join(isim), hedef.join(format!("{isim}.mp4")));
        ensure!(!film.exists() || kl.join("parmak.json").exists(), "{} başka bir motorun filmi; üstüne yazılmaz, yeni klasör ver", film.display());
        std::fs::create_dir_all(&kl)?;
        let eski = std::fs::read(kl.join("parmak.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| Some(v["parca"].as_array()?.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())).unwrap_or_default();
        Ok(Self { fps: 24, kl, film, w, h, eski, izler: vec![], kod: None, biten: vec![], cizilen: 0, atlanan: 0 })
    }
    fn yol(&self, p: u32) -> PathBuf { self.kl.join(format!("p{p:04}.mp4")) }
    /// bu saniyenin eski parçası var mı (varsa karar için bütün saniyenin girdisi beklenir)
    pub fn aday(&self, p: u32) -> bool { self.eski.get(p as usize).is_some_and(|x| !x.is_empty()) && self.yol(p).exists() }
    pub fn ayni(&self, p: u32, iz: &str) -> bool { self.aday(p) && self.eski[p as usize] == iz }
    pub fn kaydet(&mut self, p: u32, iz: String, atlandi: bool) {
        // dosya değişmeden önce eski izi silinir: iş yarıda kesilirse yeni parça eski izle eşleşip yanlışlıkla kullanılamaz
        if !atlandi && self.aday(p) { self.eski[p as usize].clear(); let _ = std::fs::write(self.kl.join("parmak.json"), json!({ "parca": self.eski }).to_string()); }
        ensure_boy(&mut self.izler, p as usize + 1); self.izler[p as usize] = iz; if atlandi { self.atlanan += 1 } else { self.cizilen += 1 } }
    /// biten kare (NV12) sıraya girer
    pub fn kare(&mut self, f: u32, b: Vec<u8>) -> Result<()> {
        let p = f / parca(); if self.kod.as_ref().is_some_and(|k| p != k.p) { self.sirala()?; }
        if self.kod.is_none() { ensure!(f.is_multiple_of(parca()), "parça ortasından başlanamaz: kare {f}"); self.kod = Some(self.ac(p)?); }
        if self.kod.as_mut().unwrap().gonder.send(b).is_err() { self.sirala()?; self.kapat(0)?; bail!("kodlayıcı durdu"); } Ok(())
    }
    fn ac(&self, p: u32) -> Result<Kod> {
        // Sabit nicelik ve B karesiz: değişken oranda ara kareler on kat az veri alıyor, film greni silinip geri geliyor (keskinlik nabız gibi atıyordu)
        let mut c = Command::new("ffmpeg").args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "nv12", "-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-s", &format!("{}x{}", self.w, self.h), "-r", &self.fps.to_string(), "-i", "-", "-color_range", "tv", "-c:v", "h264_nvenc", "-preset", "p7", "-rc", "constqp", "-qp", if self.fps > 100 { "21" } else { "18" }, "-bf", "0", "-g", &parca().to_string(), "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]).arg(self.kl.join(format!("y{p:04}.mp4"))).stdin(Stdio::piped()).spawn().context("ffmpeg")?;
        let mut gir = c.stdin.take().unwrap(); let (gonder, al) = sync_channel::<Vec<u8>>(12); let yazan = std::thread::spawn(move || { for b in al { gir.write_all(&b)?; } Ok(()) });
        Ok(Kod { p, gonder, yazan, c })
    }
    /// saniye bitti: kodlayıcı arkada kapanır, çizim beklemez
    fn sirala(&mut self) -> Result<()> { if let Some(Kod { p, gonder, yazan, c }) = self.kod.take() { drop(gonder); self.biten.push(Kapanan { p, yazan, c }); } self.kapat(3) }
    fn kapat(&mut self, kalsin: usize) -> Result<()> {
        while self.biten.len() > kalsin { let Kapanan { p, yazan, mut c } = self.biten.remove(0); let y = yazan.join().map_err(|_| anyhow::anyhow!("yazan iş parçacığı çöktü"))?; let s = c.wait()?; ensure!(s.success() && y.is_ok(), "kodlayıcı hatası: {s} {y:?}");
            let g = self.kl.join(format!("y{p:04}.mp4")); std::fs::rename(&g, self.yol(p)).with_context(|| format!("parça yazılmamış: {}", g.display()))?; } Ok(())
    }
    /// son parçalar yazılır, film birleştirilir. Dönen: birleştirme yapıldı mı
    pub fn bitir(&mut self, kare: u32, olay: &Value) -> Result<bool> {
        self.sirala()?; self.kapat(0)?; let n = kare.div_ceil(parca()); ensure!(self.izler.len() as u32 == n, "{} parça bekleniyordu, {} geldi", n, self.izler.len());
        std::fs::write(self.film.with_extension("kam.json"), serde_json::to_vec(olay)?)?; /* ses kurgusunun okuduğu dosya (atış, havan, adım, kamera yolu) */ if self.cizilen == 0 && self.film.exists() && self.eski.len() as u32 == n { return Ok(false); }
        std::fs::write(self.kl.join("liste.txt"), (0..n).map(|p| format!("file 'p{p:04}.mp4'\n")).collect::<String>())?; let gec = self.kl.join("film.mp4");
        let s = Command::new("ffmpeg").args(["-v", "error", "-y", "-f", "concat", "-safe", "0", "-i"]).arg(self.kl.join("liste.txt")).args(["-c", "copy", "-movflags", "+faststart"]).arg(&gec).status()?; ensure!(s.success(), "birleştirme hatası");
        std::fs::rename(&gec, &self.film)?; std::fs::write(self.kl.join("parmak.json"), serde_json::to_vec(&json!({ "kare": kare, "parca": self.izler }))?)?; Ok(true)
    }
}
fn ensure_boy(v: &mut Vec<String>, n: usize) { if v.len() < n { v.resize(n, String::new()); } }

#[cfg(test)]
mod sina { use super::*;
    #[test] fn iz_tek_bit_ve_boy() { let g: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect(); let iz = |b: &[u8]| { let mut z = Iz::yeni(); z.kat(b); z.yazi() }; let a = iz(&g); assert_eq!(a, iz(&g)); for k in [0usize, 7, 8, 500, 999] { let mut h = g.clone(); h[k] ^= 1; assert_ne!(a, iz(&h)); } assert_ne!(iz(&[0; 8]), iz(&[0; 9])); assert_ne!(iz(&[]), iz(&[0])); }
}
