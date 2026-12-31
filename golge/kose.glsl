// Işın ağacı için köşe yeri: çizimdeki köşe hesabının aynısı, bakış ve izdüşüm birim matris olduğundan çıkan değer dünya konumudur.
layout(local_size_x = 64) in;
layout(buffer_reference, scalar, buffer_reference_align = 4) writeonly buffer RsYerYaz { vec3 d[]; };
layout(push_constant, scalar) uniform RsKo { RsBakis v; RsNesne o; RsF m; RsYerYaz cik; uint n; } ko;
void main() { uint i = (gl_WorkGroupID.y * 65535u + gl_WorkGroupID.x) * 64u + gl_LocalInvocationIndex; if (i >= ko.n) return; rs_V = ko.v; rs_O = ko.o; rs_M = ko.m; rs_yukle(); vec4 p = rs_yer(0u, i); ko.cik.d[i] = p.xyz / p.w; }
