"""Black Pudding, Large, 50 mm base: a black, corrosive tide of slime rearing off a dungeon floor like a
breaking wave, about to close over what is left of an adventurer, a skeleton half sunk in the slick that
still claws at the flagstones. A smaller pudding is budding off behind.

Detail pass: a body of its own, no longer the Green Ooze's cone (`ooze.build`) scaled up, which also made its
skull and sword nearly twice life size.
- Body: a wide, lobed slick heaped into a mound, from which a hollow crest rears and curls forward, its lip
  breaking into dripping fingers. Ropes of slime run down it, and strands hang from the lip to the mound.
- Pseudopods: one sweeps round the front low over the floor, one lashes up at the side.
- Blisters, burst craters, and a budding second pudding joined by a sagging neck.
- Victim, at the scale of a human figure: rib cage, skull thrown back, one arm raised and one clawing the floor;
  a round shield eaten through; a notched sword standing in the slick; a dented helmet on the stones.

Base (flagstone): the dungeon floor, with acid-eaten pits round the slick.

Engraved HP 85 (SRD 5.1 Black Pudding).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.undead import Tube, arm_ops, ribcage_ops, skull_ops, spine_ops, spline

META = {"name": "Black Pudding", "diam": 50.0, "size": "L", "height": 28.0, "color": (74, 71, 78)}
TAGS = {"category": "monster", "race": "black pudding", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["dissolved helm", "shield", "sword", "bones"], "armor": "none",
        "features": ["corrosive slime", "pseudopods", "sunken bones", "budding blob"], "pose": "rearing like a breaking wave"}
TOP = None


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _slick(H, R_top, seed):
    """A solid sheet of slime with a lobed, rounded edge."""
    nz = Noise3(4.0, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        a, r = np.arctan2(Y - 0.5, X), np.sqrt(X * X + (Y - 0.5) ** 2)
        edge = 18.6 + 1.6 * np.sin(3 * a + 0.9) + 1.2 * np.sin(5 * a + 2.4) + 0.8 * np.sin(8 * a + 0.3)
        q = np.clip(1 - r / edge, 0, 1)
        top = H + 0.4 + 2.3 * q ** 0.45 + (0.35 * nz(X, Y, Z * 0) + 0.16 * np.sin(1.5 * r + 2.5 * np.sin(2 * a))) * np.minimum(1, q * 5)
        return smax((Z - top) * 0.7, (r - edge) * 0.7, 0.7)
    return Func(fn, (-23.5, -23.5, H - 0.8), (23.5, 23.5, H + 4.2))


def _shield(c, M, seed):
    """Round shield with a rim, a boss and planks, eaten through in ragged holes. Columns of M: across, up, out."""
    nz = Noise3(1.2, seed)
    t = config.fdm_pick(0.42, 0.6)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r = np.sqrt(u * u + v * v)
        w = w + 0.045 * r * r - 0.4  # dished
        plank = 0.09 * np.clip(1 - np.abs(((u / 1.5) % 1.0) - 0.5) / 0.09, 0, 1)
        rim = 0.24 * np.clip((r - 4.1) / 0.15, 0, 1)
        body = np.maximum(r - 4.9, np.abs(w) - t + plank - rim)
        eaten = 10.0
        for hu, hv, hr in ((2.3, 1.6, 1.25), (-1.9, 2.9, 0.8), (3.9, -1.6, 1.2), (-2.6, -1.4, 0.65)):
            eaten = np.minimum(eaten, np.sqrt((u - hu) ** 2 + (v - hv) ** 2) - hr)
        body = smax(body, -(eaten + 0.45 * nz(X, Y, Z)), 0.2)
        boss = np.sqrt(u * u + v * v + (w * 1.1) ** 2) - 1.35
        return np.minimum(body, boss) * 0.8
    return Func(fn, c - 5.4, c + 5.4)


def _skeleton(H, seed):
    """The victim from the ribs up, leaning out of the slick. Returns ops."""
    c = np.array([1.2, -11.8, H + 4.9])
    R = rot_matrix(34, 6, 12)
    ops, info = ribcage_ops(c, R, s=1.0, r=0.4)
    sp = info["spine"]
    nk = sp[-1] + R @ np.array([0, -0.7, 1.5])
    ops += spine_ops([sp[0] - R @ np.array([0, 0, 1.2])] + list(sp) + [nk], R @ np.array([0, 1.0, 0]), procs=True)
    sk = nk + np.array([0.1, -1.5, 2.1])
    ops += skull_ops(sk, rot_matrix(-20, 6, 24), s=0.98, jaw_open=26.0, teeth=not config.FDM)[0]
    ops.append(("add", _limb([nk, sk + (0, 0.7, -1.0)], [0.6, 0.6], 2), 0.15))
    rf = config.r_feature
    for sx, el, wr, f_, up in ((1, (7.2, -14.6, 3.4), (7.0, -18.6, 2.0), (-0.12, -1.0, -0.1), (0, 0, 1.0)),
                               (-1, (-4.6, -14.4, 6.8), (-6.4, -16.2, 11.0), (-0.3, -0.45, 1.0), (0, 1.0, 0.3))):
        E, W = np.array(el) + (0, 0, H), np.array(wr) + (0, 0, H)
        ops += arm_ops(info["shoulders"][sx], E, W, np.array([sx, 0, 0.0]), r=0.5)
        f = _n(f_)
        u = _n(np.asarray(up, float) - f * (np.asarray(up, float) @ f))
        s = np.cross(f, u)
        ops.append(("add", Ellipsoid(W + f * 0.45, (0.8, 0.42, 0.6), np.stack([s, u, f], 1)), 0.12))
        for x in (-0.75, -0.25, 0.25, 0.75):  # metacarpals and clawing fingers
            k = W + f * 1.8 + s * x * 1.15 + u * 0.15
            m = k + f * 0.95 + s * x * 0.4 + u * 0.35
            t = m + f * 0.75 + s * x * 0.2 - u * 0.75
            ops += [("add", Tube([W + f * 0.5 + s * x * 0.7, k], [rf(0.33), rf(0.36)]), 0.05), ("add", Sphere(k, rf(0.43)), 0.05),
                    ("add", Tube([k, m], [rf(0.33), rf(0.37)]), 0.04), ("add", Tube([m, t], [rf(0.36), config.fdm_pick(0.28, 0.5)]), 0.04)]
        k = W + f * 0.7 - s * sx * 1.05 + u * 0.1
        ops.append(("add", _limb([W + f * 0.2, k, k + f * 0.9 - s * sx * 0.5], [rf(0.34), rf(0.38), config.fdm_pick(0.29, 0.5)], 3), 0.05))
    return ops


def build(seed=1627):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 31.0), config.vox(config.fdm_pick(0.15, 0.16)))
    # ---- slick, mound and crest
    ops = [("add", _slick(H, R_top, seed), 0.0),
           ("add", Ellipsoid(P(0, 4.5, 2.0), (13.5, 10.5, 6.5)), 3.0),
           ("add", Ellipsoid(P(0.5, 7.0, 7.0), (10.5, 6.8, 6.5)), 3.0)]
    tips = []
    for x, h, reach, drop in ((-8.6, 17.5, -1.5, 3.4), (-5.2, 22.5, -5.0, 5.6), (-1.4, 26.0, -8.2, 4.0), (2.6, 26.4, -9.4, 6.4), (6.4, 22.0, -6.4, 4.2), (9.4, 16.5, -2.2, 4.6)):
        q = x * 0.9
        pts = [P(x, 8.5, 4.0), P(x, 9.4, h * 0.45), P(x * 0.96, 7.6, h * 0.78), P(q, 2.6, h - 1.6), P(q, reach * 0.6, h - 1.9), P(q * 0.97, reach, h - 4.6), P(q * 0.95, reach + 0.2, h - 5.6 - drop)]
        ops.append(("add", _limb(pts, [5.0, 4.4, 3.5, 2.9, 2.3, 1.55, 0.75], 3), 2.6 if tips else 3.0))
        tips.append([P(q, reach * 0.35, h - 2.2)] + pts[-2:])
    # hollow the crest from the front
    ops.append(("sub", Ellipsoid(P(0, -4.2, 12.2), (7.6, 7.0, 7.4), rot_matrix(-10, 0, 0)), 2.5))
    # ---- pseudopods
    ops += [("add", _limb([P(-9, 1, 4.0), P(-14.0, -3.0, 6.4), P(-15.4, -9.0, 6.8), P(-12.4, -14.4, 5.4), P(-8.4, -16.8, 5.6)], [4.2, 2.9, 2.1, 1.6, 1.35], 4), 2.2),
            ("add", Ellipsoid(P(-7.6, -17.0, 5.6), (2.0, 1.7, 1.7)), 0.9),
            ("add", _limb([P(9, 2, 5.0), P(14.6, 0.6, 9.0), P(17.6, -2.4, 14.4), P(16.4, -6.2, 18.4), P(13.4, -7.4, 18.0)], [4.0, 2.7, 1.95, 1.5, 1.1], 4), 2.2),
            ("add", Ellipsoid(P(12.8, -7.4, 17.4), (1.6, 1.5, 1.7)), 0.8)]
    # ---- bud and its neck
    ops += [("add", Ellipsoid(P(-13.4, 11.4, 2.6), (5.4, 5.0, 4.8)), 1.8), ("add", _limb([P(-12.5, 10.5, 4.0), P(-9.5, 9.0, 4.6), P(-5, 7.5, 7.0)], [3.2, 2.5, 4.0]), 1.8)]
    f.apply_ops(ops)
    # ---- skin: ropes of slime running down with the flow
    n1, n2, wp = Noise3(1.0, seed + 1, n=64), Noise3(1.0, seed + 2, n=64), Noise3(7.0, seed + 3)
    band = np.nonzero(np.abs(f.d) < 1.0)
    p = f.lo + f.h * np.stack(band, 1).astype(np.float32)
    X, Y, Z = p.T
    w = wp(X, Y, Z)
    r1 = 0.5 - np.abs(n1((X + 1.6 * w) / 2.3, (Y + 1.6 * w) / 6.0, Z / 11.0))
    r2 = 0.5 - np.abs(n2((X + w) / 1.15, Y / 3.2, Z / 5.0))
    amp = np.clip((Z - H - 1.0) / 2.5, 0.15, 1)
    f.d[band] -= (amp * (0.85 * (r1 - 0.28) + 0.28 * (r2 - 0.28))).astype(np.float32)
    # ---- strands from the lip to the mound, drips off the pseudopods: after the skin, whose furrows would cut them
    ops = []
    for t in tips:  # the fingers of the lip
        ops += [("add", _limb(t, [2.0, 1.45, 0.75], 4), 0.9), ("add", Ellipsoid(t[-1] - (0, 0, 0.3), (0.95, 0.95, 1.4)), 0.6)]
    for a, b, sag in (((-4.6, -2.0, 15.6), (-3.0, 0.4, 7.6), -0.6), ((3.6, -4.4, 18.0), (4.6, -1.6, 6.4), 0.8), ((0.6, 1.8, 18.4), (0.2, 2.2, 8.0), 0.0)):
        a, b = P(*a), P(*b)
        m = (a + b) / 2 + (sag, 0, 0)
        ops.append(("add", _limb([a, (a + m) / 2, m, (m + b) / 2, b], [1.7, 0.85, 0.62, 0.85, 1.9]), 1.0))
    for x, y, z, ln in ((-15.2, -8.0, 5.4, 3.4), (-13.0, -13.6, 4.4, 2.6), (17.4, -2.6, 12.8, 4.2), (16.0, -6.4, 17.2, 4.6), (13.0, -7.8, 16.2, 3.6), (15.6, -0.8, 8.0, 4.0)):
        q = P(x, y, z)
        ops += [("add", _limb([q, q - (0, 0, ln * 0.45), q - (0, 0, ln * 0.8)], [1.2, 0.62, 0.55]), 0.8), ("add", Ellipsoid(q - (0, 0, ln * 0.95), (0.85, 0.85, 1.15)), 0.4)]
    f.apply_ops(ops)
    # ---- blisters, craters
    rng = np.random.default_rng(seed)
    for i in range(46):
        a = rng.uniform(0, 2 * math.pi)
        o = P(0, 5.0, 6.0) if i % 4 else P(-13.4, 11.4, 3.0)
        d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.15, 0.9)]))
        tp = f.surface_point(o, d, t_max=16.0 if i % 4 else 7.5)
        if tp is None or tp[2] < H + 1.6:
            continue
        r = rng.uniform(0.45, 1.25)
        if i % 5 == 0:
            r = max(r, 0.95)
            f.add(Torus(tp - d * 0.1, d, r, 0.46), k=0.5)
            f.sub(Ellipsoid(tp + d * 0.3, (r * 0.75,) * 3), k=0.25)
        else:
            f.add(Sphere(tp - d * r * 0.35, r), k=0.4)
    for i in range(18):  # bubbles in the slick
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(11, 17)
        tp = f.surface_point(P(r * math.cos(a), r * math.sin(a), 0.2), (0, 0, 1), t_max=6.0)
        if tp is not None:
            f.add(Sphere(tp, rng.uniform(0.4, 0.85)), k=0.25)
    tp = f.surface_point(P(2.2, 0.5, 22.0), (0, 0, 1), t_max=8.0)
    TOP = float(tp[2] - H) if tp is not None else 25.0
    Zg = f.grid()[2]
    Xg, Yg, _ = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.5) - np.broadcast_to(Zg, f.d.shape), np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3))).astype(np.float32)
    slime = f.to_manifold()
    # ---- the victim and gear, on a finer grid
    g = Field((-20.5, -23.4, H - 0.4), (21.5, -4.5, H + 18.0), config.vox(0.115))
    g.apply_ops(_skeleton(H, seed))
    if config.FDM:
        g.d -= 0.12
    g.add(Ellipsoid(P(1.0, -10.6, 1.6), (4.6, 3.6, 2.0)), k=0.8)  # slime closing over the ribs
    for a_, b_ in (((-1.4, -9.4, 2.5), (-1.6, -12.4, 7.2)), ((3.6, -9.6, 2.4), (3.4, -13.2, 7.4))):
        g.add(_limb([P(*a_), (P(*a_) + P(*b_)) / 2 + (0, 0.3, 0), P(*b_)], [1.3, 0.65, 0.8]), k=0.5)
    out = _n(np.array([0.45, -0.72, 0.62]))
    right = _n(np.cross((0, 0, 1.0), out))
    g.add(_shield(P(14.6, -11.4, 3.9), np.stack([right, np.cross(out, right), out], 1), seed + 4), k=0.1)
    # sword, point down
    sb = P(-3.6, -20.4, 0.3)
    sd = _n(np.array([-0.16, 0.05, 1.0]))
    sf = _n(np.cross(sd, (0.2, 1.0, 0)))
    SM = np.stack([sf, np.cross(sd, sf), sd], 1)
    nb = Noise3(0.9, seed + 6)
    th = config.fdm_pick(0.42, 0.58)

    def blade(X, Y, Z):
        d = [X - sb[0], Y - sb[1], Z - sb[2]]
        u, v, w_ = (SM[0, i] * d[0] + SM[1, i] * d[1] + SM[2, i] * d[2] for i in range(3))
        e = np.clip(nb(X, Y, Z) * 1.5 - 0.1, 0, 1) * np.clip((8.0 - w_) / 3.0, 0, 1)
        full = 0.14 * np.exp(-(u / 0.24) ** 2)
        return smax(np.abs(u) - 1.0 + 0.55 * e, np.maximum(np.abs(v) - th * (1 - 0.3 * np.abs(u)) + full * (w_ > 2), np.maximum(-w_ - 0.5, w_ - 9.0)), 0.1) * 0.8
    g.add(Func(blade, sb - (4, 3, 1), sb + (4, 3, 10.5)), k=0.05)
    g0 = sb + sd * 9.0
    g.add(_limb([g0 - sf * 2.3 - sd * 0.4, g0, g0 + sf * 2.3 - sd * 0.4], [0.62, 0.56, 0.62]), k=0.06)
    g.add(Tube([g0, g0 + sd * 3.0], [0.5, 0.45]), k=0.05)
    for j in range(5):
        g.add(Torus(g0 + sd * (0.6 + 0.5 * j), sd, 0.42, 0.2), k=0.04)
    g.add(Sphere(g0 + sd * 3.4, 0.85), k=0.05)
    g.add(Ellipsoid(sb + (0, 0, 0.3), (2.6, 2.0, 1.1)), k=0.6)
    # dented helmet with a nose guard, on its side
    hc = P(9.0, -19.0, 1.9)
    HM = rot_matrix(24, -28, 35)
    L = lambda x, y, z: hc + HM @ np.array([x, y, z])  # noqa: E731
    g.add(Ellipsoid(L(0, 0, 0.2), (2.0, 2.3, 2.1), HM))
    g.sub(Ellipsoid(L(0, -0.3, -1.6), (1.55, 1.8, 1.5), HM), k=0.12)
    g.sub(Ellipsoid(L(1.4, -0.6, 2.2), (1.2, 1.2, 0.7), HM), k=0.4)
    g.add(Torus(L(0, 0, -0.5), HM @ np.array([0, 0, 1.0]), 2.12, 0.42), k=0.12)
    g.add(_limb([L(0, -2.1, 0.6), L(0, -2.5, -0.6), L(0, -2.45, -1.7)], [0.42, 0.45, 0.42]), k=0.1)
    g.add(_limb([L(0, -2.0, 1.1), L(0, 0, 2.45), L(0, 2.1, 0.9)], [0.35, 0.38, 0.35]), k=0.12)
    Zg = g.grid()[2]
    g.d = np.maximum(g.d, (H - 0.3) - np.broadcast_to(Zg, g.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    # acid-eaten pits
    pits = Field((-R_top, -R_top, H - 0.35), (R_top, R_top, H + 1.2), config.vox(0.16))
    for x, y, a, s in ((-17.5, -12.5, 0, 1.0), (19.4, 4.0, 40, 1.1), (11.5, 18.2, 70, 1.0), (-3.0, 21.2, 15, 0.9), (-20.6, 2.6, 80, 0.9)):
        pits.add(Ellipsoid(P(x, y, 0.45), np.array([1.9, 1.3, 0.75]) * s, rot_matrix(0, 0, a)), k=0.3)
        for j in range(3):
            pits.add(Ellipsoid(P(x + 1.6 * math.cos(a + 2 * j), y + 1.6 * math.sin(a + 2 * j), 0.45), np.array([0.8, 0.7, 0.6]) * s), k=0.3)
    m = (base - pits.to_manifold()) + slime + g.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the crest above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_pudding.py",
#  "items": [
#   {"id": "detail:black_pudding", "name": "Black Pudding", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/black_pudding.jpg", "hp": 85, "armor_class": 7, "challenge": 4.0, "stat_block": "Black Pudding (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["caves", "ruins", "sewer", "underdark", "water"],
#     "features": ["budding blob", "corrosive slime", "pseudopods", "sunken bones"],
#     "gear": ["bones", "dissolved helm", "shield", "sword"],
#     "immunity": ["acid", "cold", "lightning", "slashing"],
#     "pose": ["rearing like a breaking wave"],
#     "race": ["black pudding"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///
