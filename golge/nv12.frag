// Film karesi ekran kartında NV12'ye çevrilir (BT.709, sınırlı aralık, üstten alta): eski motorun okuNV12 formülünün aynısı
layout(location = 0) in vec2 vU; layout(location = 0) out vec4 c;
layout(push_constant, scalar) uniform PC { uint t; int w, h; } pc;
vec3 al(int x, int y) { return texelFetch(rs_T2[pc.t], ivec2(clamp(x, 0, pc.w - 1), pc.h - 1 - clamp(y, 0, pc.h - 1)), 0).rgb; }
const vec3 K = vec3(.2126, .7152, .0722);
float Y(int x, int y) { return (16. + 219. * dot(al(x, y), K)) / 255.; }
vec2 UV(int x, int y) { vec3 q = .125 * (al(x - 1, y) + al(x + 1, y) + al(x - 1, y + 1) + al(x + 1, y + 1)) + .25 * (al(x, y) + al(x, y + 1)); float l = dot(q, K); return (128. + 224. * vec2((q.b - l) / 1.8556, (q.r - l) / 1.5748)) / 255.; }
void main() { ivec2 p = ivec2(gl_FragCoord.xy); int x = p.x * 4; if (p.y < pc.h) c = vec4(Y(x, p.y), Y(x + 1, p.y), Y(x + 2, p.y), Y(x + 3, p.y)); else { int y = (p.y - pc.h) * 2; c = vec4(UV(x, y), UV(x + 2, y)); } }
