// Hile haritası: yeşil gökyüzü (hazır resim), sarı ışık önbelleğinden okunan, kırmızı her alt karede gerçekten boyanan
layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1;
void main() { float z = texelFetch(rs_T2[rs_derin], ivec2(gl_FragCoord.xy), 0).r; if (rs_tur == 1u && z <= 0.) discard; o0 = vec4(rs_tur == 1u ? vec3(.95, .05, .03) : z <= 0. ? vec3(.04, .5, .1) : vec3(.8, .55, .02), .6); o1 = vec4(0.); }
