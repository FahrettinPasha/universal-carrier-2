//! Gökyüzü resmi (Radiance .hdr, RLE): three.js HDRLoader'ın yarım kayan noktalı çıktısıyla aynı baytlar
use crate::asm;
use anyhow::{bail, ensure, Context, Result};
use rayon::prelude::*;

/// yanıt: u32 en, u32 boy, sonra en*boy RGBA yarım
pub fn coz(b: &[u8]) -> Result<Vec<u8>> {
    ensure!(b.starts_with(b"#?"), "hdr değil"); let mut p = 0; let (mut w, mut h) = (0usize, 0usize); while w == 0 { let n = b[p..].iter().take(4096).position(|c| *c == b'\n').context("hdr başlığı")?; let s = std::str::from_utf8(&b[p..p + n]).unwrap_or(""); p += n + 1; if s.starts_with("EXPOSURE") || s.starts_with("GAMMA") { bail!("hdr başlığında {s}: desteklenmiyor"); } if let Some(q) = s.strip_prefix("-Y ") { let (y, x) = q.split_once(" +X ").context("hdr boyu")?; (h, w) = (y.trim().parse()?, x.trim().parse()?); } }
    ensure!((8..=16384).contains(&w) && (1..=16384).contains(&h), "hdr boyu {w}x{h}");
    // satır başları ancak sırayla bulunur; açma satır satır paralel
    let mut bas = Vec::with_capacity(h); for _ in 0..h { ensure!(b.get(p..p + 4) == Some(&[2, 2, (w >> 8) as u8, w as u8][..]), "hdr satırı RLE değil"); p += 4; bas.push(p); for _ in 0..4 { let mut n = 0; while n < w { let c = *b.get(p).context("hdr kısa")? as usize; let (c, k) = if c > 128 { (c - 128, 1) } else { (c, c) }; ensure!(c > 0 && n + c <= w, "hdr satırı bozuk"); n += c; p += 1 + k; } } } ensure!(p <= b.len(), "hdr kısa");
    let mut o = vec![0u8; 8 + w * h * 8]; o[..4].copy_from_slice(&(w as u32).to_le_bytes()); o[4..8].copy_from_slice(&(h as u32).to_le_bytes());
    o[8..].par_chunks_mut(w * 8).zip(bas).for_each_init(|| (vec![0u8; w * 4], vec![[0u16; 4]; w]), |(s, c), (o, mut p)| { let mut n = 0; while n < w * 4 { let k = b[p] as usize; if k > 128 { s[n..n + k - 128].fill(b[p + 1]); n += k - 128; p += 2; } else { s[n..n + k].copy_from_slice(&b[p + 1..p + 1 + k]); n += k; p += 1 + k; } } asm::rgbe(&s[..w], &s[w..w * 2], &s[w * 2..w * 3], &s[w * 3..], c); o.copy_from_slice(bytemuck::cast_slice(c)); }); Ok(o)
}
#[cfg(test)]
mod sina { use super::*;
    #[test] fn kucuk_resim() { let mut b = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 8\n".to_vec(); for y in 0..2u8 { b.extend([2, 2, 0, 8]); b.extend([136, 255]); b.extend([8, 0, 1, 2, 3, 4, 5, 6, 7]); b.extend([133, 9, 3, 1, 2, 3]); b.extend([136, 128 + y]); } let o = coz(&b).unwrap(); let q: Vec<u16> = o[8..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); assert_eq!((o[0], o[4], q.len()), (8, 2, 64)); assert_eq!([q[0], q[1], q[3]], [0x3c00, 0, 0x3c00]); assert_eq!(q[32], 0x4000); assert_eq!(q[4 * 7 + 1], asm::yarim(7. / 255.)); assert_eq!(q[4 * 7 + 2], asm::yarim(3. / 255.));
        for n in 0..b.len() { let _ = coz(&b[..n]); } }
}
