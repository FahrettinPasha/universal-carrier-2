# Uzun saçlı lisanslı başın (Rocketbox, MIT) dokusunu asker tıraşına indirir: kulak üstünden enseye saç, tene doğru söner; ense dokusu kendi boynundan alınır.
# python -I tiras.py <baş rengi.tga> <baş normali.tga> <çıkış ön adı> [kulak üstü 0..1] [kulak altı 0..1]
import sys, numpy as np, cv2
from PIL import Image
oku = lambda p: np.asarray(Image.open(p).convert('RGB'))[..., ::-1]
R, N, C = sys.argv[1:4]; y0, y1 = (float(sys.argv[4]) if len(sys.argv) > 4 else .30), (float(sys.argv[5]) if len(sys.argv) > 5 else .40)
im = oku(R).astype(np.float32); nr = oku(N).astype(np.float32); H, W = im.shape[:2]; L = cv2.GaussianBlur(im, (0, 0), 6).mean(2); rng = np.random.default_rng(3)
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32); dis = np.abs(xx / W - .5)  # yüzün ortasından uzaklık
ten = im.copy(); tn = nr.copy(); orta = np.median(im[int(.36 * H):int(.42 * H), int(.44 * W):int(.56 * W)].reshape(-1, 3), 0).mean()
for x in range(W):
    d = abs(x / W - .5)
    if d < .20: continue
    k = L[:int(.56 * H), x]; ko = np.where((k < orta * .58) & (k > 9))[0]; ko = ko[ko < .54 * H]
    if len(ko) == 0: continue
    b = min(int(ko[-1]) + 58, int(.60 * H)); P = 70
    if im[min(b + P, H - 1), x].mean() < 12: b0 = b; P = max(8, next((i for i in range(P) if im[min(b0 + i, H - 1), x].mean() < 12), P) - 6)
    r = np.arange(b)[::-1]; m = np.abs((r % (2 * P)) - P); ten[:b, x] = im[np.minimum(b + P - m, H - 1), x]; tn[:b, x] = nr[np.minimum(b + P - m, H - 1), x]
yum = cv2.GaussianBlur(ten, (0, 0), 5); ten = yum + (ten - cv2.GaussianBlur(ten, (0, 0), 2)) * .8
g = rng.normal(0, 1, (H, W)).astype(np.float32); kil = cv2.GaussianBlur(g, (0, 0), 1.1); kil = np.clip(kil / kil.std() * .5 + .5, 0, 1)[..., None]
f = np.clip((yy / H - y0) / (y1 - y0), 0, 1); f = f * f * (3 - 2 * f); yan = np.clip((dis - .205) / .03, 0, 1); sac = np.clip((orta * .62 - L) / (orta * .15), 0, 1); sac = cv2.GaussianBlur(cv2.dilate(sac, np.ones((25, 25))), (0, 0), 8)
w = (yan * sac)[..., None]; f = f[..., None]; koyu = np.median(im[(L < orta * .4) & (L > 12) & (yy < .3 * H)].reshape(-1, 3), 0)
kisa = koyu * (.75 + .45 * kil); golge = ten * (1 - .42 * (1 - f)) * (1 - .35 * (1 - f * .85) * kil); yeni = kisa * (1 - f) + golge * f
son = im * (1 - w) + yeni * w; duz = np.array([255, 128, 128], np.float32); yn = (nr * .35 + duz * .65) * (1 - f) + (tn * .5 + duz * .5) * f; sn = nr * (1 - w) + yn * w
# ten tonu: yanak ortası hedefe (doğrusal R G B) getirilir, göz ve ağız içi parçası (sol alt) aynı kalır
HED = [float(v) for v in sys.argv[6].split(',')] if len(sys.argv) > 6 else None
if HED:
    lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4); geri = lambda v: np.where(v <= .0031308, v * 12.92, 1.055 * np.maximum(v, 1e-9) ** (1 / 2.4) - .055)
    b = lin(np.clip(son, 0, 255) / 255.); s = H / 1024; y = [slice(int(330 * s), int(380 * s))]; m = np.median(np.vstack([b[y[0], int(420 * s):int(470 * s)].reshape(-1, 3), b[y[0], int(554 * s):int(604 * s)].reshape(-1, 3)]), 0)
    k = np.array(HED[::-1]) / m; disi = (~((yy / H > .56) & (xx / W < .37)))[..., None]; son = np.where(disi, geri(np.clip(b * k, 0, 1)) * 255, son)
cv2.imwrite(C + '_renk.png', np.clip(son, 0, 255).astype(np.uint8)); cv2.imwrite(C + '_nor.png', np.clip(sn, 0, 255).astype(np.uint8))
