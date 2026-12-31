"""Gerçek çalı taramalarını (Poly Haven, CC0) motora hazırlar. Yaprak azaltılırken kalanlar büyür, kütle aynı kalır.
blender-gpu -b --factory-startup -P arac/cali.py -- <kaynak klasör> <çıkış .bin> <ad:düğüm>..."""
import bpy, sys, os, json, numpy as np
kok, cik, *adlar = sys.argv[sys.argv.index('--') + 1:]
KAT, YK = 3, .56  # yapraklar üç kez, döndürülmüş ve yarı boyda: tarama 1 m'lik fidan, bizde 1,5-2 m'lik çalı
KADEME = [(1.0, 9000), (.36, 2200), (.07, 500), (.012, 90), (.002, 0)]; veri = bytearray(); bas = []; rg = np.random.default_rng(5)
def yaz(a): p = len(veri); veri.extend(a.tobytes()); return p
def diz(me):
    me.calc_loop_triangles(); n = len(me.loop_triangles) * 3; lp = np.empty(n, 'i4'); me.loop_triangles.foreach_get('loops', lp); vi = np.empty(n, 'i4'); me.loop_triangles.foreach_get('vertices', vi); co = np.empty(len(me.vertices) * 3, 'f4'); me.vertices.foreach_get('co', co); uv = np.empty(len(me.loops) * 2, 'f4'); me.uv_layers[0].data.foreach_get('uv', uv); no = np.empty(len(me.loops) * 3, 'f4'); me.corner_normals.foreach_get('vector', no)
    return co.reshape(-1, 3), vi.reshape(-1, 3), uv.reshape(-1, 2)[lp].reshape(-1, 3, 2), no.reshape(-1, 3)[lp].reshape(-1, 3, 3)
def ada(ix, n):  # bağlı parçalar (her yaprak bir parça)
    e = np.arange(n)
    while True:
        m = e[ix].min(1); y = e.copy(); np.minimum.at(y, ix.ravel(), np.repeat(m, 3)); y = y[y]
        if (y == e).all(): return e
        e = y
for t in adlar:
    ad, dugum = t.split(':'); bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=os.path.join(kok, ad, ad + '.gltf')); o = next(q for q in bpy.data.objects if q.type == 'MESH' and dugum in q.name); bpy.context.view_layer.objects.active = o; [q.select_set(q is o) for q in bpy.data.objects]; o.location = (0, 0, 0); o.parent = None
    bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.separate(type='MATERIAL'); bpy.ops.object.mode_set(mode='OBJECT'); P = {('yaprak' if 'leaves' in q.data.materials[0].name else 'dal' if 'twigs' in q.data.materials[0].name else 'govde'): q for q in bpy.context.selected_objects}
    Y = [diz(P[k].data) for k in ('yaprak', 'dal')]; hep = np.concatenate([y[0] for y in Y]); a, b = np.percentile(hep, .5, 0), np.percentile(hep, 99.5, 0); a[2] = 0; orta = (a + b) / 2; boy = b - a; yn = lambda p: (p - [orta[0], orta[1], 0]) / boy  # ayak ortada, her eksen 1 birim
    def cogalt(co, ix, uv, no):
        C, I, U, N = [], [], [], []
        for k in range(KAT):
            t = k * 2.0944 + .3 * k; R = np.array([[np.cos(t), -np.sin(t), 0], [np.sin(t), np.cos(t), 0], [0, 0, 1]]); m = np.array([orta[0], orta[1], 0]); C.append(((co - m) / boy @ R.T * boy + m) * [1, 1, 1 - .13 * k]); I.append(ix + k * len(co)); U.append(uv); N.append(no @ R.T)
        return [np.concatenate(x) for x in (C, I, U, N)]
    Y[0] = cogalt(*Y[0]); kd = []
    for oran, dal in KADEME:
        p, n, u, c, w = [], [], [], [], []
        for (co, ix, uv, no), yp in zip(Y, (1, 0)):
            if not yp and oran < .05: continue
            e = ada(ix, len(co)); par, ters = np.unique(e[ix[:, 0]], return_inverse=True); sec = rg.random(len(par)) < oran; tut = sec[ters]; k = YK * min(5.5, oran ** -.5 * .97) if yp else min(1.7, oran ** -.25); v = co[ix[tut]].copy(); es = ters[tut]
            top = np.zeros((len(par), 3)); np.add.at(top, es, v.mean(1)); say = np.bincount(es, minlength=len(par))[:, None]; m = (top / np.maximum(say, 1))[es][:, None]; v = (v - m) * k + m; q = yn(v)
            r = np.linalg.norm((q - [0, 0, .5]) * [2, 2, 2], axis=2, keepdims=True); dis = (q - [0, 0, .28]) * [1, 1, .9]; dis /= np.linalg.norm(dis, axis=2, keepdims=True) + 1e-6; nn = no[tut]; nn = np.where((nn * dis).sum(2, keepdims=True) < 0, -nn, nn); nn = nn * .45 + dis * .55; nn /= np.linalg.norm(nn, axis=2, keepdims=True) + 1e-6
            g = np.clip(.52 + .52 * r, .5, 1.05) * (rg.uniform(.80, 1.2, len(par))[es][:, None, None]); p.append(q); n.append(nn); u.append(uv[tut]); c.append(g * (np.array([1, 1, 1]) if yp else np.array([1.0, .78, 1.25]))); w.append(np.clip(q[..., 2:] * 1.1, 0, 1))
        if dal and 'govde' in P:
            q = P['govde']; d = q.modifiers.new('d', 'DECIMATE'); d.ratio = min(1, dal / len(q.data.loop_triangles or q.data.polygons)); m = q.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); co, ix, uv, no = diz(m); v = yn(co[ix]); p.append(v); n.append(no); u.append(uv); c.append(np.full(v.shape, .8) * [1.0, .78, 1.25]); w.append(np.clip(v[..., 2:] * .5, 0, 1)); q.modifiers.clear()
        p, n, u, c, w = [np.concatenate(x).reshape(-1, x[0].shape[-1]) for x in (p, n, u, c, w)]; p, n = p[:, [0, 2, 1]] * [1, 1, -1], n[:, [0, 2, 1]] * [1, 1, -1]; u = np.stack([u[:, 0], 1 - u[:, 1]], 1)
        X = np.concatenate([p, n, u, c, w], 1).astype('f4'); X, ix = np.unique(np.round(X, 4), axis=0, return_inverse=True); ix = ix.ravel().astype('u4'); X = X.copy(); kd.append({'n': len(X), 'u': len(ix) // 3, 'p': yaz(X[:, :3].copy()), 'y': yaz(X[:, 3:6].copy()), 'uv': yaz(X[:, 6:8].copy()), 'c': yaz(X[:, 8:11].copy()), 'b': yaz(X[:, 11:12].copy()), 'i': yaz(ix)})
    bas.append({'ad': t, 'olcu': [float(boy[0]), float(boy[2]), float(boy[1])], 'kd': kd}); print('CALI', t, [k['u'] for k in kd], bas[-1]['olcu'])
open(cik, 'wb').write(veri); open(cik + '.json', 'w').write(json.dumps(bas)); print('YAZILDI', len(veri))
