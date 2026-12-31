layout(push_constant, scalar) uniform PC { uvec2 a[9]; uint doku; float esik; } pc;
layout(location = 0) in vec2 vU;
void main() { if (texture(rs_T2[pc.doku], vU).a < pc.esik) discard; }
