"""Animated Broom, Small (on a 25 mm base): a witch's besom come to life in a scullery, rearing up on the dust it
has swept and swinging its handle at whoever has walked in.

Broom: a crooked ash handle with knots, a grain of long grooves and a band of carved runes (resin), a hanging
loop of cord through its end; a bundle of twigs round a solid core, bound with three turns of cord and a peg, the
twigs bent sideways by the swing and splayed at the tips, with a few snapped and sticking out.

Dust: the broom hovers, so what carries it is a low whirl of swept dust: billows heaped under the twigs and three
arms of dust puffs spiralling out over the floor, with wisps curling up off them and twigs caught in them.

Base (cobblestone): a wooden bucket knocked over with its water running out, a broken crock and a mouse on the run.

Sources: Small construct (animated object), habitat urban, as listed for the 2024 Monster Manual by aidedd.org.
The sculpt is original. No stat block in SRD 5.1 or SRD 5.2, so the base carries the name only.

Conventions: millimetres, Z up, the broom swings toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Local, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops

META = {"name": "Animated Broom", "diam": 25.0, "size": "S", "height": 25.0, "color": (164, 132, 92)}
TAGS = {"category": "monster", "race": "animated broom", "creature_type": "construct", "role": "guardian",
        "weapons": ["broomstick"], "gear": ["bucket", "crock"], "armor": "none",
        "features": ["animated object", "twigs", "runes", "dust", "hovering", "mouse"],
        "pose": "rearing up and swinging its handle"}


def _bez(p0, p1, p2, t):
    return (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2


def build(seed=1097):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    rng = np.random.default_rng(seed)
    rf, pick = config.r_feature, config.fdm_pick
    A3 = lambda *q: np.array(q, float)  # noqa: E731
    neck = A3(0.2, 1.4, H + 11.0)                                           # where the twigs are bound to the handle
    foot = A3(3.0, 2.2, H + 2.4)                                            # middle of the splayed twig ends
    end = A3(-5.6, -5.0, H + 25.0)                                          # free end of the handle
    bow = A3(-0.6, -0.4, H + 19.5)
    ops = []
    # ---- handle: a crooked pole, thicker at the neck, with knots
    n = 26
    H_ = [_bez(neck + A3(0.5, 0.2, -2.0), bow, end, t) for t in np.linspace(0, 1, n)]
    for i in range(1, n - 1):                                               # natural crook
        H_[i] = H_[i] + 0.22 * np.array([math.sin(i * 0.9), math.cos(i * 0.7), 0])
    rh = [0.98 - 0.2 * i / (n - 1) for i in range(n)]
    ops += [("add", Cone(H_[i], H_[i + 1], rh[i], rh[i + 1]), 0.12) for i in range(n - 1)]
    ops.append(("add", Sphere(end, 1.0), 0.25))                             # worn, rounded end
    for i, a in ((8, 0.6), (14, 3.4), (20, 5.0)):                           # knots: a swelling with a cut-off branch stub
        d = _n(H_[i + 1] - H_[i])
        u, v, _ = frame(d)
        w = math.cos(a) * u + math.sin(a) * v
        ops.append(("add", Ellipsoid(H_[i] + w * 0.25, (0.95, 0.95, 0.95)), 0.35))
        ops.append(("add", Cone(H_[i], H_[i] + w * 1.35 + d * 0.3, 0.55, 0.5), 0.2))
    # ---- twigs round a solid core, bent by the swing and splayed at the tips
    ax = _n(foot - neck)
    mid = 0.5 * (neck + foot) + A3(-0.9, 0.0, -0.4)
    core = [_bez(neck, mid, foot, t) for t in np.linspace(0, 0.9, 9)]
    ops += [("add", Cone(a, b, 1.1 + 0.2 * i, 1.3 + 0.2 * i), 0.2) for i, (a, b) in enumerate(zip(core[:-1], core[1:]))]
    u, v, _ = frame(ax)
    nt = pick(120, 58)
    for i in range(nt):
        q = math.sqrt((i + 0.5) / nt)
        a = i * 2.39996
        w = math.cos(a) * u + math.sin(a) * v
        r0 = rf(0.34) * rng.uniform(0.95, 1.2)
        ln = rng.uniform(0.88, 1.08)
        p0 = neck + w * (1.05 * q) - ax * 0.6
        p1 = mid + w * (2.6 * q) + ax * 0.3
        p2 = foot + w * (4.4 * q) + ax * (rng.uniform(-0.5, 0.7) - 1.1 * q * q) + rng.normal(0, 0.25, 3)
        ops += bezier_tube_ops(p0, p1, p0 + (p2 - p0) * ln, r0, rf(0.33), n=8, k=0.02)
    for a, t, l in ((0.4, 0.35, 2.4), (2.2, 0.5, 2.6), (3.9, 0.3, 2.2), (5.3, 0.55, 2.4)):    # snapped twigs sticking out
        w = math.cos(a) * u + math.sin(a) * v
        p = _bez(neck, mid, foot, t) + w * (1.1 + 1.6 * t)
        k1 = p + _n(w + ax * 0.9) * l * 0.55
        ops += [("add", Cone(p, k1, rf(0.34), rf(0.32)), 0.08), ("add", Cone(k1, k1 + _n(w * 0.4 + ax) * l * 0.6, rf(0.32), rf(0.3)), 0.02)]
    # ---- cord binding and its peg
    for t, r in ((-0.35, 1.42), (0.45, 1.55), (1.25, 1.72)):
        c = neck + ax * t
        ops.append(("add", Cone(c - ax * 0.2, c + ax * 0.2, r), 0.05))
        ops.append(("add", Torus(c, _n(ax + 0.12 * u), r + 0.08, rf(0.36)), 0.03))
    pg = neck + ax * 0.45
    ops.append(("add", Cone(pg - v * 2.6, pg + v * 2.5, rf(0.38), rf(0.42)), 0.05))
    ops += bezier_tube_ops(neck + ax * 1.2 + u * 1.7, neck + ax * 2.4 + u * 3.0, neck + ax * 3.6 + u * 2.5, rf(0.32), rf(0.3), n=7, k=0.05)   # loose cord end
    # ---- hanging loop through the end of the handle
    d = _n(H_[-1] - H_[-3])
    lp = end - d * 0.5
    L1, L2 = lp + A3(-1.5, -0.4, -1.6), lp + A3(-0.3, -1.5, -3.6)
    ops += bezier_tube_ops(lp + A3(-0.5, 0.2, 0), L1 + A3(-0.6, 0.4, 0), L2, rf(0.32), rf(0.32), n=9, k=0.05)
    ops += bezier_tube_ops(lp + A3(0.3, -0.7, 0), lp + A3(1.1, -1.9, -1.8), L2, rf(0.32), rf(0.32), n=9, k=0.05)
    ops.append(("add", Sphere(L2, rf(0.5)), 0.1))
    f = field_from_ops(ops, h, pad=0.8)
    if not config.FDM:
        for i in range(3, n - 3):                                           # wood grain: short grooves along the pole
            d = _n(H_[i + 1] - H_[i])
            uu, vv, _ = frame(d)
            for g in range(5):                                              # runs of four or five segments, staggered
                if (i + 3 * g) % 7 > 4 or i in (10, 11, 12, 13) and g in (3, 4):
                    continue
                a = 2 * math.pi * g / 5 + 0.05 * i
                w = math.cos(a) * uu + math.sin(a) * vv
                f.sub(Cone(H_[i] + w * (rh[i] + 0.04), H_[i + 1] + w * (rh[i + 1] + 0.04), 0.13), k=0.03)
        for j, i in enumerate((10, 11, 12, 13)):                            # carved runes facing the front
            d = _n(H_[i + 1] - H_[i])
            w = _n(A3(0.2, -1, 0) - d * (A3(0.2, -1, 0) @ d))
            s = np.cross(d, w)
            c = H_[i] + w * (rh[i] + 0.03)
            for a, b in (((-0.3, 0.0), (0.3, 0.0)), ((0.0, 0.0), (0.22 * (-1) ** j, 0.28))):
                f.sub(Cone(c + d * a[0] + s * a[1], c + d * b[0] + s * b[1], 0.12), k=0.02)
    # ---- the whirl of swept dust that carries it
    dops = []
    c0 = A3(foot[0] - 0.4, foot[1], H)
    for i in range(24):                                                     # billows heaped under the twigs
        q = math.sqrt((i + 0.5) / 24)
        a = i * 2.39996
        r = 1.75 - 0.55 * q + rng.uniform(-0.1, 0.25)
        dops.append(("add", Ellipsoid(c0 + A3(3.7 * q * math.cos(a), 3.7 * q * math.sin(a), 1.5 * (1 - q) + 0.55), (r, r, r * 0.95)), 0.22))
    for a0, r1 in ((0.4, 6.6), (2.6, 8.4), (4.5, 7.6)):                     # arms spiralling out: puffs of uneven size, thinning to wisps
        for i, t in enumerate(np.linspace(0, 1, 17)):
            a = a0 + 2.0 * t
            rr = 2.8 + (r1 - 2.8) * t
            tg = A3(-math.sin(a), math.cos(a), 0)
            for k in range(2 if t < 0.75 else 1):
                r = (1.25 - 0.75 * t) * rng.uniform(0.75, 1.2)
                w = rr + rng.uniform(-0.8, 0.8) * (1.1 - 0.7 * t)
                p = A3(c0[0] * (1 - 0.8 * t) + w * math.cos(a), c0[1] * (1 - 0.8 * t) + w * math.sin(a), H + 0.25 + 0.35 * r)
                dops.append(("add", Ellipsoid(p, (r, r, 0.8 * r + 0.15)), 0.18))
            if i % 4 == 3:                                                  # a wisp licking up and curling over
                q = p + tg * 0.5 + A3(0, 0, 0.45 * r)
                rw = rf(0.42)
                dops += bezier_tube_ops(p, q + tg * 0.9 + A3(0, 0, 0.5), q + tg * 0.9 + A3(0, 0, 1.4), rw * 1.6, rw, n=7, k=0.2)
                dops += bezier_tube_ops(q + tg * 0.9 + A3(0, 0, 1.4), q + tg * 0.8 + A3(0, 0, 2.1), q + tg * 0.05 + A3(0, 0, 1.75), rw, rf(0.3), n=6, k=0.05)
    for x, y, a in ((-3.4, 5.6, 0.5), (6.6, -3.0, 2.2), (0.6, -4.2, 1.1)):  # twigs caught in the dust
        w = A3(math.cos(a), math.sin(a), 0.35)
        p = A3(x, y, H + 0.8)
        dops.append(("add", Cone(p - w * 1.4, p + w * 1.4, rf(0.32), rf(0.3)), 0.05))
    dust = field_from_ops(dops, h, pad=0.6)
    # ---- scullery floor: bucket, spilled water, crock, mouse
    gops = []
    bk = Local(A3(-6.6, 1.2, H + 2.05), rot_matrix(0, 0, 205) @ rot_matrix(0, 90, 0))        # local Z runs along the bucket to its mouth
    gops.append(("add", bk.cone((0, 0, -1.6), (0, 0, 1.2), 1.62, 2.0), 0.0))
    gops.append(("sub", bk.box((0, 0, -3.3), (3, 3, 1.5)), 0.03))           # flat bottom
    gops.append(("sub", bk.box((0, 0, 3.6), (3, 3, 1.5)), 0.03))            # open mouth
    gops.append(("sub", bk.cone((0, 0, pick(-0.2, 0.9)), (0, 0, 3.6), pick(1.1, 1.0), pick(1.5, 1.3)), 0.04))
    for z, r in ((-1.1, 1.66), (1.25, 1.98)):                               # hoops
        gops.append(("add", Torus(bk.p((0, 0, z)), bk.R @ A3(0, 0, 1), r, rf(0.3)), 0.04))
    if not config.FDM:                                                      # joints between the staves
        for k in range(12):
            a = 2 * math.pi * k / 12
            gops.append(("sub", bk.cone((1.68 * math.cos(a), 1.68 * math.sin(a), -1.9), (2.08 * math.cos(a), 2.08 * math.sin(a), 2.2), 0.12), 0.02))
    gops += [("add", p, 0.05) for _o, p, _k in bezier_tube_ops(bk.p((0, 2.0, 1.5)), bk.p((3.6, 0.0, 4.4)), bk.p((0, -2.0, 1.5)), rf(0.32), rf(0.32), n=12)]    # bail
    for x, y, a, b in ((-8.2, -1.6, 1.8, 1.3), (-7.4, -3.6, 1.9, 1.5), (-5.6, -5.4, 1.7, 1.2), (-7.6, -5.6, 1.0, 0.8)):          # water
        gops.append(("add", Ellipsoid((x, y, H + 0.15), (a, b, 0.42)), 0.5))
    cr = Local(A3(3.4, -7.9, H + 0.95), rot_matrix(0, 0, 30) @ rot_matrix(68, 0, 0))         # crock on its side, its shoulder broken out
    gops.append(("add", cr.ell((0, 0, 0), (1.5, 1.5, 1.7)), 0.0))
    gops.append(("add", cr.cone((0, 0, 1.3), (0, 0, 2.0), 0.95, 1.0), 0.15))
    gops.append(("add", Torus(cr.p((0, 0, 2.2)), cr.R @ A3(0, 0, 1), 0.86, rf(0.36)), 0.05))
    gops.append(("sub", cr.cone((0, 0, 2.3), (0, 0, 4.0), pick(0.5, 0.42)), 0.04))
    gops.append(("sub", cr.ell((0.9, 1.45, -0.3), (0.8, 0.7, 0.75)), 0.03))
    for x, y, a in ((5.9, -7.2, 20), (6.6, -6.2, 80), (1.2, -10.0, 140)):    # shards
        gops.append(("add", Box((x, y, H + 0.45), (0.75, 0.5, pick(0.32, 0.5)), 0.08, rot_matrix(14, 10, a)), 0.02))
    ms = Local(A3(-1.9, -7.9, H + 0.8), rot_matrix(0, 0, 38), 1.2)              # mouse running off, facing local -Y
    gops.append(("add", ms.ell((0, 0.5, 0.05), (0.72, 1.15, 0.72)), 0.0))
    gops.append(("add", ms.cone((0, -0.6, 0.1), (0, -1.55, -0.12), 0.5, 0.28), 0.25))
    for sx in (-1, 1):
        gops.append(("add", ms.ell((sx * 0.46, -0.5, 0.62), (0.42, pick(0.33, 0.42), 0.42)), 0.06))      # ears
        gops.append(("sub", ms.sphere((sx * 0.36, -1.12, 0.26), 0.12), 0.02))
        gops.append(("add", ms.cone((sx * 0.45, -0.4, -0.3), (sx * 0.62, -1.1, -0.6), rf(0.26), rf(0.24)), 0.1))
        gops.append(("add", ms.cone((sx * 0.5, 1.0, -0.2), (sx * 0.75, 1.7, -0.6), 0.42, rf(0.26)), 0.1))
    gops += bezier_tube_ops(ms.p((0, 1.5, -0.1)), ms.p((0.9, 2.8, -0.35)), ms.p((-0.4, 4.0, -0.3)), rf(0.3), rf(0.3), n=9, k=0.1)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    for fl in (f, dust, ground):
        X, Y, Z = fl.grid()
        fl.d = np.maximum(fl.d, (H - 0.6) - np.broadcast_to(Z, fl.d.shape)).astype(np.float32)
        fl.d = np.maximum(fl.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + ground.to_manifold() + dust.to_manifold() + f.to_manifold()


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/animated_broom.py",
#  "items": [
#   {"id": "detail:animated_broom", "name": "Animated Broom", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/animated_broom.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["urban"],
#     "features": ["animated object", "dust", "hovering", "mouse", "runes", "twigs"],
#     "gear": ["bucket", "crock"],
#     "pose": ["rearing up and swinging its handle"],
#     "race": ["animated broom"],
#     "role": ["guardian"],
#     "weapons": ["broomstick"]}}
#  ]}
# ///
