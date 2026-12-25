"""Dretch, Small, 25 mm base: the lowest of demons, a squat, pot-bellied, hunched thing with spindly
limbs, shambling forward through a festering pit, one long-clawed hand dragging on the ground, the other
raised to scratch, its bald, lumpy head thrust forward with the slack mouth hanging open on stubby fangs,
a cloud of fetid gas welling up round its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) at Small
scale: a huge pot belly sagging over the groin, with a navel and a fold under it, a hunched back with knobs of
spine, thin arms and legs, knobbly knees and elbows, splayed three-toed feet. Hands: long, filthy claws
(`ghoul._hand`). Head: bald and lumpy, a low brow, beady sunken eyes, a snub nose with flared nostrils, big
ragged ears, a slack hanging jaw with long fangs, drool. Skin: blotchy and mottled, irregular warts, weeping
sores and creases (resin).

Base (earth): a festering pit: the fetid cloud in billowing heaps with gas rising off them, bones, broken pot
shards, a rag, a puddle of filth with bubbles.

Engraved HP 18 (SRD 5.1 Dretch).

Conventions: millimetres, Z up, the dretch faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.folk import Torus
from detailed.canine import _n, _tip
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bone_ops

META = {"name": "Dretch", "diam": 25.0, "size": "S", "height": 18.0, "color": (128, 112, 96)}
TAGS = {"category": "monster", "race": "dretch", "creature_type": "fiend", "role": "minion",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["pot belly", "fangs", "fetid cloud", "warts", "ragged ears"], "pose": "shambling, claw dragging"}
HEAD_TOP = None


def _fz(ax):
    """Rotation whose local Z axis is ax."""
    z = _n(ax)
    x = _n(np.cross((0, 0, 1) if abs(z[2]) < 0.9 else (1, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def build(seed=1818):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.72, "pelvis": (0.0, 0.8, Z(8.0)), "pelvis_rot": (10, 0, 4), "chest_rot": (28, 0, 6),
            "head_rot": (-30, 0, -10), "span_mul": 0.9, "head_scale": 1.0, "leg_mul": 0.85, "arm_mul": 1.25,
            "ankle": {-1: (-2.4, 2.4, Z(1.3)), 1: (2.2, -1.4, Z(1.3))},
            "toe": {-1: (-0.4, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.6, -1.0, 0.0)},
            "hand": {-1: (-4.6, -4.6, Z(1.6)), 1: (4.4, -3.8, Z(13.0))},
            "elbow_pole": {-1: (-0.8, 0.5, 0.0), 1: (1.0, 0.3, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.3, chest_mul=0.95)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pp((0, -1.9, 1.7)), np.array([3.9, 3.7, 3.5]) * s, J["Rp"]), 1.0))  # a huge pot belly
    ops.append(("add", Ellipsoid(Pp((0, -2.5, -0.1)), np.array([3.3, 2.8, 1.9]) * s, J["Rp"] @ rot_matrix(-12, 0, 0)), 0.6))  # sagging over the groin
    ops.append(("add", Ellipsoid(Pc((0, 1.2, 1.2)), np.array([2.8, 1.6, 2.2]) * s, J["Rc"]), 0.8))  # hunch
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.7, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.75)
        ops += [("add", Sphere(J[("elbow", sx)], 0.75 * s), 0.2), ("add", Sphere(J[("knee", sx)], 0.95 * s), 0.25)]
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(0.45)]) + tf * 1.1
        ops += [("add", Cone(an, ball, 0.55, 0.5), 0.2)]
        for a in (-1, 0, 1):
            d = _n(tf + sd * a * 0.55)
            ops += [("add", Cone(ball, ball + d * 1.1, 0.34, 0.3), 0.1),
                    ("add", Cone(ball + d * 1.1, ball + d * 1.7 + np.array([0, 0, -0.3]), 0.28, rf(0.22)), 0.05)]
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.1)
    ops += hb
    det += hd
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        palm = np.array([0, 0.2, -1.0]) if sx == -1 else np.array([0.3, -1.0, 0.2])
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), palm, s=0.95, spread=22.0, curl=36.0, talon=1.05)  # long, filthy claws
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(20.0)), h)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.5)  # blotchy, mottled skin
    Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    n1, n2 = Noise3(0.9, seed + 1), Noise3(0.35, seed + 2)
    f.d[idx] = (f.d[idx] + 0.06 * n1(Pq[:, 0], Pq[:, 1], Pq[:, 2]) + config.fdm_pick(0.03, 0.0) * n2(Pq[:, 0], Pq[:, 1], Pq[:, 2])).astype(np.float32)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    # ---- face: low brow, beady eyes, snub nose, ragged ears, slack fanged mouth, drool
    f.add(E((0, -1.95, 0.45), (1.35, 0.42, 0.35)), k=0.3)
    f.add(E((0, -2.35, -0.6), (0.55, 0.4, 0.38)), k=0.2)
    f.add(E((0, -1.75, -1.95), (1.0, 0.75, 0.5)), k=0.3)  # a slack, hanging jaw
    f.sub(E((0, -2.2, -1.55), (0.9, 0.4, 0.42)), k=0.08)  # the mouth hanging open
    for sx in (-1, 1):  # beady eyes sunk under the low brow
        ec = P((sx * 0.55, -2.05, 0.05))
        f.sub(Sphere(ec, 0.34 * hs), k=0.06)
        f.add(Sphere(ec + J["Rh"] @ np.array([0, -0.08, 0]) * hs, 0.2 * hs), k=0.02)
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.24, -2.65, -0.65)), rf(0.16)), k=0.03)  # nostrils
        f.add(Cone(P((sx * 0.45, -2.08, -1.22)), P((sx * 0.4, -2.15, -1.8)), rf(0.22), _tip(0.09)), k=0.03)  # upper fangs
        f.add(Cone(P((sx * 0.62, -2.0, -1.95)), P((sx * 0.6, -2.08, -1.45)), rf(0.2), _tip(0.09)), k=0.03)  # crooked lower fangs
        f.add(Ellipsoid(P((sx * 2.1, 0.2, -0.1)), np.array([0.35, 0.9, 1.1]) * hs, J["Rh"]), k=0.2)  # ragged ears
        f.sub(Sphere(P((sx * 2.3, 0.6, 0.7)), 0.35 * hs), k=0.05)  # a notch torn out
    for j in range(10):  # lumps on the bald scalp
        a, b = rng.uniform(0, 2 * math.pi), rng.uniform(0.2, 1.2)
        q = P((1.9 * math.cos(a) * math.cos(b), 0.3 + 2.0 * math.sin(a) * math.cos(b), 0.2 + 2.0 * math.sin(b)))
        f.add(Sphere(q, rf(rng.uniform(0.3, 0.45))), k=0.15)
    lip = P((0.2, -2.15, -1.9))
    f.add(Cone(lip, lip + np.array([0, -0.1, -1.4]), rf(0.24), rf(0.2)), k=0.08)  # drool
    f.add(Sphere(lip + np.array([0, -0.1, -1.5]), rf(0.32)), k=0.05)  # a drip gathering
    # ---- belly navel and fold, spine knobs, warts
    f.sub(Sphere(Pp((0, -4.6, 2.0)), 0.3), k=0.05)
    f.sub(Ellipsoid(Pp((0, -3.2, -0.6)), np.array([2.2, 0.4, 0.15]) * s, J["Rp"]), k=0.1)
    for j in range(6):
        q = J["chest"] + J["Rc"] @ (np.array([0, 0.8, 2.2 - 0.9 * j]) * s)
        tp = f.surface_point(q, J["Rc"] @ np.array([0, 1.0, 0.2]), t_max=4.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.4)), k=0.15)
    origins = [J["chest"], J["pelvis"]]
    for n_ in range(34):  # irregular warts, weeping sores (resin), and skin folds
        o = origins[rng.integers(2)]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(o, d, t_max=6.0)
        if tp is None or tp[2] < Z(3.0):
            continue
        if n_ % 3 == 0 and not config.FDM:
            f.add(Ellipsoid(tp - d * 0.1, (0.55, 0.55, 0.3), _fz(d)), k=0.15)  # a swollen sore
            f.sub(Sphere(tp + d * 0.12, 0.22), k=0.08)  # its weeping pit
        else:
            r_ = rf(rng.uniform(0.28, 0.42))
            f.add(Ellipsoid(tp - d * 0.08, (r_ * 1.3, r_, r_ * 0.8), rot_matrix(*rng.uniform(0, 180, 3))), k=0.1)
    if not config.FDM:
        for sx in (-1, 1):  # folds of skin creasing the flanks of the belly and the neck
            for j in range(3):
                f.sub(Ellipsoid(Pp((sx * 3.1, -0.9 + 0.35 * j, 0.7 + 0.9 * j)), np.array([0.12, 1.0, 0.18]) * s, J["Rp"] @ rot_matrix(0, 0, sx * 25)), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- the fetid cloud in rolling puffs round its feet, a filth puddle with bubbles, bones
    gops = []
    nb = Noise3(1.0, seed + 5)
    for j in range(11):  # the fetid cloud: billowing, noise-roughened heaps rolling round its feet
        a = 2 * math.pi * j / 11 + rng.uniform(-0.2, 0.2)
        r = rng.uniform(4.5, 8.0)
        c = np.array([r * math.cos(a), 0.4 + r * math.sin(a), Z(0.4)])
        for k_ in range(3):
            rr = rng.uniform(1.0, 1.7) * (1.0 - 0.2 * k_)
            q = c + np.array([rng.uniform(-0.8, 0.8), rng.uniform(-0.8, 0.8), 0.5 * k_ * rr])
            gops.append(("add", Displace(Ellipsoid(q, (rr * 1.15, rr, rr * 0.8)), lambda X, Y, Z_, rr=rr: 0.25 * rr * nb(X, Y, Z_), 0.25 * rr), 0.5))
        if j % 2 == 0:  # gas rising off it
            w0 = c + np.array([0, 0, 1.0])
            d2 = np.array([math.cos(a + 0.8), math.sin(a + 0.8), 0.0])
            for k_, (rr, dz) in enumerate(((0.95, 0.9), (0.72, 1.75))):  # gas rising off it in shrinking puffs
                q = w0 + d2 * 0.45 * (k_ + 1) + np.array([0, 0, dz])
                gops.append(("add", Displace(Ellipsoid(q, (rr * 1.1, rr, rr * 0.85)), lambda X, Y, Z_, rr=rr: 0.2 * rr * nb(X, Y, Z_), 0.2 * rr), 0.35))
    pc = np.array([6.6, -6.0, Z(0.05)])  # the filth puddle: bubbles swelling and a burst ring
    gops.append(("add", Ellipsoid(pc, (2.6, 2.0, 0.28)), 0.2))
    for j in range(5):
        a = rng.uniform(0, 2 * math.pi)
        gops.append(("add", Sphere(pc + np.array([1.4 * math.cos(a), 1.0 * math.sin(a), 0.22]), rng.uniform(0.3, 0.55)), 0.05))
    gops.append(("add", Torus(pc + np.array([-0.6, 0.3, 0.3]), (0, 0, 1), 0.5, 0.1), 0.03))
    gops += bone_ops((-9.0, -3.0, Z(0.4)), (-6.4, -7.2, Z(0.4)), r=0.38, knob=0.65)
    gops += bone_ops((3.0, -9.6, Z(0.35)), (5.2, -9.0, Z(0.35)), r=0.32, knob=0.5)
    for c_, ang in (((-3.0, -9.5), 20), ((-4.2, -8.6), 70), ((8.8, 3.6), -30)):  # broken pot shards
        q = np.array([c_[0], c_[1], Z(0.35)])
        gops.append(("add", Box(q, (0.9, 0.6, 0.32), 0.12, rot_matrix(rng.uniform(-15, 15), rng.uniform(-15, 15), ang)), 0.05))
    rg = np.array([-8.6, 4.2, Z(0.25)])  # a filthy rag
    gops.append(("add", Displace(Ellipsoid(rg, (1.8, 1.2, 0.32), rot_matrix(0, 0, 30)), lambda X, Y, Z_: 0.12 * np.sin(4.0 * X + 3.0 * Y), 0.13), 0.1))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (raised claw excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dretch.py",
#  "items": [
#   {"id": "detail:dretch", "name": "Dretch", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/dretch.jpg", "hp": 18, "armor_class": 11, "challenge": 0.25, "stat_block": "Dretch (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["fangs", "fetid cloud", "pot belly", "ragged ears", "warts"],
#     "immunity": ["poison"],
#     "pose": ["shambling, claw dragging"],
#     "race": ["dretch"],
#     "resistance": ["cold", "fire", "lightning"],
#     "role": ["minion"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
