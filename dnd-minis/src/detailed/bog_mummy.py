"""Bog Mummy, Medium, 25 mm base: an ancient sacrifice preserved in the peat, risen waist-deep from a
black bog pool, its leathery, flattened, shrivelled body stained dark, a braided leather noose still knotted
round its neck, a pointed sheepskin cap on its head, reaching out with long, tanned fingers.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), shrunken and squeezed thin,
emerging from the bog slab at the hips. Skin: wrinkled leather (crisp folds as noise plus sagging creases),
ribs showing, shrunken muscles. Head: the kit face shrunken onto the skull: hollow cheeks, sunken closed
eyes, lips drawn back, a few strands of hair under the cap. Noose: a braided thong (a twisted pair of cords)
round the neck with a slip knot and a trailing end. Cap: a pointed sheepskin cap with a chin strap. Hands:
long fingers (`ghoul._hand`).

Base (earth): the bog: a dark peat-water slab with ripple rings, tussocks of sedge grass, a cut peat
bank and a bog-oak root.

Folklore undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Bog Mummy", "diam": 25.0, "size": "M", "height": 18.0, "color": (92, 70, 50)}
TAGS = {"category": "monster", "race": "bog mummy", "creature_type": "undead", "role": "brute",
        "weapons": ["claws"], "gear": ["noose", "sheepskin cap"], "armor": "none",
        "features": ["leathery skin", "shrivelled", "ribs", "noose"], "pose": "rising from a bog, reaching"}
HEAD_TOP = None


def build(seed=361):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.2
    Z = lambda z: W + z  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(22.0)), h)
    wn = Noise3(0.6, seed + 7)
    f.add(Displace(Box(np.array([0, 0, (H - 0.6 + W) / 2]), np.array([R_top, R_top, (W - H + 0.6) / 2]), 0.2), lambda X, Y, Z_: 0.05 * wn(X, Y, Z_), 0.08), k=0.0)  # bog pool
    pose = {"scale": 0.9, "pelvis": (0.0, 1.0, Z(0.6)), "pelvis_rot": (14, 0, 6), "chest_rot": (22, 0, 10),
            "head_rot": (6, 0, -16), "span_mul": 0.88, "head_scale": 0.92, "arm_mul": 1.15,
            "ankle": {-1: (-1.6, 1.0, H - 8.0), 1: (1.6, 1.0, H - 8.0)},
            "hand": {-1: (-3.6, -6.4, Z(9.4)), 1: (4.0, -4.6, Z(6.6))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.2, -0.8)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-1.0, chest_mul=0.85)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.78, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=0.9)
    ops += hb
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    # wrinkled leather skin
    leather = crust_fn(seed, amp=0.14, crack=0.06, cell=0.5)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    sel = band & (np.broadcast_to(Zg, f.d.shape) > W + 0.3)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[sel] for A in (X, Y, Zg))
    f.d[sel] = (f.d[sel] + leather(Xb, Yb, Zb)).astype(np.float32)
    # ribs showing
    chest = J["chest"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    for i in range(4):
        for sx in (-1, 1):
            pts = []
            for a in np.linspace(0.2, 1.3, 5):
                d = _n(sdc * sx * math.sin(a) + fwd_c * math.cos(a))
                tp = f.surface_point(chest + upc * (0.9 - 0.6 * i), d, t_max=5.0)
                if tp is not None:
                    pts.append(tp - d * 0.06)
            if len(pts) >= 3:
                f.add(Tube(pts, [rf(0.28)] * len(pts)), k=0.08)
    # shrunken face, hair strands, sheepskin cap
    Rh, hs = J["Rh"], J["hs"]
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 1.0, -1.6, -0.9)), np.array([0.35, 0.5, 0.6]) * hs, Rh), k=0.12)  # hollow cheeks
        f.add(Ellipsoid(P((sx * 0.6, -2.05, 0.0)), np.array([0.32, 0.12, 0.08]) * hs, Rh), k=0.04)  # closed lids
    f.sub(Box(P((0, -2.25, -1.5)), np.array([0.55, 0.3, 0.1]) * hs, 0.04, Rh), k=0.04)  # lips drawn back
    cap = [P((0, 0.2, 1.4)), P((0.1, 0.6, 2.6)), P((0.3, 1.1, 3.4))]
    f.add(Tube(cap, [2.1 * hs, 1.3 * hs, rf(0.36)]), k=0.25)  # pointed sheepskin cap
    f.add(Torus(P((0, 0.1, 1.2)), Rh @ np.array([0, 0, 1.0]), 2.05 * hs, rf(0.36)), k=0.08)  # rolled edge
    for sx in (-1, 1):
        f.add(Cone(P((sx * 1.9, -0.2, 0.9)), P((sx * 1.2, -1.2, -2.2)), rf(0.24), rf(0.24)), k=0.03)  # chin strap
    # braided noose round the neck with a trailing end
    nk = J["neck"] - upc * 0.1
    for k_ in range(2):
        ring = [nk + (sdc * math.cos(t) + fwd_c * math.sin(t)) * (1.2 * s + 0.12 * math.cos(3 * t + k_ * math.pi)) + upc * (0.12 + 0.5 * k_) * math.sin(3 * t + k_ * math.pi)
                for t in np.linspace(0, 2 * math.pi, 22)]
        f.add(Tube(ring, [rf(0.34)] * len(ring)), k=0.04)  # two-strand braid, thick enough to read at arm's length
    kn = nk + sdc * 1.1 + fwd_c * 0.6
    f.add(Sphere(kn, 0.5), k=0.05)  # slip knot
    f.add(Tube([kn, kn + np.array([0.3, -0.3, -1.6]), kn + np.array([0.4, -0.2, -3.2])], [rf(0.34), rf(0.32), rf(0.3)]), k=0.04)  # trailing end
    # long fingers
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0, -1.0]), s=1.0, spread=24.0, curl=30.0, talon=0.6)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    for r in (3.6, 5.0):
        f.add(Torus(np.array([0, 0.8, W + 0.05]), (0, 0, 1.0), r, rf(0.22)), k=0.08)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # sedge tussocks, a cut peat bank, a bog-oak root
    gops = []
    peat = crust_fn(seed + 2, amp=0.15, crack=0.1, cell=0.8)
    gops.append(("add", Displace(Box(np.array([0, 9.6, W + 0.6]), np.array([9.0, 1.6, 1.2]), 0.3), peat, 0.2), 0.2))  # peat bank
    for c in ((-7.4, -4.6), (7.0, -5.6), (-8.0, 3.0)):
        b = np.array([c[0], c[1], W - 0.2])
        gops.append(("add", Ellipsoid(b + np.array([0, 0, 0.3]), (1.2, 1.2, 0.6)), 0.2))
        for k_ in range(9):
            a = 2 * math.pi * k_ / 9
            d = np.array([math.cos(a) * 0.5, math.sin(a) * 0.5, 1.0])
            gops.append(("add", Cone(b + np.array([0, 0, 0.4]), b + d * rng.uniform(2.4, 3.6), 0.3, rf(0.22)), 0.04))  # sedge blades
    rt = np.array([6.4, 4.0, W + 0.3])
    gops.append(("add", Tube([rt, rt + np.array([1.4, 1.0, 0.8]), rt + np.array([2.6, 0.4, 1.8]), rt + np.array([3.2, -0.6, 2.2])], [0.8, 0.6, 0.45, 0.35]), 0.1))  # bog-oak root
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (cap point excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bog_mummy.py",
#  "items": [
#   {"id": "detail:bog_mummy", "name": "Bog Mummy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/bog_mummy.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["swamp"],
#     "features": ["leathery skin", "noose", "ribs", "shrivelled"],
#     "gear": ["noose", "sheepskin cap"],
#     "pose": ["rising from a bog, reaching"],
#     "race": ["bog mummy"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
