// Desen önbelleği ("bir kez boya"): duran yüzeyin pahalı deseni grup başına bir kez hesaplanır, öteki alt kareler yeniden izdüşürerek okur.
// Gölge ve ışık her alt karede gerçek hesaplanır. Tutmayan (yeni açılan, kayan) dörtlü tam boyanır.
layout(buffer_reference, scalar, buffer_reference_align = 16) buffer RsOnb { uvec4 d[]; };
vec2 rs_sek(vec3 n) { n /= abs(n.x) + abs(n.y) + abs(n.z); vec2 s = mix(vec2(-1.), vec2(1.), greaterThanEqual(n.xy, vec2(0.))); return n.z >= 0. ? n.xy : (1. - abs(n.yx)) * s; }
vec3 rs_sekAc(vec2 e) { vec3 n = vec3(e, 1. - abs(e.x) - abs(e.y)); vec2 s = mix(vec2(-1.), vec2(1.), greaterThanEqual(n.xy, vec2(0.))); if (n.z < 0.) n.xy = (1. - abs(n.yx)) * s; return normalize(n); }
void rs_onbYaz(vec3 c, vec3 n, float r) { if ((rs_O.golgeAl & 2u) == 0u) return; RsOnb(rs_V.onb).d[uint(gl_FragCoord.y) * uint(rs_V.ekran.x) + uint(gl_FragCoord.x)] = uvec4(packHalf2x16(c.rg), packHalf2x16(vec2(c.b, r)), packSnorm2x16(rs_sek(n)), floatBitsToUint(1. / gl_FragCoord.w)); }
bool rs_onbOku(vec3 p, inout vec4 c, inout vec3 n, inout float r) {
  vec4 q = rs_V.onbG * vec4(p, 1.); vec2 u = (q.xy / q.w * .5 + .5) * rs_V.ekran.xy; float pay = 2. * fwidth(q.w) + .0005 * q.w; bool v = (rs_O.golgeAl & 2u) != 0u && q.w > 0. && all(greaterThanEqual(u, vec2(0.))) && all(lessThan(u, rs_V.ekran.xy)); uvec4 d = uvec4(0u);
  if (v) { d = RsOnb(rs_V.onb).d[uint(u.y) * uint(rs_V.ekran.x) + uint(u.x)]; v = d.w != 0u && abs(uintBitsToFloat(d.w) - q.w) <= pay; }
  v = v && subgroupQuadSwapHorizontal(v) && subgroupQuadSwapVertical(v) && subgroupQuadSwapDiagonal(v); if (!v) return false;
  vec2 a = unpackHalf2x16(d.x), b = unpackHalf2x16(d.y); c.rgb = vec3(a, b.x); r = b.y; n = rs_sekAc(unpackSnorm2x16(d.z)); return true; }

// Işık önbelleği: duran yüzeyin rengi = güneşsiz pay + güneş payı × gölge. Paylar grup başına bir kez, gölge her alt karede hesaplanır (okuyan: tazele.frag)
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer RsK { uint d[]; };
void rs_isYaz(vec3 a, vec3 g, vec4 ga, bool arka, bool golge) { if ((rs_O.golgeAl & 2u) == 0u) return; if (!golge) { a += g; g = vec3(0.); } vec3 n = vec3(ga.xy, sqrt(max(0., 1. - dot(ga.xy, ga.xy)))); RsK K = RsK(rs_V.onb); uint k = (uint(gl_FragCoord.y) * uint(rs_V.ekran.x) + uint(gl_FragCoord.x)) * 6u;
  K.d[k] = floatBitsToUint(ga.w); K.d[k + 1u] = packSnorm2x16(rs_sek(n)); K.d[k + 2u] = floatBitsToUint(arka ? -ga.z : ga.z); K.d[k + 3u] = packHalf2x16(a.rg); K.d[k + 4u] = packHalf2x16(vec2(a.b, g.r)); K.d[k + 5u] = packHalf2x16(g.gb); }
