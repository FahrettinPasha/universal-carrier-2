// sınav çıkışı: birikmiş ortalama, son işlem yok
layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;
layout(push_constant, scalar) uniform PC { uint t; float w; } pc;
void main() { vec4 a = texelFetch(rs_T2[pc.t], ivec2(gl_FragCoord.xy), 0); if (any(isnan(a))) { o = vec4(1., 0., 1., 1.); return; } if (any(isinf(a))) { o = vec4(0., 1., 1., 1.); return; } o = vec4(clamp(a.rgb / max(a.a, 1e-4), 0., 1.), 1.); }
