// Kalabalık: birkaç asker gerçek yürüyüş kaydından BİR adım döngüsü olarak kaydedilir, yüzlercesi bunu farklı yer, boy ve fazda oynatır.
// Faz yürünen yoldan hesaplanır (ayak kaymaz), gövde yokuş kadar eğik düzleme oturur (ayak havada kalmaz). Yakın plan için değildir (≥ 15 m).
import { THREE, rng, kis, yum } from '/motor/src/ortak.js';
import { araclar } from '/motor/src/arazi.js';
import { hTop } from './hizli.js';
const K = 48;
/** 3x4 (satır satır) sayılar: dst = (a*(1-w) + b*w) */
const al12 = (e, d, j) => { for (let r = 0; r < 3; r++) for (let c = 0; c < 4; c++) d[j + r * 4 + c] = e[c * 4 + r]; };

/** bir askeri kurar, bir adım döngüsünü kaydeder, sahneden çıkarır */
async function kalip(s, o) {
  const S = s.m.sahne, once = new Set(S.children), n0 = araclar.length, nL = s.L.length, nY = s.c.yuruyenler?.length ?? 0, nA = s.c.olaylar?.adim?.length ?? 0;
  const A = await s.yuruyen({ yol: [[0, 0], [0, -20], [0, -40]], har: 'asker', zemin: () => 0, sure: 6, bas: 8, bakG: 8, ...o }), f = s.L.splice(nL).pop(); araclar.length = n0; if (s.c.yuruyenler) s.c.yuruyenler.length = nY; if (s.c.olaylar?.adim) s.c.olaylar.adim.length = nA;
  const T = A.temas.Left.filter(q => q.a > .2 && q.a < 6); if (T.length < 3) throw Error('kalabalık: adım döngüsü bulunamadı'); const n = T.length - 1, P = (T[n].a - T[0].a) / n, t0 = T[0].a + P; const z0 = A.konum(t0).p.z, v = (A.konum(t0).p.z - A.konum(t0 + P).p.z) / P;
  const yeni = S.children.filter(q => !once.has(q)), deri = [], kati = [], isk = new Map(); f(t0); S.updateMatrixWorld(true);
  const gor = q => { for (; q && q !== S; q = q.parent) if (!q.visible) return false; return true; };
  for (const k of yeni) k.traverse(q => { if (!q.isMesh || !gor(q)) return; if (q.isSkinnedMesh) { if (!isk.has(q.skeleton)) isk.set(q.skeleton, new Float32Array(K * q.skeleton.bones.length * 12)); deri.push(q); } else kati.push({ q, M: new Float32Array(K * 12) }); });
  for (const q of [...deri, ...kati.map(k => k.q)]) if (Object.keys(q.geometry.morphAttributes).length) { s.m.morphPisir(q); s.m.morflar.pop(); } // yüz ifadesi köşelere bir kez işlenir
  const yaz = (t, k, w) => { f(t); S.updateMatrixWorld(true); const dz = -(z0 - v * (t - t0)), g = new Float32Array(12), koy = (e, D, j) => { al12(e, g, 0); g[11] += dz; for (let i = 0; i < 12; i++) D[j + i] += g[i] * w; }; for (const [sk, D] of isk) { sk.update(); const nb = sk.bones.length; for (let i = 0; i < nb; i++) koy(sk.boneMatrices.subarray(i * 16, i * 16 + 16), D, (k * nb + i) * 12); } for (const { q, M } of kati) koy(q.matrixWorld.elements, M, k * 12); };
  for (let k = 0; k < K; k++) { const u = k / K, w = yum(.75, 1, u), t = t0 + P * u; yaz(t, k, 1 - w); if (w > 0) yaz(t - P, k, w); } // döngünün sonu başına yumuşakça bağlanır
  for (const k of yeni) S.remove(k); return { deri, kati, isk, boy: v * P, v };
}
/** kemiksiz iskelet: matrisleri kalabalık döngüsü yazar */
class SahteIskelet extends THREE.Skeleton { constructor(n) { super(Array(n).fill(null), Array(n).fill(null)); for (let i = 0; i < n; i++) this.boneMatrices[i * 16 + 15] = 1; } update() { if (this.boneTexture) this.boneTexture.needsUpdate = true; } }

/** yol: [[x,z],...]; adet; ara: iki sıra arası metre; en: yan yana kişi; yanAra: metre; bas: en öndekinin yolda başladığı yer (m); kalip: asker seçenekleri */
export async function kalabalik(s, { yol, adet = 100, ara = 2.4, en = 1, yanAra = 1.5, bas = null, tempo = 1, tohum = 5, kaliplar = [{ tohum: 5 }, { tohum: 9, sirt: true }, { tohum: 13 }, { tohum: 21, sirt: true }], sure = 6, dagit = .35 } = {}) {
  const c = s.c, S = s.m.sahne, r = rng(tohum), KL = []; for (const k of kaliplar) KL.push(await kalip(s, k)); const eg = new THREE.CatmullRomCurve3(yol.map(([x, z]) => new THREE.Vector3(x, 0, z))); eg.arcLengthDivisions = 800; const U = eg.getLength(), sira = Math.ceil(adet / en); bas ??= sira * ara + 1;
  const ER = []; for (let i = 0; i < adet; i++) { const L = KL[r() * KL.length | 0], olc = .955 + r() * .09, sr = Math.floor(i / en), yan = (i % en - (en - 1) / 2) * yanAra + (r() - .5) * 2 * dagit, d0 = bas - sr * ara + (r() - .5) * ara * .45; ER.push({ L, olc, yan, d0, faz: r(), v: L.v * olc * tempo }); }
  // yer yüksekliği: her asker yalnız birkaç metre yürür; o parça baştan tablolanır
  const AD = .2, xs = [], zs = []; for (const e of ER) { const n = Math.ceil((e.v * sure + 2) / AD) + 1; e.n = n; e.D = new Float32Array(n * 5); for (let j = 0; j < n; j++) { const d = e.d0 - 1 + j * AD, u = kis(d / U), p = eg.getPointAt(u), g = eg.getTangentAt(u), F = [g.x, g.z], R = [-g.z, g.x], tas = d - u * U, X = p.x + F[0] * tas + R[0] * e.yan, Z = p.z + F[1] * tas + R[1] * e.yan; e.D[j * 5] = X; e.D[j * 5 + 1] = Z; e.D[j * 5 + 2] = Math.atan2(g.x, -g.z); for (const a of [-.35, 0, .35]) { xs.push(X + F[0] * a); zs.push(Z + F[1] * a); } } }
  { const H = hTop(c.a, new Float64Array(xs), new Float64Array(zs)); let q = 0; for (const e of ER) for (let j = 0; j < e.n; j++, q += 3) { e.D[j * 5 + 3] = (H[q] + H[q + 1] + H[q + 2]) / 3; e.D[j * 5 + 4] = (H[q + 2] - H[q]) / .7; } }
  for (const L of KL) { L.er = ER.filter(e => e.L === L); L.kati.forEach(k => { const im = k.im = new THREE.InstancedMesh(k.q.geometry, k.q.material, Math.max(1, L.er.length)); im.castShadow = k.q.castShadow; im.receiveShadow = k.q.receiveShadow; im.customDepthMaterial = k.q.customDepthMaterial; im.frustumCulled = false; im.name = 'kalabalik'; if (L.er.length) S.add(im); }); }
  for (const e of ER) { e.isk = new Map(); for (const sk of e.L.isk.keys()) e.isk.set(sk, new SahteIskelet(sk.bones.length)); for (const q of e.L.deri) { const m = new THREE.SkinnedMesh(q.geometry, q.material); m.bindMode = q.bindMode; m.bindMatrix.copy(q.bindMatrix); m.bindMatrixInverse.identity(); m.skeleton = e.isk.get(q.skeleton); m.castShadow = q.castShadow; m.receiveShadow = q.receiveShadow; m.customDepthMaterial = q.customDepthMaterial; m.frustumCulled = false; m.name = 'kalabalik'; m.boundingSphere = new THREE.Sphere(new THREE.Vector3(), 1e5); S.add(m); } }
  const X = new Float64Array(12), carp = (D, a, b, w, O, j) => { const p = 1 - w; for (let q = 0; q < 4; q++) { const x = D[a + q] * p + D[b + q] * w, y = D[a + 4 + q] * p + D[b + 4 + q] * w, z = D[a + 8 + q] * p + D[b + 8 + q] * w; O[j + q * 4] = X[0] * x + X[1] * y + X[2] * z + (q === 3 ? X[3] : 0); O[j + q * 4 + 1] = X[4] * x + X[5] * y + X[6] * z + (q === 3 ? X[7] : 0); O[j + q * 4 + 2] = X[8] * x + X[9] * y + X[10] * z + (q === 3 ? X[11] : 0); } };
  s.L.push(t => { for (const L of KL) L.er.forEach((e, no) => { const d = e.v * t, y = kis((d + 1) / AD, 0, e.n - 1.001), j = Math.floor(y), w = y - j, A = j * 5, B = A + 5, D = e.D, k = q => D[A + q] * (1 - w) + D[B + q] * w; const yon = k(2), cs = Math.cos(yon) * e.olc, sn = Math.sin(yon) * e.olc, eg = k(4) * e.olc;
      // yerel eksen: x sağ, -z ileri; y'ye yokuş kadar kayma eklenir (iki ayak da zemine oturur)
      X[0] = cs; X[1] = 0; X[2] = -sn; X[3] = k(0); X[4] = 0; X[5] = e.olc; X[6] = -eg; X[7] = k(3); X[8] = sn; X[9] = 0; X[10] = cs; X[11] = k(1);
      const u = ((d / e.olc / L.boy + e.faz) % 1 + 1) % 1 * K, a = Math.floor(u) % K, b = (a + 1) % K, f = u - Math.floor(u); for (const [sk, M] of L.isk) { const h = e.isk.get(sk), nb = h.bones.length; for (let i = 0; i < nb; i++) carp(M, (a * nb + i) * 12, (b * nb + i) * 12, f, h.boneMatrices, i * 16); } for (const q of L.kati) carp(q.M, a * 12, b * 12, f, q.im.instanceMatrix.array, no * 16); });
    for (const L of KL) for (const q of L.kati) { const M = q.im.instanceMatrix.array; for (let i = 15; i < M.length; i += 16) M[i] = 1; q.im.instanceMatrix.needsUpdate = true; } });
  return { ER, KL, ozet: { asker: adet, kalip: KL.map(L => ({ v: +L.v.toFixed(2), adim: +L.boy.toFixed(2), deri: L.deri.length, kati: L.kati.length, ucgen: [...L.deri, ...L.kati.map(q => q.q)].reduce((a, q) => a + (q.geometry.index?.count ?? q.geometry.attributes.position.count) / 3, 0) | 0 })) } };
}
