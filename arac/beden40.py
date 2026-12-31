#!/usr/bin/env python3
"""Beden denetimi: listedeki planları çizmeden ölçer (5 plan yan yana), hata tablosu yazar.
kullanım: beden40.py <liste.txt> <çıktı klasörü> [--yalniz] [--en 60] [--ek "--beden 0"]   (--yalniz: ölçme, yalnız tablo)"""
import sys, os, json, subprocess, re
from concurrent.futures import ThreadPoolExecutor
a = sys.argv[1:]; HATA = []; sec = lambda k, v: a[a.index('--' + k) + 1] if '--' + k in a else v
liste, cik = a[0], a[1]; os.makedirs(cik, exist_ok=True); MR = os.path.expanduser('~/.cache/motor_rs/target_dev/release/motor_rs')
pl = [l.split()[0] for l in open(liste) if l.strip() and not l.startswith('#')] if os.path.exists(liste) else liste.split(',')
ek = sec('ek', '').split(); KOL = int(sec('kol', '5')); yuva = list(range(KOL))
def olc(p):
    y = yuva.pop(); d = os.path.join(cik, p.replace(':', '_').replace('/', '_') + '.txt')
    try:
        for _ in range(2):
            r = subprocess.run(['nice', '-n', '19', MR, p, '--denetim', '--gercek', '--fps', '60', *ek], capture_output=True, text=True, env={**os.environ, 'PROFIL': f'_d{y}'}); open(d, 'w').write(r.stdout + r.stderr)
            if 'DENETIM' in r.stdout: break
    finally: yuva.append(y)
if '--yalniz' not in a:
    with ThreadPoolExecutor(KOL) as H: list(H.map(olc, pl))
L, yok, top = [], [], {}
for p in pl:
    d = os.path.join(cik, p.replace(':', '_').replace('/', '_') + '.txt'); m = re.search(r'DENETIM (\{.*\})', open(d).read()) if os.path.exists(d) else None
    if not m: yok.append(p); continue
    v = json.loads(m[1])
    if not v['kisi']: continue
    S = v['sinir']
    for k in v['dok']:
        if not k['kare']: continue
        for h, (deg, kare, say, *_) in k['h'].items():
            if say == 0 or k['boy'] < 60: continue
            gor = min(1, k['boy'] / 500); asim = (deg - S[h]) / max(4, abs(S[h]) or 4) ; L.append((asim * gor * (.3 + .7 * say / k['kare']), p, k['no'], k['tur'], k.get('poz'), k['boy'], h, deg, S[h], kare, say, k['kare'], (_ or [None])[0])); t = top.setdefault(h, [0, 0, set()]); t[0] += 1; t[1] = max(t[1], deg); t[2].add(p)
L.sort(key=lambda x: -x[0]); n = int(sec('en', 60))
print('OLÇÜ       kişi  en kötü  plan sayısı')
for h, t in sorted(top.items(), key=lambda x: -x[1][0]): print(f'{h:<11}{t[0]:>4}  {t[1]:>7}  {len(t[2])}')
hat = [f'{p}: ' + l.strip()[:260] for p in pl for l in open(os.path.join(cik, p.replace(':', '_').replace('/', '_') + '.txt')) if 'Error' in l or 'hata' in l.lower() or 'panicked' in l]
print('\n'.join(hat[:6]))
print(f'\ntoplam {len(L)} kusur, {len(set((x[1], x[2]) for x in L))} kişi; ölçülemeyen: {" ".join(yok) or "yok"}\n')
for x in L[:n]: print(f'{x[0]:5.2f} {x[1]:<22} #{x[2]:<2} {x[3][:3]} {str(x[4])[:14]:<14} boy {x[5]:<5} {x[6]:<11} {x[7]:>6} (sınır {x[8]}) kare {x[9]:<4} {x[10]}/{x[11]}')
