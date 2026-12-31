"""Siyah zeminli yaprak fotoğrafından saydam doku: python -I cali_doku.py <renk.jpg> <çıkış.png>. Renk ortalaması .5'e çekilir, asıl rengi motorda çalının kendi rengi verir."""
import cv2, numpy as np, sys
a = cv2.imread(sys.argv[1]).astype(np.float32) / 255; n = a.shape[0]; lin = a ** 2.2; kb = int(n * .635); en = a.max(2); al = np.clip((cv2.GaussianBlur(en, (0, 0), .6) - .10) / .12, 0, 1); al[:, kb:] = 1; sol = al.copy(); sol[:, kb:] = 0
yp = np.zeros_like(sol); yp[:int(n * .40)] = sol[:int(n * .40)]; o = lin.copy()
for m, he in ((yp > .9, .5), ((sol - yp) > .9, .42)): o[(sol > 0) & ((np.arange(n)[:, None] < n * .40) == (he == .5))] *= he / lin[m].mean(0)
o[:, kb:] *= .42 / lin[:, kb:].mean((0, 1)); m = (al > .6).astype(np.float32); f, w = o * m[..., None], m.copy(); d, dw = f.copy(), w.copy()  # yaprak rengi dışarı taşırılır, küçülünce kenar kararmasın
for s in (1.5, 4, 12, 40): q, qw = cv2.GaussianBlur(f, (0, 0), s), cv2.GaussianBlur(w, (0, 0), s); bos = dw < .5; d[bos] = (q / np.maximum(qw, 1e-6)[..., None])[bos]; dw[bos & (qw > 1e-3)] = 1
cv2.imwrite(sys.argv[2], np.dstack([np.clip(d, 0, 1) ** (1 / 2.2), al]) * 255)
