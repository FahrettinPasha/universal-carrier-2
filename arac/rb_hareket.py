# Rocketbox koşu kayıtları (MIT, Microsoft) -> motorun hareket biçimi. blender-gpu -b --factory-startup -P arac/rb_hareket.py -- <fbx klasörü> <avatar.fbx> <çıktı klasörü>
# k[kemik] = kaydın dünya dönüşü * dinlenme dönüşünün tersi; yon = uzvun dinlenmedeki yönü. Eksen: Blender (-y ön, z yukarı) -> motor (-z ön, y yukarı)
import bpy, sys, json, os, math
from mathutils import Matrix, Vector
kl, av, cik = sys.argv[-3:]; E = Matrix(((-1, 0, 0), (0, 0, 1), (0, 1, 0))); os.makedirs(cik, exist_ok=True)
AD = {'Pelvis': 'Hips', 'Spine': 'Spine', 'Spine1': 'Spine1', 'Spine2': 'Spine2', 'Neck': 'Neck', 'Head': 'Head'}
for k, S in (('L', 'Left'), ('R', 'Right')): AD.update({f'{k} Clavicle': S + 'Shoulder', f'{k} UpperArm': S + 'Arm', f'{k} Forearm': S + 'ForeArm', f'{k} Hand': S + 'Hand', f'{k} Thigh': S + 'UpLeg', f'{k} Calf': S + 'Leg', f'{k} Foot': S + 'Foot', f'{k} Toe0': S + 'ToeBase'})
def yukle(p): bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.fbx(filepath=p); return [o for o in bpy.data.objects if o.type == 'ARMATURE'][0]
rot = lambda M: (E @ M.to_3x3().normalized() @ E.transposed())
A = yukle(av); R0 = {n: rot(A.matrix_world @ A.data.bones['Bip01 ' + b].matrix_local) for b, n in AD.items()}; P0 = {n: E @ (A.matrix_world @ A.data.bones['Bip01 ' + b].head_local) for b, n in AD.items()}
uc = {'Arm': 'ForeArm', 'ForeArm': 'Hand', 'UpLeg': 'Leg', 'Leg': 'Foot', 'Foot': 'ToeBase'}; yon = {}
for S in ('Left', 'Right'):
    for a, b in uc.items(): yon[S + a] = list((P0[S + b] - P0[S + a]).normalized())
bacak = (P0['LeftUpLeg'] - P0['LeftLeg']).length + (P0['LeftLeg'] - P0['LeftFoot']).length
taban = min(P0['LeftToeBase'].y, P0['RightToeBase'].y); f0, t0 = P0['LeftFoot'], P0['LeftToeBase']; ayak = [f0.y - t0.y, math.hypot(f0.x - t0.x, f0.z - t0.z)]
print('BACAK', bacak, 'AYAK', ayak, 'toe y', taban)
for f in sorted(os.listdir(kl)):
    if not f.endswith('.fbx'): continue
    A = yukle(os.path.join(kl, f)); ac = A.animation_data.action; a, b = map(round, ac.frame_range); n = b - a; K = {v: [] for v in AD.values()}; P = []
    for i in range(n + 1):
        bpy.context.scene.frame_set(a + i); q = {}
        for bn, ad in AD.items():
            M = A.matrix_world @ A.pose.bones['Bip01 ' + bn].matrix; W = rot(M) @ R0[ad].transposed(); u = W.to_quaternion(); K[ad].append([u.x, u.y, u.z, u.w]); q[ad] = list(E @ M.translation)
        P.append(q)
    json.dump({'ad': f.split('.')[0], 'fps': 30, 'n': n, 'K': K, 'P': P, 'yon': yon, 'bacak': bacak, 'ayak': ayak}, open(os.path.join(cik, f.split('.')[0] + '.ham.json'), 'w'))
    h0, h1 = P[0]['Hips'], P[-1]['Hips']; print('AD', f, 'kare', n, 'yol', [round(y - x, 2) for x, y in zip(h0, h1)], 'uc y', round(min(p[s + 'ToeBase'][1] for p in P for s in ('Left', 'Right')), 3))
