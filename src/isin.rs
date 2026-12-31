//! Işın izlemeli ortam ışığı (`--isin`): sahne ekran kartının ışın çekirdeklerine verilir, film karesi başına bir kez ışık haritası çıkarılır.
//! Harita iki şey taşır: yüzeyin göğün ne kadarını gördüğü ve çevresinden ona yansıyan ışık. Kapalıyken motorun çizimi değişmez.
use crate::cevir::{self, Program};
use crate::cizim::tam_kaynak;
use crate::mat;
use crate::paket::*;
use crate::set::{Set, Tur};
use crate::vk::{Gpu, Tampon};
use anyhow::{Context, Result};
use ash::khr::acceleration_structure::Device as Yapi;
use ash::vk::{self, AccessFlags2 as A, PipelineStageFlags2 as P};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

/// rays: piksel başına ışın, bol: harita kaçta bir çözünürlükte, yansi: seken ışığın gücü, suz: süzgeç turu
#[derive(Clone, Copy)]
pub struct IsinAyar { pub isin: u32, pub bol: u32, pub yansi: f32, pub suz: u32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] struct GCz { ix: u64, uv: u64, doku: u32, rdoku: u32, esik: f32, renk: [f32; 3] }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] struct ItK { v: u64, o: u64, m: u64, cik: u64, n: u32, bos: u32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] struct ItI { v: u64, cz: u64, cik: u64, tlas: u64, derin: u32, kare: u32, isin: u32, bol: u32, ortam: u32, ortam_g: f32, e: [u32; 2], nokta: u32, yansi: f32, gec: u64, tavan: u32, bos: u32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] struct ItZ { v: u64, gir: u64, cik: u64, e: [u32; 2], ad: i32, sert: f32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] struct Orn { m: [f32; 12], no: u32, bayrak: u32, blas: u64 }
struct Oyuncu { cz: usize, kose: Tampon, blas: vk::AccelerationStructureKHR, adr: u64, kar: u64, nk: u32, kuruldu: std::cell::Cell<bool>, /// sert cismin (kamyon, tüfek) kurulduğu andaki yeri: sonra yalnız taşınır
    yer0: std::cell::Cell<Option<(mat::M4, [u32; 2])>> }
pub struct Isin { y: Yapi, kose: HashMap<usize, vk::Pipeline>, iz: vk::Pipeline, suz: vk::Pipeline, oy: Vec<Oyuncu>, gecici: Tampon, orn: Tampon, n_orn: u32, tlas: vk::AccelerationStructureKHR, tlas_adr: u64, cz: Tampon, pub isik: [Tampon; 2], /// süzülmemiş birikim: biri önceki kare, biri bu kare
    gec: [Tampon; 2], eski: std::cell::Cell<Option<(u32, usize, mat::M4)>>, isiklar: std::cell::RefCell<Vec<[f32; 3]>>, pub e: [u32; 2], ortam: (u32, f32), pub ayar: IsinAyar, sakla: Vec<Tampon> }

type Geo<'a> = vk::AccelerationStructureGeometryKHR<'a>;
fn ucgen<'a>(kose: u64, adim: u64, nk: u32, ix: u64, delikli: bool) -> Geo<'a> {
    let t = vk::AccelerationStructureGeometryTrianglesDataKHR::default().vertex_format(vk::Format::R32G32B32_SFLOAT).vertex_data(vk::DeviceOrHostAddressConstKHR { device_address: kose }).vertex_stride(adim).max_vertex(nk.max(1) - 1).index_type(if ix != 0 { vk::IndexType::UINT32 } else { vk::IndexType::NONE_KHR }).index_data(vk::DeviceOrHostAddressConstKHR { device_address: ix });
    Geo::default().geometry_type(vk::GeometryTypeKHR::TRIANGLES).geometry(vk::AccelerationStructureGeometryDataKHR { triangles: t }).flags(if delikli { vk::GeometryFlagsKHR::NO_DUPLICATE_ANY_HIT_INVOCATION } else { vk::GeometryFlagsKHR::OPAQUE }) }
const ALT: vk::AccelerationStructureTypeKHR = vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL;
const UST: vk::AccelerationStructureTypeKHR = vk::AccelerationStructureTypeKHR::TOP_LEVEL;
type Bay = vk::BuildAccelerationStructureFlagsKHR;
fn satir(m: &mat::M4) -> [f32; 12] { std::array::from_fn(|i| m[(i % 4) * 4 + i / 4] as f32) }

/// ışın ağacına giren çizim: katı, gölge atan ya da alan, göğe ve efekte ait olmayan
fn girer(s: &Sahne, set: &Set, prog: &[Program], i: usize) -> bool { let c = &set.cz[i]; let q = &s.nes[c.nes]; let m = &s.mal[c.mal]; c.tur != Tur::Efekt && !q.efekt && !q.tam && q.ad != "__gok" && m.goster && !m.saydam && m.dy && m.dt && m.po.is_none() && c.kac >= 3 && (q.golge_at || q.golge_al) && !(c.tur == Tur::Oyuncu && q.ornek.is_some()) && (!prog[m.prog].atar || m.at > 0.) /* boyarken delinen kumaş ışın ağacında bütün durur, altını karartırdı */ }

impl Isin {
    fn boy(y: &Yapi, tur: vk::AccelerationStructureTypeKHR, b: Bay, g: &[Geo], n: &[u32]) -> (u64, u64) { let mut o = vk::AccelerationStructureBuildSizesInfoKHR::default(); let i = vk::AccelerationStructureBuildGeometryInfoKHR::default().ty(tur).flags(b).mode(vk::BuildAccelerationStructureModeKHR::BUILD).geometries(g); unsafe { y.get_acceleration_structure_build_sizes(vk::AccelerationStructureBuildTypeKHR::DEVICE, &i, n, &mut o); } (o.acceleration_structure_size.next_multiple_of(256), o.build_scratch_size.next_multiple_of(256)) }
    fn ac(y: &Yapi, t: &Tampon, yer: u64, boy: u64, tur: vk::AccelerationStructureTypeKHR) -> Result<(vk::AccelerationStructureKHR, u64)> { unsafe { let a = y.create_acceleration_structure(&vk::AccelerationStructureCreateInfoKHR::default().buffer(t.b).offset(yer).size(boy).ty(tur), None)?; let d = y.get_acceleration_structure_device_address(&vk::AccelerationStructureDeviceAddressInfoKHR::default().acceleration_structure(a)); Ok((a, d)) } }
    fn kur_ver(y: &Yapi, c: vk::CommandBuffer, tur: vk::AccelerationStructureTypeKHR, b: Bay, l: &[(Geo, vk::AccelerationStructureKHR, u64, u32, u32)]) { let gs: Vec<[Geo; 1]> = l.iter().map(|x| [x.0]).collect(); let bi: Vec<_> = l.iter().zip(&gs).map(|(x, g)| vk::AccelerationStructureBuildGeometryInfoKHR::default().ty(tur).flags(b).mode(vk::BuildAccelerationStructureModeKHR::BUILD).geometries(g).dst_acceleration_structure(x.1).scratch_data(vk::DeviceOrHostAddressKHR { device_address: x.2 })).collect(); let ar: Vec<_> = l.iter().map(|x| [vk::AccelerationStructureBuildRangeInfoKHR { primitive_count: x.3, primitive_offset: x.4, first_vertex: 0, transform_offset: 0 }]).collect(); let ar: Vec<&[_]> = ar.iter().map(|x| &x[..]).collect(); if !bi.is_empty() { unsafe { y.cmd_build_acceleration_structures(c, &bi, &ar); } } }
    fn engel(g: &Gpu, c: vk::CommandBuffer) { g.engel(c, P::COMPUTE_SHADER | P::ACCELERATION_STRUCTURE_BUILD_KHR | P::ALL_TRANSFER, A::SHADER_WRITE | A::ACCELERATION_STRUCTURE_WRITE_KHR | A::TRANSFER_WRITE, P::COMPUTE_SHADER | P::ACCELERATION_STRUCTURE_BUILD_KHR, A::SHADER_READ | A::SHADER_WRITE | A::ACCELERATION_STRUCTURE_READ_KHR | A::ACCELERATION_STRUCTURE_WRITE_KHR); }

    /// `nesne`: her çizimin nesne bilgisi adresi (o anki alt kare), `birim`: birim bakış adresi
    pub fn kur(g: &Gpu, s: &Sahne, set: &Set, prog: &[Program], veri: &Tampon, ek_ix: &Tampon, mal: &[u64], nesne: &[u64], birim: u64, boy: [u32; 2], ayar: IsinAyar) -> Result<Self> {
        let y = Yapi::new(g.ornek(), &g.d); let var: Vec<usize> = (0..set.cz.len()).filter(|&i| girer(s, set, prog, i)).collect(); let mut sakla = vec![];
        // 1) dünya köşesini üreten borular (örnekli çizimler ham köşeyi kullanır)
        let mut kose = HashMap::new(); for &i in &var { let c = &set.cz[i]; let p = s.mal[c.mal].prog; if c.tur != Tur::Ornek && !kose.contains_key(&p) { kose.insert(p, g.hesap(&cevir::derle(&format!("p{p}k"), "comp", &prog[p].kose)?)?); } }
        // 2) çizim tablosu: çarpılan yüzeyin ortalama rengi ve delikli yaprak bilgisi
        let mut tab = vec![GCz { ix: 0, uv: 0, doku: 0, rdoku: 0, esik: 0., renk: [0.3; 3] }; set.cz.len()]; let mut delik = vec![false; set.cz.len()];
        for &i in &var { let c = &set.cz[i]; let m = &s.mal[c.mal]; let q = &s.nes[c.nes]; let ge = &s.geo[q.geo]; let p = &prog[m.prog]; let v3 = |ad: &str| p.uni.iter().find(|u| u.ad == ad && u.tip == "vec3").map(|u| [m.deger[u.yer], m.deger[u.yer + 1], m.deger[u.yer + 2]]); let dk = |ad: &str| p.uni.iter().find(|u| u.ad == ad && u.tip == "sampler2D").map(|u| m.deger[u.yer] as i32).filter(|n| *n >= 0).map(|n| n as u32 + 1);
            let t = &mut tab[i]; let mut r = v3("diffuse").unwrap_or([1.; 3]); if let Some(d) = dk("map").or_else(|| dk("tD")) { t.rdoku = d; if let Some(k) = v3("uTn") { for e in 0..3 { r[e] *= k[e]; } } } else if r == [1.; 3] { r = [0.30, 0.25, 0.17]; if let Some(k) = v3("uTon") { for e in 0..3 { r[e] *= k[e]; } } } if let Some(ry) = q.ornek.as_ref().and_then(|o| o.renk.map(|y| (y, o.n as usize))) { let f = s.floatlar(ry.0, ry.1 * 3); for e in 0..3 { r[e] *= f.iter().skip(e).step_by(3).sum::<f32>() / ry.1.max(1) as f32; } } t.renk = r;
            if let (true, Some(uv), true) = (m.at > 0., ge.oz.get("uv").filter(|o| o.k == 2), m.harita >= 0) { delik[i] = true; t.doku = m.harita as u32 + 1; t.esik = m.at; t.ix = if c.ek_ix { ek_ix.a + c.ix as u64 * 4 } else { ge.ix.map(|x| veri.a + x.0 + c.ix as u64 * 4).unwrap_or(0) }; t.uv = veri.a + uv.yer + if t.ix == 0 { c.ix as u64 * 8 } else { 0 }; } }
        let cz = g.yukle(bytemuck::cast_slice(&tab))?;
        // 3) köşeler ve alt ağaçlar
        let ixa = |i: usize| { let c = &set.cz[i]; if c.ek_ix { ek_ix.a } else { s.geo[s.nes[c.nes].geo].ix.map(|x| veri.a + x.0).unwrap_or(0) } }; let bas = |i: usize| { let c = &set.cz[i]; c.ix * if ixa(i) != 0 { 4 } else { 12 } };
        let mut iller: Vec<(usize, Geo, u32)> = vec![]; let mut oy = vec![]; let mut gec: Vec<Tampon> = vec![]; let mut is: Vec<(vk::Pipeline, ItK)> = vec![];
        for &i in &var { let c = &set.cz[i]; let q = &s.nes[c.nes]; let ge = &s.geo[q.geo]; let Some(o) = ge.oz.get("position") else { continue }; if c.tur == Tur::Ornek { iller.push((i, ucgen(veri.a + o.yer, o.k as u64 * 4, ge.n, ixa(i), delik[i]), c.kac / 3)); continue; }
            let t = g.tampon(ge.n as u64 * 12, 0)?; if c.tur == Tur::Oyuncu { oy.push(Oyuncu { cz: i, kose: t, blas: vk::AccelerationStructureKHR::null(), adr: 0, kar: 0, nk: ge.n, kuruldu: std::cell::Cell::new(false), yer0: std::cell::Cell::new(None) }); continue; }
            is.push((kose[&s.mal[c.mal].prog], ItK { v: birim, o: nesne[i], m: mal[c.mal], cik: t.a, n: ge.n, bos: 0 })); gec.push(t); iller.push((i, ucgen(t.a, 12, ge.n, ixa(i), delik[i]), c.kac / 3)); }
        let bay = Bay::PREFER_FAST_TRACE | Bay::from_raw(0x800) /* ALLOW_DATA_ACCESS: çarpılan üçgenin köşeleri okunur */; let bayo = Bay::PREFER_FAST_BUILD | Bay::from_raw(0x800);
        let mut yer = 0; let mut azk = 0; let mut l = vec![]; for (i, q, n) in &iller { let (b, k) = Self::boy(&y, ALT, bay, &[*q], &[*n]); l.push((*i, *q, *n, yer, b)); yer += b; azk = azk.max(k); }
        let mut kt = 0; for o in &mut oy { let c = &set.cz[o.cz]; let (b, k) = Self::boy(&y, ALT, bayo, &[ucgen(o.kose.a, 12, o.nk, ixa(o.cz), delik[o.cz])], &[c.kac / 3]); o.adr = yer; yer += b; o.kar = kt; kt += k; o.nk = o.nk.max(1); l.push((usize::MAX, Geo::default(), 0, o.adr, b)); }
        let depo = g.tampon(yer, 0)?; sakla.push(depo); let karala = g.tampon(azk + 256, 0)?; let mut blas: HashMap<usize, u64> = HashMap::new(); let mut kur = vec![]; let mut k = 0; let karal = |t: &Tampon| t.a.next_multiple_of(256);
        for (i, q, n, yr, b) in &l { let (a, d) = Self::ac(&y, &depo, *yr, *b, ALT)?; if *i == usize::MAX { oy[k].blas = a; oy[k].adr = d; k += 1; } else { blas.insert(*i, d); kur.push((*q, a, karal(&karala), *n, bas(*i))); } }
        g.hemen(|c| unsafe { g.d.cmd_bind_descriptor_sets(c, vk::PipelineBindPoint::COMPUTE, g.duzen, 0, &[g.kume], &[]); for (p, it) in &is { Self::kose_ver(g, c, *p, it); } Self::engel(g, c); for q in kur.chunks(1) { Self::kur_ver(&y, c, ALT, bay, q); Self::engel(g, c); } Ok(()) })?; for t in gec { g.tampon_sil(t); } g.tampon_sil(karala);
        // 4) örnekler: önce oyuncu yuvaları (her karede yazılır), sonra kamera yoluna yakın duran her şey
        let mut on: Vec<Orn> = vec![Orn::zeroed(); oy.len()]; let kam: Vec<[f64; 3]> = s.yol.iter().step_by(8).map(|q| [q.m[12], q.m[13], q.m[14]]).collect(); 
        for (i, _, _) in &iller { let c = &set.cz[*i]; let q = &s.nes[c.nes]; let d = blas[i]; let tek = |m: &mat::M4| Orn { m: satir(m), no: *i as u32 | 0xff << 24, bayrak: 1 << 24, blas: d }; if c.tur != Tur::Ornek { on.push(tek(&mat::BIR)); continue; }
            let o = q.ornek.as_ref().context("örnek")?; let f = s.floatlar(o.yer, o.n as usize * 16); let kr = s.geo[q.geo].kure; for m in f.chunks_exact(16) { let m = mat::carp(&q.m, &mat::f64ye(m)); let k = kure_tasi(&m, &kr); if k[3] < 1e-4 { continue; } let uz = kam.iter().map(|p| (0..3).map(|e| (p[e] - k[e]).powi(2)).sum::<f64>()).fold(f64::MAX, f64::min).sqrt(); if kam.is_empty() || uz - k[3] < 25. + k[3] * 260. { on.push(tek(&m)); } } }
        let orn = g.yukle(bytemuck::cast_slice(&on))?; let ug = Self::ust_geo(orn.a); let (tb, tk) = Self::boy(&y, UST, Bay::PREFER_FAST_TRACE, &[ug], &[on.len() as u32]); let td = g.tampon(tb, 0)?; let (tlas, tlas_adr) = Self::ac(&y, &td, 0, tb, UST)?; sakla.push(td); let gecici = g.tampon(kt.max(tk) + 256, 0)?;
        // 5) ışınlar, süzgeç, ışık haritası
        let ek = |k: &str| tam_kaynak(k).replacen("#version 460\n", "#version 460\n#extension GL_EXT_ray_query : require\n#extension GL_EXT_ray_tracing_position_fetch : require\n", 1); let or = include_str!("../golge/isin_ortak.glsl"); let iz = g.hesap(&cevir::derle("isin", "comp", &ek(&format!("{or}{}", include_str!("../golge/isin.comp"))))?)?; let suz = g.hesap(&cevir::derle("isin_suz", "comp", &tam_kaynak(&format!("{or}{}", include_str!("../golge/isin_suz.comp"))))?)?;
        let e = boy.map(|v| v.div_ceil(ayar.bol)); let b = e[0] as u64 * e[1] as u64 * 16; let isik = [g.tampon(b, 0)?, g.tampon(b, 0)?]; let gec = [g.tampon(b, 0)?, g.tampon(b, 0)?];
        let ortam = s.mal.iter().find_map(|m| { let p = &prog[m.prog]; let d = |ad: &str, tip: &str| p.uni.iter().find(|u| u.ad == ad && u.tip == tip).map(|u| m.deger[u.yer]); d("envMap", "samplerCube").filter(|v| *v >= 0.).map(|v| (v as u32 + 1, d("envMapIntensity", "float").unwrap_or(1.))) }).unwrap_or((0, 0.));
        if std::env::var("DOKUM").is_ok() { for i in 0..set.cz.len() { let c = &set.cz[i]; let m = &s.mal[c.mal]; println!("  {} {:?} {} mal {} prog {} delikli {} at {} renk {:?} doku {} üçgen {}", if var.contains(&i) { "+" } else { "-" }, c.tur, s.nes[c.nes].ad, c.mal, m.prog, prog[m.prog].atar, m.at, tab[i].renk, tab[i].rdoku, c.kac / 3); } }
        println!("ışın ağacı: {} çizim, {} örnek, {} hareketli, {} MB; gök dokusu {} x{:.2}, harita {}x{}, {} ışın", iller.len(), on.len(), oy.len(), (yer + tb) >> 20, ortam.0, ortam.1, e[0], e[1], ayar.isin);
        Ok(Self { y, kose, iz, suz, oy, gecici, orn, n_orn: on.len() as u32, tlas, tlas_adr, cz, isik, gec, eski: Default::default(), isiklar: Default::default(), e, ortam, ayar, sakla }) }
    fn ust_geo<'a>(a: u64) -> Geo<'a> { Geo::default().geometry_type(vk::GeometryTypeKHR::INSTANCES).geometry(vk::AccelerationStructureGeometryDataKHR { instances: vk::AccelerationStructureGeometryInstancesDataKHR::default().data(vk::DeviceOrHostAddressConstKHR { device_address: a }) }) }
    fn kose_ver(g: &Gpu, c: vk::CommandBuffer, p: vk::Pipeline, it: &ItK) { let n = it.n.div_ceil(64); let (x, y) = if n > 65535 { (65535, n.div_ceil(65535)) } else { (n, 1) }; unsafe { g.d.cmd_bind_pipeline(c, vk::PipelineBindPoint::COMPUTE, p); g.it(c, it); g.d.cmd_dispatch(c, x, y, 1); } }

    /// hareketlilerin ağacı ve üst ağaç: film karesi başına bir kez. `gor`: çizim -> (görünür mü, [başlangıç, dizin sayısı]); `yaz`: akış belleğine koyar, (tampon, yer) döner
    pub fn agac(&self, g: &Gpu, s: &Sahne, set: &Set, c: vk::CommandBuffer, veri: &Tampon, ek_ix: &Tampon, mal: &[u64], nesne: &[u64], birim: u64, gor: &dyn Fn(usize) -> Option<[u32; 2]>, taze: &dyn Fn(usize, usize) -> bool, yaz: &mut dyn FnMut(&[u8]) -> Result<(vk::Buffer, u64)>) -> Result<()> {
        g.engel(c, P::ALL_COMMANDS, A::MEMORY_WRITE | A::MEMORY_READ, P::ALL_COMMANDS, A::MEMORY_WRITE | A::MEMORY_READ); unsafe { g.d.cmd_bind_descriptor_sets(c, vk::PipelineBindPoint::COMPUTE, g.duzen, 0, &[g.kume], &[]); }
        let mut on = vec![Orn::zeroed(); self.oy.len()]; let mut kur = vec![]; let ks = self.gecici.a.next_multiple_of(256); let bayo = Bay::PREFER_FAST_BUILD | Bay::from_raw(0x800);
        for (k, o) in self.oy.iter().enumerate() { let q = &set.cz[o.cz]; let Some(kes) = gor(o.cz) else { continue }; if kes[1] < 3 || nesne[o.cz] == 0 { continue; } on[k] = Orn { m: satir(&mat::BIR), no: o.cz as u32 | 0xff << 24, bayrak: 1 << 24, blas: o.adr };
            // ekranda küçük oyuncunun ağacı her karede yeniden kurulmaz: birkaç karelik eski duruş gölgede görünmez
            let nq = &s.nes[q.nes]; if nq.isk.is_none() && nq.ornek.is_none() && s.geo[nq.geo].canli.is_empty() && mat::det3(&nq.m).abs() > 1e-12 { match o.yer0.get() { Some((m0, k0)) if k0 == kes => { on[k].m = satir(&mat::carp(&nq.m, &mat::ters(&m0))); continue; } _ => o.yer0.set(Some((nq.m, kes))) } }
            else if o.kuruldu.get() && !taze(o.cz, k) { continue; } o.kuruldu.set(true); Self::kose_ver(g, c, self.kose[&s.mal[q.mal].prog], &ItK { v: birim, o: nesne[o.cz], m: mal[q.mal], cik: o.kose.a, n: o.nk, bos: 0 });
            let ix = if q.ek_ix { ek_ix.a } else { s.geo[s.nes[q.nes].geo].ix.map(|x| veri.a + x.0).unwrap_or(0) }; kur.push((ucgen(o.kose.a, 12, o.nk, ix, s.mal[q.mal].at > 0. && s.mal[q.mal].harita >= 0), o.blas, ks + o.kar, kes[1] / 3, (q.ix + kes[0]) * if ix != 0 { 4 } else { 12 })); }
        if !on.is_empty() { let (b, y) = yaz(bytemuck::cast_slice(&on))?; unsafe { g.d.cmd_copy_buffer(c, b, self.orn.b, &[vk::BufferCopy { src_offset: y, dst_offset: 0, size: on.len() as u64 * 64 }]); } }
        Self::engel(g, c); Self::kur_ver(&self.y, c, ALT, bayo, &kur); Self::engel(g, c); Self::kur_ver(&self.y, c, UST, Bay::PREFER_FAST_TRACE, &[(Self::ust_geo(self.orn.a), self.tlas, ks, self.n_orn, 0)]); Self::engel(g, c); Ok(()) }
    /// önceki karenin bakışı (yoksa birikim baştan başlar)
    pub fn onceki(&self) -> mat::M4 { self.eski.get().map(|e| e.2).unwrap_or(mat::BIR) }
    /// derinlik okunabilir hâldeyken çağrılır: ışınlar, kareler arası birikim, süzgeç; sonuç `isik[0]`. `bak`: bu karenin izdüşümü x görüşü
    pub fn iz(&self, g: &Gpu, c: vk::CommandBuffer, v: u64, derin: u32, kare: u32, bak: mat::M4, nokta: &[[f32; 3]], zincir: bool) { let a = &self.ayar; let mut ol = self.isiklar.borrow_mut(); let ayni = ol.len() == nokta.len() && ol.iter().zip(nokta).all(|(p, q)| p.iter().zip(q).all(|(a, b)| (a - b).abs() <= 0.02 * a.abs().max(b.abs()))); *ol = nokta.to_vec();
        // bir saniyelik parçalar birbirinden bağımsız çekilir: birikim parça başında sıfırlanır. Lamba yanıp sönünce de
        let es = self.eski.get().filter(|e| e.0.wrapping_add(1) == kare && (zincir || !crate::cikis::parca_basi(kare))); let yeni = 1 - self.eski.get().map(|e| e.1).unwrap_or(1); self.eski.set(Some((kare, yeni, bak)));
        unsafe { g.d.cmd_bind_descriptor_sets(c, vk::PipelineBindPoint::COMPUTE, g.duzen, 0, &[g.kume], &[]); let (x, y) = (self.e[0].div_ceil(8), self.e[1].div_ceil(8)); let en = || g.engel(c, P::COMPUTE_SHADER, A::SHADER_WRITE, P::COMPUTE_SHADER | P::FRAGMENT_SHADER, A::SHADER_READ | A::SHADER_WRITE);
        g.d.cmd_bind_pipeline(c, vk::PipelineBindPoint::COMPUTE, self.iz); g.it(c, &ItI { v, cz: self.cz.a, cik: self.gec[yeni].a, tlas: self.tlas_adr, derin, kare, isin: a.isin, bol: a.bol, ortam: self.ortam.0, ortam_g: self.ortam.1, e: self.e, nokta: nokta.len() as u32, yansi: a.yansi, gec: self.gec[1 - yeni].a, tavan: match es { None => 0, Some(_) if ayni => (a.isin * 9).max(54), /* 60 karede 3 ışın: birikim yine 54 örnek */ _ => 1 }, bos: 0 }); g.d.cmd_dispatch(c, x, y, 1); en();
        g.d.cmd_bind_pipeline(c, vk::PipelineBindPoint::COMPUTE, self.suz); for i in 0..a.suz { let gir = if i == 0 { self.gec[yeni].a } else { self.isik[((a.suz - i) % 2) as usize].a }; g.it(c, &ItZ { v, gir, cik: self.isik[((a.suz - 1 - i) % 2) as usize].a, e: self.e, ad: 1 << i, sert: 3. }); g.d.cmd_dispatch(c, x, y, 1); en(); } } }
    pub fn bellek(&self) -> u64 { self.sakla.iter().chain(&self.isik).chain(&self.gec).chain([&self.gecici, &self.orn, &self.cz]).map(|t| t.boy).sum::<u64>() + self.oy.iter().map(|o| o.kose.boy).sum::<u64>() }
}
