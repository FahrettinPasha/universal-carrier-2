// Alt kareler ayrı katmanlarda durur, tek geçişte toplanır: tam hassas hedefe 12 kez karıştırmaktan çok daha ucuz, sonuç aynı
layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;
layout(push_constant, scalar) uniform PC { uint t, n; float w; } pc;
void main() { ivec2 p = ivec2(gl_FragCoord.xy); vec4 s = vec4(0.); for (uint i = 0u; i < pc.n; i++) { vec3 c = max(texelFetch(rs_T2[pc.t + i], p, 0).rgb, 0.); if (any(isnan(c)) || any(isinf(c))) c = vec3(0.); float l = max(c.r, max(c.g, c.b)); c *= 1. / (1. + max(0., l - 6.) * .15); s += vec4(c * pc.w, pc.w); } o = s; }
