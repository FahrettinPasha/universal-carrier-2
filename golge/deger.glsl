// Üçgen bu alt karede en az bir piksel merkezine değebilir mi? (pay: ekran kartının yuvarlamasına karşı)
bool rs_deger(vec4 p0, vec4 p1, vec4 p2, vec2 W, float e, float yon, bool tek) {
  if (min(p0.w, min(p1.w, p2.w)) < 1e-3) return max(p0.w, max(p1.w, p2.w)) > 0.;
  vec2 q0 = (p0.xy / p0.w + 1.) * W, q1 = (p1.xy / p1.w + 1.) * W, q2 = (p2.xy / p2.w + 1.) * W; vec2 A = q1 - q0, B = q2 - q0; float al = (A.x * B.y - A.y * B.x) * yon; if (tek && al < -e * max(max(abs(A.x), abs(A.y)), max(abs(B.x), abs(B.y)))) return false;
  vec2 c0 = ceil(max(min(q0, min(q1, q2)) - e, vec2(0.)) - .5), c1 = floor(min(max(q0, max(q1, q2)) + e, W * 2.) - .5); if (any(lessThan(c1, c0))) return false; if (c0 != c1) return true;
  /* tek piksel adayı: merkez üçgenin içinde mi (pay ile) */ vec2 m = c0 + .5; vec2 e0 = q1 - q0, e1 = q2 - q1, e2 = q0 - q2; float s = al * yon < 0. ? -1. : 1.; vec3 w = s * vec3(e0.x * (m.y - q0.y) - e0.y * (m.x - q0.x), e1.x * (m.y - q1.y) - e1.y * (m.x - q1.x), e2.x * (m.y - q2.y) - e2.y * (m.x - q2.x)); vec3 b = -e * 1.5 * vec3(length(e0), length(e1), length(e2)) - 1e-6; return !any(lessThan(w, b)); }
