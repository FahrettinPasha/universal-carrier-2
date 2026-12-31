"""Gerçek kaya taramalarını (Poly Haven, CC0) motora hazırlar: 5 ayrıntı kademesi, yönler hep en ince ağdan alınır.
blender-gpu -b --factory-startup -P arac/tarama.py -- <kaynak klasör> <çıkış .bin> <ad>..."""
import bpy, bmesh, sys, os, json, numpy as np
from mathutils.bvhtree import BVHTree
from mathutils import Vector
kok, cik, *adlar = sys.argv[sys.argv.index('--') + 1:]
KADEME = [16000, 4000, 1000, 240, 60]; veri = bytearray(); bas = []
for ad in adlar:
    bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=os.path.join(kok, ad, ad + '.gltf')); o = next(q for q in bpy.data.objects if q.type == 'MESH')
    bm = bmesh.new(); bm.from_mesh(o.data); bm.transform(o.matrix_world); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    par = [];  # taramadan kopuk küçük parçalar atılır
    gor = set()
    for v in bm.verts:
        if v.index in gor: continue
        y, k = [v], []; gor.add(v.index)
        while y:
            q = y.pop(); k.append(q)
            for e in q.link_edges:
                w = e.other_vert(q)
                if w.index not in gor: gor.add(w.index); y.append(w)
        par.append(k)
    par.sort(key=len); bmesh.ops.delete(bm, geom=[v for k in par[:-1] for v in k], context='VERTS')
    bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0); bmesh.ops.triangulate(bm, faces=bm.faces); bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    P = np.array([v.co for v in bm.verts]); a, b = P.min(0), P.max(0); orta = (a + b) / 2; boy = (b - a).max()
    for v in bm.verts: v.co = (v.co - Vector(orta)) / boy
    bm.normal_update(); ince = bpy.data.meshes.new('ince'); bm.to_mesh(ince); agac = BVHTree.FromBMesh(bm); bm.faces.ensure_lookup_table(); no = [v.normal.copy() for v in bm.verts]
    def yon(p):  # en ince ağdaki noktanın yumuşatılmış yönü
        k, n, i, _ = agac.find_nearest(p); vs = bm.faces[i].verts; w = [1 / ((v.co - k).length + 1e-5) for v in vs]; return sum((no[v.index] * q for v, q in zip(vs, w)), Vector()).normalized()
    kd = []
    for hedef in KADEME:
        q = bpy.data.objects.new('k', ince.copy()); bpy.context.collection.objects.link(q); d = q.modifiers.new('d', 'DECIMATE'); d.ratio = min(1, hedef / len(ince.polygons)); d.use_collapse_triangulate = True
        m = q.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); m.calc_loop_triangles(); p = np.empty(len(m.vertices) * 3, 'f4'); m.vertices.foreach_get('co', p); t = np.empty(len(m.loop_triangles) * 3, 'i4'); m.loop_triangles.foreach_get('vertices', t); p = p.reshape(-1, 3); n = np.array([yon(Vector(v)) for v in p], 'f4')
        p, n = p[:, [0, 2, 1]] * [1, 1, -1], n[:, [0, 2, 1]] * [1, 1, -1]  # z yukarı -> y yukarı
        kd.append({'n': len(p), 'u': len(t) // 3, 'p': len(veri)}); veri += p.astype('f4').tobytes(); kd[-1]['y'] = len(veri); veri += n.astype('f4').tobytes(); kd[-1]['i'] = len(veri); veri += t.astype('u4').tobytes(); bpy.data.objects.remove(q)
    P = (P - orta) / boy; bas.append({'ad': ad, 'olcu': [float(P[:, 0].ptp() if hasattr(P, 'ptp') else np.ptp(P[:, 0])), float(np.ptp(P[:, 2])), float(np.ptp(P[:, 1]))], 'kd': kd}); print('KAYA', ad, len(ince.polygons), [k['u'] for k in kd], bas[-1]['olcu'])
open(cik, 'wb').write(veri); open(cik + '.json', 'w').write(json.dumps(bas)); print('YAZILDI', len(veri))
