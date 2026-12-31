# Lisanslı baş modelinden (Microsoft Rocketbox, MIT) yalnız baş + boyun + göz + yüz kemikleri çıkarır: blender -b -P bas_yap.py -- <model kökü> <çıkış klasörü>
# Ağ bir kez bölünür (siluet köşeli kalmasın); bölünen yüzey ana noktalardan kaymasın diye kafes ters yönde düzeltilir (göz kapağı göz küresinden ayrılmaz).
import bpy, bmesh, sys, os
import numpy as np
A = sys.argv[sys.argv.index('--') + 1:]; K, C = A[0].rstrip('/') + '/', A[1].rstrip('/') + '/'
L = [('b1', 'rocketbox_m02/Military_Male_02.fbx', 'rocketbox_m02/sm024_head_color_acu.tga', 'rocketbox_m02/sm024_head_normal.tga'), ('b2', 'rocketbox_m05/Military_Male_05.fbx', 'rocketbox_m05/sm022_head_color_acu.tga', 'rocketbox_m05/sm022_head_normal.tga'), ('b3', 'rocketbox_a03/Male_Adult_03.fbx', 'rocketbox_a03/m004_head_color.tga', 'rocketbox_a03/m004_head_normal.tga')]
# ikinci takım: sivil yetişkin başları (dokular önce tiras.py'den geçer): blender -b -P bas_yap.py -- <rocketbox/yuz> <çıkış> yeni
if len(A) > 2: L = [(ad, f'{n}/Male_Adult_{n}.fbx', f'tiras/{n}_renk.png', f'tiras/{n}_nor.png') for ad, n in (('b4', '01'), ('b5', '02'), ('b6', '06'), ('b7', '04'))]
def oku(ob, dg):
    e = ob.evaluated_get(dg); me = e.to_mesh(); q = np.empty(len(me.vertices) * 3); me.vertices.foreach_get('co', q); e.to_mesh_clear(); return q.reshape(-1, 3)
def sac_kes(o, ar, ref, ad):
    """uzun saçın hacmi askerî tıraşlı başın (b1) yüzeyine çekilir: miğfer ve sarık taşmaz, ense şişmez. Yüz ve kulak aynı kalır"""
    from mathutils import Vector; from mathutils.bvhtree import BVHTree
    once = set(bpy.data.objects); bpy.ops.import_scene.gltf(filepath=ref); yeni = [x for x in bpy.data.objects if x not in once]; rm = [x for x in yeni if x.type == 'MESH' and len(x.data.vertices) > 900]; ra = [x for x in yeni if x.type == 'ARMATURE'][0]
    bul = lambda a, n: next(a.matrix_world @ b.head_local for b in a.data.bones if b.name.replace(' ', '_') == n); bpy.context.view_layer.update()
    def cer(a): h = bul(a, 'Bip01_Head'); g = (bul(a, 'Bip01_REye') + bul(a, 'Bip01_LEye')) / 2; on = g - h; on.z = 0; on.normalize(); return h, g, on
    H, G, F = cer(ar); Hr, Gr, Fr = cer(ra); oran = (G - H).length / (Gr - Hr).length; print(ad, 'oran', round(oran, 3), 'ön', tuple(round(x, 2) for x in F), tuple(round(x, 2) for x in Fr))
    vs, fs = [], []
    for m in rm:
        n = len(vs); vs += [m.matrix_world @ v.co for v in m.data.vertices]; fs += [[n + i for i in q.vertices] for q in m.data.polygons]
    T = BVHTree.FromPolygons(vs, fs); yum = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(min(1, max(0, (x - a) / (b - a)))); S = F.cross(Vector((0, 0, 1))); Sr = Fr.cross(Vector((0, 0, 1))); ters = o.matrix_world.inverted(); en, say = 0, 0; mer = Vector((0, 0, .02))
    for v in o.data.vertices:
        w = o.matrix_world @ v.co; d = w - G; on, ya, yu = d.dot(F), abs(d.dot(S)), d.z; c = G - F * .085 + mer; q = w - c; r = q.length; bi = q / r
        k = max(yum(.035, .060, yu), yum(-.045, -.075, on)) * yum(-.15, -.10, yu) * (1 - yum(.055, .066, ya) * yum(-.075, -.060, yu) * (1 - yum(.018, .034, yu)) * yum(-.105, -.092, on) * (1 - yum(-.040, -.030, on)))
        if k <= 0: continue
        br = Fr * bi.dot(F) + Sr * bi.dot(S) + Vector((0, 0, bi.z)); cr = Gr - Fr * .085 / oran + mer; h = T.ray_cast(cr + br * .5, -br)
        if h[0] is None: continue
        R = (h[0] - cr).length * oran * 1.004
        if r > R: v.co = ters @ (c + bi * (r + (R - r) * k)); en = max(en, (r - R) * k); say += 1
    o.data.update(); print(ad, 'saç kesimi en çok cm', round(en * 100, 1), 'köşe', say)
    for x in yeni: bpy.data.objects.remove(x, do_unlink=True)
for ad, f, renk, nor in L:
    bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.fbx(filepath=K + f)
    o = [x for x in bpy.data.objects if x.type == 'MESH'][0]; ar = [x for x in bpy.data.objects if x.type == 'ARMATURE'][0]
    if ar.animation_data: ar.animation_data_clear()
    for b in ar.pose.bones: b.matrix_basis.identity()
    # yalnız baş malzemesi ve ten/göz parçaları (kep ve yaka parçaları tamamen Head'e bağlı, 366 yüzlü ayrı parça)
    bm = bmesh.new(); bm.from_mesh(o.data); hi = [i for i, m in enumerate(o.data.materials) if '_head' in m.name][0]; bm.faces.ensure_lookup_table(); gor = set(); at = [x for x in bm.faces if x.material_index != hi]; parca = []
    for f0 in bm.faces:
        if f0.index in gor or f0.material_index != hi: continue
        st = [f0]; gor.add(f0.index); P = []
        while st:
            a = st.pop(); P.append(a)
            for e in a.edges:
                for b in e.link_faces:
                    if b.index not in gor and b.material_index == hi: gor.add(b.index); st.append(b)
        parca.append(P)
    for P in parca:
        if len(P) == 366: at += P
    goz = {x for P in parca if len(P) == 126 for x in P}
    for x in bm.faces: x.material_index = 1 if x in goz else 0; x.smooth = True
    bmesh.ops.delete(bm, geom=at, context='FACES'); bm.to_mesh(o.data); bm.free()
    im = bpy.data.images.load(K + renk); im2 = bpy.data.images.load(K + nor); im2.colorspace_settings.name = 'Non-Color'
    def mal(n):
        m = bpy.data.materials.new(n); m.use_nodes = True; T = m.node_tree; B = T.nodes['Principled BSDF']; t = T.nodes.new('ShaderNodeTexImage'); t.image = im; T.links.new(t.outputs[0], B.inputs['Base Color']); u = T.nodes.new('ShaderNodeTexImage'); u.image = im2; nm = T.nodes.new('ShaderNodeNormalMap'); T.links.new(u.outputs[0], nm.inputs['Color']); T.links.new(nm.outputs[0], B.inputs['Normal']); return m
    o.data.materials.clear(); o.data.materials.append(mal('bas_ten')); o.data.materials.append(mal('bas_goz'))
    # iskelet: Spine2, Neck, Head ve yüz kemikleri kalır
    bpy.context.view_layer.objects.active = ar; bpy.ops.object.mode_set(mode='EDIT'); eb = ar.data.edit_bones; kal = {'Bip01 Spine2', 'Bip01 Neck', 'Bip01 Head'} | {b.name for b in eb['Bip01 Head'].children_recursive}
    for n in kal: eb[n].use_connect = False
    for b in list(eb):
        if b.name not in kal: eb.remove(b)
    bpy.ops.object.mode_set(mode='OBJECT')
    for g in list(o.vertex_groups):
        if g.name not in kal: o.vertex_groups.remove(g)
    # üçgen -> dörtgen, bölme + kafes düzeltmesi
    bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o; bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.mesh.tris_convert_to_quads(face_threshold=.7, shape_threshold=.7, seam=True, materials=True); bpy.ops.object.mode_set(mode='OBJECT')
    for m in list(o.modifiers): m.show_viewport = False
    s = o.modifiers.new('bol', 'SUBSURF'); s.levels = 1; s.render_levels = 1; s.boundary_smooth = 'PRESERVE_CORNERS'; s.uv_smooth = 'PRESERVE_BOUNDARIES'; s.use_limit_surface = False
    n = len(o.data.vertices); asil = np.empty(n * 3); o.data.vertices.foreach_get('co', asil); asil = asil.reshape(-1, 3); kaf = asil.copy()
    for k in range(5):
        q = oku(o, bpy.context.evaluated_depsgraph_get())[:n]; d = asil - q; kaf += d * .9; o.data.vertices.foreach_set('co', kaf.ravel()); o.data.update(); bpy.context.view_layer.update(); print(ad, 'kafes', k, 'en çok kayma mm', round(float(np.abs(d).max()) * 10, 2))
    bpy.ops.object.modifier_move_to_index(modifier='bol', index=0); bpy.ops.object.modifier_apply(modifier='bol')
    for m in list(o.modifiers): m.show_viewport = True
    if len(A) > 2: sac_kes(o, ar, C + 'b1.glb', ad)
    bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); ar.select_set(True); print(ad, 'köşe', len(o.data.vertices), 'yüz', len(o.data.polygons), 'kemik', len(ar.data.bones))
    os.makedirs(C, exist_ok=True); bpy.ops.export_scene.gltf(filepath=C + ad + '.glb', use_selection=True, export_format='GLB', export_yup=True, export_animations=False, export_image_format='JPEG', export_jpeg_quality=93, export_apply=False, export_skins=True, export_def_bones=False)
