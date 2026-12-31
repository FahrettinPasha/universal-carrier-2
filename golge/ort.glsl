// Örtme eleme: duran katı yüzeylerin derinliğinden yapılan "en uzak" piramidine bakar; önü kapalı üçgeni listeden düşürür.
layout(local_size_x = 32) in;
layout(buffer_reference, scalar, buffer_reference_align = 4) writeonly buffer RsYaz { uint d[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer RsKomut { uint kac, orn, bas, kay, ilk; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsKare { uint n; vec2 ekran; float pay; mat4 don[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsHz { uvec2 veri; uint alt_; float kay; uint sev; uvec2 ol[12]; uint yer[12]; };
layout(push_constant, scalar) uniform RsEl { RsBakis va, vb; RsNesne o; RsF ma, mb; RsU liste; RsU gir; RsYaz maske; RsKomut once; RsYaz gr; RsKare kare; RsHz hz; uint nv, bas, bayrak, nG; } el;
// alanın en uzak (x) ve en yakın (y) derinliği
vec2 rs_bak(vec2 a, vec2 b, vec2 E) { uvec2 c0 = uvec2(clamp(a, vec2(0.), E - 1.)) >> 1, c1 = uvec2(clamp(b, vec2(0.), E - 1.)) >> 1; uint s = 0u; while (s + 1u < el.hz.sev && any(greaterThan((c1 >> s) - (c0 >> s), uvec2(1u)))) s++; c0 >>= s; c1 >>= s; uint y = el.hz.yer[s], w = el.hz.ol[s].x; Rs_vec2 H = Rs_vec2(el.hz.veri);
  vec2 p = H.v[y + c0.y * w + c0.x], q = H.v[y + c0.y * w + c1.x], r = H.v[y + c1.y * w + c0.x], t = H.v[y + c1.y * w + c1.x]; return vec2(min(min(p.x, q.x), min(r.x, t.x)), max(max(p.y, q.y), max(r.y, t.y))); }
void main() {
  uint t = (gl_WorkGroupID.y * 65535u + gl_WorkGroupID.x) * 32u + gl_LocalInvocationIndex; bool kal = false, var = t * 3u < el.once.kac; uint m = 0u; uvec3 k = uvec3(0);
  if (var) { uint y = el.bas + t * 3u; k = uvec3(el.gir.d[y], el.gir.d[y + 1u], el.gir.d[y + 2u]); uint orn = 0u; uvec3 v = k; if (el.nv != 0u) { orn = el.liste.d[k.x / el.nv]; v = k % el.nv; }
    vec4 a[3], f[3]; rs_O = el.o; rs_V = el.va; rs_M = el.ma; rs_yukle(); for (int i = 0; i < 3; i++) { a[i] = rs_yer(orn, v[i]); f[i] = vec4(0.); } uint n = el.kare.n;
    if ((el.bayrak & 4u) != 0u) { rs_V = el.vb; rs_M = el.mb; rs_yukle(); for (int i = 0; i < 3; i++) f[i] = rs_yer(orn, v[i]) - el.kare.don[n - 1u] * a[i]; }
    vec2 W = el.kare.ekran * .5;
    // ters derinlik: yakın = büyük. Tek bakış açısında, öteki alt karelerde kameranın kayabileceği kadar genişletilmiş alanda önü kapalıysa hiçbirinde görünmez
    uint q = el.hz.alt_; mat4 D = el.kare.don[q]; float u = n > 1u ? float(q) / float(n - 1u) : 0.; vec4 p0 = D * a[0] + u * f[0], p1 = D * a[1] + u * f[1], p2 = D * a[2] + u * f[2]; vec4 zt = el.va.zt; float w0 = min(p0.w, min(p1.w, p2.w)), w1 = max(p0.w, max(p1.w, p2.w));
    if (w0 < 1e-3 || (el.bayrak & 8u) != 0u) kal = true; else { vec2 q0 = p0.xy / p0.w, q1 = p1.xy / p1.w, q2 = p2.xy / p2.w; float z = zt.x + zt.y / w0, zu = zt.x + zt.y / w1; vec2 en = (min(q0, min(q1, q2)) + 1.) * W, us = (max(q0, max(q1, q2)) + 1.) * W; float pay = 1.5; for (int i = 0; i < 3; i++) pay = max(pay, 1.5 + length(f[i].xy * W) / w0);
      vec2 m = rs_bak(en - pay, us + pay, W * 2.); float kay = el.hz.kay * max(m.y - zu, 0.); if (z >= m.x - 1e-7) kal = true; else if (kay > .25) { m = rs_bak(en - pay - kay, us + pay + kay, W * 2.); kal = z >= m.x - 1e-7; } }
    if (kal) { float yon = (el.bayrak & 2u) != 0u ? -1. : 1.; bool tek = (el.bayrak & 1u) != 0u; for (uint j = 0u; j < n; j++) { mat4 D = el.kare.don[j]; float u = n > 1u ? float(j) / float(n - 1u) : 0.; if (rs_deger(D * a[0] + u * f[0], D * a[1] + u * f[1], D * a[2] + u * f[2], W, el.kare.pay, yon, tek)) m |= 1u << j; } }
    el.maske.d[el.bas / 3u + t] = m; }
  uint yz = el.nG * 2u + (el.bas / 96u + t / 32u) * el.kare.n; for (uint j = 0u; j < el.kare.n; j++) { uint c = subgroupAdd(m >> j & 1u); if (subgroupElect()) el.gr.d[yz + j] = c; } }
