//! three.js'in ürettiği GLSL'i Vulkan GLSL'ine çevirir. Formüllere dokunmaz: yalnız uniform, öznitelik ve doku bağları değişir.
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct Uni { pub ad: String, pub tip: String, pub n: usize, pub yer: usize }
#[derive(Clone, Default)]
pub struct Program { pub ele: String, pub ort: String, /// ışın ağacı için dünya köşesi üreten hesap
    pub kose: String, pub vs: String, pub fs: String, pub fs_derin: String, pub fs_gri: String, pub fs_duz: String, /// desen önbelleğine yazan ve oradan okuyan sürümler (yalnız dünya konumuyla kaplanan yüzeyler)
    pub fs_onb: Option<[String; 2]>, /// ışık önbelleğini yazan sürüm (okuyan tek geçiş: tazele.frag)
    pub fs_yaz: Option<String>, /// hacimli duman: ızgara pişiren hesap + pişmiş ızgarayı okuyan çizim
    pub duman: Option<[String; 2]>, pub uni: Vec<Uni>, pub girdi: Vec<String>, pub atar: bool, pub cikis: usize }

const NESNE: &[&str] = &["modelMatrix", "modelViewMatrix", "normalMatrix", "bindMatrix", "bindMatrixInverse", "boneTexture", "receiveShadow"];
const BAKIS: &[&str] = &["viewMatrix", "projectionMatrix", "cameraPosition", "isOrthographic", "toneMappingExposure"];
const ISIK: &[&str] = &["ambientLightColor", "lightProbe", "sunLights", "sunLightShadows", "sunShadowMap", "sunShadowMatrix", "sunShadowCascade", "pointLights"];
const YASAK: &[&str] = &["sampler", "sample", "buffer", "shared", "patch", "resource", "precise", "coherent", "restrict", "subroutine"];
/// hacim.js duman programının özeti: kaynak değişirse pişmiş sürüm kendiliğinden kapanır, bulut eskisi gibi gerçek çizilir
const DUMAN_OZET: u64 = 0xc549d799d2d341b6;
const ORTAK: &str = include_str!("../golge/ortak.glsl");
/// ışın izlemeli ortam ışığı açık mı (`--isin`); süreç boyunca değişmez
pub static ISIN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
pub fn isinli() -> bool { *ISIN.get().unwrap_or(&false) }
fn isin_oku() -> &'static str { if isinli() { concat!(include_str!("../golge/isin_ortak.glsl"), include_str!("../golge/isin_oku.glsl")) } else { "" } }

pub fn ozet(s: &[u8]) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); h.finish() }
pub fn onbellek(alt: &str) -> PathBuf { let p = PathBuf::from(std::env::var("HOME").unwrap()).join(".cache/motor_rs").join(alt); let _ = std::fs::create_dir_all(&p); p }

fn glslc(kaynak: &str, arg: &[&str]) -> Result<Vec<u8>> {
    let mut c = Command::new("glslc").args(arg).args(["-o", "-", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().context("glslc")?;
    let mut g = c.stdin.take().unwrap();
    let k = kaynak.to_string();
    let y = std::thread::spawn(move || { let _ = g.write_all(k.as_bytes()); });
    let o = c.wait_with_output()?;
    let _ = y.join();
    if !o.status.success() { bail!("glslc: {}", String::from_utf8_lossy(&o.stderr).lines().take(12).collect::<Vec<_>>().join("\n")); }
    Ok(o.stdout)
}
/// derle (disk önbelleği içerik özetine göre)
pub fn derle(ad: &str, asama: &str, kaynak: &str) -> Result<Vec<u32>> {
    let d = onbellek("spv").join(format!("{:016x}.{asama}", ozet(kaynak.as_bytes())));
    let b = match std::fs::read(&d) { Ok(b) if !b.is_empty() => b, _ => {
        let b = glslc(kaynak, &[&format!("-fshader-stage={asama}"), "--target-env=vulkan1.3", "-O"]).map_err(|e| { let h = onbellek("hata").join(format!("{ad}.{asama}")); let _ = std::fs::write(&h, kaynak); anyhow!("{ad} ({asama}) {e}\n  kaynak: {}", h.display()) })?;
        static SAY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); let g = d.with_extension(format!("{asama}.{}.{}", std::process::id(), SAY.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); std::fs::write(&g, &b)?; std::fs::rename(&g, &d)?; b } };
    Ok(b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

fn parcala(s: &str) -> Vec<String> {
    let b = s.as_bytes(); let (mut o, mut i) = (vec![], 0);
    while i < b.len() { let c = b[i]; let bas = i;
        if c.is_ascii_whitespace() { while i < b.len() && b[i].is_ascii_whitespace() { i += 1; } o.push(if s[bas..i].contains('\n') { "\n".into() } else { " ".into() }); continue; }
        if c == b'#' { while i < b.len() && b[i] != b'\n' { i += 1; } continue; }
        if c.is_ascii_alphabetic() || c == b'_' { while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') { i += 1; } }
        else if c.is_ascii_digit() || (c == b'.' && i + 1 < b.len() && b[i + 1].is_ascii_digit()) { while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || ((b[i] == b'-' || b[i] == b'+') && matches!(b[i - 1], b'e' | b'E') && !s[bas..i].starts_with("0x"))) { i += 1; } }
        else { i += 1; }
        o.push(s[bas..i].into()); }
    o
}
fn bos(t: &str) -> bool { t == " " || t == "\n" }
fn hesap(t: &[String]) -> Result<usize> { // dizi boyu: yalnız + - * / ( ) ve sayı
    fn at(t: &[&str], i: &mut usize) -> Result<i64> { let s = *t.get(*i).ok_or_else(|| anyhow!("dizi boyu"))?; *i += 1; if s == "(" { let v = top(t, i)?; *i += 1; Ok(v) } else { s.trim_end_matches('u').parse().map_err(|_| anyhow!("dizi boyu {s}")) } }
    fn car(t: &[&str], i: &mut usize) -> Result<i64> { let mut v = at(t, i)?; while let Some(&o) = t.get(*i) { if o == "*" { *i += 1; v *= at(t, i)?; } else if o == "/" { *i += 1; v /= at(t, i)?; } else { break; } } Ok(v) }
    fn top(t: &[&str], i: &mut usize) -> Result<i64> { let mut v = car(t, i)?; while let Some(&o) = t.get(*i) { if o == "+" { *i += 1; v += car(t, i)?; } else if o == "-" { *i += 1; v -= car(t, i)?; } else { break; } } Ok(v) }
    let d: Vec<&str> = t.iter().map(|x| x.as_str()).filter(|x| !bos(x)).collect(); Ok(top(&d, &mut 0)? as usize)
}
/// "tip ad[n], ad2" -> [(tip, ad, n)]
fn bildir(t: &[String]) -> Result<Vec<(String, String, usize)>> {
    let d: Vec<String> = t.iter().filter(|x| !bos(x)).cloned().collect(); let tip = d.first().context("boş bildirim")?.clone(); let (mut o, mut i) = (vec![], 1);
    while i < d.len() { let ad = d[i].clone(); i += 1; let mut n = 0; if d.get(i).map(|x| x == "[").unwrap_or(false) { let b = i + 1; while d[i] != "]" { i += 1; } n = hesap(&d[b..i])?; i += 1; } o.push((tip.clone(), ad, n)); if i < d.len() && d[i] == "," { i += 1; } else { break; } }
    Ok(o)
}
fn bilesen(t: &str) -> Result<usize> { Ok(match t { "float" | "int" | "uint" | "bool" => 1, "vec2" | "ivec2" => 2, "vec3" => 3, "vec4" | "mat2" => 4, "mat3" => 9, "mat4" => 16, _ if t.contains("sampler") => 1, _ => bail!("desteklenmeyen uniform tipi {t}") }) }
fn oku(tip: &str, y: &str) -> Result<String> { let n = bilesen(tip)?; let e = |i: usize| format!("rs_M.d[{y}{}]", if i > 0 { format!("+{i}") } else { String::new() }); Ok(match tip { "float" => e(0), "int" => format!("int({})", e(0)), "uint" => format!("uint({})", e(0)), "bool" => format!("({} != 0.)", e(0)), _ => format!("{tip}({})", (0..n).map(e).collect::<Vec<_>>().join(",")) }) }
fn dizi_adi(t: &str) -> &'static str { match t { "sampler2DArray" => "rs_T2A", "sampler3D" => "rs_T3", "samplerCube" => "rs_TC", _ => "rs_T2" } }

enum Oge { Duz(Vec<String>), Islev { ad: String, par: HashSet<String>, t: Vec<String> } }
#[derive(Default)]
struct Asama { oge: Vec<Oge>, uni: Vec<(String, String, usize)>, gir: Vec<(String, String, String, usize)>, cik: Vec<(String, String, String, usize, usize)> }

fn ayir(kaynak: &str, asama: &str) -> Result<Asama> {
    let d = onbellek("on").join(format!("{:016x}.{asama}", ozet(kaynak.as_bytes())));
    let on = match std::fs::read_to_string(&d) { Ok(s) => s, _ => { let k31 = kaynak.replacen("#version 300 es", "#version 310 es", 1); let s = String::from_utf8(glslc(&k31, &["-E", &format!("-fshader-stage={asama}")])?)?; std::fs::write(&d, &s)?; s } };
    let t: Vec<String> = parcala(&on).into_iter().filter(|x| !matches!(x.as_str(), "highp" | "mediump" | "lowp")).map(|x| if YASAK.contains(&x.as_str()) { x + "_" } else { x }).collect();
    let mut a = Asama::default(); let mut i = 0;
    while i < t.len() { if bos(&t[i]) || t[i] == ";" { i += 1; continue; }
        let bas = i; let (mut par, mut blok, mut islev) = (0, 0, false);
        loop { let s = t.get(i).ok_or_else(|| anyhow!("yarım bildirim: {}", t[bas..(bas + 30).min(t.len())].concat()))?.as_str();
            match s { "(" => par += 1, ")" => par -= 1, "{" => { if blok == 0 && par == 0 && !t[bas..i].iter().any(|x| x == "struct" || x == "=" || x == "uniform") { islev = true; } blok += 1; } "}" => { blok -= 1; if blok == 0 && islev { i += 1; break; } } ";" if par == 0 && blok == 0 => { i += 1; break; } _ => {} } i += 1; }
        let p = &t[bas..i];
        if islev { let k = p.iter().position(|x| x == "(").unwrap(); let ad = p[..k].iter().rev().find(|x| !bos(x)).unwrap().clone(); let mut j = k + 1; let mut ps = HashSet::new(); let mut son = String::new(); let mut der = 1; while der > 0 { match p[j].as_str() { "(" => der += 1, ")" => { der -= 1; if der == 0 { ps.insert(son.clone()); } } "," if der == 1 => { ps.insert(son.clone()); } "[" => { while p[j] != "]" { j += 1; } } x if !bos(x) => son = x.into(), _ => {} } j += 1; } a.oge.push(Oge::Islev { ad, par: ps, t: p.to_vec() }); continue; }
        let mut q: Vec<String> = p[..p.len() - 1].to_vec(); if q[0] == "precision" { continue; }
        let (mut yer, mut nit) = (None, vec![]); let mut tur = "";
        loop { while !q.is_empty() && bos(&q[0]) { q.remove(0); } match q.first().map(|x| x.as_str()) { Some("layout") => { let k = q.iter().position(|x| x == ")").unwrap(); if let Some(l) = q[..k].iter().position(|x| x == "location") { yer = q[l..k].iter().find_map(|x| x.parse::<usize>().ok()); } q.drain(..=k); } Some(x @ ("flat" | "smooth" | "centroid" | "invariant")) => { nit.push(x.to_string()); q.remove(0); } Some("uniform") => { tur = "u"; q.remove(0); } Some("in") | Some("attribute") => { tur = "i"; q.remove(0); } Some("out") => { tur = "o"; q.remove(0); } Some("varying") => { tur = if asama == "vert" { "o" } else { "i" }; q.remove(0); } _ => break } }
        match tur { "u" => for (tip, ad, n) in bildir(&q)? { a.oge.push(Oge::Duz(vec![format!("\u{1}{ad}")])); a.uni.push((tip, ad, n)); }, "i" => for (tip, ad, n) in bildir(&q)? { a.gir.push((nit.join(" "), tip, ad, n)); }, "o" => for (tip, ad, n) in bildir(&q)? { a.cik.push((nit.join(" "), tip, ad, n, yer.unwrap_or(0))); }, _ => a.oge.push(Oge::Duz(p.to_vec())) } }
    Ok(a)
}

fn govde(a: &Asama, uni: &[Uni], degis: &BTreeMap<String, String>, yapilar: &mut Vec<String>) -> String {
    let mut o = String::new();
    let yaz = |t: &[String], par: &HashSet<String>, o: &mut String| { let mut i = 0; while i < t.len() { let s = &t[i];
        if s == "getSunShadow" { let mut d = 0; let mut j = i + 1; loop { match t[j].as_str() { "(" => d += 1, ")" => { d -= 1; if d == 0 { break; } } _ => {} } j += 1; } o.push_str("rs_golge(vSunShadowWorldPosition, vSunShadowWorldNormal)"); i = j + 1; continue; }
        let once = t[..i].iter().rev().find(|x| !bos(x)).map(|x| x.as_str()).unwrap_or(""); match degis.get(s) { Some(y) if once != "." && !par.contains(s) => o.push_str(y), _ => o.push_str(s) } i += 1; } };
    let bosk = HashSet::new();
    for g in &a.oge { match g {
        Oge::Duz(t) if t[0].starts_with('\u{1}') => { let ad = &t[0][1..]; if ISIK.contains(&ad) { let u = a.uni.iter().find(|u| u.1 == ad).unwrap(); if !u.0.contains("sampler") { o.push_str(&format!("{} {}{};\n", u.0, ad, if u.2 > 0 { format!("[{}]", u.2) } else { String::new() })); yapilar.push(ad.into()); } } else if NESNE.contains(&ad) || BAKIS.contains(&ad) { let u = a.uni.iter().find(|u| u.1 == ad).unwrap(); if !u.0.contains("sampler") { o.push_str(&format!("{} {};\n", u.0, ad)); } } else if let Some(u) = uni.iter().find(|u| u.ad == ad) { if !u.tip.contains("sampler") && u.n <= 4 { o.push_str(&format!("{} {}{};\n", u.tip, ad, if u.n > 0 { format!("[{}]", u.n) } else { String::new() })); } } }
        Oge::Duz(t) => { yaz(t, &bosk, &mut o); o.push('\n'); }
        Oge::Islev { ad, par, t } => { if ad == "getSunShadow" { continue; } if ad == "getBoneMatrix" { o.push_str("mat4 getBoneMatrix(const in float i){ return mat4(transpose(rs_O.kemik.m[int(i)])); }\n"); continue; } yaz(t, par, &mut o); o.push('\n'); } } }
    o
}
fn yukle(a: &Asama, uni: &[Uni]) -> Result<String> {
    let mut o = String::from("void rs_yukle(){\n");
    for (tip, ad, n) in &a.uni { match ad.as_str() { "modelMatrix" => o += "modelMatrix = rs_O.m;", "modelViewMatrix" => o += "modelViewMatrix = rs_V.gor * rs_O.m;", "normalMatrix" => o += "normalMatrix = mat3(rs_V.gor) * rs_O.n;", "bindMatrix" => o += "bindMatrix = rs_O.bag;", "bindMatrixInverse" => o += "bindMatrixInverse = rs_O.bagT;", "receiveShadow" => o += "receiveShadow = (rs_O.golgeAl & 1u) != 0u;", "viewMatrix" => o += "viewMatrix = rs_V.gor;", "projectionMatrix" => o += "projectionMatrix = rs_V.izd;", "cameraPosition" => o += "cameraPosition = rs_V.kam;", "isOrthographic" => o += "isOrthographic = false;", "toneMappingExposure" => o += "toneMappingExposure = 1.;", "ambientLightColor" => o += "ambientLightColor = vec3(0.);", "lightProbe" => o += &format!("for (int i = 0; i < {n}; i++) lightProbe[i] = vec3(0.);"), "sunLights" => o += "sunLights[0].direction = rs_V.gunG; sunLights[0].color = rs_V.gunR;", "pointLights" => for i in 0..*n { o += &format!("pointLights[{i}].position = rs_V.nokta[{i}].p; pointLights[{i}].color = rs_V.nokta[{i}].r; pointLights[{i}].distance = rs_V.nokta[{i}].uz; pointLights[{i}].decay = rs_V.nokta[{i}].az;"); }, "boneTexture" => {} _ if ISIK.contains(&ad.as_str()) => {}
        _ => { let u = uni.iter().find(|u| u.ad == *ad).unwrap(); if !tip.contains("sampler") && u.n <= 4 { if u.n == 0 { o += &format!("{ad} = {};", oku(tip, &u.yer.to_string())?); } else { let b = bilesen(tip)?; for i in 0..u.n { o += &format!("{ad}[{i}] = {};", oku(tip, &(u.yer + i * b).to_string())?); } } } } } o.push('\n'); }
    Ok(o)
}

pub fn cevir(p: &Value) -> Result<Program> {
    let v = ayir(p["vs"].as_str().context("vs")?, "vert")?; let f = ayir(&isaretle(&dene(p["fs"].as_str().context("fs")?)), "frag")?;
    let mut uni: Vec<Uni> = vec![]; let mut yer = 0;
    for (tip, ad, n) in v.uni.iter().chain(&f.uni) { if NESNE.contains(&ad.as_str()) || BAKIS.contains(&ad.as_str()) || ISIK.contains(&ad.as_str()) || uni.iter().any(|u| u.ad == *ad) { continue; } let b = bilesen(tip).with_context(|| format!("uniform {ad}"))? * (*n).max(1); uni.push(Uni { ad: ad.clone(), tip: tip.clone(), n: *n, yer }); yer += b; }
    let mut degis: BTreeMap<String, String> = BTreeMap::new();
    for u in &uni { if u.tip.contains("sampler") { if u.n > 0 { bail!("doku dizisi uniform'u: {}", u.ad); } degis.insert(u.ad.clone(), format!("{}[int(rs_M.d[{}]) + 1]", dizi_adi(&u.tip), u.yer)); } else if u.n > 4 { degis.insert(u.ad.clone(), format!("Rs_{}(rs_mAdres({})).v", u.tip, u.yer * 4)); } }
    degis.insert("gl_VertexID".into(), "int(rs_kose)".into()); degis.insert("gl_InstanceID".into(), "int(rs_ornek)".into());
    // değişkenler: VS çıkışlarına sırayla yer
    let mut yerler = BTreeMap::new(); let mut say = 0; let mut vcik = String::new();
    for (nit, tip, ad, n, _) in &v.cik { let k = (*n).max(1) * match tip.as_str() { "mat3" => 3, "mat4" => 4, "mat2" => 2, _ => 1 }; yerler.insert(ad.clone(), say); vcik += &format!("layout(location={say}) {nit} out {tip} {ad}{};\n", if *n > 0 { format!("[{n}]") } else { String::new() }); say += k; }
    let oz = p["oz"].as_object().context("oz")?; let (mut girdi, mut vgir, mut vyuk) = (vec![], String::new(), String::new());
    for (_, tip, ad, _) in &v.gir { vgir += &format!("{tip} {ad};\n"); let d = bilesen(tip)?; let Some(q) = oz.get(ad) else { vyuk += &format!("{ad} = {};\n", if d == 4 { "vec4(0.,0.,0.,1.)".to_string() } else { format!("{tip}(0.)") }); continue; }; let k = q[0].as_u64().unwrap() as usize; let j = girdi.len(); girdi.push(ad.clone()); let ix = if q[1].as_u64() == Some(1) { "rs_ornek" } else { "rs_kose" };
        let e: Vec<String> = (0..d).map(|c| if c < k { format!("f.d[o+{c}u]") } else if c == 3 { "1.".into() } else { "0.".into() }).collect(); vyuk += &format!("{{ RsF f = RsF(rs_O.oz[{j}]); uint o = {ix} * {k}u; {ad} = {tip}({}); }}\n", e.join(",")); }
    let mut yp = vec![]; let gv = govde(&v, &uni, &degis, &mut yp); let gf = govde(&f, &uni, &degis, &mut yp);
    // ters derinlik (yakın 1, uzak 0): uzakta hassasiyet kaybolmaz. İzdüşümlü malzemede doğrudan w'den, gökyüzü gibilerde z'den
    let gov = ana(&gv);
    let ters = if gov.matches("projectionMatrix").count() > 1 /* three.js değişkeni her yerde bildirir; önemli olan kullanılması */ { /* eski motorun derinliği 24 bitti: 6 km'de 36 m'lik basamak, araziye değen işaretleri tam gösteriyordu. Aynı pay (2^-24) hareketli kemiksiz nesneye verilir; 100 m'de 1 cm eder */ "gl_Position.z = rs_V.zt.x * gl_Position.w + rs_V.zt.y; if ((rs_O.golgeAl & 4u) != 0u) gl_Position.z += 5.96e-8 * gl_Position.w;" } else { "gl_Position.z = .5 * (gl_Position.w - gl_Position.z);" };
    let yuk = yukle(&v, &uni)?;
    let vs = format!("{ORTAK}\n{vcik}{vgir}uint rs_ornek, rs_kose;\ninvariant gl_Position;\n{gov}\n{yuk}\n{vyuk}}}\nvoid main(){{ rs_kose = uint(gl_VertexIndex); if (rs_O.ek != 0u) {{ rs_ornek = rs_I.d[rs_kose / rs_O.ek]; rs_kose %= rs_O.ek; }} else rs_ornek = rs_ornekNo(); rs_yukle(); main_(); {ters} }}\n");
    // aynı köşe hesabının üçgen eleyen (compute) eşi: rs_V ve rs_M değişken olur, öznitelikler köşe başına yeniden yüklenir
    let hesap = |son: &str| { let ort: String = ORTAK.lines().filter(|l| !l.contains("uniform RsPC") && !l.contains("rs_ornekNo")).map(|l| if l.starts_with("#version") { format!("{l}\n#extension GL_KHR_shader_subgroup_basic : require\n#extension GL_KHR_shader_subgroup_arithmetic : require\n#extension GL_KHR_shader_subgroup_ballot : require\n") } else if l.contains("rs_mAdres") { format!("RsBakis rs_V; RsNesne rs_O; RsF rs_M;\n{l}\n") } else { format!("{l}\n") }).collect(); let cg: String = v.cik.iter().map(|(_, tip, ad, n, _)| format!("{tip} {ad}{};\n", if *n > 0 { format!("[{n}]") } else { String::new() })).collect();
        format!("{ort}{cg}{vgir}uint rs_ornek, rs_kose; vec4 rs_Konum;\n{}\n{yuk}}}\nvec4 rs_yer(uint orn, uint kose) {{ rs_ornek = orn; rs_kose = kose;\n{vyuk} main_(); return rs_Konum; }}\n{}", gov.replace("gl_Position", "rs_Konum"), include_str!("../golge/deger.glsl").to_string() + son) };
    let ele = hesap(include_str!("../golge/ele.glsl")); let ort = hesap(include_str!("../golge/ort.glsl")); let kose = hesap(include_str!("../golge/kose.glsl"));
    let mut fgir = String::new(); for (nit, tip, ad, n) in &f.gir { let y = yerler.get(ad).ok_or_else(|| anyhow!("VS'de olmayan değişken {ad}"))?; fgir += &format!("layout(location={y}) {nit} in {tip} {ad}{};\n", if *n > 0 { format!("[{n}]") } else { String::new() }); }
    let cik = |d: bool| f.cik.iter().map(|(_, tip, ad, _, y)| if d { format!("{tip} {ad};\n") } else { format!("layout(location={y}) out {tip} {ad};\n") }).collect::<String>();
    let gun = f.uni.iter().any(|u| u.1 == "sunLights"); let golgeli = f.gir.iter().any(|g| g.2 == "vSunShadowWorldPosition"); let nor = f.gir.iter().any(|g| g.2 == "vNormal"); let c0 = f.cik.iter().find(|c| c.4 == 0).map(|c| c.2.clone()).unwrap_or_default();
    let gri = if nor { format!("float gg = 1.; vec3 gn = normalize(vNormal);{}{}{c0} = vec4(vec3(.18 + .72 * gg), 1.);", if gun && golgeli { "gg = receiveShadow ? rs_golge(vSunShadowWorldPosition, vSunShadowWorldNormal) : 1.;" } else { "" }, if gun { "gg *= max(0., dot(gn, sunLights[0].direction));" } else { "" }) } else { String::new() };
    let fsy = |d: bool, son: &str| -> Result<String> { Ok(format!("{ORTAK}\n#define RS_PARCA\n{}{}\n{fgir}{}{}\n{}}}\nvoid main(){{ rs_yukle(); main_(); {son} }}\n", include_str!("../golge/golge.glsl"), isin_oku(), cik(d), ana(&gf), yukle(&f, &uni)?)) };
    let atar = f.oge.iter().any(|o| matches!(o, Oge::Islev { t, .. } if t.iter().any(|x| x == "discard")));
    // desen bloğu: ana işlevde gYr ile biten { ... }
    let ek = "#extension GL_KHR_shader_subgroup_basic : require\n#extension GL_KHR_shader_subgroup_quad : require\n#extension GL_ARB_fragment_shader_interlock : enable\n"; let bas = ORTAK.replacen("#version 460\n", &format!("#version 460\n{ek}"), 1); let yuk = yukle(&f, &uni)?; let kur = |govde: &str, on: &str| format!("{bas}\n#define RS_PARCA\n{on}{}{}\n{}\n{fgir}{}{}\n{yuk}}}\n#ifndef RS_SON\n#define RS_SON\n#endif\nvoid main(){{ rs_yukle(); main_(); RS_SON }}\n", include_str!("../golge/golge.glsl"), isin_oku(), include_str!("../golge/onbellek.glsl"), cik(false), ana(govde));
    const GA: &str = "gA = vec4(normalize(nonPerturbedNormal).xy,"; let gy = isik_sonrasi(&gf); let isikli = gy.is_some() && gf.contains("RS_GUNES_SON") && gf.contains(GA) && gf.contains("vViewPosition") && std::env::var("ISIK").as_deref() != Ok("0");
    let fs_yaz = isikli.then(|| { let gf = gy.as_ref().unwrap(); let son = gf.rfind('}').unwrap(); let m = gf.rfind("void main").unwrap(); let arka = if gf[m..].contains("normal *= faceDirection") { "!gl_FrontFacing" } else { "false" };
        kur(&format!("{} rsYa = {c0}.rgb; rsYs = rsS; rsYg = gA; rsYk = {arka}; rsYl = receiveShadow; {c0}.rgb += rsS * rsG; {}", &gf[..son], &gf[son..]), "layout(early_fragment_tests, pixel_interlock_ordered) in; /* aynı derinlikte iki yüzey varsa önbelleğe yazış sırası çizim sırasıdır: kare hep aynı çıkar */\nvec3 rsYa, rsYs; vec4 rsYg; bool rsYk, rsYl;\n#define RS_SON beginInvocationInterlockARB(); rs_isYaz(rsYa, rsYs, rsYg, rsYk, rsYl); endInvocationInterlockARB();\n#define RS_GUNES_BAS vec3 rsR = directLight.color; ReflectedLight rsO = reflectedLight;\n#define RS_GUNES_ORTA float rsG = rsR.r > 0. ? directLight.color.r / rsR.r : 1.; directLight.color = rsR;\n#define RS_GUNES_SON vec3 rsS = max(reflectedLight.directDiffuse - rsO.directDiffuse + reflectedLight.directSpecular - rsO.directSpecular, 0.); reflectedLight = rsO;\n") });
    let fs_onb = desen_blogu(&gf).filter(|_| !atar).map(|(a, b)| [kur(&format!("{} rs_onbYaz(diffuseColor.rgb, gYn, gYr); {}", &gf[..b], &gf[b..]), "layout(early_fragment_tests) in;\n"), kur(&format!("{} if (!rs_onbOku(vWp, diffuseColor, gYn, gYr)) {}", &gf[..a], &gf[a..]), "")]);
    let kay = p["fs"].as_str().unwrap_or(""); let duman = kay.find("float yog(vec3 p, bool ince").is_some_and(|k| { let o = ozet(kay[k..].replace(char::is_whitespace, "").as_bytes()); if o != DUMAN_OZET { println!("UYARI duman kaynağı değişmiş ({o:#x}), bulut gerçek çiziliyor"); } o == DUMAN_OZET }).then(|| { let m = gf.rfind("void main").unwrap(); let ce = |t: &str| ["uB", "uD", "uE", "uG3", "uDer"].iter().fold(t.to_string(), |t, a| t.replace(&format!("{a}["), &format!("{}[", degis[*a])).replace(&format!("{a},"), &format!("{},", degis[*a]))); let (or, pi, ci) = (ce(include_str!("../golge/duman_ortak.glsl")), ce(include_str!("../golge/duman_pis.glsl")), ce(include_str!("../golge/duman_ciz.glsl")));
        [format!("{ORTAK}\n{}\n{yuk}}}\n{or}\n{pi}", &gf[..m]), format!("{ORTAK}\n{fgir}{}{}\n{yuk}}}\n{or}\n{ci}\nvoid main(){{ rs_yukle(); main_(); }}\n", cik(false), &gf[..m])] });
    Ok(Program { duman, fs_onb, fs_yaz, vs, ele, ort, kose, fs: fsy(false, "")?, fs_derin: fsy(true, "")?, fs_gri: fsy(false, &gri)?, fs_duz: fsy(false, &if nor { format!("{c0} = vec4(vec3(.5), 1.);") } else { String::new() })?, uni, girdi, atar, cikis: f.cik.len() })
}
/// hata ayıklama: DENE='ifade' ortamda varsa ana işlevin sonunda o ifade renk olarak yazılır (yerel değişkenlere de erişir; eski motorda da aynısı var)
/// ışık hesabına işaret koyar ve sonucu değiştirmeyen boş işleri atlatır: sönük ışık, güneşe sırtı dönük yüzeyin gölgesi
fn isaretle(s: &str) -> String {
    const IF: &str = "if ( directLight.color != vec3( 0. ) ) "; let mut o = s.replace("RE_Direct( directLight,", &format!("{IF}RE_Direct( directLight,"));
    if isinli() { const TD: &str = "vec3 totalDiffuse = reflectedLight.directDiffuse"; if o.contains(TD) && o.contains("vViewPosition") { /* ISIN_BAK=1 yalnız ortam ışığı, 2 gök payı, 3 yansıyan ışık (yüzey rengi olmadan) */ let bak = match std::env::var("ISIN_BAK").as_deref() { Ok("1") => "reflectedLight.directDiffuse = reflectedLight.directSpecular = reflectedLight.indirectSpecular = vec3(0.); ", Ok(k) => if k == "2" { "reflectedLight.directDiffuse = reflectedLight.directSpecular = reflectedLight.indirectSpecular = vec3(0.); reflectedLight.indirectDiffuse = vec3(rs_isBak.a) * .5; " } else { "reflectedLight.directDiffuse = reflectedLight.directSpecular = reflectedLight.indirectSpecular = vec3(0.); reflectedLight.indirectDiffuse = rs_isBak.rgb; " }, _ => "" }; let dif = if o.contains("material.diffuseContribution =") { "material.diffuseContribution" } else { "material.diffuseColor" }; o = o.replacen(TD, &format!("rs_isinUygula( vViewPosition, {dif}, reflectedLight.indirectDiffuse, reflectedLight.indirectSpecular ); {bak}{TD}"), 1).replace("outgoingLight *= altGolge(", "outgoingLight *= rs_altG("); } }
    let Some(i) = o.find("directLight.color *= ( directLight.visible && receiveShadow ) ? getSunShadow(") else { return o }; let Some(e) = o[i..].find(';').map(|k| i + k + 1) else { return o }; let Some(r) = o[e..].find(IF).map(|k| e + k) else { return o }; let Some(b) = o[r..].find(';').map(|k| r + k + 1) else { return o };
    o = format!("{}RS_GUNES_BAS {}{}RS_GUNES_ORTA {} RS_GUNES_SON {}", &o[..i], o[i..e].replacen("receiveShadow )", "receiveShadow && dot( geometryNormal, directLight.direction ) > 0. )", 1), &o[e..r], &o[r..b], &o[b..]); o }
fn dene(s: &str) -> String { let Ok(e) = std::env::var("DENE") else { return s.into() }; if !s.contains("reflectedLight") { return s.into(); } let k = s.rfind('}').unwrap(); format!("{} gl_FragColor = vec4({e}, 1.); }}\n", &s[..k]) }
/// ışık döngüsünden sonra rengi değiştiren satırlar: `outgoingLight *= X;` güneş payına (rsS) da uygulanır; tanınmayan değişiklik varsa None (o malzemede ışık önbelleği kullanılmaz)
fn isik_sonrasi(s: &str) -> Option<String> {
    let b = s.rfind("RS_GUNES_SON")?; let mut k = String::new(); for (i, c) in s[b..].split_inclusive(';').enumerate() { let t: String = c.split_whitespace().collect::<Vec<_>>().join(" ");
        if i > 0 && (t.contains("totalDiffuse =") && !t.contains("vec3 totalDiffuse = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse;") || t.contains("reflectedLight.direct") && t.contains("*=")) { return None; }
        if let Some(x) = t.split("outgoingLight *=").nth(1) { let x = x.trim_end_matches(';'); let on = &c[..c.find("outgoingLight *=")?]; k += &format!("{on}{{ vec3 rsK = vec3({x}); outgoingLight *= rsK; rsS *= rsK; }}"); } else if t.contains("outgoingLight =") && !t.contains("vec3 outgoingLight =") { return None; } else { k += c; } }
    Some(format!("{}{k}", &s[..b])) }
/// ana işlevde `gYr = ...;` ile biten süslü bloğun başı ve sonu
fn desen_blogu(s: &str) -> Option<(usize, usize)> { let m = s.rfind("void main")?; let g = m + s[m..].find("gYr =")?; let k = m + s[m..].rfind("gYr =").filter(|k| m + k >= g)?; let b = k + s[k..].find('}')? + 1; let mut der = 0; for (i, c) in s[m..b].char_indices().rev() { match c { '}' => der += 1, '{' => { der -= 1; if der == 0 { return Some((m + i, b)); } } _ => {} } } None }
fn ana(s: &str) -> String { // void main( -> void main_(
    let k = s.rfind("void main").expect("main yok"); format!("{}void main_{}", &s[..k], &s[k + 9..]) }

pub fn uni_json(p: &Program) -> Value { json!({ "uni": p.uni.iter().map(|u| json!({ "ad": u.ad, "tip": u.tip, "n": u.n })).collect::<Vec<_>>() }) }

#[cfg(test)]
mod sina {
    use super::*;
    /// küçük bir three.js programı: çizim, ön derinlik, gri ve üçgen eleme sürümlerinin hepsi derlenmeli
    #[test]
    fn dort_surum_derlenir() {
        let vs = "#version 300 es\n#define varying out\nprecision highp float;\nuniform mat4 modelMatrix; uniform mat4 modelViewMatrix; uniform mat4 projectionMatrix; uniform mat3 normalMatrix; uniform float uZ; uniform sampler2D uG;\nin vec3 position; in vec3 normal; in vec2 uv; in mat4 instanceMatrix;\nvarying vec2 vUv; varying vec3 vNormal;\nvoid main() { vUv = uv; vNormal = normalMatrix * normal; vec4 p = instanceMatrix * vec4(position, 1.); p.x += sin(uZ + float(gl_VertexID)) * texture(uG, uv).r; gl_Position = projectionMatrix * modelViewMatrix * p; }\n";
        let fs = "#version 300 es\n#define varying in\nprecision highp float;\nlayout(location = 0) out highp vec4 pc_fragColor; layout(location = 1) out highp vec4 gB;\nuniform vec3 diffuse; varying vec2 vUv; varying vec3 vNormal;\nvoid main() { if (vUv.x > .9) discard; pc_fragColor = vec4(diffuse, 1.); gB = vec4(vNormal, 1.); }\n";
        let p = cevir(&json!({ "tip": "sina", "vs": vs, "fs": fs, "oz": { "position": [3, 0], "normal": [3, 0], "uv": [2, 0], "instanceMatrix": [16, 1] } })).unwrap();
        for (ad, a, k) in [("vs", "vert", &p.vs), ("fs", "frag", &p.fs), ("derin", "frag", &p.fs_derin), ("gri", "frag", &p.fs_gri), ("ele", "comp", &p.ele), ("ort", "comp", &p.ort)] { if let Err(e) = derle(ad, a, k) { panic!("{ad}: {e:#}"); } }
        assert!(p.atar && p.cikis == 2);
    }
}
