// Pikselin bir önceki karedeki yeri (ekran payı). Yazılmayan piksel 9 kalır: orada yalnız kamera hareketi kullanılır
layout(push_constant, scalar) uniform PC { uvec2 a[10]; uint doku; float esik; } pc;
layout(location = 0) in vec2 vU; layout(location = 1) in vec4 vA; layout(location = 2) in vec4 vB; layout(location = 0) out vec2 o;
void main() { if (pc.esik > 0. && texture(rs_T2[pc.doku], vU).a < pc.esik) discard; o = vA.w <= 0. || vB.w <= 0. ? vec2(9.) : (vB.xy / vB.w - vA.xy / vA.w) * .5; }
