layout(location = 0) in vec2 vU; layout(location = 0) out vec4 o;
layout(push_constant, scalar) uniform PC { uint t; float w; } pc;
void main() { vec3 c = texelFetch(rs_T2[pc.t], ivec2(gl_FragCoord.xy), 0).rgb; o = vec4(c * pc.w, pc.w); }
