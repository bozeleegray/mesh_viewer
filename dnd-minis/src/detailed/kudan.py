"""Kudan, Medium, 25 mm base: the human-faced calf of Japanese folklore, born to an ordinary cow, which speaks in a
human voice to deliver a prophecy of disaster, war or plague, always true, and then dies within days. It stands on
wobbly new-born legs in the straw of a cowshed beside the manger, its calf's body still damp and gangly, but with
the solemn, bearded face of an old man, lips parted as it speaks its prophecy; a lantern hangs on the post and a
milk pail has been knocked over.

Built directly as one signed-distance field in the 25 mm frame: a gangly calf with a deep chest, a bony spine and
hips, knobbly knees, long thin legs splayed for balance, cloven hooves, a short tail with a tuft and floppy ears;
an old man's face on the calf's head: a furrowed brow, deep-set eyes, a long nose, a mouth open in speech and a
straggling beard; a wooden manger, a post with a hanging lantern, straw heaps, and a toppled milk pail.

Base (earth): a straw-strewn cowshed floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Kudan", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 110, 80)}
TAGS = {"category": "monster", "race": "kudan", "creature_type": "monstrosity", "role": "prophet",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["calf body", "human face", "prophecy"],
        "pose": "standing on wobbly legs in a cowshed, speaking"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5555):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- straw heaps on the floor
    for (x, y, s) in ((-6.0, 5.0, 2.4), (6.5, 4.0, 2.0), (-6.5, -5.0, 1.6), (3.0, 7.5, 1.6)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (s * 1.2, s, s * 0.45)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.4)
    for j in range(22):  # loose straws
        p = np.array([rng.uniform(-8, 8), rng.uniform(-8, 8), G + 0.25])
        if math.hypot(p[0], p[1]) > R_top - 1.5:
            continue
        a = rng.uniform(0, math.pi)
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Tube([p - d * 0.9, p + d * 0.9], [fp(0.3, 0.47)] * 2), k=0.05)
    # ---- wooden manger and a post with a hanging lantern
    mg = np.array([0.0, 7.6, G])
    for sx in (-1, 1):
        f.add(Box(mg + np.array([sx * 3.6, 0, 1.4]), (fp(0.35, 0.55), fp(0.35, 0.55), 1.5), 0.05), k=0.03)  # legs
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X - mg[0]) - 3.9, np.abs(Y - mg[1]) - 1.2 + fp(0.4, 0.0) * np.clip((mg[2] + 3.6 - Z) / 1.2, 0, 1)),
                                          np.maximum(Z - (mg[2] + 3.6), (mg[2] + 2.4) - Z)),
               mg + np.array([-4.2, -1.5, 2.2]), mg + np.array([4.2, 1.5, 3.8])), k=0.05)  # trough
    f.add(Displace(Ellipsoid(mg + np.array([0, 0, 3.5]), (3.3, fp(0.8, 1.0), fp(0.45, 0.65))), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z * 4), 0.12), k=0.1)  # hay in it
    ps = np.array([7.0, 2.0, G])
    f.add(Box(ps + np.array([0, 0, 6.5]), (0.6, 0.6, 6.7), 0.12), k=0.03)  # weathered post
    rngw = np.random.default_rng(seed + 9)
    for k_ in range(0 if config.FDM else 6):  # grain and splits in the old wood
        sd = (-1) ** k_
        x0 = rngw.uniform(-0.4, 0.4)
        z0, z1 = G + rngw.uniform(0.5, 5.0), G + rngw.uniform(6.0, 12.5)
        if k_ % 2:
            f.sub(Tube([ps + np.array([x0, -0.62, z0]), ps + np.array([x0 + 0.1, -0.62, z1])], [fp(0.06, 0.12)] * 2), k=0.02)
        else:
            f.sub(Tube([ps + np.array([0.62, x0, z0]), ps + np.array([0.62, x0 - 0.1, z1])], [fp(0.06, 0.12)] * 2), k=0.02)
    cb = ps + np.array([-2.0, 0, 12.6])
    f.add(Box(cb, (3.0, 0.5, fp(0.45, 0.52)), 0.1), k=0.05)  # crossbeam
    f.add(Box(ps + np.array([-0.95, 0, 11.6]), (fp(0.3, 0.47), 0.4, 1.0), 0.05, rot_matrix(0, -45, 0)), k=0.05)  # brace
    rp = cb + np.array([-2.2, 0, -0.45])
    RP = spline([rp, rp + np.array([0.1, 0.05, -2.2]), rp + np.array([-0.05, 0.1, -4.2])], 3)
    f.add(Tube(RP, [fp(0.28, 0.52)] * len(RP)), k=0.05)  # hanging rope
    f.add(Torus(RP[-1] + np.array([0, 0, -0.55]), (0, 1, 0), 0.5, fp(0.3, 0.52)), k=0.05)  # its loop
    f.add(Sphere(RP[-1], fp(0.4, 0.5)), k=0.05)  # knot
    hk = ps + np.array([-0.6, 0, 11.0])
    f.add(Tube(spline([hk, hk + np.array([-0.8, 0, 0.3]), hk + np.array([-1.2, 0, -0.3])], 2), [fp(0.28, 0.47)] * 5), k=0.02)  # hook
    lt = hk + np.array([-1.2, 0, -1.6])
    f.add(Box(lt, (0.6, 0.6, 0.85), 0.15), k=0.03)  # lantern
    f.add(Cone(lt + np.array([0, 0, 0.8]), lt + np.array([0, 0, 1.3]), 0.75, fp(0.25, 0.46)), k=0.03)
    # ---- the mother cow lying in the straw behind, head turned to the calf
    mc = np.array([-5.6, 3.6, G + 1.0])
    Rm = rot_matrix(0, 0, 28)
    f.add(Ellipsoid(mc, (3.3, 1.9, 1.45), Rm), k=0.4)  # body
    f.add(Ellipsoid(mc + Rm @ np.array([-1.5, 0, 0.55]), (1.2, 1.4, 0.8), Rm), k=0.4)  # shoulders
    f.add(Ellipsoid(mc + Rm @ np.array([1.9, 0, 0.5]), (1.1, 1.3, 0.8), Rm), k=0.4)  # hips
    for (lx, ly) in ((-1.9, -1.4), (1.6, -1.5)):  # legs folded under
        f.add(Ellipsoid(mc + Rm @ np.array([lx, ly, -0.8]), (1.1, 0.55, 0.45), Rm), k=0.3)
    mh = mc + Rm @ np.array([-3.2, -1.2, 0.9])
    f.add(Tube([mc + Rm @ np.array([-2.3, -0.4, 0.6]), mh], [1.0, 0.8]), k=0.4)  # neck
    f.add(Ellipsoid(mh + np.array([0.6, -0.7, -0.15]), (0.75, 1.1, 0.7), rot_matrix(0, 0, 35)), k=0.3)  # head
    f.add(Ellipsoid(mh + np.array([1.0, -1.4, -0.35]), (0.6, 0.6, 0.5), rot_matrix(0, 0, 35)), k=0.2)  # muzzle
    for sg in (-1, 1):
        q = mh + np.array([0.6, -0.7, 0.3]) + np.array([0.85, 0.6, 0]) * sg * 0.75
        f.add(Ellipsoid(q, (0.6, fp(0.3, 0.46), 0.3), rot_matrix(0, sg * 20, 35)), k=0.08)  # ears
        f.add(Cone(q + np.array([0, 0, 0.25]), q + np.array([-0.1 * sg, 0.1, 0.8]), fp(0.3, 0.46), rf(0.2)), k=0.05)  # stubby horns
    f.add(Tube(spline([mc + Rm @ np.array([3.2, 0.2, 0.3]), mc + Rm @ np.array([3.8, 0.9, -0.6]), mc + Rm @ np.array([3.4, 1.8, -0.95])], 2), [fp(0.28, 0.47)] * 5), k=0.08)  # tail
    # ---- toppled milk pail
    mp = np.array([-4.8, -1.0, G + 0.9])
    pa = _n(np.array([1.0, -0.4, 0.15]))
    f.add(Func(lambda X, Y, Z: (lambda a, r: np.maximum(r - (0.9 + 0.1 * a), np.abs(a) - 0.9))(
        (X - mp[0]) * pa[0] + (Y - mp[1]) * pa[1] + (Z - mp[2]) * pa[2],
        np.sqrt(np.maximum((X - mp[0]) ** 2 + (Y - mp[1]) ** 2 + (Z - mp[2]) ** 2 - ((X - mp[0]) * pa[0] + (Y - mp[1]) * pa[1] + (Z - mp[2]) * pa[2]) ** 2, 0))),
        mp - 1.5, mp + 1.5), k=0.05)
    f.sub(Sphere(mp + pa * 1.1, fp(0.75, 0.5)), k=0.03)
    for t in (-0.5, 0.4):
        f.add(Torus(mp + pa * t, pa, 0.95 + 0.1 * t, fp(0.15, 0.3)), k=0.02)
    f.add(Displace(Ellipsoid(mp + pa * 2.2 + np.array([0, 0, -0.9]), (1.4, 1.0, fp(0.4, 0.55))), lambda X, Y, Z: 0.05 * nz(X * 5, Y * 5, Z), 0.06), k=0.1)  # spilt milk
    # ---- the calf
    bc = np.array([0.0, 0.5, G + 6.2])
    f.add(Ellipsoid(bc, (1.7, 3.0, 1.6)), k=0.6)  # body
    f.add(Ellipsoid(bc + np.array([0, -1.7, 0.2]), (1.6, 1.4, 1.75)), k=0.6)  # deep chest
    for i in range(7):  # bony spine
        f.add(Sphere(bc + np.array([0, -1.8 + 0.6 * i, 1.55 - 0.05 * abs(i - 3)]), 0.38), k=0.15)
    for sx in (-1, 1):
        f.add(Sphere(bc + np.array([sx * 1.1, 2.2, 0.8]), 0.55), k=0.2)  # hip bones
    # long, unsteady legs: knees and hocks, fetlocks above cloven hooves
    for (fy, sx, splay) in ((-1.8, -1, 0.6), (-1.8, 1, 0.9), (2.2, -1, 0.8), (2.2, 1, 0.5)):
        top = bc + np.array([sx * 0.9, fy, -0.8])
        hf = np.array([top[0] + sx * splay, top[1] + (0.4 if fy > 0 else -0.3), G + 0.4])
        if fy < 0:  # foreleg: knee (carpus) bent slightly forward
            j1 = np.array([top[0] + sx * splay * 0.45, top[1] - 0.25, G + 3.0])
        else:  # hindleg: hock jutting backward
            j1 = np.array([top[0] + sx * splay * 0.5, top[1] + 0.7, G + 2.9])
        fl = np.array([hf[0] - sx * 0.05, hf[1] + (0.25 if fy > 0 else -0.15), G + 1.1])
        wob = np.array([0.12 * sx, 0, 0])
        f.add(Tube(spline([top, (top + j1) / 2 + wob, j1], 2), [0.75, 0.6, 0.5, 0.46, 0.44]), k=0.25)
        f.add(Tube([j1, (j1 + fl) / 2 - wob, fl], [fp(0.42, 0.5), fp(0.36, 0.48), fp(0.38, 0.48)]), k=0.15)
        f.add(Tube([fl, hf], [fp(0.38, 0.48), fp(0.36, 0.47)]), k=0.1)
        f.add(Sphere(j1, 0.52), k=0.12)  # knobbly knee / hock
        f.add(Sphere(fl, fp(0.42, 0.52)), k=0.1)  # fetlock
        for s in (-1, 1):
            f.add(Ellipsoid(hf + np.array([s * 0.22, -0.2, -0.1]), (fp(0.24, 0.3), 0.42, 0.3)), k=0.05)  # cloven hoof
    # short tail curving off to the side, with a tuft
    tb = bc + np.array([0, 3.0, 0.8])
    TQ = spline([tb, tb + np.array([0.6, 0.6, -0.5]), tb + np.array([1.4, 0.7, -1.2])], 2)
    f.add(Tube(TQ, [fp(0.34, 0.48)] * len(TQ)), k=0.1)
    f.add(Cone(TQ[-1], TQ[-1] + np.array([0.5, 0.1, -0.6]), fp(0.42, 0.5), rf(0.25)), k=0.08)
    # ---- the head: a large, solemn old man's face
    nk = bc + np.array([0, -2.6, 1.0])
    hc = nk + np.array([0, -1.6, 1.3])
    f.add(Tube([nk, hc + np.array([0, 0.5, -0.4])], [1.1, 0.9]), k=0.5)
    f.add(Ellipsoid(hc, (1.25, 1.25, 1.35)), k=0.3)  # skull
    fc = hc + np.array([0, -1.0, -0.15])
    f.add(Ellipsoid(fc, (1.15, 0.65, 1.3)), k=0.3)  # broad human face
    f.add(Ellipsoid(fc + np.array([0, -0.5, 0.55]), (0.95, 0.3, 0.22)), k=0.15)  # brow ridge
    for z in (0.95, 1.18):  # lined forehead
        f.add(Tube([fc + np.array([-0.65, -0.42, z]), fc + np.array([0, -0.52, z + 0.06]), fc + np.array([0.65, -0.42, z])], [fp(0.14, 0.4)] * 3), k=0.06)
    for sx in (-1, 1):
        e = fc + np.array([sx * 0.42, -0.6, 0.3])
        f.sub(Sphere(e, 0.25), k=0.05)
        f.add(Sphere(e + np.array([0, 0.06, -0.02]), fp(0.17, 0.2)), k=0.02)  # eyes
        f.add(Ellipsoid(e + np.array([sx * 0.04, -0.08, 0.13]), (0.3, 0.16, fp(0.12, 0.16)), rot_matrix(0, sx * 18, 0)), k=0.03)  # heavy lids drooping at the outer corners
        f.add(Tube([e + np.array([-sx * 0.12, -0.05, 0.38]), e + np.array([sx * 0.3, 0.0, 0.25])], [fp(0.16, 0.36)] * 2), k=0.05)  # brows raised in sorrow at the inner ends
        f.add(Tube(spline([fc + np.array([sx * 0.32, -0.7, -0.15]), fc + np.array([sx * 0.5, -0.62, -0.55]), fc + np.array([sx * 0.45, -0.58, -0.85])], 2), [fp(0.13, 0.38)] * 5), k=0.05)  # deep folds by the mouth
        f.add(Sphere(fc + np.array([sx * 0.62, -0.48, -0.1]), 0.3), k=0.12)  # cheekbones
        f.add(Ellipsoid(hc + np.array([sx * 1.45, 0.0, 0.2]), (0.85, fp(0.32, 0.52), fp(0.34, 0.52)), rot_matrix(0, sx * -30, sx * 20)), k=0.12)  # floppy calf ears
    f.add(Tube([fc + np.array([0, -0.62, 0.35]), fc + np.array([0, -0.85, -0.2])], [0.2, 0.26]), k=0.08)  # nose bridge
    f.add(Ellipsoid(fc + np.array([0, -0.85, -0.3]), (0.32, 0.22, 0.2)), k=0.06)  # nose tip
    f.add(Ellipsoid(fc + np.array([0, -0.66, -0.58]), (0.38, 0.14, 0.1)), k=0.04)  # upper lip
    f.add(Ellipsoid(fc + np.array([0, -0.62, -0.82]), (0.33, 0.14, 0.11)), k=0.04)  # lower lip
    f.sub(Ellipsoid(fc + np.array([0, -0.72, -0.7]), (0.28, 0.12, fp(0.06, 0.1))), k=0.02)  # lips parted, about to speak
    f.add(Ellipsoid(fc + np.array([0, -0.45, -1.2]), (0.45, 0.35, 0.3)), k=0.15)  # chin
    HEAD_TOP = float(ps[2] + 13.2 - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the lantern post above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kudan.py",
#  "items": [
#   {"id": "detail:kudan", "name": "Kudan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/kudan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland", "urban"],
#     "features": ["calf body", "human face", "prophecy"],
#     "origin": ["japanese"],
#     "pose": ["standing on wobbly legs in a cowshed, speaking"],
#     "race": ["kudan"],
#     "role": ["prophet"]}}
#  ]}
# ///
