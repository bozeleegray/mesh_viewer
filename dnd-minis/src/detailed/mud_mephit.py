"""Mud Mephit, Small, 25 mm base: a slouching, sulky imp of wet mud squatting on a slick boulder at the
edge of a sucking mud pool, bat wings sagging half open, the right arm raised with a dripping ball of
mud ready to throw, the left hanging toward the pool. Mud drips in heavy gobs from its chin and
elbows, and splatters dot the stone around it.

Body on the Steam / Ice Mephit and Imp kit (`imp._Limb`, `imp._hand`, `imp._foot`, `imp._wing`): the same
swept limbs and pose. Skin: thick, smeared and lumpy (`magma_mephit.crust_fn`, high amplitude, no
fissures). Mud: drips as teardrop chains (a sphere at the tip of a tapering neck); the mud ball as a
lumpy sphere with drips hanging off it.

Base (rocky): a flat mud pool with a raised, slumped rim, bubbles and splats, reeds and pebbles.

Engraved HP 27 (SRD 5.1 Mud Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n, _tip
from detailed.magma_mephit import crust_fn
from detailed.imp import _bend_out, _foot, _frame, _hand, _Limb, _perp, _wing
from detailed.parts import bezier_tube_ops

META = {"name": "Mud Mephit", "diam": 25.0, "size": "S", "height": 20.0, "color": (112, 88, 62)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["fists", "mud breath"], "gear": ["mud pool"], "armor": "none",
        "features": ["wings", "horns", "dripping mud", "open jaw", "claws", "mud pool"],
        "pose": "standing on a boulder, wings spread, a mud ball raised to throw"}
HEAD_TOP = None


def shard(ops, base, d, ln, r, k=0.08):
    """Ice shard: a tapering six-sided-looking prism (two crossed cones) ending in a point."""
    d = _n(d)
    tip = base + d * ln
    ops.append(("add", Cone(base, base + d * ln * 0.72, r, r * 0.85), k))
    ops.append(("add", Cone(base + d * ln * 0.72, tip, r * 0.85, _tip(0.12)), k * 0.5))


def puffs(ops, pts, r0, r1, noise, k=0.35):
    """Billowing puffs: overlapping displaced spheres along a polyline, swelling from r0 to r1."""
    n = len(pts)
    rng = np.random.default_rng(int(abs(np.asarray(pts[0]).sum()) * 100))
    for i, q in enumerate(pts):
        r = r0 + (r1 - r0) * i / max(n - 1, 1)
        q = np.asarray(q, float)
        ops.append(("add", Displace(Sphere(q, r), noise, 0.25), k))
        for _ in range(3):  # cumulus lobes
            d = rng.normal(size=3)
            d = d / np.linalg.norm(d)
            ops.append(("add", Displace(Sphere(q + d * r * 0.75, r * rng.uniform(0.5, 0.7)), noise, 0.25), k * 0.6))


def drip(ops, top, ln, r, k=0.12):
    """A hanging gob of mud: a tapering neck down from `top` ending in a round drop."""
    tip = top - np.array([0, 0, ln])
    ops.append(("add", Cone(top, tip, r * 0.8, r * 0.55), k))
    ops.append(("add", Sphere(tip - np.array([0, 0, r * 0.2]), r), k * 0.6))


def build(seed=1347):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 26.0), h)
    skin = crust_fn(seed, amp=0.11, crack=0.0, cell=0.8)
    cloud = crust_fn(seed + 3, amp=0.22, crack=0.0, cell=0.7)
    rock = crust_fn(seed + 7, amp=0.22, crack=0.0, cell=1.6)
    up = np.array([0, 0, 1.0])
    # ---- the boulder
    T = H + 3.0
    ops = OpList()
    ops.add(Displace(Ellipsoid((0.2, 0.4, H + 0.9), (5.4, 4.8, 2.2)), rock, 0.3), 0.0)
    ops.add(Displace(Ellipsoid((-2.6, 2.6, H + 1.6), (2.4, 2.2, 1.6)), rock, 0.3), 0.8)
    ops.add(Displace(Ellipsoid((3.0, -1.6, H + 0.8), (2.0, 2.2, 1.3)), rock, 0.3), 0.8)
    f.apply_ops(ops.ops)
    # ---- torso: upright, heavier than the imp
    pelvis = np.array([0.0, 0.7, T + 5.0])
    belly = np.array([0.0, 0.1, T + 6.4])
    chest = np.array([0.0, -0.3, T + 8.3])
    neck = np.array([0.0, -0.8, T + 9.9])
    hc = np.array([0.0, -1.3, T + 11.4])
    Mc = rot_matrix(-12, 0, 0)
    ops = OpList()
    ops.add(Displace(Ellipsoid(pelvis, (1.5, 1.25, 1.15), rot_matrix(-15, 0, 0)), skin, 0.2), 0.0)
    ops.add(Displace(Ellipsoid(belly, (1.4, 1.3, 1.3)), skin, 0.2), 0.6)
    ops.add(Displace(Ellipsoid(chest, (1.8, 1.3, 1.65), Mc), skin, 0.2), 0.6)
    for sx in (-1, 1):
        ops.add(Displace(Ellipsoid(chest + np.array([sx * 0.8, -0.85, 0.4]), (0.75, 0.42, 0.6), Mc), skin, 0.2), 0.3)  # pectorals
        ops.add(Displace(Ellipsoid(chest + np.array([sx * 1.6, 0.05, 0.85]), (0.7, 0.7, 0.62)), skin, 0.2), 0.35)  # shoulders
    ops.add(Cone(chest + np.array([0, -0.2, 1.1]), neck, 0.85, 0.6), 0.4)
    ops.add(Cone(neck, hc + np.array([0, 0.5, -0.9]), 0.6, 0.66), 0.3)
    f.apply_ops(ops.ops)
    # ---- legs: digitigrade, planted on the rock, the right a half step back
    ops = OpList()
    legs = {1: (np.array([1.7, -1.7, T + 3.1]), np.array([1.65, 0.5, T + 1.25]), np.array([1.85, -1.2, T + 0.25])),
            -1: (np.array([-1.7, -0.9, T + 3.0]), np.array([-1.6, 1.4, T + 1.3]), np.array([-1.8, -0.3, T + 0.2]))}
    for sx, (knee, hock, ball) in legs.items():
        hip = pelvis + np.array([sx * 1.1, -0.2, -0.25])
        ok = _bend_out(hip, knee, hock)
        th = _n(knee - hip)
        sh_d = _n(hock - knee)
        ops.add(Displace(_Limb(hip, knee, ok, [(0.0, 1.0, 0.98, -0.05), (0.3, 0.9, 0.95, 0.1), (0.7, 0.64, 0.66, 0.05),
                                               (1.0, 0.52, 0.5, -0.03)]), skin, 0.2), 0.4)
        ops.add(Ellipsoid(knee + ok * 0.32 - th * 0.08, (0.32, 0.22, 0.36), _frame(_n(th - sh_d), ok)), 0.12)
        fs = _perp(ok, sh_d)
        ops.add(Displace(_Limb(knee, hock, fs, [(0.0, 0.55, 0.52, 0.0), (0.25, 0.5, 0.62, -0.15), (0.6, 0.4, 0.44, -0.06),
                                                (1.0, 0.38, 0.36, 0.0)]), skin, 0.2), 0.25)
        _foot(ops, hock, ball, (sx * 0.15, -1.0, 0), T - 0.15, toe_r=config.fdm_pick(0.36, 0.5))
    f.apply_ops(ops.ops)
    # ---- arms
    ops = OpList()
    sR, sL = chest + np.array([-1.6, 0.0, 0.8]), chest + np.array([1.6, 0.0, 0.8])
    eR, wR = np.array([-3.1, -1.5, T + 10.1]), np.array([-3.0, -3.6, T + 11.6])  # flung up and forward
    eL, wL = np.array([3.3, 0.9, T + 7.4]), np.array([3.8, 0.4, T + 5.4])  # swept down and back
    for s0, e, w in ((sR, eR, wR), (sL, eL, wL)):
        out = _bend_out(s0, e, w)
        ops.add(Displace(_Limb(s0, e, -out, [(0.0, 0.62, 0.62, 0.0), (0.3, 0.54, 0.56, 0.04), (0.6, 0.46, 0.5, 0.06),
                                             (1.0, 0.42, 0.38, -0.02)]), skin, 0.2), 0.25)
        ops.add(Displace(_Limb(e, w, -out, [(0.0, 0.42, 0.4, 0.0), (0.25, 0.48, 0.44, 0.05), (0.6, 0.38, 0.35, 0.02),
                                            (1.0, 0.34, 0.3, 0.0)]), skin, 0.2), 0.2)
        oc = _perp(out, _n(w - e))
        ops.add(Ellipsoid(e + oc * 0.28, (0.28, 0.26, 0.32), _frame(_n(_n(w - e) + _n(s0 - e)), oc)), 0.1)  # elbow
    _hand(ops, wR, np.array([0.0, -0.7, 0.55]), np.array([0.1, 0.2, 1.0]), s=1.05, spread=20.0, curl=40.0)
    _hand(ops, wL, np.array([0.15, -0.3, -1.0]), np.array([-1.0, 0.2, 0.0]), s=1.05, spread=12.0, curl=30.0)
    f.apply_ops(ops.ops)
    rf = config.r_feature
    # a dripping ball of mud in the raised claws, gobs hanging from the elbows
    rf_ = config.r_feature
    iops = []
    grip = wR + np.array([0.0, -0.6, 1.0])
    iops.append(("add", Displace(Sphere(grip, 1.05), cloud, 0.25), 0.3))
    for k_ in range(3):
        a = 2 * math.pi * k_ / 3 + 0.4
        drip(iops, grip + np.array([math.cos(a) * 0.6, math.sin(a) * 0.6, -0.7]), 0.9 + 0.3 * k_, rf_(0.42))
    for e in (eR, eL):
        drip(iops, e + np.array([0, 0.2, -0.3]), 1.0, rf_(0.45))
    f.apply_ops(iops)
    # ---- head: an icy skull, brow ridge, deep cold eyes, open jaw hung with icicles, stubby horns
    hf = _n(np.array([0.1, -1.0, 0.1]))
    sd = _n(np.cross(hf, up))
    hu = np.cross(sd, hf)
    P = lambda q: hc + sd * q[0] + (-hf) * q[1] + hu * q[2]  # noqa: E731  local: x side, y back (+), z up
    M = np.stack([sd, -hf, hu], 1)
    ops = []
    ops.append(("add", Displace(Ellipsoid(P((0, 0.1, 0.25)), (1.25, 1.3, 1.25), M), skin, 0.2), 0.0))  # cranium
    ops.append(("add", Displace(Ellipsoid(P((0, -0.8, 0.35)), (1.15, 0.55, 0.4), M), skin, 0.2), 0.3))  # brow ridge
    ops.append(("add", Ellipsoid(P((0, -0.95, -0.35)), (0.75, 0.7, 0.55), M), 0.35))  # snout
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 0.8, -0.5, -0.3)), (0.45, 0.55, 0.45), M), 0.3))  # cheekbones
    Rj = rot_matrix(28, 0, 0)
    jaw_c = P((0, -0.7, -0.95))
    ops.append(("add", Ellipsoid(jaw_c + M @ (Rj @ np.array([0, -0.3, -0.25])), (0.7, 0.85, 0.32), M @ Rj), 0.3))  # dropped jaw
    f.apply_ops(ops)
    f.sub(Ellipsoid(P((0, -1.25, -0.7)), (0.55, 0.5, 0.3), M), k=0.08)  # gaping mouth
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.45, -1.2, 0.12)), 0.3), k=0.08)  # deep sockets
        f.add(Sphere(P((sx * 0.45, -1.0, 0.1)), config.r_feature(0.22)), k=0.05)  # cold glinting eyes
        for k_ in range(2):  # fangs
            x = sx * (0.22 + 0.2 * k_)
            f.add(Cone(P((x, -1.3, -0.45)), P((x, -1.38, -0.78)), config.r_feature(0.16), _tip(0.07)), k=0.03)
        # stubby horns curving back
        f.apply_ops(bezier_tube_ops(P((sx * 0.7, -0.4, 1.05)), P((sx * 1.15, 0.1, 1.65)), P((sx * 1.2, 0.9, 1.9)),
                                    0.36, _tip(0.12), n=7, k=0.15))
    # mud dripping off the chin and slumped over the scalp
    cops = []
    cops.append(("add", Displace(Ellipsoid(P((0, 0.4, 1.0)), (1.2, 1.25, 0.6), M), cloud, 0.2), 0.4))
    for x in (-0.3, 0.25):
        drip(cops, P((x, -1.1, -1.2)), 0.8 + abs(x), config.r_feature(0.4))
    f.apply_ops(cops)
    # ---- wings, spread
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.9, 1.1, 1.0])
        bones, mem = _wing(sx, sh, pelvis + np.array([sx * 1.1, 0.8, 0.3]), skin)
        f.apply_ops(mem + bones)
    # ---- ground: a mud pool lapping the boulder, a slumped rim, bubbles, splats, reeds and pebbles
    pc = np.array([5.6, -5.6])
    gops = [("add", Displace(Ellipsoid((pc[0], pc[1], H + 0.1), (4.0, 3.2, 0.9)), rock, 0.25), 0.4)]  # mineral rim
    f.apply_ops(gops)
    f.sub(Ellipsoid((pc[0], pc[1], H + 1.0), (3.2, 2.5, 1.0)), k=0.3)  # pool hollow
    wl = H + 0.55
    f.add(Ellipsoid((pc[0], pc[1], wl - 0.3), (3.3, 2.6, 0.6)), k=0.1)
    X0, Y0, Z0 = f.grid()
    inpool = ((X0 - pc[0]) / 3.1) ** 2 + ((Y0 - pc[1]) / 2.4) ** 2 < 1.0
    f.d = np.where(inpool & (Z0 > wl) & (Z0 < wl + 1.5), np.maximum(f.d, Z0 - wl), f.d).astype(np.float32)  # flat water surface
    gops = []
    for _ in range(9):  # bubbles on the surface
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.3, 2.0)
        q = np.array([pc[0] + r * math.cos(a), pc[1] + r * math.sin(a) * 0.8, wl])
        gops.append(("add", Sphere(q, rng.uniform(0.32, 0.5)), 0.05))
    for c in ((-7.6, 4.6), (-3.0, -8.8), (8.6, 4.0)):  # splats of mud on the stone
        q = np.array([c[0], c[1], H + 0.05])
        gops.append(("add", Ellipsoid(q, (1.0, 0.8, 0.25)), 0.2))
        for j in range(4):
            a = 2 * math.pi * j / 4 + 0.3
            gops.append(("add", Sphere(q + np.array([math.cos(a) * 1.2, math.sin(a) * 1.0, 0.0]), 0.36), 0.1))
    for c in ((9.4, -1.0), (8.8, -2.4), (1.8, -9.6)):  # reeds at the pool edge
        q = np.array([c[0], c[1], H])
        for j in range(3):
            d = _n(np.array([rng.normal() * 0.25, rng.normal() * 0.25, 1.0]))
            gops.append(("add", Cone(q, q + d * rng.uniform(2.6, 3.8), 0.36, config.r_feature(0.3)), 0.1))
    for c, r in (((-8.6, -2.4), 0.6), ((-1.0, 9.2), 0.65), ((8.4, 5.0), 0.7)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.25, r, r * 0.8)), rock, 0.3), 0.15))
    f.apply_ops(gops)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc + np.array([0, 0.3, 0]), (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mud_mephit.py",
#  "items": [
#   {"id": "detail:mud_mephit", "name": "Mud Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/mud_mephit.jpg", "hp": 27, "armor_class": 11, "challenge": 0.25, "stat_block": "Mud Mephit (Monster Manual 2014)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["claws", "dripping mud", "horns", "mud pool", "open jaw", "wings"],
#     "gear": ["mud pool"],
#     "immunity": ["poison"],
#     "pose": ["standing on a boulder, wings spread, a mud ball raised to throw"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "weapons": ["fists", "mud breath"]}}
#  ]}
# ///
