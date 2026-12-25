"""Krampus, Medium, 25 mm base: the shaggy, horned winter demon of Alpine folklore striding through the
snow on goat legs, a bundle of birch switches raised to lash in its right hand and a length of heavy
chain swinging from its left, a wicker basket strapped on its back, its long tongue lolling from a
fanged goat-demon grin under two great curling horns.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`): a hunched, broad-shouldered
trunk under long shaggy fur (clumps of hanging locks over the shoulders, back, flanks and thighs), bare
clawed hands (`ghoul._hand` for the open hand, `human.fist_ops` round the switch), and goat legs: furry
haunches over long digitigrade shanks to cloven hooves. Head: a goat-demon face with a long muzzle, a
broad flat nose, a wide fanged mouth with a long tongue hanging out and down, slit eyes under a heavy
brow, long drooping ears and two great ridged horns curving back and out. Gear: chains looped round the
waist and hanging from the left hand (chains of torus links, alternating in orientation), a birch switch
(a bundle of thin twigs bound at the grip), and a wicker basket on its back (woven bands) on shoulder
straps, with a sack bulging out of it.

Base (earth): a snowy village lane: drifts, a cobble edge and a dropped sleigh bell.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Krampus", "diam": 25.0, "size": "M", "height": 24.0, "color": (96, 70, 58)}
TAGS = {"category": "monster", "race": "krampus", "creature_type": "fiend", "role": "brute",
        "weapons": ["birch switch", "chains"], "gear": ["basket", "sack", "chains"], "armor": "none",
        "features": ["horns", "fur", "goat legs", "hooves", "long tongue", "fangs", "claws"], "pose": "striding, switch raised"}
HEAD_TOP = None


def _chain(f, pts, link, rf):
    """Chain of torus links along a polyline, alternating orientation."""
    P = [np.asarray(p, float) for p in pts]
    seg = []
    for a, b in zip(P[:-1], P[1:]):
        L = float(np.linalg.norm(b - a))
        n = max(1, int(L / (link * 1.6)))
        seg += [a + (b - a) * (i / n) for i in range(n)]
    seg.append(P[-1])
    for i in range(len(seg) - 1):
        c = (seg[i] + seg[i + 1]) / 2
        d = _n(seg[i + 1] - seg[i])
        side = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.9 else np.cross(d, (1.0, 0, 0)))
        ax = side if i % 2 == 0 else np.cross(d, side)  # the link ring's axis, perpendicular to the chain
        f.add(Torus(c, ax, link * 0.75, rf(0.28)), k=0.03)


def build(seed=1205):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.088)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 1.2, Z(12.4)), "pelvis_rot": (10, 0, -8), "chest_rot": (24, 0, -10),
            "head_rot": (-28, 0, 12), "span_mul": 1.12, "head_scale": 0.9, "arm_mul": 1.1, "leg_mul": 1.0,
            "ankle": {-1: (-2.4, 4.2, Z(3.4)), 1: (2.4, -1.8, Z(3.2))},
            "toe": {-1: (-0.1, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-4.8, 1.6, Z(24.6)), 1: (5.6, -4.0, Z(12.2))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.3), 1: (1.0, 0.4, -0.4)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.2, chest_mul=1.15)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.15, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.2)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        hoof = np.array([an[0], an[1], Z(0.55)]) + tf * 1.3
        ops.append(("add", Cone(an, hoof, 0.62, 0.52), 0.2))
        for sg in (-1, 1):
            side = np.cross(tf, (0, 0, 1.0)) * sg * 0.34
            ops.append(("add", Cone(hoof + side, hoof + side + tf * 0.9 - np.array([0, 0, 0.15]), 0.44, 0.32), 0.08))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops)
    fur = crust_fn(seed, amp=0.18, crack=0.0, cell=0.7)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)
    # shaggy locks over the body and thighs
    chest, pel = J["chest"], J["pelvis"]
    for _ in range(46):
        c0 = chest if rng.random() < 0.6 else pel
        d = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.6]))
        if d[1] < -0.55 and c0 is chest:
            continue  # keep the chest front a bit clearer
        tp = f.surface_point(c0, d, t_max=7.0)
        if tp is None:
            continue
        ln = rng.uniform(1.2, 2.2)
        f.add(Cone(tp - d * 0.15, tp + d * 0.3 + np.array([0, 0, -ln]), 0.5, rf(0.24)), k=0.15)
    for sx in (-1, 1):
        kn = J[("knee", sx)]
        hp = J[("hip", sx)]
        for j in range(6):
            q = hp + (kn - hp) * (0.2 + 0.13 * j)
            d = _n(np.array([sx * 1.0, rng.uniform(-1, 1), 0]))
            f.add(Cone(q + d * 1.4, q + d * 1.6 + np.array([0, 0, -1.8]), 0.5, rf(0.24)), k=0.2)  # haunch fur
    # head: goat-demon
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(E((0, 0.3, 0.3), (1.8, 2.0, 1.8)), k=0.3)
    f.add(Cone(P((0, -0.8, -0.3)), P((0, -3.4, -0.8)), 1.3 * hs, 0.9 * hs), k=0.4)  # muzzle
    f.add(E((0, -3.3, -0.55), (0.85, 0.5, 0.5)), k=0.15)  # broad nose
    f.sub(Ellipsoid(P((0, -2.6, -1.35)), np.array([1.0, 0.9, 0.3]) * hs, Rh), k=0.08)  # open mouth
    tg = [P((0.1, -2.6, -1.35)), P((0.2, -3.3, -1.9)), P((0.35, -3.5, -2.9)), P((0.5, -3.2, -3.9))]
    f.add(Tube(tg, [0.45, 0.48, 0.45, 0.4]), k=0.1)  # long tongue lolling out
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.6, -2.8, -1.1)), P((sx * 0.58, -2.85, -1.6)), rf(0.3), rf(0.2)), k=0.03)  # fangs
        f.add(Cone(P((sx * 0.3, -1.6, 1.05)), P((sx * 1.35, -1.1, 0.85)), rf(0.36), rf(0.3)), k=0.12)  # brow
        f.add(Sphere(P((sx * 0.8, -1.55, 0.45)), 0.26 * hs), k=0.04)  # eyes
        f.add(Cone(P((sx * 1.5, 0.2, 0.1)), P((sx * 2.8, -0.2, -1.4)), 0.5, rf(0.28)), k=0.15)  # drooping ears
        ctrl = [P((sx * 0.9, -0.4, 1.6)), P((sx * 2.0, 0.6, 3.4)), P((sx * 3.4, 2.6, 3.6)), P((sx * 4.0, 3.4, 1.8)),
                P((sx * 3.8, 2.4, 0.6))]
        Q = [ctrl[0]]
        for a, b in zip(ctrl[:-1], ctrl[1:]):
            Q += [a + (b - a) * t for t in (0.5, 1.0)]
        rr = [max(0.95 * (1 - i / (len(Q) - 1)) ** 0.7, rf(0.24)) for i in range(len(Q))]
        f.add(Tube(Q, rr), k=0.15)  # great curling horn
    # hands: switch raised (right), open clawed hand with the chain (left)
    hr = J[("hand", -1)]
    sax = _n(np.array([0.3, 0.6, 0.75]))
    for op, q, k in sum(fist_ops(hr, sax, (-1.0, 0, 0), s=s * 1.1, rh=0.55), []):
        f.apply(q, op, k)
    for j in range(7):  # birch twigs fanning from the grip
        d = _n(sax + np.array([rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), rng.uniform(-0.1, 0.2)]))
        f.add(Cone(hr - sax * 0.8, hr + d * rng.uniform(5.0, 6.5), rf(0.3), rf(0.22)), k=0.05)
    f.add(Torus(hr + sax * 1.0, sax, 0.6, rf(0.26)), k=0.05)  # binding
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, 0.2, -1.0]), s=1.05, spread=20.0, curl=40.0, talon=1.0)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    hl = J[("hand", 1)]
    _chain(f, [hl + np.array([0, -0.3, -0.6]), hl + np.array([0.5, -1.2, -4.0]), np.array([hl[0] + 0.6, hl[1] - 1.0, Z(0.5)]),
               np.array([hl[0] - 1.6, hl[1] - 2.2, Z(0.45)])], 0.75, rf)
    upp = Rp @ np.array([0, 0, 1.0])
    waist = [pel + upp * 0.8 + Rp @ np.array([math.cos(a) * 2.9, math.sin(a) * 2.6, 0]) * s for a in np.linspace(0, 2 * math.pi, 15)]
    _chain(f, waist, 0.7, rf)
    # basket on the back, with a bulging sack
    upc, fwd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    bc = chest - fwd_c * 3.6 * s - upc * 1.4
    f.add(Cone(bc - upc * 2.2, bc + upc * 2.0, 1.9, 2.3), k=0.3)  # basket
    for j in range(5):
        f.add(Torus(bc + upc * (-1.9 + 0.9 * j), upc, 1.95 + 0.1 * j, rf(0.3)), k=0.04)  # woven bands
    f.add(Displace(Ellipsoid(bc + upc * 2.6, (1.8, 1.7, 1.3)), fur, 0.1), k=0.3)  # sack bulging out
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        f.add(Cone(sh + upc * 0.6, sh + fwd_c * 1.4 - upc * 2.4, rf(0.4), rf(0.4)), k=0.1)  # straps
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.3, 2.1))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # snowy lane: drifts, cobble edge, a sleigh bell
    snow = crust_fn(seed + 3, amp=0.18, crack=0.0, cell=1.4)
    gops = []
    for c, e in (((-5.0, 6.0), (4.0, 2.6, 0.9)), ((6.4, 4.0), (3.0, 3.6, 0.8)), ((-6.0, -6.0), (3.0, 2.0, 0.6))):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H), e), snow, 0.25), 0.4))
    for j in range(5):
        a = math.radians(-60 + 22 * j)
        q = np.array([math.cos(a) * 9.4, math.sin(a) * 9.4, H + 0.35])
        gops.append(("add", Box(q, np.array([0.9, 0.8, 0.45]), 0.25), 0.1))  # cobbles at the lane edge
    bc2 = np.array([-3.0, -8.6, H + 0.75])
    gops.append(("add", Sphere(bc2, 0.85), 0.05))  # sleigh bell
    gops.append(("sub", Box(bc2 + np.array([0, -0.6, -0.1]), np.array([0.7, 0.4, 0.1]), 0.05), 0.03))  # its slot
    gops.append(("add", Torus(bc2 + np.array([0, 0, 0.85]), (1.0, 0, 0), 0.35, rf(0.22)), 0.03))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the skull above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/krampus.py",
#  "items": [
#   {"id": "detail:krampus", "name": "Krampus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/krampus.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["arctic", "mountain", "urban"],
#     "features": ["claws", "fangs", "fur", "goat legs", "hooves", "horns", "long tongue"],
#     "gear": ["basket", "chains", "sack"],
#     "origin": ["germanic"],
#     "pose": ["striding, switch raised"],
#     "race": ["krampus"],
#     "region": ["alpine"],
#     "role": ["brute"],
#     "weapons": ["birch switch", "chains"]}}
#  ]}
# ///
