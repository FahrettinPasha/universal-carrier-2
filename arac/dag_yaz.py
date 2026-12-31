# dag.c çıktısı -> kopru/veri/dag.bin (yükseklik, eğim, merdiven yoluna uzaklık ve pay) + dag.json. python3 dag_yaz.py <ham> <N> <dx>
import sys, json, heapq, numpy as np
from scipy.ndimage import gaussian_filter, gaussian_filter1d, zoom
from scipy.spatial import cKDTree
ham, N, dx = sys.argv[1], int(sys.argv[2]), float(sys.argv[3]); h = np.fromfile(ham, np.float32).reshape(2, N, N)[0].astype(float)
h = h / h.max(); h = np.where(h > .5, .5 + (h - .5) * (1 - .10 * (h - .5)), h); h = gaussian_filter(h, .55); h = h / h.max() * 6153
c = np.unravel_index(h.argmax(), h.shape); sirt = np.clip((h - gaussian_filter(h, 7)) / 120, -1.5, 1.5); r = np.hypot(*np.meshgrid(np.arange(N) - c[1], np.arange(N) - c[0]))
# merdiven: sırttan, güneybatı eteğinden zirveye (en az masraflı yol). satır 0 = güney
D = np.full((N, N), np.inf); G = {}; Q = [(0., c[0], c[1])]; D[c] = 0
while Q:
    d, i, j = heapq.heappop(Q)
    if d > D[i, j]: continue
    for a, b in ((0,1),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1),(1,2),(2,1),(-1,2),(-2,1),(1,-2),(2,-1),(-1,-2),(-2,-1)):
        p, q = i + a, j + b
        if not (0 <= p < N and 0 <= q < N): continue
        l = np.hypot(a, b); e = (h[i, j] - h[p, q]) / (l * dx); m = l * (1 + 2.2 * (1.5 - sirt[p, q]) + (6 * max(0, -e + .05) * 6) + (3 * max(0, e - .9)))
        if d + m < D[p, q]: D[p, q] = d + m; G[p, q] = (i, j); heapq.heappush(Q, (d + m, p, q))
et = [(D[p, q], p, q) for p in range(N) for q in range(N) if h[p, q] > 900 and h[p, q] < 1000 and (p - c[0]) < -.55 * abs(q - c[1]) - 40 and r[p, q] > 120]; _, p, q = min(et); Y = [(p, q)]
while (p, q) != c: p, q = G[p, q]; Y.append((p, q))
Y = np.array(Y, float); t = np.r_[0, np.cumsum(np.hypot(*np.diff(Y, axis=0).T))]; u = np.linspace(0, t[-1], 700); Y = np.stack([np.interp(u, t, Y[:, k]) for k in (0, 1)], 1); Y = np.stack([gaussian_filter1d(Y[:, k], 5, mode='nearest') for k in (0, 1)], 1)
P, X = np.meshgrid(np.arange(N), np.arange(N), indexing='ij'); d, k = cKDTree(Y).query(np.stack([P.ravel(), X.ravel()], 1)); gy, gx = np.gradient(h, dx)
np.stack([h.ravel(), gx.ravel(), gy.ravel(), np.minimum(d * dx, 5000), k / 699], 1).astype(np.float32).tofile('kopru/veri/dag.bin'); H = lambda p, q: float(h[int(round(p)), int(round(q))])
json.dump({'N': N, 'dx': dx, 'zirve': [float((c[1] - (N - 1) / 2) * dx), float((c[0] - (N - 1) / 2) * dx)], 'yol': [[round((q - (N - 1) / 2) * dx, 1), round((p - (N - 1) / 2) * dx, 1), round(H(p, q), 1)] for p, q in Y[::7]]}, open('kopru/veri/dag.json', 'w')); print('yol', round(t[-1] * dx / 1000, 1), 'km, başı', H(*Y[0]), 'eğim', np.degrees(np.arctan(np.hypot(gx, gy)))[h > 1500].mean().round(1))
