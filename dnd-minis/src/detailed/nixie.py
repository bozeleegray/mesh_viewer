"""Nixie, Medium, 25 mm base: the water spirit of Norse and Germanic folklore (Nix, Nøkken, Näcken), who sits by
brooks and waterfalls and plays the fiddle so sweetly that his listeners walk into the water and drown. He sits
on a boulder in midstream, bare to the waist, head bent over the fiddle, the bow drawn across the strings and
his feet in the current.

Body on the human kit (`human.py`), trousers rolled to the knee, bare feet under water. Built here:
- Fiddle: waisted body, neck, scroll and strings, held at the left shoulder; the bow in the right fist.
- Hair and beard: long wet strands down the back and over the shoulders, a chin beard, a water-lily.

Base (earth): a brook with ripples round his shins, boulders, lily pads and reeds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Nixie", "diam": 25.0, "size": "M", "height": 20.0, "color": (96, 128, 124)}
TAGS = {"category": "monster", "race": "nixie", "creature_type": "fey", "role": "lure",
        "weapons": ["enchanted music"], "gear": ["fiddle", "bow", "trousers"], "armor": "none",
        "features": ["long wet hair", "beard", "water lily", "brook", "reeds"], "pose": "seated on a boulder, playing the fiddle"}
HEAD_TOP = None


def build(seed=2062):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.0  # water surface
    Z = lambda z: H + z  # noqa: E731
    # fiddle axis: from the left collarbone out over the left hand
    chin = np.array([1.5, -2.6, Z(14.6)])
    ax = _n((0.72, -0.68, -0.04))
    pose = {"scale": 0.92, "pelvis": (0.0, 2.4, Z(6.4)), "pelvis_rot": (-4, 0, 0), "chest_rot": (8, 0, 6),
            "head_rot": (16, 12, 22), "span_mul": 0.9, "head_scale": 1.0, "arm_mul": 1.0,
            "ankle": {-1: (-2.4, -4.2, Z(1.2)), 1: (2.6, -3.2, Z(1.2))}, "toe": {-1: (-0.2, -1.0, 0), 1: (0.3, -1.0, 0)},
            "knee_pole": {-1: (-0.5, -1.0, 0.8), 1: (0.5, -1.0, 0.8)},
            "hand": {-1: (-1.6, -6.4, Z(13.4)), 1: tuple(chin + ax * 5.6 + np.array([0, 0, -0.5]))},
            "elbow_pole": {-1: (-1.0, 0.1, -0.6), 1: (0.7, 0.0, -1.0)}}
    J = solve_pose(pose)
    s, Rc, hs, Rh = J["s"], J["Rc"], J["hs"], J["Rh"]
    ops = torso_ops(J, belly=-0.3, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.92, bare_forearm=True) + leg_ops(J, sx, trouser=1.1)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.95)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), config.vox(0.086))
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    # rolled trouser cuffs and a rope belt
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        f.add(Torus(kn + (an - kn) * 0.45, _n(an - kn), 0.95, rf(0.34)), k=0.1)
    up_p = J["Rp"] @ np.array([0, 0, 1.0])
    pel = J["pelvis"]
    f.add(Ellipsoid(pel + np.array([0, 0.5, -0.1]), np.array([3.0, 2.5, 2.1]) * s, J["Rp"]), k=0.4)  # loose trouser seat
    waist = [pel + up_p * 1.9 + np.array([math.cos(t) * 2.45, 0.15 + math.sin(t) * 2.0, 0]) for t in np.linspace(0, 2 * math.pi, 25)]
    f.add(Tube(waist, [rf(0.36)] * 25), k=0.08)
    for dx in (-0.35, 0.35):  # the knot's loose ends
        q = pel + up_p * 1.9 + np.array([dx * 0.6, -1.9, 0])
        f.add(Cone(q, q + np.array([dx, -0.5, -1.7]), rf(0.3), rf(0.26)), k=0.08)
    # hair: cap, centre parting, long wet ropes; beard
    f.add(Ellipsoid(P((0, 0.4, 0.65)), np.array([2.15, 2.3, 2.0]) * hs, Rh), k=0.2)
    f.sub(Cone(P((0, -1.8, 2.45)), P((0, 1.6, 2.65)), rf(0.14)), k=0.05)
    for j in range(15):
        a = math.pi * (-0.06 + 1.12 * j / 14)
        d = Rh @ np.array([math.cos(a), math.sin(a), 0])
        root = P((math.cos(a) * 1.7, 0.4 + math.sin(a) * 1.6, 1.0))
        q1 = root + d * 0.7 - np.array([0, 0, 2.6])
        q2 = q1 + d * 0.6 - np.array([0, -0.5, 2.4 + rng.uniform(0, 0.6)])
        q3 = q2 + d * 0.1 - np.array([rng.uniform(-0.4, 0.4), -0.1, 2.2 + rng.uniform(0, 1.2)])
        f.add(Tube([root, q1, q2, q3], [0.6, 0.55, 0.46, rf(0.26)]), k=0.12)
    for j in range(5):
        x = (j - 2) * 0.42
        f.add(Tube([P((x, -1.6, -1.9)), P((x * 0.9, -2.1, -2.9)), P((x * 0.5, -1.9, -4.0 + abs(x)))], [0.42, 0.36, rf(0.24)]), k=0.12)
    lily = P((-1.6, -0.7, 1.9))
    ln = Rh @ _n((-0.75, -0.4, 0.55))
    e1 = _n(np.cross(ln, (0, 0, 1.0)))
    e2 = np.cross(ln, e1)
    for j in range(7):
        d = e1 * math.cos(j * 2 * math.pi / 7) + e2 * math.sin(j * 2 * math.pi / 7)
        f.add(Cone(lily, lily + d * 0.95 + ln * 0.5, 0.4, rf(0.2)), k=0.05)
    f.add(Sphere(lily + ln * 0.4, 0.4), k=0.05)
    # ---- fiddle: n is its face, w across it
    n = _n(np.array([-0.25, -0.3, 1.0]) - ax * (np.array([-0.25, -0.3, 1.0]) @ ax))
    w = np.cross(n, ax)
    tb = config.fdm_pick(0.5, 0.6)
    for t, rw, rl in ((0.9, 1.35, 1.25), (3.0, 1.1, 1.05)):  # lower and upper bouts
        f.add(_FlatEllipse(chin + ax * t, ax, w, n, rl, rw, tb), k=0.25 if t > 2 else 0.0)
    for sg in (-1, 1):
        f.sub(Sphere(chin + ax * 2.05 + w * sg * 1.6, 0.72), k=0.05)  # waist
    nk0, nk1 = chin + ax * 3.6 + n * 0.25, chin + ax * 7.0 + n * 0.25
    f.add(Cone(nk0, nk1, rf(0.36)), k=0.08)
    f.add(Sphere(nk1 + ax * 0.2 - n * 0.3, 0.55), k=0.08)  # scroll
    for t, sg in ((6.3, 1), (6.3, -1), (6.8, 1), (6.8, -1)):
        f.add(Cone(chin + ax * t, chin + ax * t + w * sg * 0.85, rf(0.22)), k=0.03)  # pegs
    bridge = chin + ax * 1.8 + n * tb
    f.add(Box(bridge, np.array([0.2, 0.6, 0.4]), 0.06, np.stack([ax, w, n], 1)), k=0.04)
    f.add(Cone(chin + ax * 0.1 + n * 0.45, bridge + n * 0.25, rf(0.24)), k=0.03)  # tailpiece
    f.add(Cone(bridge + n * 0.25, nk0 + ax * 0.4 + n * 0.3, rf(0.24)), k=0.03)  # strings, as one rib
    # ---- bow across the strings, in the right fist
    hr = J[("hand", -1)]
    cross = bridge + ax * 0.7 + n * 0.75
    bd = _n(cross - hr)
    for op, q, k in sum(fist_ops(hr, bd, (-0.6, -0.4, 0.6), s=0.85, rh=rf(0.3)), []):
        f.apply(q, op, k)
    tip = cross + bd * 3.4
    b0 = hr - bd * 1.0
    f.add(Tube([b0, (b0 + tip) / 2 + n * 0.55, tip], [rf(0.28), rf(0.26), rf(0.26)]), k=0.04)  # stick
    f.add(Cone(b0, tip, rf(0.22)), k=0.04)  # hair of the bow
    # left hand round the neck of the fiddle
    for op, q, k in sum(fist_ops(chin + ax * 5.6 + n * 0.1, ax, -n + w * 0.4, s=0.85, rh=rf(0.36)), []):
        f.apply(q, op, k)
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.25)).astype(np.float32)
    HEAD_TOP = float(J["crown"][2] - H)
    m = max(f.to_manifold().decompose(), key=lambda q: q.volume())
    # ---- the brook
    wn, cn = Noise3(0.7, seed + 7), Noise3(1.1, seed + 9)
    rock = lambda X, Y, Z_: 0.32 * cn(X, Y, Z_)  # noqa: E731
    flow = lambda X, Y, Z_: 0.1 * np.sin(1.9 * Y + 0.8 * np.sin(0.7 * X)) + 0.06 * wn(X, Y, Z_)  # noqa: E731
    g = [("add", Displace(Box((0, 0, (H - 0.6 + W) / 2), (R_top, R_top, (W - H + 0.6) / 2), 0.2), flow, 0.2), 0.0),
         ("add", Displace(Ellipsoid((0, 3.6, Z(1.4)), (4.6, 3.9, 4.1)), rock, 0.4), 0.3)]  # the seat
    for c, rr in (((-6.8, 3.8, W), (2.3, 1.9, 1.7)), ((6.6, 4.8, W), (2.0, 1.7, 1.3)), ((7.6, -3.4, W), (1.4, 1.2, 0.9))):
        g.append(("add", Displace(Ellipsoid(c, rr), rock, 0.4), 0.25))
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        for rr in (1.5, 2.3):
            g.append(("add", Torus(np.array([an[0], an[1] + 0.3, W + 0.05]), (0, 0, 1.0), rr, rf(0.2)), 0.08))
    for x, y, rr, a in ((-5.6, -7.0, 1.6, 30), (-8.4, -4.2, 1.2, 150), (3.6, -8.6, 1.3, 250)):  # lily pads with a notch
        c = np.array([x, y, W + 0.2])
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        g += [("add", _FlatEllipse(c, np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), rr, rr, 0.3), 0.05),
              ("sub", Cone(c + d * rr * 0.5 + np.array([0, 0, 0.3]), c + d * rr * 1.2 + np.array([0, 0, 0.3]), 0.15, 0.4), 0.04)]
    for x, y, hh, lean in ((8.6, 1.0, 7.4, 0.5), (9.2, 0.0, 5.6, 0.9), (8.0, 0.0, 6.2, -0.4), (-9.2, 0.6, 6.0, -0.8), (-8.6, -0.6, 4.6, 0.2)):
        p0, p1 = np.array([x, y, W - 0.3]), np.array([x + lean, y + 0.3, W + hh])
        g.append(("add", Cone(p0, p1, config.r_haft(0.36), config.r_haft(0.3)), 0.15))
        if hh > 5.8:
            dd = _n(p1 - p0)
            g.append(("add", Cone(p1 - dd * 1.9, p1 - dd * 0.4, 0.52, 0.48), 0.05))  # bulrush head
    ground = field_from_ops(g, config.vox(0.095), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nixie.py",
#  "items": [
#   {"id": "detail:nixie", "name": "Nixie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/nixie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "water"],
#     "features": ["beard", "brook", "long wet hair", "reeds", "water lily"],
#     "gear": ["bow", "fiddle", "trousers"],
#     "origin": ["germanic", "norse"],
#     "pose": ["seated on a boulder, playing the fiddle"],
#     "race": ["nixie"],
#     "role": ["lure"],
#     "weapons": ["enchanted music"]}}
#  ]}
# ///
