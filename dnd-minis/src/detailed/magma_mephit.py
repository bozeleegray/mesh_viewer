"""Magma Mephit, Small, 25 mm base: an impish creature of molten rock standing on a cooling lava
boulder, bat wings spread wide, the right arm flung up and forward with a glob of burning magma in its
palm, ready to hurl, the left arm swept down and back, a stream of magma pouring from its fingers onto
the rock. Its jaw hangs open in a cackle with molten spittle drooling from the lip, eyes burn deep in
their sockets and a crown of fire licks up off its scalp between two stubby horns.

Body on the Imp kit's swept limbs, hands, digitigrade feet and bat wings (`imp._Limb`, `imp._hand`,
`imp._foot`, `imp._wing`), heavier and upright. Skin: a crust of cooled rock (`crust`): a slabby,
lumpy displacement broken by a network of deep fissures where the molten interior glows through,
the fissures following the ridges of a noise field so they branch and join like cracked lava.
Molten drips hang from the elbows and the chin.

Base (rocky): the boulder is a lumpy lava rock with the same cracked crust; around it ropy coils of
pahoehoe, a lava pool where the stream lands and splashes up, and clinker lumps.

Detail pass: the flame crown swept back like a mane, long and short licks alternating, some forked;
the drool as thin strings from the corners of the mouth ending in drops (it read as a tongue); the
boulder and the wing membranes cut by a polygonal cooling-crack network (`cooling_cracks`: the edges
of a Worley cell pattern; resin) so the wings read as cooling rock, not imp leather; bolder pahoehoe
rope arcs. Thin fraction down from 0.97% to 0.61%.

Engraved HP 22 (SRD 5.1 Magma Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n, _tip
from detailed.flameskull import lick
from detailed.imp import _bend_out, _flame_ops, _foot, _frame, _hand, _Limb, _perp, _wing
from detailed.parts import bezier_tube_ops

META = {"name": "Magma Mephit", "diam": 25.0, "size": "S", "height": 20.0, "color": (92, 74, 66)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["magma glob", "fire breath"], "gear": ["lava rock"], "armor": "none",
        "features": ["wings", "horns", "cracked crust", "flame crown", "open jaw", "claws", "dripping magma"],
        "pose": "standing on a boulder, wings spread, hurling magma"}
HEAD_TOP = None


def crust_fn(seed, amp=0.12, crack=0.14, cell=1.1):
    """Displacement for a cracked lava crust: slabby lumps plus fissures along the zero set of a noise field."""
    n1, n2, n3 = Noise3(cell, seed), Noise3(cell * 0.55, seed + 1), Noise3(0.3, seed + 2)

    def fn(X, Y, Z):
        lump = amp * np.clip(n1(X, Y, Z) * 1.6, -1, 1) * 0.5 + 0.02 * n3(X, Y, Z)
        a = np.abs(n2(X, Y, Z))
        fiss = crack * np.clip(1.0 - a / 0.09, 0.0, 1.0)
        return lump + fiss
    return fn


def cooling_cracks(seed, lo, hi, cell=1.5, width=0.13, depth=0.22, lump=0.1):
    """Displacement for cooled lava: a polygonal network of cracks (the edges of a Worley cell pattern,
    where the nearest two seed points are almost equidistant) over gently domed slabs."""
    from scipy.spatial import cKDTree
    rng = np.random.default_rng(seed)
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    n = int(np.prod((hi - lo) / cell)) + 8
    pts = lo + rng.uniform(0, 1, (n, 3)) * (hi - lo)
    tree = cKDTree(pts)
    nl = Noise3(cell * 1.3, seed + 3)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, _ = tree.query(Q, k=2)
        edge = (d[:, 1] - d[:, 0]).reshape(X.shape)
        crack = depth * np.clip(1.0 - edge / width, 0.0, 1.0) ** 2 if width > 0 else 0.0 * edge  # soft-lipped V
        dome = -lump * np.clip(edge / cell, 0.0, 1.0)  # slab centres bulge a little
        return crack + dome + 0.03 * nl(X, Y, Z)
    return fn


def build(seed=1313):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 26.0), h)
    skin = crust_fn(seed, amp=0.1, crack=config.fdm_pick(0.12, 0.0))
    rock = crust_fn(seed + 7, amp=0.22, crack=config.fdm_pick(0.2, 0.0), cell=1.6)
    cool = cooling_cracks(seed + 9, (-6.5, -6, H - 1.5), (6.5, 6.5, H + 4.0), cell=1.6,
                          width=config.fdm_pick(0.22, 0.0), depth=config.fdm_pick(0.18, 0.0))  # the boulder: a cooling-crack network
    up = np.array([0, 0, 1.0])
    # ---- the boulder
    T = H + 3.0
    ops = OpList()
    ops.add(Displace(Ellipsoid((0.2, 0.4, H + 0.9), (5.4, 4.8, 2.2)), cool, 0.3), 0.0)
    ops.add(Displace(Ellipsoid((-2.6, 2.6, H + 1.6), (2.4, 2.2, 1.6)), cool, 0.3), 0.8)
    ops.add(Displace(Ellipsoid((3.0, -1.6, H + 0.8), (2.0, 2.2, 1.3)), cool, 0.3), 0.8)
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
    # the magma glob in the raised palm, flaming
    nfl = Noise3(0.4, seed + 4)
    glob = wR + np.array([0.0, -0.7, 0.95])
    f.add(Displace(Sphere(glob, 0.95), lambda X, Y, Z: 0.12 * nfl(X, Y, Z), 0.12), k=0.25)
    f.apply_ops(_flame_ops(glob + np.array([0, 0, 0.4]), 0.85, rng, nfl))
    # the stream pouring from the left fingers onto the rock, landing in a splash
    src = wL + np.array([0.1, -0.4, -1.3])
    land = np.array([4.2, -0.6, H + 0.4])
    stream = bezier_tube_ops(src, src + np.array([0.5, -0.5, -1.5]), land + np.array([0, 0, 0.6]), 0.45, 0.9, n=12, k=0.3)
    f.apply_ops([(op, Displace(p, lambda X, Y, Z: 0.16 * nfl(X * 1.6, Y * 1.6, Z * 0.6), 0.16), k) for op, p, k in stream])
    for t in (0.35, 0.6):  # blobs swelling and slumping down the stream
        q = (1 - t) ** 2 * src + 2 * (1 - t) * t * (src + np.array([0.5, -0.5, -1.5])) + t * t * (land + np.array([0, 0, 0.6]))
        f.add(Ellipsoid(q + np.array([0.2, -0.1, -0.2]), (0.7, 0.65, 0.9)), k=0.3)
    f.add(Displace(Ellipsoid(land + np.array([0, 0, 0.1]), (1.4, 1.2, 0.45)), lambda X, Y, Z: 0.1 * nfl(X, Y, Z), 0.1), k=0.4)
    for k_ in range(5):  # splash tongues
        a = 2 * math.pi * k_ / 5 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0.0])
        fops = []
        lick(fops, land + d * 0.9 + np.array([0, 0, 0.3]), d * 0.6 + up, rng.uniform(0.9, 1.4), config.r_feature(0.42),
             rng, curl=(d[0] * 0.6, d[1] * 0.6, 1.0), fork=False, n=6)
        f.apply_ops(fops)
    # molten drips from the elbows
    for e in (eR, eL):
        p0 = e + np.array([0, 0.25, -0.35])
        f.apply_ops([("add", Cone(p0, p0 - np.array([0, 0, 0.9]), config.r_feature(0.32), config.r_feature(0.22)), 0.12),
                     ("add", Sphere(p0 - np.array([0, 0, 1.05]), config.r_feature(0.34)), 0.12)])
    # ---- head: a rocky skull, brow ridge, deep burning eyes, open jaw drooling magma, stubby horns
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
        f.add(Sphere(P((sx * 0.45, -1.0, 0.1)), config.r_feature(0.22)), k=0.05)  # burning eyes
        for k_ in range(2):  # fangs
            x = sx * (0.22 + 0.2 * k_)
            f.add(Cone(P((x, -1.3, -0.45)), P((x, -1.38, -0.78)), config.r_feature(0.16), _tip(0.07)), k=0.03)
        # stubby horns curving back
        f.apply_ops(bezier_tube_ops(P((sx * 0.7, -0.4, 1.05)), P((sx * 1.15, 0.1, 1.65)), P((sx * 1.2, 0.9, 1.9)),
                                    0.36, _tip(0.12), n=7, k=0.15))
    # molten drool from the lip down onto the chest
    # molten drool: thin strings stretching from the corners of the open mouth, each ending in a drop
    for sx, ln in ((-1, 1.3), (1, 0.9)):
        lip = P((sx * 0.42, -1.15, -0.95))
        end = lip + np.array([sx * 0.15, -0.1, -ln])
        f.apply_ops(bezier_tube_ops(lip, lip + np.array([sx * 0.05, -0.2, -ln * 0.5]), end,
                                    config.r_feature(0.2), config.r_feature(0.18), n=6, k=0.1))
        f.add(Sphere(end + np.array([0, 0, -0.15]), config.fdm_pick(0.34, 0.55)), k=0.12)
    # crown of fire licking up off the scalp
    fops = []
    for i in range(10):  # licks swept back off the scalp like a mane of fire, long and short alternating
        a = math.pi * (0.12 + 0.76 * i / 9) + rng.uniform(-0.08, 0.08)
        q = P((1.0 * math.cos(a), 0.1 + 0.5 * math.sin(a) + rng.uniform(0, 0.5), 1.0 + 0.25 * math.sin(a)))
        d = _n(np.array([math.cos(a) * 0.45, 0.0, 0.75]) + (-hf) * 0.9)
        ln = (2.6 if i % 2 else 1.5) * rng.uniform(0.8, 1.2)
        lick(fops, q, d, ln, config.r_feature(0.5), rng, curl=-hf * 1.0 + up * 0.35, fork=(i % 3 == 0), n=8)
    f.apply_ops(fops)
    # ---- wings, spread
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.9, 1.1, 1.0])
        # the membranes take a shallow cooling-crack network, so they read as cooling rock, not imp leather
        wing_skin = cooling_cracks(seed + 20 + sx, sh + np.array([-9, -3, -3]), sh + np.array([9, 7, 10]), cell=1.1,
                                   width=config.fdm_pick(0.16, 0.0), depth=config.fdm_pick(0.08, 0.0), lump=0.03)
        bones, mem = _wing(sx, sh, pelvis + np.array([sx * 1.1, 0.8, 0.3]), skin)
        if not config.FDM:
            mem = [(op, Displace(p_, wing_skin, 0.1), k_) for op, p_, k_ in mem]
        f.apply_ops(mem + bones)
    # ---- ground: pahoehoe ropes, clinker
    gops = []
    for cx, cy, a0, n in ((-6.8, -4.8, 0.6, 4), (6.6, 5.0, 3.6, 4), (-5.8, 6.6, 5.0, 3)):
        for j in range(n + 1):
            r = 0.8 + 0.62 * j
            pts = [np.array([cx + r * math.cos(a0 + t), cy + r * math.sin(a0 + t), H + 0.05])
                   for t in np.linspace(-1.1, 1.1, 7)]
            for q0, q1 in zip(pts[:-1], pts[1:]):
                gops.append(("add", Cone(q0 + np.array([0, 0, 0.12]), q1 + np.array([0, 0, 0.12]), config.r_feature(0.42)), 0.15))
    for c, r in (((7.8, -5.2), 0.7), ((-8.6, 1.4), 0.6), ((2.4, 9.2), 0.65), ((-2.6, -9.2), 0.5), ((8.8, 0.8), 0.45)):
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
    """Top of the head (through the flame crown) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/magma_mephit.py",
#  "items": [
#   {"id": "detail:magma_mephit", "name": "Magma Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/magma_mephit.jpg", "hp": 22, "armor_class": 11, "challenge": 0.5, "stat_block": "Magma Mephit (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "slashing"],
#     "environment": ["caves", "mountain", "plane-of-earth", "plane-of-fire", "underdark"],
#     "features": ["claws", "cracked crust", "dripping magma", "flame crown", "horns", "open jaw", "wings"],
#     "gear": ["lava rock"],
#     "immunity": ["fire", "poison"],
#     "pose": ["standing on a boulder, wings spread, hurling magma"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "vulnerability": ["cold"],
#     "weapons": ["fire breath", "magma glob"]}}
#  ]}
# ///
