// Yüzey boyanırken: yarım boy ışık haritasından derinliğe duyarlı okuma. Alt kare kaymışsa dünya konumuyla geri bulunur.
float rs_altG(vec3 p) { return 1.; } // sahte temas gölgesi: gerçeği ışınla geliyor
vec4 rs_isBak = vec4(0., 0., 0., 1.);
void rs_isinUygula(vec3 vp, vec3 dif, inout vec3 id, inout vec3 is) {
  if (rs_V.isin == uvec2(0)) return; vec4 q = rs_V.isG * (rs_V.dunya * vec4(-vp, 1.)); if (q.w <= 0.) return;
  RsIsik K = RsIsik(rs_V.isin); ivec2 E = rs_V.isE; vec2 u = (q.xy / q.w * .5 + .5) * vec2(E) - .5, f = fract(u); ivec2 b = ivec2(floor(u)); vec4 t = vec4(0.), en = vec4(0., 0., 0., 1.); float tw = 0., ef = 1e30, tol = q.w * .006 + .01 + fwidth(q.w) * 1.5;
  for (int i = 0; i < 4; i++) { ivec2 o = ivec2(i & 1, i >> 1), c = clamp(b + o, ivec2(0), E - 1); RsIsP p = K.d[c.y * E.x + c.x]; if (p.z <= 0.) continue; vec4 v = rs_isAc(p); float d = abs(p.z - q.w); if (d < ef) { ef = d; en = v; } float w = (o.x == 1 ? f.x : 1. - f.x) * (o.y == 1 ? f.y : 1. - f.y) * exp(-d / tol); t += v * w; tw += w; }
  t = tw > .02 ? t / tw : en; rs_isBak = t; /* ışın bir kez sekiyor; gölgedeki ikinci ve sonraki sekmeler yüzey renginden tahmin edilir (yoksa gölge simsiyah) */ vec3 cs = 1. / (1. - clamp(dif, 0., .85) * (1. - clamp(t.a, 0., 1.))); id = (id * t.a * 1.22 + t.rgb * dif * 1.15) * cs; is *= clamp(t.a * 1.15, .06, 1.25); }
