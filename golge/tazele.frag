// Işık önbelleğini ekranı tek seferde kaplayan geçişle okur: üçgen başına değil piksel başına bir kez.
// Tutan piksel boyanır ve şablona 1 yazılır; tutmayanı (yeni açılan yer, ince ot kenarı, oyuncu) üçgen çizimi tam hesapla boyar.
layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1;
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsK { uint d[]; };
vec3 sekAc(vec2 e) { vec3 n = vec3(e, 1. - abs(e.x) - abs(e.y)); vec2 s = mix(vec2(-1.), vec2(1.), greaterThanEqual(n.xy, vec2(0.))); if (n.z < 0.) n.xy = (1. - abs(n.yx)) * s; return normalize(n); }
float rs_tan(float c) { c = max(c, .05); return sqrt(1. - min(c * c, 1.)) / c; }
void main() {
  float z = texelFetch(rs_T2[rs_derin], ivec2(gl_FragCoord.xy), 0).r; if (z <= 0.) discard; float w = rs_V.zt.y / (z - rs_V.zt.x); vec2 nd = gl_FragCoord.xy / rs_V.ekran.xy * 2. - 1.;
  vec3 pv = vec3((nd + rs_V.izd[2].xy) * w / vec2(rs_V.izd[0][0], rs_V.izd[1][1]), -w), pw = (rs_V.dunya * vec4(pv, 1.)).xyz; vec4 q = rs_V.onbG * vec4(pw, 1.); if (q.w <= 0.) discard; vec2 u = (q.xy / q.w * .5 + .5) * rs_V.ekran.xy;
  RsK K = RsK(rs_V.onb); ivec2 E = ivec2(rs_V.ekran.xy), b = ivec2(floor(u - .5)), yk = ivec2(floor(u)); vec3 bk = normalize(pv); float px = 3. / (rs_V.ekran.y * rs_V.izd[1][1]), en = 1e30; uint sec = 0u; vec3 n = vec3(0.); bool v = false;
  for (int i = 0; i < 5 && !(v && i == 1); i++) { // önce tam karşılığı, tutmazsa dört komşunun derinliği en yakın olanı; sınır yüzeyin eğimi kadar (camın önündeki ince demir camla karışmasın)
    ivec2 c = i == 0 ? yk : b + ivec2((i - 1) & 1, (i - 1) >> 1); if (any(lessThan(c, ivec2(0))) || any(greaterThanEqual(c, E))) continue; uint k = uint(c.y * E.x + c.x) * 6u; float d = uintBitsToFloat(K.d[k]); if (d == 0.) continue;
    vec3 m = sekAc(unpackSnorm2x16(K.d[k + 1u])); float f = abs(d - q.w); if (f <= q.w * (px * .6 * rs_tan(abs(dot(m, bk))) + .0002) && f < en) { en = f; sec = k; n = m; v = true; } }
  if (!v) discard; float s = uintBitsToFloat(K.d[sec + 2u]); vec2 e = unpackHalf2x16(K.d[sec + 4u]); vec3 a = vec3(unpackHalf2x16(K.d[sec + 3u]), e.x), g = vec3(e.y, unpackHalf2x16(K.d[sec + 5u]));
  if (any(greaterThan(g, vec3(0.)))) g *= rs_golge(vec4(pw, w), mat3(rs_V.dunya) * (s < 0. ? -n : n)); o0 = vec4(a + g, 1.); o1 = vec4(n.xy, abs(s), w); }
