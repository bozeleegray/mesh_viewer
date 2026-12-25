"""Awakened Shrub, Small, 25 mm base: a squat, rounded bush that has pulled itself up out of the earth on
two stumpy root-legs and waddles forward, twiggy branch-arms raised and raking, a face of dark knotholes
peering out of its foliage, its torn-up roots trailing clods of soil behind it.

Body: a woody, gnarled trunk core rising from the root-legs and splitting into branches. Foliage: a domed
crown of overlapping leaf clumps (noise-displaced ellipsoids) studded with small pointed leaves, so it
reads as a bush rather than a ball. Face: a ring of bark around a hollow knothole mouth and two deep knot
eyes under a twig brow, set into the front of the crown. Arms: forked branches reaching out and forward,
each ending in three twig fingers with a leaf or two. Legs: two stout root bundles that splay into toes.

Base (earth): a forest floor with the hole it tore itself out of (a rim of heaped soil), trailing root
tips, a fallen twig and a mushroom.

Engraved HP 10 (SRD 5.1 Awakened Shrub).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.vine_blight import _bez, _leaf, _tube

META = {"name": "Awakened Shrub", "diam": 25.0, "size": "S", "height": 15.0, "color": (92, 120, 66)}
TAGS = {"category": "monster", "race": "awakened shrub", "creature_type": "plant", "role": "minion",
        "weapons": ["raking branches"], "gear": [], "armor": "none",
        "features": ["leaves", "branches", "root legs", "knothole face"], "pose": "waddling forward, branches raised"}
HEAD_TOP = None


def build(seed=1811):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    bark = crust_fn(seed, amp=0.12, crack=0.05, cell=0.8)
    leafy = crust_fn(seed + 1, amp=0.35, crack=0.0, cell=0.9)
    ops = []
    # ---- root legs: two stout bundles, mid-stride, splaying into toes
    hip = np.array([0.0, 0.6, H + 5.2])
    feet = {-1: np.array([-2.4, -1.4, H + 0.5]), 1: np.array([2.2, 2.2, H + 0.5])}
    for sx, ft in feet.items():
        c4 = [hip + np.array([sx * 1.2, 0, 0]), hip + np.array([sx * 2.2, 0, -1.8]), ft + np.array([0, 0, 1.8]), ft]
        for k_ in range(3):  # twisted root strands
            ph = 2 * math.pi * k_ / 3 + sx
            pts = [_bez(c4, t) + np.array([math.cos(ph + 2 * t), math.sin(ph + 2 * t), 0]) * 0.45 for t in np.linspace(0, 1, 8)]
            _tube(ops, pts, 0.75, 0.6, k=0.25)
        for a in (-50, -10, 30, 150):  # root toes
            d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
            _tube(ops, [ft, ft + d * 1.2 + np.array([0, 0, -0.1]), ft + d * 2.2 + np.array([0, 0, -0.25])], 0.55, 0.4, k=0.15)
    # ---- gnarled trunk core, splitting into branches inside the crown
    trunk = [hip, hip + np.array([0, -0.2, 2.0]), hip + np.array([0.2, -0.4, 4.0])]
    _tube(ops, trunk, 1.9, 1.6, k=0.6)
    crown = np.array([0.0, -0.3, H + 11.0])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), h)
    f.apply_ops([(op, Displace(q, bark, 0.15) if isinstance(q, Cone) else q, k) for op, q, k in ops])
    # ---- foliage crown: overlapping leaf clumps
    clumps = [(crown, (4.4, 4.0, 3.6))]
    for j in range(9):
        a = 2 * math.pi * j / 9 + rng.uniform(-0.2, 0.2)
        z = rng.uniform(-1.6, 2.4)
        c = crown + np.array([math.cos(a) * 3.0, math.sin(a) * 2.7, z])
        clumps.append((c, tuple(rng.uniform(1.6, 2.2, 3))))
    for c, e in clumps:
        f.add(Displace(Ellipsoid(c, np.array(e)), leafy, 0.4), k=0.8)
    # ---- face: bark ring, knothole mouth, knot eyes, twig brow (front of the crown)
    fc = f.surface_point(crown + np.array([0, 0, -0.6]), (0, -1.0, 0), t_max=8.0)
    fc = fc if fc is not None else crown + np.array([0, -4.0, -0.6])
    f.sub(Ellipsoid(fc + np.array([0, 0.3, 0.6]), (2.6, 1.4, 2.4)), k=0.5)  # clear the leaves off the face
    f.add(Displace(Ellipsoid(fc + np.array([0, 1.0, 0.4]), (2.1, 1.3, 2.0)), bark, 0.15), k=0.4)  # bark face plate
    face = fc + np.array([0, -0.2, 0.4])
    for sx in (-1, 1):
        e = face + np.array([sx * 0.85, 0, 0.55])
        f.add(Torus(e - np.array([0, 0.05, 0]), (0, -1.0, 0), 0.5, rf(0.28)), k=0.1)  # knot rims
        f.sub(Sphere(e + np.array([0, 0.25, 0]), 0.4), k=0.08)  # deep knot eyes
        f.add(Cone(e + np.array([-sx * 0.6, -0.2, 0.55]), e + np.array([sx * 0.7, -0.15, 0.85]), rf(0.32), rf(0.28)), k=0.08)  # twig brow
    m = face + np.array([0, 0, -0.75])
    f.add(Torus(m + np.array([0, -0.05, 0]), (0, -1.0, 0), 0.62, rf(0.3)), k=0.1)
    f.sub(Ellipsoid(m + np.array([0, 0.4, 0]), (0.55, 0.6, 0.42)), k=0.08)  # knothole mouth
    # ---- branch arms: forked, raking forward with twig fingers
    for sx in (-1, 1):
        sh = crown + np.array([sx * 3.2, -0.6, -1.2])
        el = sh + np.array([sx * 2.4, -1.6, 1.4 if sx < 0 else 0.0])
        wr = el + np.array([sx * 0.8, -2.6, 1.8 if sx < 0 else 0.6])
        ar = []
        _tube(ar, [crown + np.array([sx * 1.4, 0, -1.2]), sh, el], 0.85, 0.7, k=0.2)
        _tube(ar, [el, (el + wr) / 2 + np.array([0, 0, 0.3]), wr], 0.7, 0.55, k=0.12)
        _tube(ar, [el, el + np.array([sx * 1.6, 0.4, 1.4]), el + np.array([sx * 2.0, 0.8, 2.6])], 0.55, 0.42, k=0.1)  # side fork
        fw = _n(wr - el)
        for a in (-35, 0, 35):
            ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
            d = _n(fw * ca + np.array([sx, 0, 0]) * sa + np.array([0, 0, 0.2]))
            _tube(ar, [wr, wr + d * 1.0, wr + d * 1.8 + np.array([0, 0, -0.5])], 0.45, 0.38, k=0.08)  # twig fingers
        for op, q, k in ar:
            f.apply(Displace(q, bark, 0.1), op, k)
        lv = []
        _leaf(lv, el + np.array([sx * 2.0, 0.8, 2.6]), np.array([sx * 0.3, 0, 1.0]), np.array([sx, 0, 0.6]), 0.9)
        _leaf(lv, (el + wr) / 2 + np.array([0, 0, 0.4]), np.array([0, -0.3, 1.0]), np.array([sx, -0.5, 0.4]), 0.8)
        for op, q, k in lv:
            f.apply(q, op, k)
    # ---- small pointed leaves over the crown
    lops = []
    for _ in range(26):
        a = rng.uniform(0, 2 * math.pi)
        d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.3, 0.9)]))
        if d[1] < -0.6 and abs(d[2]) < 0.5:
            continue  # keep the face clear
        tp = f.surface_point(crown, d, t_max=8.0)
        if tp is None:
            continue
        t2 = _n(np.cross(d, rng.normal(size=3)))
        _leaf(lops, tp - d * 0.15, d, t2 + d * 0.4, rng.uniform(0.75, 1.0))
    for op, q, k in lops:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(crown, (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(crown[2] + 3.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- forest floor: torn-up hole with heaped rim, trailing roots, a twig, a mushroom
    soil = crust_fn(seed + 3, amp=0.25, crack=0.0, cell=0.9)
    gops = []
    hc = np.array([1.2, 6.8, H])
    gops.append(("add", Displace(Torus(hc + np.array([0, 0, 0.2]), (0, 0, 1.0), 2.6, 0.9), soil, 0.3), 0.3))  # heaped rim
    for c in ((-3.8, 6.4), (5.2, 4.6), (-1.0, 9.4), (4.0, 9.0)):
        gops.append(("add", Displace(Sphere(np.array([c[0], c[1], H + 0.1]), 0.65), soil, 0.25), 0.2))  # clods
    for a in (200, 250, 300):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        q0 = hc + d * 2.0 + np.array([0, 0, 0.3])
        _tube(gops, [q0, q0 + d * 1.6 + np.array([0, 0, -0.1]), q0 + d * 2.6 + np.array([0.4, 0, -0.2])], 0.45, 0.38, k=0.1)  # root tips
    _tube(gops, [np.array([-8.6, -3.0, H + 0.3]), np.array([-6.4, -5.0, H + 0.35]), np.array([-4.2, -7.6, H + 0.3])], 0.45, 0.4, k=0.1)  # twig
    mc = np.array([7.4, -5.2, H])
    gops.append(("add", Cone(mc, mc + np.array([0, 0, 1.6]), 0.5, 0.42), 0.1))
    gops.append(("add", Ellipsoid(mc + np.array([0, 0, 1.8]), (1.3, 1.3, 0.6)), 0.15))  # mushroom
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the foliage crown above the base top (raised branches excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/awakened_shrub.py",
#  "items": [
#   {"id": "detail:awakened_shrub", "name": "Awakened Shrub", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/awakened_shrub.jpg", "hp": 10, "armor_class": 9, "challenge": 0.0, "stat_block": "Awakened Shrub (SRD 5.1)", "engraved": "HP 10",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["slashing"],
#     "environment": ["forest", "jungle", "laboratory", "swamp"],
#     "features": ["branches", "knothole face", "leaves", "root legs"],
#     "pose": ["waddling forward, branches raised"],
#     "race": ["awakened shrub"],
#     "resistance": ["piercing"],
#     "role": ["minion"],
#     "vulnerability": ["fire"],
#     "weapons": ["raking branches"]}}
#  ]}
# ///
