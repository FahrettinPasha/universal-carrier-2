// Hareket geçişi: oyuncunun her köşesi bu karenin ve bir önceki karenin duruşuyla iki kez yerleştirilir (iskelet dâhil).
layout(push_constant, scalar) uniform PC { RsBakis V; Rs_mat4 G; RsNesne O, E; RsF poz, uv, si, sw, om, uvM; uint doku; float esik; } pc;
layout(location = 0) out vec2 vU; layout(location = 1) out vec4 vA; layout(location = 2) out vec4 vB;
vec4 yer(RsNesne O, uint v, vec4 p) { if (uvec2(pc.si) != uvec2(0)) { p = O.bag * p; vec4 q = vec4(0.); for (int i = 0; i < 4; i++) { float w = pc.sw.d[v * 4 + i]; if (w != 0.) q += w * vec4(p * O.kemik.m[int(pc.si.d[v * 4 + i])], 1.); } p = O.bagT * q; p.w = 1.; }
  if (uvec2(pc.om) != uvec2(0)) p = Rs_mat4(uvec2(pc.om)).v[gl_InstanceIndex] * p; return O.m * p; }
void main() { uint v = uint(gl_VertexIndex); vec4 p = vec4(pc.poz.d[v * 3], pc.poz.d[v * 3 + 1], pc.poz.d[v * 3 + 2], 1.), a = yer(pc.O, v, p), b = yer(pc.E, v, p);
  gl_Position = pc.V.izd * (pc.V.gor * a); gl_Position.z = pc.V.zt.x * gl_Position.w + pc.V.zt.y; vA = pc.G.v[0] * a; vB = pc.G.v[1] * b;
  vU = vec2(0.); if (uvec2(pc.uv) != uvec2(0)) { vec3 u = vec3(pc.uv.d[v * 2], pc.uv.d[v * 2 + 1], 1.); vU = u.xy; if (uvec2(pc.uvM) != uvec2(0)) { RsF m = pc.uvM; vU = vec2(m.d[0] * u.x + m.d[3] * u.y + m.d[6], m.d[1] * u.x + m.d[4] * u.y + m.d[7]); } } }
