"""Piercer, Medium, 25 mm base: a roper's young, which hides on cave ceilings in a rock-like shell with the look
of a stalactite, waits for something to walk beneath it and lets go. It has just landed: point down, driven
clean through an adventurer's round shield and into the cave floor, leaning with the shock, its one eye rolled
wide and its toothy maw agape in the side of the stone.

Body: a stalactite as one solid of revolution with fluted flowstone, drip ledges and chipped plates; the broad
upper end, torn off the ceiling, is a crown of stone shards round a pad of flesh dotted with suckers. The eye
sits in a heavy-lidded socket under a stone brow; the maw below it is ringed with uneven fangs.

Base (rocky): the split shield (planks, riveted iron rim, splinters bent up round the point), slabs of the
floor thrown up round it, the victim's snapped spear, and two stalagmites.

No SRD stat block, so the base is engraved with the name only. Size, ceiling-climbing and the drop attack are from
the stat block summary at https://www.aidedd.org/monster/piercer.

Conventions: millimetres, Z up, the eye faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.gibbering_mouther import eye
from detailed.grell import _Squash
from detailed.mummy import Band
from detailed.shrieker import _Local
from detailed.undead import Tube

META = {"name": "Piercer", "diam": 25.0, "size": "M", "height": 24.0, "color": (140, 132, 120)}
TAGS = {"category": "monster", "race": "piercer", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["bite", "drop"], "gear": ["shield", "spear"], "armor": "none",
        "features": ["stalactite shell", "single eye", "fanged mouth", "cave base"], "pose": "driven point-first into the floor"}
HEAD_TOP = None
LEN = 24.5  # tip to the ceiling end (mm)


def build(seed=1150):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.095)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    n1, n2, n3 = Noise3(3.2, seed), Noise3(1.1, seed + 1), Noise3(0.55, seed + 2)
    foot = np.array([-0.6, 1.0, H - 0.5])
    M = rot_matrix(6, 9, 0)  # leaning with the shock
    ax = M @ np.array([0, 0, 1.0])
    S = np.array([-2.0, 0.0, 2.0, 5.0, 9.0, 13.0, 17.0, 20.5, 23.0, 28.0])
    RR = np.array([1.0, 1.2, 1.5, 2.1, 3.3, 4.45, 5.3, 5.9, 6.0, 6.0])

    def shell(u, v, w):
        u, v, w = np.broadcast_arrays(u, v, w)
        a = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v)
        lo = n1(u, v, w)
        R = np.interp(w, S, RR)
        R = R * (1 + 0.05 * np.sin(2 * a + 1.0) + 0.04 * np.sin(3 * a + 0.25 * w))
        fl = 0.16 * np.abs(np.sin(4.5 * a + 0.8 * lo + 0.12 * w)) * np.clip(w / 6, 0.2, 1)  # flowstone flutes
        saw = np.mod(w + 1.1 * lo + 0.5 * np.sin(2 * a), 2.9) / 2.9  # drip ledges: each band swells, then steps in below
        led = 0.42 * np.clip(1 - saw / 0.75, 0, 1) * np.clip(saw / 0.12, 0, 1) * np.clip(w / 5, 0.3, 1)
        d = r - R - led + fl - 0.3 * lo - 0.13 * n2(u, v, w) - 0.05 * n3(u, v, w)
        return smax(d * 0.9, w - LEN + 0.8, 1.2)
    f = Field((-R_b + 0.1, -R_b + 0.1, H - 0.7), (R_b - 0.1, R_b - 0.1, H + 27.0), h)
    mid = foot + ax * 12.0
    f.add(_Local(mid, M, lambda u, v, w: shell(u, v, w + 12.0), 15.5))
    # ---- the ceiling end: a crown of torn stone round a wrinkled, sucker-dotted pad of flesh
    top = foot + ax * (LEN - 0.9)
    stone = lambda X, Y, Z: 0.3 * n2(X, Y, Z) + 0.12 * n3(X, Y, Z)  # noqa: E731
    f.add(Displace(Ellipsoid(top - ax * 0.3, (4.7, 4.7, 1.9), M), lambda X, Y, Z: 0.2 * n2(X, Y, Z), 0.3), k=0.4)
    for j in range(13):  # shards of the shell's broken rim, uneven, leaning outward
        t = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / 13
        d = np.array([math.cos(t), math.sin(t), 0.0])
        q, ln = top + M @ (d * 5.35 - [0, 0, 1.4]), rng.uniform(1.7, 3.3)
        f.add(Displace(_Squash(Cone(q, q + M @ (d * 0.14 * ln + [0, 0, ln]), rng.uniform(1.7, 2.2), config.fdm_pick(0.42, 0.75)), q, M @ d, config.fdm_pick(0.62, 0.75)), lambda X, Y, Z: 0.12 * n2(X, Y, Z), 0.15), k=0.15)
    for ring, (n, r, s) in enumerate(((9, 3.2, 0.62), (5, 1.6, 0.5))):  # suckers
        for j in range(n):
            t = 2 * math.pi * (j + 0.5 * ring + rng.uniform(-0.15, 0.15)) / n
            q = f.surface_point(top - ax * 2.0 + M @ np.array([r * math.cos(t), r * math.sin(t), 0.0]), ax, t_max=6.0)
            if q is None:
                continue
            f.add(Torus(q - ax * 0.12, ax, s, 0.34), k=0.3)
            if not config.FDM:
                f.sub(Sphere(q + ax * 0.15, s * 0.62), k=0.15)
    # ---- the eye, under a stone brow
    fwd = _n(M @ np.array([0.05, -1.0, 0.0]))
    sx, up = M @ np.array([1.0, 0, 0]), ax
    ep = f.surface_point(foot + ax * 18.0, fwd, t_max=12.0)
    en = _n(fwd - up * 0.12)
    f.sub(Ellipsoid(ep + en * 0.5, (2.7, 1.7, 2.0), M), k=0.5)
    eye(f, ep - en * 1.25, en, 1.35, rng)
    for s in (-1, 1):  # two slabs meeting in a scowl
        f.add(Displace(Ellipsoid(ep + up * 2.15 + sx * s * 1.35 + fwd * 0.05, (1.9, 1.25, 0.75), M @ rot_matrix(0, -s * 16, 0)), stone, 0.4), k=0.45)
    # ---- the maw
    mc = foot + ax * 12.0
    mp = f.surface_point(mc, fwd, t_max=12.0)
    aw, ah = 2.8, 1.9
    f.sub(Ellipsoid(mp - fwd * 0.2, (aw, 2.6, ah), M), k=0.35)
    lip = []
    for t in np.linspace(0, 2 * math.pi, 41):
        o = mc + up * ah * 1.12 * math.sin(t)
        d = _n(fwd * 3.6 + sx * aw * 1.1 * math.cos(t))
        q = f.surface_point(o, d, t_max=12.0)
        lip.append(q - d * 0.18 if q is not None else mp + sx * aw * math.cos(t) + up * ah * math.sin(t))
    dep = np.array([(q - mc) @ fwd for q in lip[:-1]])  # follow the stone without its ledges
    dep_s = sum(np.roll(dep, i) for i in range(-5, 6)) / 11
    lip = [q + fwd * (dep_s[i % 40] - dep[i % 40]) for i, q in enumerate(lip)]
    f.add(Tube(lip, [0.5 + 0.12 * math.sin(3 * i) for i in range(len(lip))]), k=0.3)
    n_f = config.fdm_pick(16, 9)
    for j in range(n_f):
        t = 2 * math.pi * (j + 0.5 + rng.uniform(-0.15, 0.15)) / n_f
        i = t / (2 * math.pi) * (len(lip) - 1)
        q = lip[int(i)] + (lip[min(int(i) + 1, len(lip) - 1)] - lip[int(i)]) * (i % 1) - fwd * 0.05
        ln = rng.uniform(1.15, 1.75) * (0.65 + 0.35 * abs(math.sin(t)))
        d = _n(-sx * 0.75 * math.cos(t) - up * math.sin(t) + fwd * 0.18)
        f.add(Cone(q, q + d * ln, config.fdm_pick(0.48, 0.56), _tip(0.14)), k=0.08)
    # ---- the shield it came through, tipped up round the point
    sc = np.array([-0.4, 0.4, H + 0.95])
    sn = _n(np.array([0.10, -0.10, 1.0]))
    e1, e2, _ = frame(sn, (0, 1, 0))
    Rs = np.stack([e1, e2, sn], 1)
    gops = [("add", Band(sc, sn, 6.6, 6.6, 0.62, rr=0.15), 0.0)]
    for k in range(-3, 4):  # planks
        a = sc + e1 * (1.75 * k + 0.87) + sn * 0.78
        gops.append(("sub", Box(a, (config.fdm_pick(0.13, 0.2), 6.6, 0.42), 0.05, Rs), 0.04))
    gops += [("add", Torus(sc + sn * 0.1, sn, 6.35, 0.68), 0.05)]
    for j in range(10):  # rivets
        t = 2 * math.pi * j / 10 + 0.2
        gops.append(("add", Sphere(sc + sn * 0.72 + 6.35 * (e1 * math.cos(t) + e2 * math.sin(t)), rf(0.36)), 0.06))
    # splits running out from the hole, and splintered plank ends bent up round the point
    for t, r in ((0.5, 6.3), (2.2, 5.0), (3.9, 6.2), (5.2, 4.6)):
        d = e1 * math.cos(t) + e2 * math.sin(t)
        s_ = np.cross(sn, d)
        P = [sc + sn * 0.6 + d * q + s_ * 0.3 * math.sin(2.6 * q) for q in np.linspace(1.4, r, 9)]
        gops.append(("sub", Tube(P, np.linspace(0.62, 0.2, 9)), 0.05))
    for j in range(9):
        t = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / 9
        d = e1 * math.cos(t) + e2 * math.sin(t)
        q = sc + sn * 0.3 + d * 2.3
        gops.append(("add", Box(q + sn * 0.7, (0.5, config.fdm_pick(0.34, 0.52), rng.uniform(0.9, 1.5)), 0.08,
                                np.stack([d, np.cross(sn, d), sn], 1) @ rot_matrix(0, rng.uniform(12, 30), 0)), 0.08))
    # thrown-up slabs of floor round the shield
    for t, r, s in ((-2.6, 9.3, 1.5), (-1.75, 9.6, 1.2), (-0.35, 9.5, 1.4), (0.3, 9.2, 1.0), (1.2, 9.4, 1.5), (3.0, 9.6, 1.3)):
        q = np.array([r * math.cos(t), r * math.sin(t), H + 0.25])
        gops.append(("add", Displace(Box(q, (s, s * 0.75, 0.55), 0.1, rot_matrix(0, 0, math.degrees(t)) @ rot_matrix(rng.uniform(-8, 8), 26, rng.uniform(-20, 20))), lambda X, Y, Z: 0.14 * n2(X, Y, Z), 0.2), 0.1))
    # the victim's snapped spear
    sp = config.r_haft(0.45)
    a, b = np.array([3.6, -9.6, H + 0.5]), np.array([9.6, -4.0, H + 0.9])
    gops += [("add", Cone(a, b, sp), 0.0)]
    d = _n(b - a)
    for s_, (e, ln) in enumerate(((b, 1.0), (b + np.array([0.25, -0.2, 0.2]), 0.7))):
        gops.append(("add", Cone(e - d * 0.3, e + d * ln + np.array([0, 0, 0.3 * s_]), config.fdm_pick(0.34, 0.5), _tip(0.15)), 0.05))
    hp = a - d * 0.2
    Rl = np.stack([_n(np.cross((0, 0, 1.0), d)), np.cross(d, _n(np.cross((0, 0, 1.0), d))), d], 1)
    gops += [("add", Ellipsoid(hp - d * 1.6, (0.95, config.fdm_pick(0.42, 0.55), 2.1), Rl), 0.08), ("add", Torus(hp + d * 0.4, d, sp, rf(0.25)), 0.06)]
    # a stalagmite under the old drip
    pt = np.array([-6.1, 7.2, H - 0.2])
    gops.append(("add", Displace(Cone(pt, pt + np.array([0.3, 0.2, 5.6]), 1.65, 0.75), lambda X, Y, Z: 0.35 * n2(X, Y, Z) + 0.14 * np.sin(4.2 * Z), 0.5), 0.3))
    gops.append(("add", Displace(Cone(pt + np.array([2.4, 1.3, 0]), pt + np.array([2.5, 1.4, 2.6]), 1.1, 0.5), lambda X, Y, Z: 0.25 * n2(X, Y, Z), 0.4), 0.3))
    g = field_from_ops(gops, h, pad=0.6)
    X, Y, Zg = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.1), g.d.shape)).astype(np.float32)
    Zf = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zf, f.d.shape)).astype(np.float32)
    tp = f.surface_point(foot + ax * 18, ax, t_max=12.0)
    HEAD_TOP = float(tp[2] - H)
    m_fig = max(f.to_manifold().decompose(), key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + g.to_manifold() + m_fig


def measure_height(m):
    """Top of the ceiling end above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/piercer.py",
#  "items": [
#   {"id": "detail:piercer", "name": "Piercer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/piercer.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "fanged mouth", "single eye", "stalactite shell"],
#     "gear": ["shield", "spear"],
#     "pose": ["driven point-first into the floor"],
#     "race": ["piercer"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "drop"]}}
#  ]}
# ///
