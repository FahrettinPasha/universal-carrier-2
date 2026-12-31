#!/usr/bin/env python3
"""Çizimsiz hareket şeridi: ekran kartı doluyken bile duruşu ve tepkiyi gösterir.
kullanım: cubuk.py <plan> <çıktı.jpg> [--bas sn] [--son sn] [--adet 12] [--kol 4]   (kadrajdaki insanlar kapsül çizilir, kırmızı çizgi tüfek, sarı uç bakış)"""
import sys, os, json, subprocess
import numpy as np, cv2
a = sys.argv[1:]; sec = lambda k, v: type(v)(a[a.index('--' + k) + 1]) if '--' + k in a else v
r = subprocess.run(['nice', '-n', '19', os.path.expanduser('~/.cache/motor_rs/target_dev/release/motor_rs'), a[0], '--denetim', '--gercek', '--fps', '60'], capture_output=True, text=True, cwd=os.path.dirname(os.path.dirname(os.path.abspath(__file__))), env={**os.environ, 'DENE': 'cubuk', 'PROFIL': '_c' + a[0].replace(':', '_').replace('/', '_')})
s = [l for l in (r.stdout + r.stderr).splitlines() if 'CUBUK {' in l]
if not s: sys.exit((r.stdout + r.stderr)[-900:])
D = json.loads(s[0][s[0].index('{'):]); K = D['kare']; b, e, n, kol = sec('bas', 0.), sec('son', 99.), sec('adet', 12), sec('kol', 4); K = [k for k in K if b <= k[0] / 60 <= e]; K = [K[round(i)] for i in np.linspace(0, len(K) - 1, min(n, len(K)))]
KEM = [(1, 2, .17), (1, 3, .10), (1, 6, .10), (3, 4, .075), (4, 5, .06), (6, 7, .075), (7, 8, .06), (2, 9, .13), (2, 13, .13), (9, 10, .10), (10, 11, .075), (11, 12, .06), (13, 14, .10), (14, 15, .075), (15, 16, .06)]; H = []
for i, P in K:
    im = np.full((1080, 1920, 3), 236, np.uint8); cv2.putText(im, f'{i / 60:.2f}', (24, 74), 0, 2.2, (40, 40, 200), 4)
    for t, L in sorted(((t, L) for t, L in zip(D['tur'], P) if L), key=lambda q: abs(q[1][0][1] - q[1][11][1])):
        bo = max(8, np.hypot(*(np.subtract(L[1], L[2]))) / .52); re = (90, 74, 60) if t != 'dusman' else (60, 90, 120)
        for u, v, w in KEM: cv2.line(im, L[u], L[v], tuple(int(q * (1.35 if u in (13, 14, 15, 6, 7) else 1)) for q in re), max(1, int(w * bo)), cv2.LINE_AA)
        cv2.circle(im, (L[0][0], int(L[0][1] - .06 * bo)), max(2, int(.125 * bo)), re, -1, cv2.LINE_AA); cv2.line(im, (L[0][0], int(L[0][1] - .08 * bo)), L[17], (0, 200, 240), max(1, int(.03 * bo)), cv2.LINE_AA)
        if len(L) > 18: cv2.line(im, L[18], L[19], (30, 30, 210), max(1, int(.035 * bo)), cv2.LINE_AA)
    H.append(cv2.resize(im, (640, 360), interpolation=cv2.INTER_AREA))
while len(H) % kol: H.append(np.full((360, 640, 3), 255, np.uint8))
cv2.imwrite(a[1], np.vstack([np.hstack(H[i:i + kol]) for i in range(0, len(H), kol)]), [cv2.IMWRITE_JPEG_QUALITY, 90]); print(a[0], len(K), 'kare')
