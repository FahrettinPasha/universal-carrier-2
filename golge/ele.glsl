// Üçgen eleme: film karesi başına bir kez çalışır. Hiçbir alt karede piksel merkezine değmeyen ya da hep arkası dönük üçgen listeden düşer.
layout(local_size_x = 32) in;
struct RsAralik { uint bas, n; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsKume { RsAralik d[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) writeonly buffer RsYaz { uint d[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsKare { uint n; vec2 ekran; float pay; mat4 don[]; };
layout(push_constant, scalar) uniform RsEl { RsBakis va, vb; RsNesne o; RsF ma, mb; RsU liste; RsKume kume; RsU ix; RsYaz gr; RsKare kare; uint toplam, boy, nv, bas; uint cikBas, bayrak; } el;
uint rs_kaynak(uint k) { return uvec2(el.ix) != uvec2(0) ? el.ix.d[k] : k; }
void main() {
  uint g = gl_WorkGroupID.y * 65535u + gl_WorkGroupID.x, t = g * 32u + gl_LocalInvocationIndex; bool kal = false; uvec3 k = uvec3(0); uint par = 0, ek = 0;
  if (t < el.toplam) {
    par = t / el.boy; uint ic_ = t % el.boy; uint ilk; bool var = true; uint orn = 0;
    if (el.nv != 0u) { ilk = el.kume.d[0].bas + ic_ * 3u; ek = par * el.nv; orn = el.liste.d[par]; } else { RsAralik a = el.kume.d[par]; ilk = a.bas + ic_ * 3u; var = ic_ * 3u + 2u < a.n; }
    if (var) { k = uvec3(rs_kaynak(ilk), rs_kaynak(ilk + 1u), rs_kaynak(ilk + 2u)); if (k.x != k.y && k.y != k.z && k.x != k.z) {
      vec4 a[3], f[3]; rs_O = el.o; rs_V = el.va; rs_M = el.ma; rs_yukle(); for (int i = 0; i < 3; i++) a[i] = rs_yer(orn, k[i]);
      uint n = el.kare.n; bool iki = (el.bayrak & 4u) != 0u; for (int i = 0; i < 3; i++) f[i] = vec4(0.);
      if (iki) { rs_V = el.vb; rs_M = el.mb; rs_yukle(); for (int i = 0; i < 3; i++) f[i] = rs_yer(orn, k[i]) - el.kare.don[n - 1u] * a[i]; }
      vec2 W = el.kare.ekran * .5; float e = el.kare.pay; float yon = (el.bayrak & 2u) != 0u ? -1. : 1.; bool tek = (el.bayrak & 1u) != 0u;
      for (uint j = 0u; j < n && !kal; j++) { mat4 D = el.kare.don[j]; float u = n > 1u ? float(j) / float(n - 1u) : 0.; vec4 p0 = D * a[0] + u * f[0], p1 = D * a[1] + u * f[1], p2 = D * a[2] + u * f[2];
        kal = rs_deger(p0, p1, p2, W, e, yon, tek); } } } }
  uint m = subgroupOr(kal ? 1u << gl_LocalInvocationIndex : 0u); if (subgroupElect()) el.gr.d[el.cikBas / 96u + g] = m; }
