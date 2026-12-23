"""Wolpertinger, Small, 25 mm base: the chimeric hare of Bavarian folklore sitting up on a mossy forest
stump, a hare with a little pair of roe-deer antlers between its long ears, small feathered wings
half spread from its shoulders, and two tiny fangs showing under its split lip.

Body: a hare sitting up on its haunches: a rounded rump and big hind feet flat on the stump, a deep chest,
short forelegs held up in front, a round head with a split upper lip, two little fangs, big round eyes,
whisker pads and two long upright ears with cupped fronts. Antlers: two small branching tines. Wings:
two short feathered wings of fanned flight feathers and coverts. Fur: soft noise and a fluffy tail.

Base (earth): a mossy tree stump with growth rings on its cut top, roots, a mushroom and fallen leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube
from detailed.vine_blight import _leaf

META = {"name": "Wolpertinger", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 120, 92)}
TAGS = {"category": "monster", "race": "wolpertinger", "creature_type": "monstrosity", "role": "trickster",
        "weapons": ["fangs", "antlers"], "gear": [], "armor": "none",
        "features": ["long ears", "antlers", "wings", "fangs", "fur"], "pose": "sitting up on a stump"}
HEAD_TOP = None


def build(seed=1516):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    bark = crust_fn(seed, amp=0.15, crack=0.08, cell=0.6)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 22.0), h)
    # stump
    sc = np.array([0.0, 0.8, H])
    f.add(Displace(Cone(sc - np.array([0, 0, 2.0]), sc + np.array([0, 0, 6.0]), 4.2, 3.9), bark, 0.2), k=0.0)
    Zs = f.grid()[2]
    f.d = np.maximum(f.d, np.broadcast_to(Zs, f.d.shape) - (sc[2] + 3.4)).astype(np.float32)  # flat saw-cut top
    for r in (1.0, 1.9, 2.8, 3.6):
        f.add(Torus(sc + np.array([0, 0, 3.4]), (0, 0, 1.0), r, rf(0.2)), k=0.02)  # growth rings on the cut top
    for a in (20, 110, 200, 290):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        f.add(Tube([sc + d * 3.6 + np.array([0, 0, 1.0]), sc + d * 5.6 + np.array([0, 0, 0.2]), sc + d * 7.4 + np.array([0, 0, -0.2])], [1.0, 0.7, 0.45]), k=0.3)  # roots
    T = sc[2] + 3.4
    # hare sitting up
    fur = Noise3(1.4, seed)
    soft = lambda X, Y, Z: 0.05 * fur(X, Y, Z)  # noqa: E731
    rump = np.array([0, 1.6, T + 2.2])
    chest = np.array([0, -0.2, T + 5.0])
    hc = np.array([0, -1.0, T + 8.4])
    f.add(Displace(Ellipsoid(rump, (2.6, 2.8, 2.3)), soft, 0.1), k=0.0)
    f.add(Displace(Ellipsoid(chest, (2.0, 1.9, 2.6), rot_matrix(-10, 0, 0)), soft, 0.1), k=1.0)
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 1.9, 1.4, T + 1.6]), (1.0, 2.0, 1.5), rot_matrix(20, 0, 0)), k=0.5)  # haunch
        f.add(Ellipsoid(np.array([sx * 1.6, -1.2, T + 0.35]), (0.75, 2.0, 0.4)), k=0.4)  # big hind foot
        sh = chest + np.array([sx * 1.1, -0.9, 0.6])
        paw = chest + np.array([sx * 0.7, -2.4, -0.6])
        f.add(Tube([sh, sh + np.array([0, -0.8, -0.8]), paw], [0.6, 0.48, 0.45]), k=0.2)  # short forelegs held up
        f.add(Sphere(paw, 0.55), k=0.1)
    f.add(Sphere(rump + np.array([0, 2.4, -0.2]), 1.1), k=0.4)  # fluffy tail
    # head
    f.add(Displace(Ellipsoid(hc, (1.7, 1.9, 1.6)), soft, 0.1), k=0.6)
    f.add(Ellipsoid(hc + np.array([0, -1.5, -0.4]), (1.0, 0.8, 0.8)), k=0.3)  # muzzle
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 0.4, -2.1, -0.55]), (0.45, 0.35, 0.35)), k=0.1)  # whisker pads
        f.add(Cone(hc + np.array([sx * 0.22, -2.25, -0.85]), hc + np.array([sx * 0.22, -2.3, -1.35]), rf(0.24), rf(0.18)), k=0.02)  # tiny fangs
        f.add(Sphere(hc + np.array([sx * 1.1, -1.0, 0.35]), 0.5), k=0.05)  # big round eyes
        b0, tip = hc + np.array([sx * 0.7, 0.3, 1.2]), hc + np.array([sx * 1.4, 1.2, 5.6])
        opening = _n(np.array([sx * 0.2, -1.0, 0.1]))
        t = config.fdm_pick(0.7, 0.9)
        f.add(FlatCone(b0, tip, 0.85, rf(0.3), t, side=np.cross(opening, tip - b0), rr=0.3), k=0.2)  # long ears
        # little roe-deer antlers between the ears
        a0 = hc + np.array([sx * 0.35, -0.3, 1.5])
        a1 = a0 + np.array([sx * 0.3, 0.1, 1.6])
        f.add(Tube([a0, a1, a1 + np.array([sx * 0.2, 0.3, 0.9])], [0.3, 0.26, rf(0.22)]), k=0.05)
        f.add(Cone(a1, a1 + np.array([sx * 0.1, -0.6, 0.5]), 0.24, rf(0.2)), k=0.03)  # front tine
        # short feathered wing
        root = chest + np.array([sx * 1.4, 1.2, 1.4])
        e1 = root + np.array([sx * 1.8, 1.0, 1.2])
        e2 = e1 + np.array([sx * 2.0, 0.6, 0.2])
        f.add(Tube([root, e1, e2], [0.45, 0.36, 0.3]), k=0.15)
        for i in range(6):
            u = i / 5
            q = e1 + (e2 - e1) * u
            d = _n(np.array([sx * 0.25 * u, 0.55, -1.0]))
            f.add(FlatCone(q, q + d * (2.0 + 1.2 * u), 0.5, rf(0.22), config.fdm_pick(0.55, 0.7), side=np.cross(d, np.array([0, 1.0, 0.3])), rr=0.1), k=0.05)
        for i in range(4):
            q = root + (e1 - root) * (0.3 + 0.2 * i)
            d = _n(np.array([sx * 0.1, 0.5, -1.0]))
            f.add(FlatCone(q, q + d * 1.4, 0.45, rf(0.22), config.fdm_pick(0.55, 0.7), side=np.cross(d, np.array([0, 1.0, 0.3])), rr=0.1), k=0.05)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 1.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # mushroom and fallen leaves
    gops = []
    mc = np.array([-7.6, -4.8, H])
    gops.append(("add", Cone(mc, mc + np.array([0, 0, 1.6]), 0.45, 0.4), 0.05))
    gops.append(("add", Ellipsoid(mc + np.array([0, 0, 1.8]), (1.2, 1.2, 0.55)), 0.08))
    for _ in range(8):
        b = np.array([rng.uniform(-10, 10), rng.uniform(-10, 10), H + 0.2])
        if np.hypot(b[0], b[1] - 0.8) < 5.0 or np.hypot(b[0], b[1]) > 10.2:
            continue
        _leaf(gops, b, np.array([0, 0, 1.0]), _n(rng.normal(size=3) * np.array([1, 1, 0])), 1.0)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (ears and antlers excluded)."""
    return HEAD_TOP
