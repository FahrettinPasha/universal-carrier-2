//! Film yöneticisi: bir plan çizilirken sıradaki plan arkada kurulur, açılış süresi beklenmez. Ekran kartında aynı anda tek plan çizilir.
use anyhow::{bail, ensure, Context, Result};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Instant;

enum Ses { Hazir(u32), Cizildi, Bitti }
struct Is { ad: String, c: Child, gir: ChildStdin, yuva: usize, hazir: bool, basladi: Option<Instant>, cizildi: bool, t: Instant, /// çizim başlayınca ayıracağı ekran belleği (MB)
    ek: u32 }

fn kopyala(a: &std::path::Path, b: &std::path::Path) -> Result<()> { std::fs::create_dir_all(b)?; for d in std::fs::read_dir(a).with_context(|| format!("{}", a.display()))? { let d = d?; let h = b.join(d.file_name()); if d.file_type()?.is_dir() { kopyala(&d.path(), &h)?; } else { std::fs::copy(d.path(), h)?; } } Ok(()) }

/// ekran kartında boş bellek (MB)
pub fn bos_ekran() -> u32 { Command::new("nvidia-smi").args(["--query-gpu=memory.free", "--format=csv,noheader,nounits"]).output().ok().and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u32>().ok()).unwrap_or(0) }
/// bir planın beklerken tuttuğu ekran belleği, tarayıcısıyla birlikte (MB, ölçülen: 1275-1382 + tarayıcı)
const KURULUM: u32 = 1700;
/// Sıraya bir plan daha açmaya yer var mı? Kurulacak planın yeri + bekleyenlerden en çok büyüyecek olan + henüz belleğini ayırmamış çizen plan. Ölçülemezse yok sayılır
fn yer_var(l: &[Is]) -> bool { let ana = std::fs::read_to_string("/proc/meminfo").ok().and_then(|s| s.lines().find(|l| l.starts_with("MemAvailable")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u32>().ok())).unwrap_or(0) >> 10; if ana < 3500 { return false; }
    let sirada = l.iter().filter(|x| x.basladi.is_none()).map(|x| x.ek).max().unwrap_or(0); let yeni = l.iter().filter(|x| !x.cizildi && x.basladi.is_some_and(|t| t.elapsed().as_secs_f32() < 3.)).map(|x| x.ek).sum::<u32>(); bos_ekran() >= KURULUM + sirada + yeni + 400 }

/// önceki çekimin günlüğünden o planın çizim süresi (sn)
fn onceki_sure(g: &str) -> Option<f32> { g.lines().rev().find(|l| l.starts_with("SONUÇ")).and_then(|l| l.split("çizim ").nth(1)?.split(' ').next()?.parse().ok()) }
/// Ağır planla hafif plan dönüşümlü: hafifin çizimi 1 sn, kurulumu 15 sn sürer; art arda gelince ekran kartı kurulum bekler. Süresi bilinmeyen plan orta sayılır, hepsi bilinmiyorsa liste sırası kalır
fn sirala(l: Vec<(String, Option<f32>)>) -> Vec<String> { if l.iter().all(|x| x.1.is_none()) { return l.into_iter().map(|x| x.0).collect(); } let mut v: Vec<(String, f32)> = l.into_iter().map(|(a, s)| (a, s.unwrap_or(15.))).collect(); v.sort_by(|a, b| b.1.total_cmp(&a.1)); let mut v: VecDeque<_> = v.into(); let mut o = vec![]; while let Some(x) = v.pop_front() { let agir = x.1; o.push(x.0); if agir >= 8. && v.back().is_some_and(|x| x.1 < 8.) { o.push(v.pop_back().unwrap().0); } } o }

pub fn yonet(a: &[String]) -> Result<()> {
    let sec = |k: &str| a.iter().position(|x| x == &format!("--{k}")).and_then(|i| a.get(i + 1)).cloned(); let liste = a.first().context("kullanım: motor_rs film <liste.txt> --hedef <klasör> [--onde 1] [çizim seçenekleri]")?; let hedef = PathBuf::from(sec("hedef").context("--hedef <klasör> gerekli")?); let fazla = sec("onde").is_none(); let onde: usize = sec("onde").map(|x| x.parse()).transpose()?.unwrap_or(1); ensure!((1..=3).contains(&onde), "--onde 1..3");
    let mut ek: std::collections::HashMap<String, Vec<String>> = Default::default(); let mut sira: VecDeque<String> = std::fs::read_to_string(liste).with_context(|| format!("liste okunamadı: {liste}"))?.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| { /* satır başına seçenek: `pamuk:magaraIc --huzme 1,8` yalnız o planda geçer */ let mut p = l.split_whitespace().map(String::from); let ad = p.next().unwrap(); ek.insert(ad.clone(), p.collect::<Vec<_>>()); ad }).collect(); let toplam = sira.len(); ensure!(toplam > 0, "liste boş"); std::fs::create_dir_all(&hedef)?;
    if !a.iter().any(|x| x == "--sirali") { sira = sirala(sira.into_iter().map(|p| { let s = std::fs::read_to_string(hedef.join(format!("{}.log", p.replace([':', '/'], "_")))).ok().and_then(|g| onceki_sure(&g)); (p, s) }).collect()).into(); }
    let mut gecir: Vec<String> = vec![]; let mut i = 1; while i < a.len() { if a[i] == "--hedef" || a[i] == "--onde" { i += 2; } else if a[i] == "--sirali" { i += 1; } else { gecir.push(a[i].clone()); i += 1; } }
    // kod başta dondurulur: çekim sürerken tarif ya da motor değişirse filmin yarısı başka çıkmasın
    let kod = std::path::absolute(&hedef)?.join("kod"); let mk = PathBuf::from(env!("CARGO_MANIFEST_DIR")); for (a, b) in [(mk.join("kopru"), "kopru"), (mk.join("../motor/src"), "src"), (mk.join("../motor/cekimler"), "cekimler")] { kopyala(&a, &kod.join(b))?; } let ben = kod.join("motor_rs"); let gec = kod.join("motor_rs.yeni"); std::fs::copy(std::env::current_exe()?, &gec)?; std::fs::rename(&gec, &ben)?;
    let (gonder, al) = channel::<(String, Ses)>(); let mut isler: Vec<Is> = vec![]; let (mut kotu, mut biten, mut yinelenen) = (vec![], 0, Vec::<String>::new()); let t0 = Instant::now();
    loop {
        let dur = hedef.join("DUR").exists(); if dur && !sira.is_empty() { println!("DUR dosyası var: {} plan başlatılmadı", sira.len()); sira.clear(); }
        while !sira.is_empty() && { let n = isler.iter().filter(|x| !x.cizildi).count(); isler.len() <= onde + 1 && (n <= onde || n == onde + 1 && fazla && isler.iter().all(|x| x.hazir || x.cizildi) && yer_var(&isler)) } {
            let ad = sira.pop_front().unwrap(); let yuva = (0..).find(|y| isler.iter().all(|x| x.yuva != *y)).unwrap(); let gun = std::fs::File::create(hedef.join(format!("{}.log", ad.replace([':', '/'], "_"))))?;
            let mut c = Command::new(&ben).arg(&ad).arg("--film").arg(&hedef).arg("--bekle").args(&gecir).args(&ek[&ad]).env("PROFIL", format!("_f{yuva}")).env("MOTOR_KOD", &kod).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(gun.try_clone()?).spawn()?; let gir = c.stdin.take().unwrap(); let cik = c.stdout.take().unwrap(); let (g, ad2, mut gun) = (gonder.clone(), ad.clone(), gun);
            std::thread::spawn(move || { for l in BufReader::new(cik).lines().map_while(|x| x.ok()) { let _ = writeln!(gun, "{l}"); if let Some(m) = l.strip_prefix("HAZIR ") { let _ = g.send((ad2.clone(), Ses::Hazir(m.parse().unwrap_or(3000)))); } else if l == "ÇİZİM BİTTİ" { let _ = g.send((ad2.clone(), Ses::Cizildi)); } else if l.starts_with("SONUÇ") { println!("{l}"); } } let _ = g.send((ad2, Ses::Bitti)); });
            isler.push(Is { ad, c, gir, yuva, hazir: false, basladi: None, cizildi: false, t: Instant::now(), ek: 0 });
        }
        if isler.is_empty() { break; }
        /* biten plan belleğini henüz bırakmadıysa ve sıradaki sığmıyorsa onun kapanması beklenir */ let kapanan = isler.iter().any(|x| x.cizildi); if !isler.iter().any(|x| x.basladi.is_some() && !x.cizildi) { if let Some(x) = isler.iter_mut().find(|x| x.hazir && x.basladi.is_none()).filter(|x| !kapanan || bos_ekran() >= x.ek + 300) { x.basladi = Some(Instant::now()); x.gir.write_all(b"basla\n")?; x.gir.flush()?; } }
        let (ad, s) = al.recv()?; let k = isler.iter().position(|x| x.ad == ad).context("tanınmayan plan")?;
        match s { Ses::Hazir(m) => { isler[k].hazir = true; isler[k].ek = m; } Ses::Cizildi => isler[k].cizildi = true, Ses::Bitti => { let mut x = isler.remove(k); let r = x.c.wait()?; if !r.success() && !yinelenen.contains(&ad) { let g = hedef.join(format!("{}.log", ad.replace([':', '/'], "_"))); let _ = std::fs::copy(&g, g.with_extension("hata1.log")); println!("DÜŞTÜ {ad}: {r}, bir kez daha denenecek (günlük: {})", g.with_extension("hata1.log").display()); yinelenen.push(ad.clone()); sira.push_front(ad); continue; } biten += 1; if !r.success() { println!("HATA {ad}: {r} (günlük: {})", hedef.join(format!("{}.log", ad.replace([':', '/'], "_"))).display()); kotu.push(ad); } else { println!("{biten}/{toplam} {ad} tamam, {:.1} sn (toplam {:.0} sn)", x.t.elapsed().as_secs_f32(), t0.elapsed().as_secs_f32()); } } }
    }
    println!("FİLM {} plan, {:.1} sn, hatalı {}{}", biten - kotu.len(), t0.elapsed().as_secs_f32(), kotu.len(), if yinelenen.is_empty() { String::new() } else { format!(", ikinci denemede: {}", yinelenen.join(" ")) }); if !kotu.is_empty() { bail!("çekilemeyen planlar: {}", kotu.join(" ")); } Ok(())
}

#[cfg(test)]
mod dene {
    use super::*;
    #[test]
    fn sira_dengeli() {
        let l = |v: &[(&str, f32)]| v.iter().map(|x| (x.0.to_string(), if x.1 < 0. { None } else { Some(x.1) })).collect::<Vec<_>>();
        assert_eq!(sirala(l(&[("a", 1.), ("b", 2.), ("c", 30.), ("d", 20.)])), ["c", "a", "d", "b"]);
        assert_eq!(sirala(l(&[("a", -1.), ("b", -1.)])), ["a", "b"]);
        let mut o = sirala(l(&[("a", 0.), ("b", 0.), ("c", 0.), ("d", 9.), ("e", -1.)])); o.sort(); assert_eq!(o, ["a", "b", "c", "d", "e"]);
        assert_eq!(onceki_sure("x\nSONUÇ a: 3 kare, çizim 4.5 sn, ekran\n"), Some(4.5));
    }
}
