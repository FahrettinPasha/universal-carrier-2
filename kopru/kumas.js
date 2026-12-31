// Gerçek kumaş (`--kumas`): üniforma boyanmış plastik gibi duruyordu. Kırışık (kolu ve bacağı enine saran katlar), ripstop dokusu, güneşte solma ve paçadan yukarı toz eklenir.
// Her şey modelin duruş almamış hâlinde hesaplanır: yürürken kumaşla birlikte gider, kaymaz.
import { THREE, kanca } from '/motor/src/ortak.js';
const KUMAS = /* glsl */`
uniform vec4 uKms; // x: metreye çevirme, y: ayak yüksekliği (m), z: toz, w: kırışık
float kmH(vec3 p) { p = fract(p * .3183099 + .1); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float kmG(vec3 x) { vec3 i = floor(x), f = fract(x); f = f * f * (3. - 2. * f); return mix(mix(mix(kmH(i), kmH(i + vec3(1, 0, 0)), f.x), mix(kmH(i + vec3(0, 1, 0)), kmH(i + vec3(1, 1, 0)), f.x), f.y), mix(mix(kmH(i + vec3(0, 0, 1)), kmH(i + vec3(1, 0, 1)), f.x), mix(kmH(i + vec3(0, 1, 1)), kmH(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
float kmK(vec3 p) { vec3 q = p * vec3(7., 17., 7.); q += (vec3(kmG(p * 5.), kmG(p * 5. + 7.3), kmG(p * 5. + 13.7)) - .5) * 3.4; float a = 1. - abs(kmG(q) * 2. - 1.), b = 1. - abs(kmG(q * 2.3 + 5.1) * 2. - 1.); return a * a * .68 + b * b * .32; }
`;
export function kumasTak(m) {
  const L = new Map(); m.sahne.traverse(q => { if (!q.isMesh) return; const k = q.material?.customProgramCacheKey?.() ?? '', z = /kumas_([a-z0-9]+)_([\d.]+)_([\d.]+)_false/i.exec(k); if (!z || !q.isSkinnedMesh) return; const s = L.get(q.material) ?? { mk: +z[2] / 1.35, y0: 1e9, y1: -1e9 }; const a = q.geometry.attributes.position; for (let i = 0; i < a.count; i += 7) { const y = a.getY(i) * s.mk; s.y0 = Math.min(s.y0, y); s.y1 = Math.max(s.y1, y); } L.set(q.material, s); });
  let taban = 1e9; for (const s of L.values()) taban = Math.min(taban, s.y0);
  for (const [mt, s] of L) { const kar = m.c.a?.kar ? 1 : 0;
    kanca(mt, o => { const deg = (f, x, y) => { if (!f.includes(x)) throw new Error('kumaş kalıbı bulunamadı: ' + x); return f.replace(x, y); }; o.uniforms.uKms = { value: new THREE.Vector4(s.mk, taban, kar ? .15 : 1, 1) }; let f = o.fragmentShader; f = deg(f, 'uniform sampler2D uCamo;', 'uniform sampler2D uCamo;' + KUMAS);
      f = deg(f, '#include <normal_fragment_maps>', `#include <normal_fragment_maps>
      { vec3 kp = vB * uKms.x, kx = dFdx(kp), ky = dFdy(kp); float iz = max(length(kx), length(ky)), kg = (1. - smoothstep(.012, .05, iz)) * uKms.w; float k0 = kmK(kp); 
        float ko = mix(.5, k0, kg); vec3 kc = diffuseColor.rgb; float kl = dot(kc, vec3(.3, .6, .1)); kc = mix(vec3(kl), kc, .74) * vec3(1.03, 1.01, .96) + .006; kc *= mix(.72, 1.16, smoothstep(.08, .75, ko));
        vec3 rp = abs(fract(kp / .0065) - .5); float rg = 1. - smoothstep(.0011, .0032, iz); float rs = max(smoothstep(.40, .47, rp.y), smoothstep(.40, .47, max(rp.x, rp.z) * step(.2, min(rp.x, rp.z) + .2))); kc *= 1. + .16 * rs * rg - .05 * rg;
        float ky2 = kp.y - uKms.y, tz = smoothstep(.62, .04, ky2) * (.45 + .9 * kmG(kp * 9.)) + .16 * kmG(kp * 4.) * smoothstep(.2, .7, ko); kc = mix(kc, vec3(.235, .185, .125), clamp(tz * .55 * uKms.z, 0., .7)); diffuseColor.rgb = kc; }`);
      /* yüzey yönü ışıktan hemen önce bükülür: daha önce yazılınca üniformanın kendi kodu eziyordu, kırışık hiç görünmüyordu */
      f = deg(f, '#include <lights_physical_fragment>', `{ vec3 kp = vB * uKms.x, kx = dFdx(kp), ky = dFdy(kp), sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition); float iz = max(length(kx), length(ky)), kg = (1. - smoothstep(.012, .05, iz)) * uKms.w; if (kg > .01) { float k0 = kmK(kp), bx = (kmK(kp + kx) - k0) * .016 * kg, by = (kmK(kp + ky) - k0) * .016 * kg; vec3 r1 = cross(sy, normal), r2 = cross(normal, sx); float dt = dot(sx, r1) * faceDirection; normal = normalize(abs(dt) * normal - sign(dt) * (bx * r1 + by * r2)); } }
#include <lights_physical_fragment>`);
      o.fragmentShader = f; }, 'kms2'); mt.needsUpdate = true; }
  return L.size; }

/** yelek ve cepler: naylon dokuma (cordura), enine askı şeritleri, buruşma, sürtünen kenarda ağarma, toz. Düz yeşil yüzey oyuncak okunuyordu */
export function yelekTak(m) {
  const L = new Set(); m.sahne.traverse(q => { const k = q.isMesh && !q.isInstancedMesh && q.material?.customProgramCacheKey?.(); if (k && /(^|\|)(yelek|cep)/.test(k)) L.add(q.material); });
  let n = 0; for (const mt of L) { const kar = m.c.a?.kar ? 1 : 0, sel = /(^|\|)yelek/.test(mt.customProgramCacheKey()); kanca(mt, o => { const x = '#include <normal_fragment_maps>'; if (!o.fragmentShader.includes(x) || !o.fragmentShader.includes('varying vec3 vG;')) throw new Error('yelek kalıbı bulunamadı'); o.fragmentShader = o.fragmentShader.replace('varying vec3 vG;', 'varying vec3 vG;' + KUMAS.replace('uniform vec4 uKms;', '')).replace(x, x + `
      { vec3 kp = vG, kx = dFdx(kp), ky = dFdy(kp); float iz = max(length(kx), length(ky)), kg = 1. - smoothstep(.006, .03, iz); float s0 = 0., s1 = 0., s2 = 0.;
        #define YB(q) (kmK((q) * ${sel ? '1.25' : '2.1'} + 3.1) * ${sel ? '.0062' : '.0046'} + kmG((q) * 21.) * .0035)
        s0 = YB(kp); s1 = YB(kp + kx) - s0; s2 = YB(kp + ky) - s0; ${sel ? `float bt = abs(fract(kp.y / .052) - .5); /* askı şeridi: 25 mm bant, 38 mm arayla dikilir, ortası kabarık */ float bg = 1. - smoothstep(.004, .02, iz); s1 += (smoothstep(.27, .21, abs(fract((kp.y + kx.y) / .052) - .5)) - smoothstep(.27, .21, bt)) * .0018 * bg; s2 += (smoothstep(.27, .21, abs(fract((kp.y + ky.y) / .052) - .5)) - smoothstep(.27, .21, bt)) * .0018 * bg;` : ''}
        vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition), r1 = cross(sy, normal), r2 = cross(normal, sx); float dt = dot(sx, r1) * faceDirection; vec3 gr = sign(dt) * (s1 * r1 + s2 * r2) * kg; normal = normalize(abs(dt) * normal - gr);
        vec3 kc = diffuseColor.rgb; float kl = dot(kc, vec3(.3, .6, .1)); kc = mix(vec3(kl), kc, .72) * vec3(1.05, 1., .93); float le = kmG(kp * 6. + 2.), in1 = kmG(kp * 34.); kc *= mix(.68, 1.22, smoothstep(.15, .85, le * .7 + in1 * .3));
        ${sel ? 'kc *= mix(1., mix(.80, 1.10, smoothstep(.29, .23, bt)) * (1. - .55 * smoothstep(.022, .008, abs(bt - .25))) * (1. - .4 * smoothstep(.06, .03, abs(fract(kp.x / .038) - .5)) * smoothstep(.27, .23, bt)), bg);' : ''}
        vec2 dv = abs(fract(vec2(kp.x + kp.z, kp.y) / .0016) - .5); kc *= 1. + (.22 * (dv.x + dv.y) - .11) * (1. - smoothstep(.0004, .0011, iz)); /* dokuma */
        kc = mix(kc, vec3(.215, .175, .125), clamp((.10 + .55 * smoothstep(.52, .85, kmG(kp * 11. + 9.)) + .30 * smoothstep(.62, .8, in1)) * ${kar ? '.15' : '.62'}, 0., .6)); diffuseColor.rgb = kc; }`); }, 'ylk'); mt.needsUpdate = true; n++; }
  return n; }

/** ten: çizgi roman renginden gerçek tene. Kırmızısı iner, gözenek ve leke gelir, kulak ve parmakta ışık hafif geçer, alın ve burun parlar */
export function tenTak(m) {
  const L = new Map(); m.sahne.traverse(q => { const mt = q.material; if (!q.isMesh || q.isInstancedMesh || !mt?.isMeshStandardMaterial || L.has(mt)) return; const k = mt.customProgramCacheKey(); if (/elboya|komel|yuz/i.test(k) || (q.isSkinnedMesh && mt.map && !/kumas|yelek|cep|raht|canta|sirt|pusi|sarik|kusak|bot|jet|shoes|eyewear/i.test(k + mt.name))) L.set(mt, k + ' ' + mt.name + ' ' + q.name); });
  for (const mt of L.keys()) { kanca(mt, o => { const x = '#include <normal_fragment_maps>'; if (!o.fragmentShader.includes(x)) return; o.fragmentShader = o.fragmentShader.replace(x, x + `
      { vec3 tc = diffuseColor.rgb; float tl = dot(tc, vec3(.3, .6, .1)), rb = tc.r / max(tc.b, 1e-4), tm = smoothstep(1.45, 1.9, rb) * smoothstep(.035, .075, tl) * step(tc.g, tc.r); /* yalnız ten: saç, kaş, göz akı ve kumaş kalır */ vec3 yt = mix(vec3(tl), tc, .56) * vec3(.97, 1.02, 1.06); diffuseColor.rgb = mix(tc, yt * 1.06, tm); }`).replace('#include <roughnessmap_fragment>', '#include <roughnessmap_fragment>\n roughnessFactor = min(roughnessFactor, .62);'); }, 'ten'); mt.needsUpdate = true; }
  return L.size; }

const PK = 8;
/** pervane: bir karede 4-8 ayrı duruş üst üste binince yelpaze gibi görünüyordu. Pala PK ara duruşa bölünür, her piksel birini rastgele seçer: alt karelerle toplanınca gerçek kameradaki savrulma çıkar */
export function pervaneTak(m) {
  // hızı ölçülür: 4 ms arayla iki duruş; saniyede 24 radyandan hızlı dönen parça pervanedir (tekerlek ~16'yı geçmez)
  const G0 = []; m.sahne.traverse(q => { if (!q.isMesh && q.children.some(x => x.isMesh && !x.isSkinnedMesh)) G0.push(q); }); if (!G0.length) return 0; const h = .004, t0 = Math.min(1, m.c.sure / 2), al = t => { m.altI = 0; m.c.guncelle(t, 0, m); return G0.map(q => [q.rotation.x, q.rotation.y, q.rotation.z]); }, A = al(t0), B = al(t0 + h), P = [];
  G0.forEach((g, i) => { const d = B[i].map((v, k) => (v - A[i][k]) / h), k = d.findIndex(v => Math.abs(v) > 24); if (k >= 0 && d.every((v, q) => q === k || Math.abs(v) < 1)) P.push([g, 'xyz'[k], d[k]]); });
  m.pervane = []; const M = new Map(); for (const [g, ek, hz] of P) for (const q of g.children.filter(x => x.isMesh)) { const as = q.material; for (let j = 0; j < PK; j++) { const an = as.uuid + j; let mt = M.get(an); if (!mt) { mt = as.clone(); mt.onBeforeCompile = as.onBeforeCompile; mt.customProgramCacheKey = as.customProgramCacheKey; mt.userData = as.userData; const no = { value: j }; kanca(mt, o => { o.uniforms.uPk = no; const x = 'void main() {'; if (!o.fragmentShader.includes(x)) throw new Error('pervane kalıbı bulunamadı'); o.fragmentShader = o.fragmentShader.replace(x, 'uniform float uPk;\n' + x + `
        { float jk = 0.;
#ifdef VULKAN
 jk = fract(sin(dot(rs_V.izd[2].xy, vec2(9127.1, 7411.7))) * 4375.85) * 64.;
#endif
 float ra = fract(52.9829189 * fract(dot(gl_FragCoord.xy + 5.588238 * floor(jk), vec2(.06711056, .00583715)))); if (int(ra * ${PK}.) != int(uPk + .5)) discard; }`); }, 'pervane'); mt.needsUpdate = true; M.set(an, mt); }
      const y = q.clone(), G = new THREE.Group(); y.material = mt; g.add(G); G.add(y); m.pervane.push([G, ek, hz, j]); } g.remove(q); }
  return m.pervane.length; }
/** @param dt iki alt kare arası (sn) */
export function pervaneAyar(m, dt) { for (const [G, ek, hz, j] of m.pervane ?? []) G.rotation[ek] = hz * dt * ((j + .5) / PK - .5); }

/** uçak gövdesi: is, yağ akıntısı, perçin sırası, solmuş boya ve yer yer parlayan metal. Temiz ve tek parlaklıkta gövde plastik okunuyordu */
export function metalTak(m) {
  const L = new Set(); m.sahne.traverse(q => { const k = q.isMesh && q.material?.customProgramCacheKey?.(); if (k && /\|jet$/.test(k)) L.add(q.material); });
  for (const mt of L) { kanca(mt, o => { const x = '#include <roughnessmap_fragment>'; if (!o.fragmentShader.includes(x)) throw new Error('uçak kalıbı bulunamadı'); o.fragmentShader = o.fragmentShader.replace(x, x + `
      { vec3 q = vJ; float iz = max(length(dFdx(q)), length(dFdy(q))), ak = jn(vec3(q.x * 7., q.y * 7., q.z * .55)), ak2 = jn(vec3(q.x * 19., q.y * 19., q.z * 1.3 + 4.)), le = jn(q * 1.7 + 11.), in1 = jn(q * 11.) * (1. - smoothstep(.02, .09, iz)) + .5 * smoothstep(.02, .09, iz); float kir = smoothstep(.50, .86, ak * .6 + le * .4), yag = smoothstep(.62, .80, ak2 * .55 + ak * .45) * smoothstep(.35, .65, le);
        diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(.50, .47, .43), kir * .75); diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.018, .016, .014), yag * .55); diffuseColor.rgb *= .84 + .32 * in1; diffuseColor.rgb = mix(diffuseColor.rgb, vec3(dot(diffuseColor.rgb, vec3(.333))) * 1.25, .35 * smoothstep(.45, .8, jn(q * .8 + 31.)));
        float pr = (1. - smoothstep(.006, .02, iz)); vec2 pv = abs(fract(q.zx * vec2(.85, 1.15) + vec2(.37, .2)) - .5); float per = smoothstep(.026, .018, .5 - pv.x) * smoothstep(.012, .018, .5 - pv.x) * step(.55, fract(q.x * 22.)); diffuseColor.rgb *= 1. - .35 * per * pr;
        roughnessFactor = clamp(.62 - .24 * le + .22 * kir + .10 * (in1 - .5), .26, .9); }`); }, 'eski'); mt.needsUpdate = true; }
  return L.size; }

/** kat kirişi, kolon ve denizlik: duvar akıntısı 24 cm'lik kirişte ve kalıp izli beton fotoğrafı 24 cm'de kesik kutu gibi okunuyordu; ikisi de yumuşar */
export function betonTak(m) { const L = new Set(); m.sahne.traverse(q => { const t = q.isMesh && !q.isInstancedMesh && q.material; if (t?.isMeshStandardMaterial && /kap_beton_/.test(t.customProgramCacheKey())) L.add(t); }); for (const mt of L) { kanca(mt, o => { o.fragmentShader = o.fragmentShader.replace('.55 + .75 * serit', '.93 + .11 * serit').replace('vec3 c = texture2D(tD, u).rgb * uTn;', 'vec3 c = mix(textureLod(tD, u, 7.).rgb, texture2D(tD, u).rgb, .15) * uTn;'); }, 'btn'); mt.needsUpdate = true; } return L.size; }

/** tüfek: gökyüzünü mavi mavi yansıtan parlak plastik okunuyordu. Çelik fosfat kaplı mat kara-gridir; köşesi ve sürtünen yeri ağarır, üstüne toz oturur */
export function silahTak(m) {
  const L = new Set(); m.sahne.traverse(q => { const t = q.isMesh && !q.isInstancedMesh && q.material; if (t?.isMeshStandardMaterial && t.defines?.KIMLIK === 6 && !/fosfat/.test(t.customProgramCacheKey())) L.add(t); });
  for (const mt of L) { mt.envMapIntensity = .75; if (/metal_(bright|dark)/.test(mt.name)) { mt.roughness = .97; mt.envMapIntensity = .30; } /* şarjör sacı mat fosfattır: düz yüzü alçak güneşi yansıtıp arkadaki tepeyle aynı tona geliyor, saydam okunuyordu */ if ('specularIntensity' in mt) mt.specularIntensity = .7; kanca(mt, o => { const x = '#include <normal_fragment_maps>', y = '#include <metalnessmap_fragment>'; if (!o.fragmentShader.includes(x) || !o.fragmentShader.includes(y)) return; o.vertexShader = o.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vSl;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvSl = position;'); o.fragmentShader = o.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 vSl;' + KUMAS.replace('uniform vec4 uKms;', '')).replace(x, x + `
      { vec3 c = diffuseColor.rgb; float l = dot(c, vec3(.3, .5, .2)), ys = smoothstep(1.06, 1.30, c.g / max(1e-4, max(c.r, c.b))), ah = smoothstep(1.35, 1.75, c.r / max(1e-4, c.b)), iz = max(length(dFdx(vSl)), length(dFdy(vSl))); vec3 ce = vec3(.020, .0195, .019) * (.65 + min(1.2, l * 5.)); c = mix(ce, mix(c * .46, mix(vec3(l), c, .72) * vec3(.70, .66, .62), ah), max(ys, ah)); float eg = length(fwidth(nonPerturbedNormal)) / max(1e-5, iz) * .0016, as1 = kmG(vSl * 46.), as2 = kmG(vSl * 190.); float an = clamp(eg, 0., 1.) * smoothstep(.35, .75, as1 * .6 + as2 * .4) * (1. - .7 * max(ys, ah)); c = mix(c, vec3(.110, .106, .100), an * .55); c *= .84 + .32 * as2 * (1. - smoothstep(.0012, .005, iz)) + .10; c = mix(c, vec3(.205, .165, .115), clamp(.02 + .20 * smoothstep(.55, .85, as1) * smoothstep(-.1, .8, nonPerturbedNormal.y), 0., .22)); diffuseColor.rgb = c; float r00 = roughnessFactor; roughnessFactor = clamp(.56 + .20 * (as1 - .5) - .16 * an + .16 * ys, .34, .92); if (r00 > .95) { roughnessFactor = .90; diffuseColor.rgb *= .62; }
        float pg = ys * (1. - smoothstep(.00025, .0011, iz)); if (pg > .01) { /* polimer: ince pütür */ vec3 kx = dFdx(vSl), ky = dFdy(vSl); float h0 = kmG(vSl * 850.), h1 = (kmG((vSl + kx) * 850.) - h0) * .00022, h2 = (kmG((vSl + ky) * 850.) - h0) * .00022; vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition), r1 = cross(sy, normal), r2 = cross(normal, sx); float dt = dot(sx, r1) * faceDirection; normal = normalize(abs(dt) * normal - sign(dt) * (h1 * r1 + h2 * r2) * pg); } }`).replace(y, y + '\n metalnessFactor = min(metalnessFactor, .28);'); }, 'fosfat3'); mt.needsUpdate = true; }
  return L.size; }

/** pürüzlü yüzeyin sıyıran ışıktaki aynalaması: three.js onu cila gibi tam beyaza çıkarır, bu yüzden karşı ışıkta taş, bez ve ot una bulanmış gibi duruyordu. Pürüz arttıkça söner; metal, cam ve ıslak yüzey aynen kalır */
export function matTak(m) { const L = new Set(); m.sahne.traverse(q => { if (q.isMesh) for (const t of [q.material].flat()) if (t?.isMeshStandardMaterial && t !== m.c.a?._m && !t.transparent) L.add(t); }); const x = '#include <lights_physical_fragment>'; let say = 0;
  for (const t of L) { say++; kanca(t, o => { if (o.fragmentShader.includes(x)) o.fragmentShader = o.fragmentShader.replace(x, x + '\n material.specularF90 *= mix(1., .22, smoothstep(.55, .92, roughnessFactor) * (1. - metalnessFactor));'); }, 'mat90'); t.needsUpdate = true; } return say; }
