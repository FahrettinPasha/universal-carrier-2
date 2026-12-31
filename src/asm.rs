//! Assembly çekirdekleri ve düz Rust eşleri. Rust eşi doğruluk ölçüsüdür; assembly yalnız ölçümde daha hızlıysa kullanılır (`motor_rs asmolc`).
use std::arch::global_asm;
global_asm!(include_str!("../asm/cekirdek.s"), options(raw));

/// iki yönlü kübik için harita tanımı; düzen assembly ile aynı (sıra değişmez)
#[repr(C)]
pub struct Tb { pub h: *const f32, pub hs: *const f32, pub carp: f64, pub kay: f64, pub n: u64 }
extern "sysv64" {
    fn mrs_taban(x: *const f64, y: *const f64, uw: *const f64, cik: *mut f64, n: usize, t: *const Tb);
    fn mrs_gur(x: *const f64, y: *const f64, p: *const f32, cik: *mut f64, n: usize);
    fn mrs_ele(x: *const f32, y: *const f32, z: *const f32, r: *const f32, d: *const [[f32; 4]; 6], o: *mut u8, enaz: f32, n: usize);
    fn mrs_rgbe(r: *const u8, g: *const u8, b: *const u8, e: *const u8, cik: *mut [u16; 4], n: usize);
}
pub fn var() -> bool { static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var_os("ASMSIZ").is_none() && is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") && is_x86_feature_detected!("f16c")) }

/// yükseklik haritası (kare, satır satır). Noktalar kenardan en az 2 göz içeride olmalı; assembly sınır denetlemez, burada denetlenir.
pub struct Harita<'a> { pub h: &'a [f32], pub hs: Option<&'a [f32]>, pub n: usize, pub carp: f64, pub kay: f64 }
impl Harita<'_> {
    pub fn icinde(&self, x: f64, y: f64) -> bool { let (u, v) = (x * self.carp + self.kay, y * self.carp + self.kay); let s = (self.n - 3) as f64; u >= 1. && v >= 1. && u < s && v < s }
    pub fn taban(&self, x: &[f64], y: &[f64], uw: &[f64], o: &mut [f64]) {
        let n = x.len(); assert!(y.len() == n && uw.len() == n && o.len() == n && self.h.len() >= self.n * self.n && self.hs.is_none_or(|h| h.len() >= self.n * self.n)); assert!((0..n).all(|i| self.icinde(x[i], y[i])), "nokta haritanın dışında");
        if var() { let t = Tb { h: self.h.as_ptr(), hs: self.hs.map_or(std::ptr::null(), |h| h.as_ptr()), carp: self.carp, kay: self.kay, n: self.n as u64 }; unsafe { mrs_taban(x.as_ptr(), y.as_ptr(), uw.as_ptr(), o.as_mut_ptr(), n, &t) } } else { self.taban_rs(x, y, uw, o) }
    }
    #[inline(always)]
    pub fn taban_rs(&self, x: &[f64], y: &[f64], uw: &[f64], o: &mut [f64]) {
        let ag = |t: f64| [t * (-0.5 + t * (1. - 0.5 * t)), 1. + t * t * (-2.5 + 1.5 * t), t * (0.5 + t * (2. - 1.5 * t)), t * t * (-0.5 + 0.5 * t)];
        for i in 0..x.len() { let (u, v) = (x[i] * self.carp + self.kay, y[i] * self.carp + self.kay); let (iu, iv) = (u.floor(), v.floor()); let (a, b) = (ag(u - iu), ag(v - iv)); let bas = (iv as usize - 1) * self.n + iu as usize - 1; let mut t = 0.;
            for (k, b) in b.iter().enumerate() { let j = bas + k * self.n; let s: &[f32; 4] = self.h[j..j + 4].try_into().unwrap(); let mut p: [f64; 4] = s.map(|q| q as f64); if let Some(hs) = self.hs { let s: &[f32; 4] = hs[j..j + 4].try_into().unwrap(); for q in 0..4 { p[q] += (s[q] as f64 - p[q]) * uw[i]; } } t += b * (p[0] * a[0] + p[1] * a[1] + p[2] * a[2] + p[3] * a[3]); } o[i] = t; }
    }
}

/// `ortak.js` rng ve P tablosu
pub fn tablo() -> &'static [f32; 65536] { static T: std::sync::OnceLock<Box<[f32; 65536]>> = std::sync::OnceLock::new(); T.get_or_init(|| { let mut a = 77u32.wrapping_mul(2654435761); let mut o = vec![0f32; 65536]; for p in &mut o { a = a.wrapping_add(0x6D2B79F5); let mut q = (a ^ a >> 15).wrapping_mul(1 | a); q = q.wrapping_add((q ^ q >> 7).wrapping_mul(61 | q)) ^ q; *p = ((q ^ q >> 14) as f64 / 4294967296.) as f32; } o.try_into().unwrap() }) }
/// değer gürültüsü (`ortak.js` gur), toplu
pub fn gur(x: &[f64], y: &[f64], o: &mut [f64]) { let n = x.len(); assert!(y.len() == n && o.len() == n); let p = tablo(); if var() { let m = n / 4 * 4; unsafe { mrs_gur(x.as_ptr(), y.as_ptr(), p.as_ptr(), o.as_mut_ptr(), m) } gur_rs(&x[m..], &y[m..], p, &mut o[m..]); } else { gur_rs(x, y, p, o) } }
#[inline(always)]
pub fn gur_rs(x: &[f64], y: &[f64], p: &[f32; 65536], o: &mut [f64]) {
    let hs = |i: i32, j: i32| p[((i.wrapping_mul(73856093) ^ j.wrapping_mul(19349663)) as u32 >> 7 & 65535) as usize] as f64; let yu = |t: f64| t * t * t * (t * (t * 6. - 15.) + 10.);
    for ((x, y), o) in x.iter().zip(y).zip(o) { let (fx, fy) = (x.floor(), y.floor()); let (i, j) = (fx as i32, fy as i32); let (u, v) = (yu(x - fx), yu(y - fy)); let (a, b, c, d) = (hs(i, j), hs(i.wrapping_add(1), j), hs(i, j.wrapping_add(1)), hs(i.wrapping_add(1), j.wrapping_add(1))); *o = a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
}

/// küre-kesik koni elemesi: o[i] |= görünür
pub fn ele(x: &[f32], y: &[f32], z: &[f32], r: &[f32], d: &[[f32; 4]; 6], enaz: f32, o: &mut [u8]) { let n = o.len(); assert!(x.len() == n && y.len() == n && z.len() == n && r.len() == n); let m = if var() { n / 8 * 8 } else { 0 }; if m > 0 { unsafe { mrs_ele(x.as_ptr(), y.as_ptr(), z.as_ptr(), r.as_ptr(), d, o.as_mut_ptr(), enaz, m) } } ele_rs(&x[m..], &y[m..], &z[m..], &r[m..], d, enaz, &mut o[m..]) }
#[inline(always)]
pub fn ele_rs(x: &[f32], y: &[f32], z: &[f32], r: &[f32], d: &[[f32; 4]; 6], enaz: f32, o: &mut [u8]) { let n = o.len(); let (x, y, z, r) = (&x[..n], &y[..n], &z[..n], &r[..n]); for i in 0..n { let mut g = r[i] >= enaz; for q in d { g &= q[0] * x[i] + q[1] * y[i] + q[2] * z[i] + q[3] >= -r[i]; } o[i] |= g as u8; } }

/// f32 -> yarım, sıfıra doğru kırpar (three.js DataUtils.toHalfFloat ile aynı; girdi 0..65504)
#[inline(always)]
pub fn yarim(f: f32) -> u16 { let b = f.to_bits(); let e = (b >> 23) as i32 - 112; if e > 0 { ((e as u32) << 10 | (b & 0x7fffff) >> 13) as u16 } else if e > -11 { ((b & 0x7fffff | 0x800000) >> (14 - e)) as u16 } else { 0 } }
pub fn rgbe(r: &[u8], g: &[u8], b: &[u8], e: &[u8], o: &mut [[u16; 4]]) { let n = o.len(); assert!(r.len() == n && g.len() == n && b.len() == n && e.len() == n); let m = if var() { n / 8 * 8 } else { 0 }; if m > 0 { unsafe { mrs_rgbe(r.as_ptr(), g.as_ptr(), b.as_ptr(), e.as_ptr(), o.as_mut_ptr(), m) } } rgbe_rs(&r[m..], &g[m..], &b[m..], &e[m..], &mut o[m..]) }
#[inline(always)]
pub fn rgbe_rs(r: &[u8], g: &[u8], b: &[u8], e: &[u8], o: &mut [[u16; 4]]) { let n = o.len(); let (r, g, b, e) = (&r[..n], &g[..n], &b[..n], &e[..n]); for i in 0..n { let k = f32::from_bits((e[i].saturating_sub(1) as u32) << 23); let c = |v: u8| yarim((v as f32 * k / 255.).min(65504.)); o[i] = [c(r[i]), c(g[i]), c(b[i]), 0x3c00]; } }

/// Rust eşlerinin AVX2 izniyle derlenmiş hâli: adil kıyas için (derleyici de aynı komutları kullanabilsin)
#[target_feature(enable = "avx2,fma,f16c,bmi2")]
unsafe fn taban_av(h: &Harita, x: &[f64], y: &[f64], uw: &[f64], o: &mut [f64]) { h.taban_rs(x, y, uw, o) }
#[target_feature(enable = "avx2,fma,f16c,bmi2")]
unsafe fn gur_av(x: &[f64], y: &[f64], o: &mut [f64]) { gur_rs(x, y, tablo(), o) }
#[target_feature(enable = "avx2,fma,f16c,bmi2")]
unsafe fn ele_av(x: &[f32], y: &[f32], z: &[f32], r: &[f32], d: &[[f32; 4]; 6], enaz: f32, o: &mut [u8]) { ele_rs(x, y, z, r, d, enaz, o) }
#[target_feature(enable = "avx2,fma,f16c,bmi2")]
unsafe fn rgbe_av(r: &[u8], g: &[u8], b: &[u8], e: &[u8], o: &mut [[u16; 4]]) { rgbe_rs(r, g, b, e, o) }

pub struct Zar(pub u64);
impl Zar { pub fn u(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ z >> 30).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ z >> 27).wrapping_mul(0x94D049BB133111EB); z ^ z >> 31 } pub fn f(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * (self.u() >> 11) as f64 / (1u64 << 53) as f64 } }

/// `motor_rs asmolc`: üç yazım, tek çekirdek, 15 tekrarın ortancası (ns / eleman)
pub fn olc() {
    if !var() { println!("bu işlemcide AVX2 yok, assembly kapalı"); return; } let mut z = Zar(1); use std::hint::black_box as bak; const N: usize = 1 << 16;
    let sure = |f: &mut dyn FnMut()| { let mut t: Vec<f64> = (0..15).map(|_| { let s = std::time::Instant::now(); for _ in 0..8 { f(); } s.elapsed().as_secs_f64() * 1e9 / (8 * N) as f64 }).collect(); t.sort_by(f64::total_cmp); t[7] };
    let yaz = |ad: &str, t: [f64; 3]| { let en = t[0].min(t[1]); println!("{ad:<22} düz Rust {:7.3}   Rust+AVX2 {:7.3}   assembly {:7.3} ns   -> {} ({:.2} kat)", t[0], t[1], t[2], if t[2] < en { "assembly" } else { "Rust" }, en / t[2]); };
    let nk = 1920; let h: Vec<f32> = (0..nk * nk).map(|_| z.f(0., 2000.) as f32).collect(); let hs: Vec<f32> = h.iter().map(|q| q * 0.5).collect(); let x: Vec<f64> = (0..N).map(|i| (i % 512) as f64 * 1.3 - 300. + z.f(0., 1.)).collect(); let y: Vec<f64> = (0..N).map(|i| (i / 512) as f64 * 2.1 - 100. + z.f(0., 1.)).collect(); let uw: Vec<f64> = (0..N).map(|_| z.f(0., 1.)).collect(); let mut o = vec![0f64; N];
    for (ad, hs) in [("arazi yüksekliği", None), ("arazi (yumuşatmalı)", Some(&hs[..]))] { let k = Harita { h: &h, hs, n: nk, carp: 0.25, kay: 959.5 }; let t = Tb { h: h.as_ptr(), hs: hs.map_or(std::ptr::null(), |h| h.as_ptr()), carp: k.carp, kay: k.kay, n: nk as u64 };
        yaz(ad, [sure(&mut || k.taban_rs(bak(&x), &y, &uw, bak(&mut o[..]))), sure(&mut || unsafe { taban_av(&k, bak(&x), &y, &uw, bak(&mut o[..])) }), sure(&mut || unsafe { mrs_taban(bak(&x).as_ptr(), y.as_ptr(), uw.as_ptr(), bak(&mut o[..]).as_mut_ptr(), N, &t) })]); }
    yaz("gürültü", [sure(&mut || gur_rs(bak(&x), &y, tablo(), bak(&mut o[..]))), sure(&mut || unsafe { gur_av(bak(&x), &y, bak(&mut o[..])) }), sure(&mut || unsafe { mrs_gur(bak(&x).as_ptr(), y.as_ptr(), tablo().as_ptr(), bak(&mut o[..]).as_mut_ptr(), N) })]);
    let f = |z: &mut Zar, a: f64, b: f64| (0..N).map(|_| z.f(a, b) as f32).collect::<Vec<f32>>(); let (kx, ky, kz, kr) = (f(&mut z, -200., 200.), f(&mut z, -20., 20.), f(&mut z, -400., 10.), f(&mut z, 0.1, 3.)); let d = [[0.8, 0., -0.6, 0.], [-0.8, 0., -0.6, 0.], [0., 0.9, -0.43, 0.], [0., -0.9, -0.43, 0.], [0., 0., -1., -0.1], [0., 0., 1., 300.]]; let mut g = vec![0u8; N];
    yaz("görünürlük elemesi", [sure(&mut || ele_rs(bak(&kx), &ky, &kz, &kr, &d, 0.2, bak(&mut g[..]))), sure(&mut || unsafe { ele_av(bak(&kx), &ky, &kz, &kr, &d, 0.2, bak(&mut g[..])) }), sure(&mut || unsafe { mrs_ele(bak(&kx).as_ptr(), ky.as_ptr(), kz.as_ptr(), kr.as_ptr(), &d, bak(&mut g[..]).as_mut_ptr(), 0.2, N) })]);
    let b: Vec<Vec<u8>> = (0..4).map(|k| (0..N).map(|_| if k == 3 { 120 + (z.u() % 20) as u8 } else { z.u() as u8 }).collect()).collect(); let mut c = vec![[0u16; 4]; N];
    yaz("gökyüzü çözme", [sure(&mut || rgbe_rs(bak(&b[0]), &b[1], &b[2], &b[3], bak(&mut c[..]))), sure(&mut || unsafe { rgbe_av(bak(&b[0]), &b[1], &b[2], &b[3], bak(&mut c[..])) }), sure(&mut || unsafe { mrs_rgbe(bak(&b[0]).as_ptr(), b[1].as_ptr(), b[2].as_ptr(), b[3].as_ptr(), bak(&mut c[..]).as_mut_ptr(), N) })]);
}

#[cfg(test)]
mod sina { use super::*;
    const N: usize = 1 << 21;
    #[test] fn taban_esit() { let mut z = Zar(3); let n = 256; let h: Vec<f32> = (0..n * n).map(|_| z.f(-10., 3000.) as f32).collect(); let hs: Vec<f32> = (0..n * n).map(|_| z.f(-10., 3000.) as f32).collect(); let x: Vec<f64> = (0..N).map(|_| z.f(1., 252.999) * 4. - 510.).collect(); let y: Vec<f64> = (0..N).map(|i| if i % 5 == 0 { (z.u() % 250 + 1) as f64 * 4. - 510. } else { z.f(1., 252.999) * 4. - 510. }).collect(); let uw: Vec<f64> = (0..N).map(|i| if i % 7 == 0 { 0. } else { z.f(0., 1.) }).collect();
        for hs in [None, Some(&hs[..])] { let k = Harita { h: &h, hs, n, carp: 0.25, kay: 127.5 }; let (mut a, mut b) = (vec![0.; N], vec![0.; N]); k.taban(&x, &y, &uw, &mut a); k.taban_rs(&x, &y, &uw, &mut b); let f = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0., f64::max); assert!(f < 1e-8, "fark {f}"); } }
    #[test] #[should_panic(expected = "dışında")] fn taban_disari_yok() { let h = vec![0f32; 64 * 64]; let k = Harita { h: &h, hs: None, n: 64, carp: 1., kay: 0. }; k.taban(&[f64::NAN], &[5.], &[0.], &mut [0.]); }
    #[test] fn gur_esit() { let mut z = Zar(5); let u = |z: &mut Zar| (0..N + 3).map(|i| match i % 9 { 0 => (z.u() % 4000) as f64 - 2000., 1 => z.f(-1e6, 1e6), _ => z.f(-3000., 3000.) }).collect::<Vec<f64>>(); let (x, y) = (u(&mut z), u(&mut z)); let (mut a, mut b) = (vec![0.; N + 3], vec![0.; N + 3]); gur(&x, &y, &mut a); gur_rs(&x, &y, tablo(), &mut b); let f = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0., f64::max); assert!(f < 1e-12, "fark {f}"); assert!(b.iter().all(|q| (-1e-9..=1.0 + 1e-9).contains(q))); }
    /// yuvarlama farkı yalnız tam sınırda olabilir; o da kürenin %2 payının çok altında. Belirgin görünen hiçbir nesne elenmemeli.
    #[test] fn ele_esit() { let mut z = Zar(7); let f = |z: &mut Zar, a: f64, b: f64| (0..N + 5).map(|i| if i % 1009 == 0 { f32::NAN } else { z.f(a, b) as f32 }).collect::<Vec<f32>>(); let (x, y, k, r) = (f(&mut z, -90., 90.), f(&mut z, -30., 30.), f(&mut z, -100., 10.), f(&mut z, 0., 4.)); let mut top = 0;
        for _ in 0..4 { let d: [[f32; 4]; 6] = std::array::from_fn(|_| { let v = [z.f(-1., 1.), z.f(-1., 1.), z.f(-1., 1.)]; let u = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); [(v[0] / u) as f32, (v[1] / u) as f32, (v[2] / u) as f32, z.f(0., 60.) as f32] }); let (mut a, mut b) = (vec![0u8; N + 5], vec![0u8; N + 5]); ele(&x, &y, &k, &r, &d, 0.3, &mut a); ele_rs(&x, &y, &k, &r, &d, 0.3, &mut b);
            for i in 0..N + 5 { if a[i] != b[i] { let u = d.iter().map(|q| (q[0] as f64 * x[i] as f64 + q[1] as f64 * y[i] as f64 + q[2] as f64 * k[i] as f64 + q[3] as f64 + r[i] as f64).abs()).fold(1e9, f64::min); assert!(u < 1e-4, "{i}: {u}"); } top += a[i] as usize; } } assert!(top > 1000); }
    #[test] fn rgbe_esit() { let mut r = vec![]; let mut e = vec![]; for i in 0..65536u32 { r.push(i as u8); e.push((i >> 8) as u8); } let g: Vec<u8> = r.iter().map(|q| q.wrapping_mul(7)).collect(); let b: Vec<u8> = r.iter().map(|q| 255 - q).collect(); let (mut p, mut q) = (vec![[0u16; 4]; 65536], vec![[0u16; 4]; 65536]); rgbe(&r, &g, &b, &e, &mut p); rgbe_rs(&r, &g, &b, &e, &mut q); assert!(p == q);
        // three.js: Math.min(c * 2^(e-128) / 255, 65504) -> f32 -> kırp
        for i in 0..65536 { let s = 2f64.powi(e[i] as i32 - 128) / 255.; let js = yarim((r[i] as f64 * s).min(65504.) as f32); assert_eq!(p[i][0], js, "c {} e {}", r[i], e[i]); } }
    #[test] fn yarim_duz() { assert_eq!([yarim(1.), yarim(0.5), yarim(65504.), yarim(0.), yarim(6.1035156e-5), yarim(5.9604645e-8), yarim(2.0f32.powi(-15))], [0x3c00, 0x3800, 0x7bff, 0, 0x400, 1, 0x200]); }
}
