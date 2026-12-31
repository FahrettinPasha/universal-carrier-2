// Hacimli ışık: sisin güneşten gelen payı yalnız güneş gören havada kalır; dağın, kayanın, askerin gölgesindeki hava kararır, aradan huzme çıkar.
// Her yer güneşliyse sonuç eski sisle birebir aynıdır. Gölge haritaları zaten pişmiş olduğundan ışın başına birkaç okuma yeter; adımlar 12 alt kareye dağıtılır.
float rs_havaGun(RsBakis V, vec3 p, float z) { for (int i = 0; i < 4; i++) { vec4 k = V.gk[i]; if (z < k.x || z >= k.y) continue; float s = 1.;
    if (V.sabit[i] >= 0) { vec3 q = (V.gm[i] * vec4(p, 1.)).xyz; if (all(greaterThan(q, vec3(0.))) && all(lessThan(q, vec3(1.)))) s = texture(rs_TG[V.sabit[i]], q); }
    if (V.canli[i] >= 0 && s > 0.) { vec3 q = (V.gd[i] * vec4(p, 1.)).xyz; if (all(greaterThan(q.xy, V.ck[i].xy)) && all(lessThan(q.xy, V.ck[i].zw)) && q.z < 1.) s = min(s, texture(rs_TG[V.canli[i]], q)); }
    return s; } return 1.; }
// eksik güneş: gölgede kalan havanın ışığa katamadığı pay (renk kanalı başına), t = 0..d boyunca; .w: güneşli havanın ağırlığı (fazladan toz ışığı için)
vec4 rs_huzme(RsBakis V, vec3 kam, vec3 R, float d, float zOran, vec4 sis, float xi) { const int N = 6; vec3 e = vec3(0.); float gu = 0.; float D = min(d, 4200.), od = 0., t0 = 0.;
  for (int j = 0; j < N; j++) { float a = (float(j) + 1.) / float(N), t1 = D * a * a, t = mix(t0, t1, xi), dt = t1 - t0; vec3 p = kam + R * t; float yog = sis.x + sis.y * exp(-max(p.y + sis.w, 0.) * .006); vec3 T = exp(-(od + yog * (t - t0)) * vec3(.82, 1., 1.24)); float s = rs_havaGun(V, p, t * zOran); vec3 w = T * yog * vec3(.82, 1., 1.24) * dt; e += w * (1. - s); gu += w.y * s; od += yog * dt; t0 = t1; }
  return vec4(e, gu); }
