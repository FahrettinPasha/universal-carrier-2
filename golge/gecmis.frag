// Kareler arası birikim: her film karesi başka yerden örnek alır, önceki karelerin aynı dünya noktasındaki sonucu üstüne eklenir.
// Geçmiş, bu karenin komşu renk aralığına kısılır: açılan yer, sönen ışık ve hareketli cisim iz bırakmaz.
layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsGb { mat4 a, b; };
layout(push_constant, scalar) uniform PC { RsBakis V; RsGb G; uint sim, der, esk, sin, var; float cok; uint har; } pc;
#define V pc.V
vec3 kis(vec3 c) { return c / (1. + dot(c, vec3(.2126, .7152, .0722))); }
vec3 ac(vec3 c) { return c / max(1. - dot(c, vec3(.2126, .7152, .0722)), 1e-3); }
vec3 ycc(vec3 c) { return vec3(dot(c, vec3(.25, .5, .25)), dot(c, vec3(.5, 0., -.5)), dot(c, vec3(-.25, .5, -.25))); }
vec3 rgb(vec3 y) { float t = y.x - y.z; return vec3(t + y.y, y.x + y.z, t - y.y); }
vec3 al(ivec2 p, ivec2 E) { vec4 s = texelFetch(rs_T2[pc.sim], clamp(p, ivec2(0), E - 1), 0); return s.rgb / max(s.a, 1e-4); }
void main() { ivec2 p = ivec2(gl_FragCoord.xy), E = textureSize(rs_T2[pc.sim], 0); vec3 c = al(p, E); if (pc.var == 0u) { o = vec4(c, 1.); return; }
  vec3 m = vec3(0.), k = vec3(0.), e0 = ycc(kis(c)), mn = e0, mx = e0; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec3 q = ycc(kis(al(p + ivec2(x, y), E))); m += q; k += q * q; mn = min(mn, q); mx = max(mx, q); } m /= 9.; k = sqrt(max(k / 9. - m * m, 0.));
  ivec2 D = textureSize(rs_T2[pc.der], 0), ib = ivec2(gl_FragCoord.xy * vec2(D) / vec2(E)); float z = -1.; ivec2 zb = ib; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { ivec2 q = clamp(ib + ivec2(x, y), ivec2(0), D - 1); float w = texelFetch(rs_T2[pc.der], q, 0).r; if (w > z) { z = w; zb = q; } }
  float w = z <= 0. ? 6e4 : V.zt.y / (z - V.zt.x); vec2 nd = (vec2(zb) + .5) / vec2(D) * 2. - 1.; vec3 pv = vec3((nd + V.izd[2].xy) * w / vec2(V.izd[0][0], V.izd[1][1]), -w), P = (V.dunya * vec4(pv, 1.)).xyz;
  vec4 a = pc.G.a * vec4(P, 1.), b = pc.G.b * vec4(P, 1.); if (b.w <= 0. || a.w <= 0.) { o = vec4(c, 1.); return; } vec2 kay = (b.xy / b.w - a.xy / a.w) * .5, hr = texelFetch(rs_T2[pc.har], zb, 0).xy; bool bil = hr.x < 8.; if (bil) kay = hr; vec2 u = vU + kay; if (any(lessThan(u, vec2(0.))) || any(greaterThan(u, vec2(1.)))) { o = vec4(c, 1.); return; }
  // geçmiş: Catmull-Rom, kaydıkça bulanmaz
  vec2 T = 1. / vec2(E), sp = u * vec2(E), t1 = floor(sp - .5) + .5, f = sp - t1, w0 = f * (-.5 + f * (1. - .5 * f)), w1 = 1. + f * f * (-2.5 + 1.5 * f), w2 = f * (.5 + f * (2. - 1.5 * f)), w3 = f * f * (-.5 + .5 * f), w12 = w1 + w2, t0 = (t1 - 1.) * T, t3 = (t1 + 2.) * T, t12 = (t1 + w2 / w12) * T;
  vec4 h = vec4(0.); float tw = 0.; vec4 q; float g; 
#define EK(U, W) q = textureLod(rs_T2[pc.esk], U, 0.); g = W; h += vec4(kis(q.rgb), q.a) * g; tw += g;
  EK(vec2(t12.x, t0.y), w12.x * w0.y) EK(vec2(t0.x, t12.y), w0.x * w12.y) EK(t12, w12.x * w12.y) EK(vec2(t3.x, t12.y), w3.x * w12.y) EK(vec2(t12.x, t3.y), w12.x * w3.y)
  h /= tw; vec3 y = ycc(max(h.rgb, vec3(0.))); float sn = floor(texelFetch(rs_T2[pc.sin], zb, 0).z); bool can = !bil && (sn == 1. || sn == 6.); // hareketi bilinmeyen insan ve silah: geçmişe az güvenilir
  vec3 s = k * (can ? .8 : 1.25), lo = max(m - s, mn), hi = min(m + s, mx); lo = min(lo, e0); hi = max(hi, e0); vec3 r = clamp(y, lo, hi); float kac = length((y - r) / max(k, vec3(.002)));
  float n = clamp(h.a, 1., can ? min(pc.cok, 3.) : pc.cok); n = mix(n, min(n, 2.), clamp(kac * .5, 0., 1.)); vec3 y2 = mix(r, e0, 1. / (n + 1.)); o = vec4(ac(max(rgb(y2), vec3(0.))), n + 1.); }
