# ham koşu kayıtları -> kopru/kosu_veri.js. Hızlı koşu ile hafif koşu aynı evrede karıştırılır (tam teçhizatlı asker hızı), 60 kare/sn döngüye örneklenir.
# python3 -P arac/rb_dongu.py <ham klasörü> <çıktı.js>
import json, sys, numpy as np
ham, cik = sys.argv[1:3]
def oku(ad):
    J = json.load(open(f'{ham}/{ad}.ham.json')); n = J['n']; K = {}
    for b, q in J['K'].items():
        q = np.array(q)
        for i in range(1, len(q)):
            if q[i] @ q[i - 1] < 0: q[i] = -q[i]
        K[b] = q
    P = {b: np.array([p[b] for p in J['P']]) for b in J['P'][0]}; v = -(P['Hips'][-1, 2] - P['Hips'][0, 2]) / (n / 30)
    return J, n, K, P, v
def orn(a, n, N, dq=None):  # döngüsel Catmull-Rom; dq: döngü başına toplam ilerleme
    y = np.arange(N) / N * n; i = np.floor(y).astype(int); f = (y - i)[:, None]
    def g(j):
        d = np.floor_divide(j, n); r = a[j % n]
        return r + d[:, None] * dq if dq is not None else r
    p0, p1, p2, p3 = g(i - 1), g(i), g(i + 1), g(i + 2); return .5 * (2 * p1 + (p2 - p0) * f + (2 * p0 - 5 * p1 + 4 * p2 - p3) * f ** 2 + (3 * p1 - p0 - 3 * p2 + p3) * f ** 3)
def kapat(q, n):  # döngü eki: son kare ile ilk kare arasındaki küçük fark bütün döngüye yayılır
    e = q[n] * (1 if q[n] @ q[0] > 0 else -1) - q[0]; return np.array([q[i] - e * (i / n) for i in range(n)])
def isaret(q):
    q = q.copy()
    if q[:, 3].sum() < 0: q = -q
    return q
def karis(A, B, w):
    (JA, na, KA, PA, va), (JB, nb, KB, PB, vb) = A, B; T = (1 - w) * na / 30 + w * nb / 30; N = round(T * 60); K = {}
    for b in KA:
        x, y = isaret(orn(kapat(KA[b], na), na, N)), isaret(orn(kapat(KB[b], nb), nb, N)); s = np.sign((x * y).sum(1))[:, None]; q = x * (1 - w) + y * s * w; K[b] = q / np.linalg.norm(q, axis=1)[:, None]
    def poz(P, n): 
        d = P['Hips'][n] - P['Hips'][0]; d = np.array([0, 0, d[2]]); return {b: orn(P[b][:n], n, N, d) for b in P}
    X, Y = poz(PA, na), poz(PB, nb); P = {b: X[b] * (1 - w) + Y[b] * w for b in X}; D = (PA['Hips'][na, 2] - PA['Hips'][0, 2]) * (1 - w) + (PB['Hips'][nb, 2] - PB['Hips'][0, 2]) * w
    hip = (P['LeftUpLeg'] + P['RightUpLeg']) / 2; z = -hip[:, 2]; il = np.diff(np.append(z, z[0] - D)); yan = hip[:, 0] - hip[:, 0].mean(); kal = hip[:, 1]; bas = {}
    for S in ('Left', 'Right'):
        t = P[S + 'ToeBase']; h = t[:, 1] - t[:, 1].min(); zz = -t[:, 2]; hz = np.diff(np.append(zz, zz[0] - D)) * 60; v = -D / (N / 60); on = [(hz[i] < .30 * v and h[i] < .045) for i in range(N)]
        i0 = next(i for i in range(N) if not on[i]); L = []; a = None
        for j in range(i0, i0 + N + 1):
            if on[j % N] and a is None: a = j
            if not on[j % N] and a is not None: L.append([a, j]); a = None
        L = [q for q in L if q[1] - q[0] >= 4]; bas[S] = L
    print(f'karışım {w:.2f}: {N} kare, {N/60:.2f} sn, {-D/(N/60):.2f} m/sn, basış {bas}, havada {100*(1-sum(q[1]-q[0] for S in bas for q in bas[S])/N):.0f}%')
    r = lambda a, k=4: [round(float(x), k) for x in np.ravel(a)]; return {'n': N, 'k': {b: r(q, 5) for b, q in K.items()}, 'ileri': r(il, 5), 'yan': r(yan, 5), 'kalca': r(kal, 5), 'bas': bas}
F1, F2, N1, N0 = (oku(a) for a in ('m_run_fast_01', 'm_run_fast_02', 'm_run_neutral_01', 'm_run_neutral')); J = N1[0]
def paket(L): return {'kaynak': 'Microsoft Rocketbox m_run_*, MIT', 'fps': 60, 'bacak': round(J['bacak'], 4), 'yon': {k: [round(x, 4) for x in v] for k, v in J['yon'].items() if not k.endswith('Foot')}, 'ayak': [round(x, 4) for x in J['ayak']], 'dongu': L}
veri = {'kosu': paket([karis(N1, F1, w) for w in (.45, .30, .58)]), 'kosu2': paket([karis(N1, F1, w) for w in (.36, .52, .24)])}
open(cik, 'w').write('// arac/rb_dongu.py üretir. Koşu kaydı: Microsoft Rocketbox (MIT), hızlı ve hafif koşunun karışımı\nexport const KOSU = ' + json.dumps(veri, separators=(',', ':')) + ';\n')
