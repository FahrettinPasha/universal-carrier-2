// Güneş gölgesi: three.js'in 5 örnekli süzgeci aynen; harita iki parça: pişmiş (duran her şey) + canlı (oyuncu, araç)
float rs_ign(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
vec2 rs_vogel(int i, float phi) { float r = sqrt((float(i) + .5) / 5.), t = float(i) * 2.399963229728653 + phi; return vec2(cos(t), sin(t)) * r; }
float rs_suz(int no, vec3 q, float phi, float taban) {
  q.z += rs_V.gp.x; if (any(lessThan(q.xy, vec2(0.))) || any(greaterThan(q.xy, vec2(1.))) || q.z > 1.) return 1.;
  vec2 r = rs_V.gp.y / vec2(taban); float s = 0.; for (int i = 0; i < 5; i++) s += texture(rs_TG[no], vec3(q.xy + rs_vogel(i, phi) * r, q.z)); return s * .2; }
float rs_golge(vec4 wp, vec3 wn) {
  float d = wp.w, g = 1., phi = rs_ign(gl_FragCoord.xy) * 6.283185307179586;
  for (int i = 3; i >= 0; i--) { vec4 k = rs_V.gk[i]; if (d < k.x || d >= k.y) continue;
    vec4 p = vec4(wp.xyz + wn * k.w, 1.); float s = 1.;
    if (rs_V.sabit[i] >= 0) s = rs_suz(rs_V.sabit[i], (rs_V.gm[i] * p).xyz, phi, float(textureSize(rs_TG[rs_V.sabit[i]], 0).x));
    if (rs_V.canli[i] >= 0 && s > 0.) { vec3 q = (rs_V.gd[i] * p).xyz; /* oyuncuların haritadaki kutusu dışında örnek alınmaz */ if (all(greaterThan(q.xy, rs_V.ck[i].xy)) && all(lessThan(q.xy, rs_V.ck[i].zw))) s = min(s, rs_suz(rs_V.canli[i], q, phi, float(textureSize(rs_TG[rs_V.canli[i]], 0).x))); }
    g = mix(s, g, smoothstep(k.z, k.y, d)); }
  return mix(1., g, rs_V.gp.z); }

// güneş hesabının çevresindeki işaretler: düz sürümde boş, ışık önbelleği yazarken güneş payını gölgesiz ayırır
#ifndef RS_GUNES_BAS
#define RS_GUNES_BAS
#define RS_GUNES_ORTA
#define RS_GUNES_SON
#endif
