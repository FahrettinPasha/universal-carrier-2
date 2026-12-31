//! Yalnız bu bilgisayara açık küçük HTTP sunucusu: eski motorun dosyalarını okur (değiştirmez), köprüden gelen paketleri ana döngüye verir.
use anyhow::{Context, Result};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};

pub struct Istek {
    pub yol: String,
    pub soru: Vec<(String, String)>,
    pub govde: Vec<u8>,
    pub yanit: Sender<Vec<u8>>,
}
impl Istek {
    pub fn al(&self, ad: &str) -> Option<&str> {
        self.soru.iter().find(|(k, _)| k == ad).map(|(_, v)| v.as_str())
    }
    pub fn sayi(&self, ad: &str) -> i64 {
        self.al(ad).and_then(|v| v.parse().ok()).unwrap_or(0)
    }
    pub fn tamam(&self) {
        let _ = self.yanit.send(b"ok".to_vec());
    }
}

fn coz(s: &str) -> String {
    let b = s.as_bytes();
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                o.push(v);
                i += 3;
                continue;
            }
        }
        o.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

fn tip(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "js" | "mjs" => "text/javascript",
        "html" => "text/html",
        "json" | "gltf" => "application/json",
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "glb" => "model/gltf-binary",
        _ => "application/octet-stream",
    }
}

fn cevap(s: &mut TcpStream, kod: &str, t: &str, b: &[u8]) -> std::io::Result<()> {
    write!(s, "HTTP/1.1 {kod}\r\ncontent-type: {t}\r\ncontent-length: {}\r\ncache-control: no-store\r\n\r\n", b.len())?;
    s.write_all(b)
}

fn baglanti(mut s: TcpStream, kok: &[(String, PathBuf)], gonder: &SyncSender<Istek>) -> std::io::Result<()> {
    s.set_nodelay(true)?;
    let mut r = BufReader::with_capacity(1 << 18, s.try_clone()?);
    loop {
        let mut satir = String::new();
        if r.read_line(&mut satir)? == 0 {
            return Ok(());
        }
        let mut par = satir.split_whitespace();
        let (yontem, hedef) = (par.next().unwrap_or("").to_string(), par.next().unwrap_or("/").to_string());
        let (mut boy, mut yabanci) = (0usize, false);
        loop {
            let mut b = String::new();
            if r.read_line(&mut b)? == 0 {
                return Ok(());
            }
            let b = b.trim_end();
            if b.is_empty() {
                break;
            }
            if let Some((k, v)) = b.split_once(':') {
                // tarayıcıda açık başka bir site bu sunucuya istek atamasın (Host ve Origin yalnız bu bilgisayar)
                let v = v.trim(); let bizim = |q: &str| q.strip_prefix("127.0.0.1:").or(q.strip_prefix("localhost:")).is_some_and(|k| k.bytes().all(|c| c.is_ascii_digit()));
                yabanci |= k.eq_ignore_ascii_case("host") && !bizim(v) || k.eq_ignore_ascii_case("origin") && !v.strip_prefix("http://").is_some_and(bizim);
                if k.eq_ignore_ascii_case("content-length") {
                    boy = v.trim().parse().unwrap_or(0);
                }
            }
        }
        if yabanci { return cevap(&mut s, "403 Yasak", "text/plain", b"yabanci istek"); }
        let (yol, soru) = hedef.split_once('?').unwrap_or((&hedef, ""));
        let yol = coz(yol);
        if yontem == "POST" {
            let mut govde = Vec::with_capacity(boy);
            r.by_ref().take(boy as u64).read_to_end(&mut govde)?;
            let soru = soru.split('&').filter_map(|q| q.split_once('=')).map(|(k, v)| (coz(k), coz(v))).collect();
            let (t, al) = channel();
            if gonder.send(Istek { yol, soru, govde, yanit: t }).is_err() {
                return Ok(());
            }
            match al.recv() {
                Ok(b) => cevap(&mut s, "200 OK", "application/octet-stream", &b)?,
                Err(_) => cevap(&mut s, "500 Hata", "text/plain", b"hata")?,
            }
            continue;
        }
        let dosya = kok.iter().find_map(|(k, d)| yol.strip_prefix(k.as_str()).map(|g| d.join(g)));
        let guvenli = dosya.filter(|d| !d.components().any(|c| matches!(c, Component::ParentDir)) && d.is_file());
        match guvenli.and_then(|d| std::fs::read(&d).ok().map(|b| (b, tip(&d)))) {
            Some((b, t)) => cevap(&mut s, "200 OK", t, &b)?,
            None => cevap(&mut s, "404 Yok", "text/plain", b"yok")?,
        }
    }
}

pub fn baslat(kok: Vec<(String, PathBuf)>, kapi: u16) -> Result<(u16, Receiver<Istek>)> {
    let l = TcpListener::bind(("127.0.0.1", kapi)).with_context(|| format!("{kapi} numaralı kapı dolu"))?;
    let kapi = l.local_addr()?.port();
    let (g, al) = sync_channel(4);
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let (kok, g) = (kok.clone(), g.clone());
            std::thread::spawn(move || {
                let _ = baglanti(s, &kok, &g);
            });
        }
    });
    Ok((kapi, al))
}

/// Tarayıcı yalnız sahne tarifini çalıştırır; iş bitince kapanır.
pub struct Tarayici(Child);
impl Tarayici {
    pub fn ac(url: &str, profil: &Path) -> Result<Self> {
        std::fs::create_dir_all(profil)?;
        // motor ölürse (zaman aşımı, Ctrl+C) tarayıcı da ölsün: yoksa profil kilitli kalır, sonraki çalışma hiç başlamaz
        use std::os::unix::process::CommandExt; extern "C" { fn prctl(o: i32, a: u64, b: u64, c: u64, d: u64) -> i32; }
        let mut k = Command::new("/usr/bin/chromium"); unsafe { k.pre_exec(|| { prctl(1, 9, 0, 0, 0); Ok(()) }); }
        let c = k
            .args(["--headless=new", "--no-sandbox", "--ignore-gpu-blocklist", "--enable-gpu", "--use-angle=gl-egl", "--disable-gpu-watchdog", "--no-first-run", "--disable-extensions", "--disable-background-networking", "--disable-background-timer-throttling", "--disable-renderer-backgrounding", "--mute-audio"])
            .arg("--js-flags=--max-old-space-size=6000")
            .arg(format!("--user-data-dir={}", profil.display()))
            .arg(url)
            .env("__NV_PRIME_RENDER_OFFLOAD", "1")
            .env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
            .env("__EGL_VENDOR_LIBRARY_FILENAMES", "/usr/share/glvnd/egl_vendor.d/10_nvidia.json")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("chromium açılamadı")?;
        Ok(Self(c))
    }
}
impl Drop for Tarayici {
    fn drop(&mut self) {
        let _ = Command::new("kill").arg(self.0.id().to_string()).status();
        let _ = self.0.wait();
    }
}

/// köprünün paketlerini dosyaya alır (KAYDET=dosya), `--oynat dosya` ile tarayıcısız geri verir: çökme avı ve temiz hız ölçümü
pub fn kaydet(f: &mut std::fs::File, q: &Istek) -> std::io::Result<()> { use std::io::Write; let bas = serde_json::json!([q.yol, q.soru]).to_string(); f.write_all(&(bas.len() as u64).to_le_bytes())?; f.write_all(bas.as_bytes())?; f.write_all(&(q.govde.len() as u64).to_le_bytes())?; f.write_all(&q.govde) }
pub fn oynat(dosya: &str) -> anyhow::Result<std::sync::mpsc::Receiver<Istek>> { use std::io::Read; let mut f = std::io::BufReader::with_capacity(1 << 20, std::fs::File::open(dosya)?); let (ver, al) = std::sync::mpsc::channel(); std::thread::spawn(move || { let mut oku = || -> Option<Vec<u8>> { let mut n = [0u8; 8]; f.read_exact(&mut n).ok()?; let mut b = vec![0u8; u64::from_le_bytes(n) as usize]; f.read_exact(&mut b).ok()?; Some(b) }; while let (Some(b), Some(govde)) = (oku(), oku()) { let Ok((yol, soru)) = serde_json::from_slice::<(String, Vec<(String, String)>)>(&b) else { break }; let (yanit, _) = std::sync::mpsc::channel(); if ver.send(Istek { yol, soru, govde, yanit }).is_err() { break; } } }); Ok(al) }
