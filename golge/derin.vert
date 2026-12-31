// Gölge haritası: three.js'in derinlik malzemesiyle aynı köşe hesabı (iskelet, örnek)
layout(push_constant, scalar) uniform PC { Rs_mat4 vp; RsNesne O; RsF poz, uv, si, sw; RsU liste; RsF om; RsF uvM; uint doku; float esik; } pc;
layout(location = 0) out vec2 vU;
void main() { uint v = uint(gl_VertexIndex); vec4 p = vec4(pc.poz.d[v * 3], pc.poz.d[v * 3 + 1], pc.poz.d[v * 3 + 2], 1.);
  if (uvec2(pc.si) != uvec2(0)) { p = pc.O.bag * p; vec4 q = vec4(0.); for (int i = 0; i < 4; i++) { float w = pc.sw.d[v * 4 + i]; if (w != 0.) q += w * vec4(p * pc.O.kemik.m[int(pc.si.d[v * 4 + i])], 1.); } p = pc.O.bagT * q; p.w = 1.; }
  if (uvec2(pc.om) != uvec2(0)) { uint i = uvec2(pc.liste) != uvec2(0) ? pc.liste.d[gl_InstanceIndex] : gl_InstanceIndex; p = Rs_mat4(uvec2(pc.om)).v[i] * p; }
  gl_Position = pc.vp.v[0] * (pc.O.m * p); vU = vec2(0.); if (uvec2(pc.uv) != uvec2(0)) { vec3 u = vec3(pc.uv.d[v * 2], pc.uv.d[v * 2 + 1], 1.); vU = u.xy; if (uvec2(pc.uvM) != uvec2(0)) { RsF m = pc.uvM; vU = vec2(m.d[0] * u.x + m.d[3] * u.y + m.d[6], m.d[1] * u.x + m.d[4] * u.y + m.d[7]); } } }
