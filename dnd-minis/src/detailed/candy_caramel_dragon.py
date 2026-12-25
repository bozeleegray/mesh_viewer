"""Caramel Dragon, Large, 50 mm base: the oldest hunger in the candy realm, a dragon of slow, golden caramel that never
quite sets. It rears over a cluster of chocolate-dipped nuts with its wings half spread and its hide running off it in
ropes. Candy corn stands in a crest from its skull to its tail, and its horns are twisted barley sugar.

Trunk, legs, wings and skull use the frame of the Young Green Dragon (`young_dragon.py`). Built here with the
confectionery kit (`candy.py`, #481): the smooth, sagging hide in place of scales, drips from jaw, wings and belly,
the candy corn crest, the twisted horns, the nut cluster.

Base: piped frosting under pooled caramel, with nuts and sprinkles. Original design. Stand-in stat block: Young Copper
Dragon.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed import candy as cd
from detailed import young_dragon as yd
from detailed.canine import _n
from detailed.undead import Tube, tube_chunks

META = {"name": "Caramel Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (196, 128, 58)}
TAGS = {"category": "monster", "race": "caramel dragon", "creature_type": "dragon", "role": "boss",
        "weapons": ["bite", "claws", "caramel breath"], "gear": ["nut cluster"], "armor": "none",
        "features": ["dripping hide", "candy corn crest", "barley-sugar horns", "wings", "open jaws"], "pose": "rearing over a nut cluster"}
INFO = {}


def build(seed=4826):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    P, r, s, T = yd.spine(H)
    dors = yd.dorsal_dirs(P, T)
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, r, 20, exact=True)]
    ops += [("add", Ellipsoid((0, -2.0, H + 19.6), (4.5, 3.8, 4.4), rot_matrix(22, 0, 0)), 1.5), ("add", Ellipsoid((0, 0.2, H + 15.2), (4.3, 4.0, 4.3), rot_matrix(32, 0, 0)), 1.5),
            ("add", Ellipsoid((0, 3.7, H + 11.6), (3.9, 3.6, 3.4), rot_matrix(40, 0, 0)), 1.2), ("add", Ellipsoid((0, -3.6, H + 24.0), (2.3, 2.3, 2.8), rot_matrix(-5, 0, 0)), 1.2)]
    hc, hR = np.array([0.0, -7.1, H + 33.6]), rot_matrix(10, 0, 0)
    hb, hd, info = yd.head_ops(hc, hR, jaw_open=32.0)
    ops += hb
    ops.append(("add", Tube(yd.catmull([P[0], hc + hR @ np.array([0, 1.4, -0.4])], 4), list(np.linspace(r[0], 1.75, 5)), exact=True), 0.7))
    # teeth, tongue and nostrils only: the horns, frills and crest are replaced
    HP = lambda *q: hc + hR @ np.array(q, float)  # noqa: E731
    det = [o for o in hd if o[0] == "sub" and np.linalg.norm(np.mean(o[1].bbox(), 0) - HP(0, -6.7, 0.5)) < 1.6]
    det += [o for o in hd if o[0] == "add" and (np.mean(o[1].bbox(), 0) - hc) @ hR[:, 1] < -1.2 and o[2] <= 0.07]
    for sx in (-1, 1):
        for fn in (yd.hind_leg, yd.fore_leg):
            b, d = fn(sx, H)
            ops += b
            det += d
        h = [HP(sx * 1.15, 1.2, 1.4), HP(sx * 2.4, 3.0, 3.8), HP(sx * 3.4, 5.6, 4.2), HP(sx * 3.4, 7.8, 2.8), HP(sx * 4.2, 9.2, 3.8)]
        det.append(("add", cd.TwistTube(h, [1.15, 1.0, 0.8, 0.6, 0.36], n=3, amp=0.24, pitch=4.2), 0.25))
        for y, z, L in ((0.6, -0.9, 1.9), (1.7, -0.3, 2.2)):  # cheek horns of candy corn
            det += cd.corn_ops(HP(sx * 1.7, y, z), hR @ np.array([sx * 0.7, 0.9, -0.1]), L + 0.9, 0.72, k=0.12, groove=0.08)
    # crest of candy corn down the spine
    sv = 0.6
    while sv < s[-1] - 0.8:
        i = int(np.searchsorted(s, sv))
        L = float(np.interp(sv, (0, 6, 14, 22, 30, 45, s[-1]), (1.9, 2.5, 3.7, 3.5, 2.9, 1.9, 1.3)))
        det += cd.corn_ops(P[i] + dors[i] * (r[i] - 0.45), dors[i] + T[i] * 0.45, L + 0.45, 0.36 * L, k=0.15, groove=0.1)
        sv += 0.8 * L
    det += cd.corn_ops(P[-1] - T[-1] * 0.6, T[-1], 5.2, 1.7, k=0.35)  # tail tip
    wings, drips = [], []
    for sx in (-1, 1):
        wb, wm = yd.wing(sx, H)
        wings += wb + wm

    def drip(p, L, r0=0.85, k=0.45):
        p = np.asarray(p, float)
        e = p - cd.UP * L
        return [("add", Tube([p + cd.UP * 0.3, p - cd.UP * 0.35 * L, e], [r0, 0.55 * r0 + 0.12, config.r_feature(0.4 * r0)]), k), ("add", Sphere(e, 0.72 * r0 + 0.06), 0.2)]
    for sx in (-1, 1):
        for x, y, z, L in ((13.0, 4.2, 28.6, 2.6), (9.4, 4.2, 25.0, 3.4), (6.4, 4.2, 23.4, 2.4), (17.0, 11.4, 19.6, 3.6), (20.5, 7.6, 27.8, 2.8), (19.3, 3.2, 35.4, 2.2)):
            drips += drip((sx * x, y, H + z), L * (1.0 if sx > 0 else 0.8))
        drips += drip((sx * 5.4, -2.9, H + 15.4), 2.6, 1.0) + drip((sx * 2.2, -4.2, H + 13.8), 2.4, 1.0)
    for x, y, L in ((0.0, -5.2, 3.4), (0.7, -3.6, 2.0), (-0.8, -4.0, 2.6)):
        hinge = np.array([0, 1.0, -1.15])
        drips += drip(hc + hR @ (hinge + rot_matrix(32, 0, 0) @ (np.array([x, y, -2.1]) - hinge)), L, 0.7, 0.25)
    # chocolate-dipped nut cluster in place of the boulder
    (cx, cy, cz), rad = yd.ROCK
    n1 = Noise3(2.4, seed)
    rng = np.random.default_rng(seed)
    rock = [("add", Ellipsoid((cx, cy, H + cz), np.array(rad) - 0.5), 0.0)]
    gold = math.pi * (3 - math.sqrt(5))
    for i in range(46):
        z = 1 - (i + 0.5) / 34
        if z < -0.4:
            break
        q = math.sqrt(1 - z * z)
        a = i * gold
        u = np.array([q * math.cos(a), q * math.sin(a), z])
        c = np.array([cx, cy, H + cz]) + u * (np.array(rad) - 1.75)
        rock.append(("add", Displace(Ellipsoid(c, (2.0, 1.55, 1.75), rot_matrix(rng.uniform(-40, 40), rng.uniform(-40, 40), rng.uniform(0, 180))), lambda X, Y, Z: 0.1 * n1(X * 3, Y * 3, Z), 0.12), 0.22))
    f = cd.figure_field(ops + rock + wings + det + drips, H, 0.146, pad=1.0)
    f.d[:] = 1.0e3
    f.apply_ops(ops)
    # slow folds of caramel instead of scales
    idx = np.nonzero(np.abs(f.d) < 0.8)
    X = f.lo + f.h * np.stack(idx, 1)
    w = n1(X[:, 0], X[:, 1], X[:, 2] * 0.45)
    sag = np.sin(2.1 * (X[:, 2] - H) + 2.6 * w + 0.5 * X[:, 1])
    quiet = np.clip((np.linalg.norm(X - HP(0, -2.6, 0), axis=1) - 4.6) / 2.0, 0.0, 1.0)
    f.d[idx] = (f.d[idx] - quiet * (0.13 * sag + 0.16 * w)).astype(np.float32)
    f.apply_ops(rock)
    for op, p, k in det + wings:
        f.apply(p, op, k)
    f.apply_ops(drips)
    yd.eye_details(f, info)
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    INFO["top"] = float(top[2] - H) if top is not None else META["height"]
    X, Y, _Z = f.grid()
    ground = [cd.frosting(H, R_top, seed, height=0.7)]
    ground += [("add", Ellipsoid((x, y, H + 0.6), (a, b, 0.85)), 0.5) for x, y, a, b in ((0, 1.0, 9.6, 8.2), (0.6, -11.4, 11.4, 8.4), (8.6, 14.6, 7.4, 4.2), (-9.4, 6.6, 4.4, 3.6), (14.4, 3.6, 3.2, 3.6))]
    nuts = [(-14.4, -8.6, 30), (-16.6, -4.6, 80), (15.0, -9.6, 120), (-12.6, 13.6, 10), (-15.4, 11.4, 60)]
    for x, y, a in nuts:
        ground.append(("add", Displace(Ellipsoid((x, y, H + 1.5), (2.3, 1.45, 1.35), rot_matrix(0, 8, a)), lambda X, Y, Z: 0.12 * n1(X * 3, Y * 3, Z), 0.14), 0.12))
    ground += cd.sprinkle_ops(H, R_top, 50, seed, [(0, 1, 9.4), (0.6, -11.4, 10.6), (8.6, 14.6, 6.4), (14.4, 3.6, 4)] + [(x, y, 3.2) for x, y, _ in nuts], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.134)


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_caramel_dragon.py",
#  "items": [
#   {"id": "detail:candy_caramel_dragon", "name": "Caramel Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/candy_caramel_dragon.jpg", "hp": 119, "armor_class": 17, "challenge": 7.0, "stat_block": "Young Copper Dragon (SRD 5.1)", "engraved": "HP 119 (Young Copper Dragon)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "piercing", "slashing"],
#     "environment": ["feywild", "mountain"],
#     "features": ["barley-sugar horns", "candy corn crest", "dripping hide", "open jaws", "wings"],
#     "gear": ["nut cluster"],
#     "immunity": ["acid"],
#     "pose": ["rearing over a nut cluster"],
#     "race": ["caramel dragon"],
#     "role": ["boss"],
#     "theme": ["candy"],
#     "weapons": ["bite", "caramel breath", "claws"]}}
#  ]}
# ///
