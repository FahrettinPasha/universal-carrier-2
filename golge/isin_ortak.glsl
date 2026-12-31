// Işın izlemeli ortam ışığı: ortak düzen. Kayıt: gelen yansıma (rgb) + göğü görme oranı, yüzey yönü, derinlik
struct RsIsP { uint a, b, n; float z; };
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer RsIsik { RsIsP d[]; };
vec2 rs_sekiz(vec3 n) { n /= abs(n.x) + abs(n.y) + abs(n.z); return n.z >= 0. ? n.xy : (1. - abs(n.yx)) * mix(vec2(-1.), vec2(1.), greaterThanEqual(n.xy, vec2(0.))); }
vec3 rs_sekizAc(vec2 e) { vec3 n = vec3(e, 1. - abs(e.x) - abs(e.y)); if (n.z < 0.) n.xy = (1. - abs(n.yx)) * mix(vec2(-1.), vec2(1.), greaterThanEqual(n.xy, vec2(0.))); return normalize(n); }
vec4 rs_isAc(RsIsP p) { return vec4(unpackHalf2x16(p.a), unpackHalf2x16(p.b)); }
// yön (2x12 bit) + bu noktada birikmiş ışın sayısı (8 bit)
uint rs_nPak(vec3 n, uint say) { uvec2 q = uvec2(round((rs_sekiz(n) * .5 + .5) * 4095.)); return q.x | q.y << 12 | min(say, 255u) << 24; }
vec3 rs_nAc(uint k) { return rs_sekizAc(vec2(k & 4095u, k >> 12 & 4095u) / 4095. * 2. - 1.); }
