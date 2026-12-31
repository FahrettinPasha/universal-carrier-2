#version 460
#extension GL_EXT_buffer_reference : require
#extension GL_EXT_buffer_reference2 : require
#extension GL_EXT_buffer_reference_uvec2 : require
#extension GL_EXT_scalar_block_layout : require
#extension GL_EXT_nonuniform_qualifier : require
// Ortak düzen: Rust tarafındaki yapılarla aynı sıra (src/duzen.rs)
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsF { float d[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsU { uint d[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsKemik { mat3x4 m[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer Rs_vec4 { vec4 v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer Rs_vec3 { vec3 v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer Rs_vec2 { vec2 v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer Rs_float { float v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer Rs_mat4 { mat4 v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 8) readonly buffer RsNesne { mat4 m; RsKemik kemik; uint golgeAl, ek; mat3 n; mat4 bag, bagT; uvec2 oz[16]; };
struct RsNokta { vec3 p, r; float uz, az; };
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer RsBakis { mat4 gor, izd, dunya; vec3 kam; vec3 gunG; vec3 gunR; vec3 gunD; mat4 gm[4]; mat4 gd[4]; vec4 gk[4]; ivec4 sabit, canli; vec4 gp; RsNokta nokta[8]; vec4 ekran; vec4 ck[4]; vec4 zt; mat4 onbG; uvec2 onb; uvec2 onbB; uvec2 isin; ivec2 isE; mat4 isG, isO; };
layout(push_constant, scalar) uniform RsPC { RsBakis rs_V; RsNesne rs_O; RsF rs_M; RsU rs_I; };
layout(set = 0, binding = 0) uniform sampler2D rs_T2[];
layout(set = 0, binding = 1) uniform sampler2DArray rs_T2A[];
layout(set = 0, binding = 2) uniform sampler3D rs_T3[];
layout(set = 0, binding = 3) uniform samplerCube rs_TC[];
layout(set = 0, binding = 4) uniform sampler2DShadow rs_TG[];
uvec2 rs_mAdres(uint o) { uvec2 a = uvec2(rs_M); uint c; a.x = uaddCarry(a.x, o, c); a.y += c; return a; }
#define rs_ornekNo() (uvec2(rs_I) == uvec2(0) ? uint(gl_InstanceIndex) : rs_I.d[gl_InstanceIndex])
