# kipir40.py <klip klasörü> [plan...]: sürekli kıpırtı (kareden kareye gidip gelen gölge, ışık) tarar. tara40 tek sıçramayı bulur, her karede olanı bulmaz.
# Ölçü: 32x18 bölgede ortalama parlaklığın ikinci farkı, 24 karelik pencerede alt ÇEYREK (karelerin dörtte üçünde süren: patlama, kesme, tüfek alevi etkilemez; pervane kanadı çıkar, o doğaldır), en kötü bölge ve pencere.
import sys, os, glob, cv2, numpy as np
from concurrent.futures import ThreadPoolExecutor
def bak(p):
    c = cv2.VideoCapture(p); L = []
    while True:
        ok, f = c.read()
        if not ok: break
        L.append(cv2.resize(cv2.cvtColor(f, cv2.COLOR_BGR2GRAY).astype(np.float32), (32, 18), interpolation=cv2.INTER_AREA))
    A = np.array(L); d = np.abs(A[:-2] - 2 * A[1:-1] + A[2:]); e = (0, 0, 0, 0)
    for i in range(0, max(1, len(d) - 23), 12):
        m = np.percentile(d[i:i + 24], 25, 0); k = np.unravel_index(m.argmax(), m.shape)
        if m[k] > e[0]: e = (float(m[k]), i, int(k[1]), int(k[0]))
    return os.path.basename(p)[:-4], e
k = sys.argv[1]; P = sorted(glob.glob(k + '/*.mp4')); P = [p for p in P if len(sys.argv) < 3 or os.path.basename(p)[:-4] in sys.argv[2:]]
with ThreadPoolExecutor(3) as h: R = sorted(h.map(bak, P), key=lambda r: -r[1][0])
for ad, (v, i, x, y) in R: print(f"{ad:22s} {v:5.2f}  kare {i}-{i + 24}  bölge x{x}/32 y{y}/18" + ("  <-- KIPIRTI" if v > 1.5 else ""))
