// Yalnız sınav içindir (filmde kullanılmaz): bilinen planların küçük bir yeri değiştirilmiş hâlleri
import * as md from '/motor/cekimler/pamuk.js';
const al = ad => md.default ? (md.default[ad] ?? md[ad]) : md[ad];
/** t0..t1 saniyeleri arasında kadrajdaki ilk askeri 25 cm yana kaydırır */
const kaydir = (ad, t0, t1) => { const a = al(ad), c = Object.create(Object.getPrototypeOf(a), Object.getOwnPropertyDescriptors(a)), g = a.guncelle; c.guncelle = function (t, i, m) { const k = g.call(this, t, i, m); if (t >= t0 && t < t1) { let s = null; m.sahne.traverse(o => { if (!s && o.isSkinnedMesh) s = o; }); let q = s; while (q?.parent && q.parent !== m.sahne) q = q.parent; if (q) q.position.x += .25; } return k; }; return c; };
export const siper = kaydir('siperYakin', 1, 2), siperAsil = kaydir('siperYakin', 9, 9);

// ---- kalabalık sınavı: yüz yirmi askerlik kol (eski motorda çekilemeyen geniş plan)
import { mekan, eksen, ISIK } from '/motor/src/yer.js'; import { cekim } from '/motor/src/oyun.js'; import { kalabalik } from './kalabalik.js';
const GUN = (az, el, o = {}) => ({ ...ISIK.ikindi, az, el, ...o }), Y = eksen(200);
const kolYol = [...Array(27)].map((_, k) => Y(-190 + k * 10, 5 * Math.sin(k * .42) + 1.6 * Math.sin(k * 1.1)));
export const tabur = cekim(mekan, { sure: 6, yer: { ad: 'ikiyaka', ox: -1040, oy: 240, isik: GUN(262, 22), kam: { x: Y(16, -10)[0], z: Y(16, -10)[1], yon: Y.q + Math.PI, aci: 360 }, ot: { boy: .26, adet: 46000, yari: 80 }, cali: { r0: 30, adet: 160 }, yasak: kolYol.map(p => [...p, 5]) }, kur: async (s, c) => { c.sis = [.0007, 0, .6, 1]; const K = await kalabalik(s, { yol: kolYol, adet: 120, en: 2, ara: 2.9, yanAra: 2.6, bas: 190, sure: 6, dagit: .7 }); console.log('KALABALIK', JSON.stringify(K.ozet)); }, kam: (t, h) => ({ p: Y.v(h, 27 - .6 * t, -13, 7.4 + .15 * t), h: Y.v(h, -26, .5, .5), mm: 36, odak: 34, f: 8, el: .3 }) });
