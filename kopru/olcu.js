// Beden ölçüsü: bir kişinin gerçek yüzeyi (kemik başına noktalar ve yarıçap çizelgesi), ağırlık merkezi, dayanma alanı ve çevresindeki engeller.
// Hem denetim (denetim.js) hem çözücü (beden.js) bunu kullanır: ölçen ve düzelten aynı cetvele bakar.
import { THREE, SINIF, kis } from '/motor/src/ortak.js';
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), M4 = () => new THREE.Matrix4(), Q = () => new THREE.Quaternion();

/** sahnedeki bütün kişiler: { A, o } */
export const KISILER = [];
const TARAF = ['Left', 'Right'];
/** parça: kemik, bittiği eklem */
export const PARCA = { ...Object.fromEntries(TARAF.flatMap(S => [[S + 'UpLeg', S + 'Leg'], [S + 'Leg', S + 'Foot'], [S + 'Foot', S + 'ToeBase'], [S + 'Arm', S + 'ForeArm'], [S + 'ForeArm', S + 'Hand']])), Hips: 'Spine', Spine: 'Spine1', Spine1: 'Spine2', Spine2: 'Neck', Neck: 'Head' };
const kisa = n => n.replace(/^mixamorig:?/, '').replace(/_\d+$/, '');
const altinda = (m, g) => { for (let u = m; u; u = u.parent) if (u === g) return true; return false; };
const gorunur = m => { for (let u = m; u; u = u.parent) if (!u.visible) return false; return true; };

/** kişinin yüzey noktaları, kemiğin kendi ekseninde (bir kez): { kemik: [Vector3] }; ayrıca silah ve canta kendi takımında */
export function yuzey(A, ince = .016) {
  if (A.yzy) return A.yzy; if (A.canta) A.cantaKoy(); A.ekKoy?.(); /* takılı parçalar kemiğinin yanına gelsin */ A.kok.updateMatrixWorld(true); const P = {}, gor = {}, ters = {}, v = V(); for (const n in A.k) ters[n] = A.k[n].matrixWorld.clone().invert(); const adBul = new Map(); for (const n in A.k) adBul.set(A.k[n], n); const kafa = A.wp('Head');
  const koy = (n, w, inv) => { v.copy(w).applyMatrix4(inv); const a = Math.round(v.x / ince) + ',' + Math.round(v.y / ince) + ',' + Math.round(v.z / ince), g = gor[n] ??= new Set(); if (g.has(a)) return; g.add(a); (P[n] ??= []).push(v.clone()); };
  const kemikAdi = b => { for (let u = b; u; u = u.parent) { const n = adBul.get(u) ?? (A.k[kisa(u.name)] === u ? kisa(u.name) : null); if (n) return n; } return /Neck/.test(b.name) ? 'Neck' : /Spine/.test(b.name) ? 'Spine2' : 'Head'; };
  const sadele = n => { const m = /^(Left|Right)Hand/.exec(n); return m ? m[1] + 'Hand' : /ToeBase|Toe_End/.test(n) ? n.replace(/Toe_End.*/, 'ToeBase') : n; };
  const ekM = new Map(); for (const e of A.ekler ?? []) e.me.traverse(q => ekM.set(q, e.kem)); const w = V();
  const si = A.silahG?.matrixWorld.clone().invert(), ci = A.canta?.matrixWorld.clone().invert();
  A.kok.traverse(m => { if (!m.isMesh || m.isInstancedMesh || !gorunur(m) || !m.geometry?.attributes?.position) return; if (Object.values(A.elX ?? {}).some(e => e.kok?.parent && altinda(m, e.kok))) return; /* takma el sonradan yerleşir: aşağıda ölçüsüyle eklenir */ if (m === A.kayis || /kayis/.test(m.name) || m.userData.kayis) return; const p = m.geometry.attributes.position; if (!p.count) return;
    if (A.silahG && altinda(m, A.silahG)) { if (m.userData.el) return; for (let i = 0; i < p.count; i++) koy('silah', w.fromBufferAttribute(p, i).applyMatrix4(m.matrixWorld), si); return; }
    if (A.canta && altinda(m, A.canta)) { for (let i = 0; i < p.count; i++) koy('canta', w.fromBufferAttribute(p, i).applyMatrix4(m.matrixWorld), ci); return; }
    if (m.isSkinnedMesh) { const a = m.geometry.attributes.skinIndex, b = m.geometry.attributes.skinWeight, ad = m.skeleton.bones.map(kemikAdi); m.skeleton.update(); for (let i = 0; i < p.count; i++) { let e = 0, t = -1; for (let j = 0; j < 4; j++) if (b.getComponent(i, j) > t) { t = b.getComponent(i, j); e = a.getComponent(i, j); } const n = sadele(ad[e] ?? 'Head'), asil = A.k[ad[e]] ? ad[e] : n; w.fromBufferAttribute(p, i); m.applyBoneTransform(i, w); w.applyMatrix4(m.matrixWorld); void asil; if (n === 'Head' && w.distanceToSquared(kafa) > .16) continue; /* başıboş köşe */ koy(n, w, ters[n] ?? ters.Head); } return; }
    const k = ekM.get(m); if (k && ters[k]) for (let i = 0; i < p.count; i++) koy(k, w.fromBufferAttribute(p, i).applyMatrix4(m.matrixWorld), ters[k]); });
  if (A.elX && A.elE) for (const S of TARAF) if (A.elX[S]?.kok?.parent) { const E = A.elE[S], q = A.k[S + 'Hand'].getWorldQuaternion(Q()).multiply(E.r.clone().invert()), o = A.wp(S + 'Hand'), d = v => v.clone().applyQuaternion(q), f = d(E.f), t = d(E.t), n = d(E.n); for (let a = 0; a <= .15; a += .02) for (const b of [-.035, -.012, .012, .035]) for (const h of [-.012, .014]) koy(S + 'Hand', o.clone().addScaledVector(f, a).addScaledVector(t, b).addScaledVector(n, h), ters[S + 'Hand']); }
  return A.yzy = P;
}

/** parça çizelgesi: eksen boyunca 8, çevresinde 16 dilimde yüzey yarıçapı (kemik ekseninde ölçülür) */
const NH = 8, NA = 16;
export function cizelge(A) {
  if (A.czg) return A.czg; const P = yuzey(A), T = {}; for (const [k, son] of Object.entries(PARCA)) { const L = P[k]; if (!L?.length || !A.k[k] || !A.k[son]) continue; const u = A.wp(son).applyMatrix4(A.k[k].matrixWorld.clone().invert()), boy = u.length(), olc = A.k[k].getWorldScale(V()).x; if (boy < 1e-6) continue; u.normalize(); const x = Math.abs(u.x) < .8 ? V(1, 0, 0) : V(0, 0, 1); x.addScaledVector(u, -x.dot(u)).normalize(); const y = u.clone().cross(x), R = Array.from({ length: NH * NA }, () => []);
    for (const p of L) { const h = p.dot(u) / boy; if (h < -.08 || h > 1.08) continue; const a = p.dot(x), b = p.dot(y), i = kis(Math.floor(h * NH), 0, NH - 1), j = Math.floor((Math.atan2(b, a) / 6.28319 + 1) % 1 * NA) % NA; R[i * NA + j].push(Math.hypot(a, b)); }
    const Z = new Float32Array(NH * NA); for (let i = 0; i < NH; i++) { let or = 0, n = 0; for (let j = 0; j < NA; j++) { const l = R[i * NA + j].sort((a, b) => a - b); if (l.length) { Z[i * NA + j] = l[Math.floor(l.length * .75)]; or += Z[i * NA + j]; n++; } } for (let j = 0; j < NA; j++) if (!Z[i * NA + j]) Z[i * NA + j] = n ? or / n * .9 : 0; }
    T[k] = { u, x, y, boy, Z, olc }; } return A.czg = T;
}
const _i = M4(), _v = V();
/** dünya noktası p, k parçasının ne kadar içinde (m; dışarıdaysa eksi). ters: kemiğin ters matrisi */
export function icinde(A, k, p, ters) { const c = cizelge(A)[k]; if (!c) return -9; _v.copy(p).applyMatrix4(ters ?? _i.copy(A.k[k].matrixWorld).invert()); const h = _v.dot(c.u) / c.boy; if (h < 0 || h > 1) return -9; const a = _v.dot(c.x), b = _v.dot(c.y), r = Math.hypot(a, b), i = kis(Math.floor(h * NH), 0, NH - 1), t = (Math.atan2(b, a) / 6.28319 + 1) % 1 * NA - .5, j = Math.floor(t), f = t - j, z = c.Z[i * NA + (j + NA) % NA] * (1 - f) + c.Z[i * NA + (j + 1) % NA] * f; return (z - r) * c.olc; }
/** L noktaları (kemik kn ekseninde) k parçasına en çok ne kadar giriyor: [derinlik, nokta] */
export function gir(A, L, Mx, k, seyrek = 1) { const c = cizelge(A)[k]; if (!c || !L) return [-9, null]; const ters = M4().copy(A.k[k].matrixWorld).invert(), w = V(); let en = -9, n = null; for (let i = 0; i < L.length; i += seyrek) { w.copy(L[i]).applyMatrix4(Mx); const d = icinde(A, k, w, ters); if (d > en) { en = d; n = w.clone(); } } return [en, n]; }

/** ağırlık merkezi (Dempster payları) + tüfek, yelek, miğfer, çanta */
export function agirlik(A) { const w = n => A.wp(n), o = V(); let m = 0; const ek = (p, k) => { o.addScaledVector(p, k); m += k; }, ar = (a, b, f) => w(a).lerp(w(b), f); ek(ar('Neck', 'Head', .9), .081 * 78 + (A.yuzB ? 1.4 : .3)); ek(ar('Spine2', 'Neck', .25), .216 * 78 + 4); ek(ar('Spine', 'Spine2', .5), .139 * 78 + 3); ek(ar('Hips', 'Spine', .2), .142 * 78 + 1.5);
  for (const S of TARAF) { ek(ar(S + 'Arm', S + 'ForeArm', .44), .028 * 78); ek(ar(S + 'ForeArm', S + 'Hand', .5), .022 * 78); ek(ar(S + 'UpLeg', S + 'Leg', .433), .1 * 78); ek(ar(S + 'Leg', S + 'Foot', .433), .0465 * 78); ek(ar(S + 'Foot', S + 'ToeBase', .5), .0145 * 78 + .8); }
  if (A.s && !A.s.tek && A.org) ek(A.org.clone().addScaledVector(A.d ?? V(), .05), 4.4); if (A.canta) ek(A.canta.getWorldPosition(V()), 9); return o.divideScalar(m); }

const capraz = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
export function kabuk(L) { L = [...L].sort((a, b) => a[0] - b[0] || a[1] - b[1]); if (L.length < 3) return L; const ya = K => { const H = []; for (const q of K) { while (H.length > 1 && capraz(H.at(-2), H.at(-1), q) <= 0) H.pop(); H.push(q); } H.pop(); return H; }; return [...ya(L), ...ya([...L].reverse())]; }
/** nokta çokgenin ne kadar dışında (m), içindeyse kenara uzaklık eksi */
export function disarida(H, x, z) { if (H.length < 3) return 9; let ic = true, en = 1e9; for (let i = 0; i < H.length; i++) { const a = H[i], b = H[(i + 1) % H.length], ux = b[0] - a[0], uz = b[1] - a[1], t = kis(((x - a[0]) * ux + (z - a[1]) * uz) / (ux * ux + uz * uz || 1)); en = Math.min(en, Math.hypot(x - a[0] - ux * t, z - a[1] - uz * t)); if (ux * (z - a[1]) - uz * (x - a[0]) < 0) ic = false; } return ic ? -en : en; }

/** çevredeki engellerin üst yüzü: 2,5 cm karelerde yükseklik (kaya, torba, sandık, duvar); toprak eteği ayrı tutulur */
export class Engel {
  constructor(m, enaz = .05) { this.m = m; this.enaz = enaz; /* bundan küçük taşlar sayılmaz */ this.H = new Map(); this.E = new Map(); this.B = .025; }
  an(x, z) { return (Math.round(x / this.B) + 262144) * 524288 + Math.round(z / this.B) + 262144; }
  /** L: [x, z, yarıçap, taban] kişilerin çevresi */
  kur(L) { const c = this.m.c, A = c.a, v = V(), a = V(), b = V(), d = V(), kisi = new Set(KISILER.map(k => k.A.kok)), sp = new THREE.Sphere(), W = M4(); let uc = 0, ag = 0; const B = this.B, yakin = (x, z, r) => L.some(q => Math.hypot(x - q[0], z - q[1]) < q[2] + r), Lk = (x, z, r) => L.filter(q => Math.hypot(x - q[0], z - q[1]) < q[2] + r); this.m.sahne.updateMatrixWorld(true);
    const ucgen = (H, D) => { uc++; const y0 = Math.min(a.y, b.y, d.y); for (const q of D) { if (y0 > q[3] + 1.05) continue; const x0 = Math.max(q[0] - q[2], Math.min(a.x, b.x, d.x)), x1 = Math.min(q[0] + q[2], Math.max(a.x, b.x, d.x)), z0 = Math.max(q[1] - q[2], Math.min(a.z, b.z, d.z)), z1 = Math.min(q[1] + q[2], Math.max(a.z, b.z, d.z)); if (x0 > x1 || z0 > z1) continue; const yz = (x, z, y) => { const k = this.an(x, z), e = H.get(k); if (e === undefined || y > e) H.set(k, y); }; for (const p of [a, b, d]) if (p.x >= x0 && p.x <= x1 && p.z >= z0 && p.z <= z1) yz(p.x, p.z, p.y); const pay = (b.z - d.z) * (a.x - d.x) + (d.x - b.x) * (a.z - d.z); if (Math.abs(pay) < 1e-9) continue;
      for (let i = Math.ceil(x0 / B); i * B <= x1; i++) for (let j = Math.ceil(z0 / B); j * B <= z1; j++) { const x = i * B, z = j * B, u = ((b.z - d.z) * (x - d.x) + (d.x - b.x) * (z - d.z)) / pay, w = ((d.z - a.z) * (x - d.x) + (a.x - d.x) * (z - d.z)) / pay; if (u < -1e-4 || w < -1e-4 || u + w > 1.0001) continue; yz(x, z, a.y * u + b.y * w + d.y * (1 - u - w)); } } };
    const ag1 = (g, Mx, H, D) => { ag++; const p = g.attributes.position, ix = g.index?.array, n = ix ? ix.length : p.count; for (let i = 0; i < n; i += 3) { const [i0, i1, i2] = ix ? [ix[i], ix[i + 1], ix[i + 2]] : [i, i + 1, i + 2]; a.fromBufferAttribute(p, i0).applyMatrix4(Mx); b.fromBufferAttribute(p, i1).applyMatrix4(Mx); d.fromBufferAttribute(p, i2).applyMatrix4(Mx); const mx = (a.x + b.x + d.x) / 3, mz = (a.z + b.z + d.z) / 3, r = Math.max(Math.hypot(a.x - mx, a.z - mz), Math.hypot(b.x - mx, b.z - mz), Math.hypot(d.x - mx, d.z - mz)); const E = D.filter(q => Math.hypot(mx - q[0], mz - q[1]) < q[2] * 1.42 + r); if (E.length) ucgen(H, E); } };
    this.liste = {}; this.m.sahne.traverse(q => { if (!q.isMesh || q.isSkinnedMesh || !q.geometry?.attributes?.position || !gorunur(q)) return; for (let u = q; u; u = u.parent) if (kisi.has(u)) return; const mt = [q.material].flat()[0]; if (!mt || mt.transparent || mt.alphaTest > 0) return; const kim = mt.defines?.KIMLIK, toprak = mt === A?._m; if (kim === SINIF.gok || kim === undefined && !toprak) return; if (kim === SINIF.bitki && mt.side === THREE.DoubleSide) return; const g = q.geometry; if (!g.boundingSphere) g.computeBoundingSphere(); const s0 = g.boundingSphere; if (toprak && s0.radius > 400) return; const H = toprak ? this.E : this.H, ad = q.name || q.parent?.name || (toprak ? 'etek' : kim + ':' + g.type);
      if (q.isInstancedMesh) { if (q.instanceMatrix.usage === THREE.DynamicDrawUsage) return; for (let i = 0; i < q.count; i++) { q.getMatrixAt(i, W); W.premultiply(q.matrixWorld); sp.copy(s0).applyMatrix4(W); if (sp.radius < (kim === SINIF.bitki ? this.enaz : .05) || !yakin(sp.center.x, sp.center.z, sp.radius)) continue; ag1(g, W, H, Lk(sp.center.x, sp.center.z, sp.radius)); this.liste[ad] = (this.liste[ad] ?? 0) + 1; } return; }
      sp.copy(s0).applyMatrix4(q.matrixWorld); if (!yakin(sp.center.x, sp.center.z, sp.radius)) return; ag1(g, q.matrixWorld, H, Lk(sp.center.x, sp.center.z, sp.radius)); this.liste[ad] = (this.liste[ad] ?? 0) + 1; });
    this.say = { ag, uc, hucre: this.H.size, etek: this.E.size, ...this.liste }; return this; }
  ust(x, z) { return this.H.get(this.an(x, z)) ?? -1e3; }
  etek(x, z) { return this.E.get(this.an(x, z)) ?? -1e3; }
  /** nokta engelin ne kadar içinde: dikey ve yatay çıkışın kısası (en çok 20 cm aranır) */
  derin(p) { const h = this.ust(p.x, p.z) - p.y; if (h <= 0) return 0; let en = h; for (let r = 1; r * this.B < Math.min(en, .2); r++) { const n = 8 * r; for (let k = 0; k < n; k++) { const a = k / n * 6.28319; if (this.ust(p.x + Math.cos(a) * r * this.B, p.z + Math.sin(a) * r * this.B) <= p.y) return Math.min(en, r * this.B); } } return Math.min(en, .2); }
}
