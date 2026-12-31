// Mercek boşluğu: odak dışı bulanıklık az sayıda mercek örneğinden birikir, iki örnek arası boş kalır ve noktalanır.
// Her piksel kendi bulanıklık yarıçapının örnek aralığı kadarını komşusundan doldurur; nettekiler dokunulmadan kalır.
layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;
layout(push_constant, scalar) uniform PC { RsBakis V; uint sim, der; float r0, odak, ara; } pc;
#define V pc.V
float uz(vec2 u) { ivec2 D = textureSize(rs_T2[pc.der], 0); float z = texelFetch(rs_T2[pc.der], clamp(ivec2(u * vec2(D)), ivec2(0), D - 1), 0).r; return z <= 0. ? 6e4 : V.zt.y / (z - V.zt.x); }
float coc(float w) { return pc.r0 * abs(1. / w - 1. / pc.odak); }
void main() { vec2 T = 1. / vec2(textureSize(rs_T2[pc.sim], 0)); vec4 c0 = textureLod(rs_T2[pc.sim], vU, 0.); float w0 = uz(vU), R = coc(w0);
  for (int i = 0; i < 12; i++) { float a = float(i) * 2.39996, d = 4. + 14. * float(i) / 11.; float w = uz(vU + vec2(cos(a), sin(a)) * d * T); if (w < w0) { float q = coc(w); if (q > d) R = max(R, q); } }
  float r = min(R * pc.ara, 18.); if (r < .6) { o = c0; return; } vec3 t = c0.rgb; float n = 1.;
  for (int i = 0; i < 40; i++) { float a = float(i) * 2.39996, d = sqrt((float(i) + .5) / 40.) * r; vec2 u = vU + vec2(cos(a), sin(a)) * d * T; float g = clamp(coc(uz(u)) - d + 1., 0., 1.); t += mix(c0.rgb, textureLod(rs_T2[pc.sim], u, 0.).rgb, g); n += 1.; }
  o = vec4(t / n, c0.a); }
