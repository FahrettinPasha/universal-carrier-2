// Küçük çizilmiş alt kareler tam boya toplanır: her alt karenin kaydırması bilinir, örnekler gerçek yerlerine göre ağırlıklanır
layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;
layout(push_constant, scalar) uniform PC { uint t, n; float w; uint bas; vec2 oran; float sig; } pc;
float hal(uint i, uint b) { float f = 1., r = 0.; while (i > 0u) { f /= float(b); r += f * float(i % b); i /= b; } return r; }
vec3 al(uint t, ivec2 q, ivec2 E) { vec3 c = max(texelFetch(rs_T2[t], clamp(q, ivec2(0), E - 1), 0).rgb, 0.); if (any(isnan(c)) || any(isinf(c))) c = vec3(0.); float l = max(c.r, max(c.g, c.b)); return c / (1. + max(0., l - 6.) * .15); }
void main() { vec4 s = vec4(0.); vec3 u1 = vec3(0.); float m1 = 0., m2 = 0.; for (uint i = 0u; i < pc.n; i++) { uint k = (pc.bas + i) % 32u + 1u; ivec2 E = textureSize(rs_T2[pc.t + i], 0); vec2 u = gl_FragCoord.xy * pc.oran - .5 - (vec2(hal(k, 2u), hal(k, 3u)) - .5), b = floor(u); vec4 kt = vec4(0.);
  for (int j = 0; j < 4; j++) { vec2 q = b + vec2(j & 1, j >> 1), d = (q - u) / pc.oran; vec3 c = al(pc.t + i, ivec2(q), E); float a = exp(-dot(d, d) * pc.sig) + 1e-5; kt += vec4(c, 1.) * a; }
  s += kt; vec3 L = kt.rgb / kt.a; float l = sqrt(dot(L, vec3(.2126, .7152, .0722))); u1 += L; m1 += l; m2 += l * l; }
  // iki toplama: yakın örneğe çok pay veren keskin, her alt kareye eşit pay veren düzgün. Hızlı ince cisimde (pervane, tekerlek, namlu) keskin olan noktalı iz bırakır; alt kareler birbirini tutmuyorsa düzgün olan seçilir
  float n = float(pc.n); m1 /= n; float sp = sqrt(max(m2 / n - m1 * m1, 0.)) / max(m1, .02); vec3 r = mix(s.rgb / max(s.a, 1e-6), u1 / n, smoothstep(.06, .20, sp)); o = vec4(r, 1.) * pc.w * n; }
