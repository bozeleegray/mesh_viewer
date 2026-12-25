"""Psychic Gray Ooze, Medium, 25 mm base: the Gray Ooze's stone-gray slime sheet welling out of a split in the
cobbles, rearing a pseudopod whose tip has swollen into a knot of lobes, with rings of psionic force
rippling up the column. Its victims are the same: a corroded breastplate and a skull half dissolved in the slick.

Variant of the Gray Ooze sculpt (detailed/gray_ooze.py), with the psionic changes below:
- Pseudopod tip: a brain-like knot of two lobes and a groove, in place of the plain hooked bulb.
- Psionic rings: two flat rings clamped round the column, the ripples of a Psychic Crush.
- Slick, body, blisters, craters, breastplate, skull, sword and cobblestone base as the Gray Ooze.

Engraved HP 37 (2024 Monster Manual Psychic Gray Ooze, Medium, CR 1, Psychic Crush 3d8 psychic).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube, skull_ops

META = {"name": "Psychic Gray Ooze", "diam": 25.0, "size": "M", "height": 12.0, "color": (128, 130, 132)}
TAGS = {"category": "monster", "race": "psychic gray ooze", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid", "psychic crush"], "gear": ["corroded breastplate", "corroded sword", "skull"], "armor": "none",
        "features": ["amoeboid", "stone camouflage", "pseudopod", "blisters", "psionic rings", "brain-lobed tip"],
        "pose": "welling from a crack, pseudopod rearing with psionic rings"}
TOP = None


def _curve(pts, n=6):
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-1]])


def _limb(pts, rs, n=6):
    Q = _curve(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _slick(H, seed):
    """The sheet of slime: a height over the plate, falling to nothing at a lobed edge."""
    nz = Noise3(2.4, seed + 7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - 0.2, Y - 0.6
        a, r = np.arctan2(y, x), np.sqrt(x * x + y * y)
        edge = 9.3 + 0.75 * np.sin(3 * a + 0.7) + 0.55 * np.sin(5 * a + 2.0) + 0.35 * np.sin(8 * a)
        q = np.clip(1 - r / edge, 0, 1)
        top = H + 0.25 + 1.15 * q ** 0.42 + 0.16 * nz(X, Y, Z * 0) * np.minimum(1, q * 5) + 0.1 * np.sin(2.6 * r + 2 * np.sin(2 * a)) * np.minimum(1, q * 4)
        return smax((Z - top) * 0.7, (r - edge) * 0.7, 0.4)
    return Func(fn, (-11.6, -11.6, H - 0.8), (11.6, 11.6, H + 2.2))


def _breastplate(c, M, seed):
    """A corroded breastplate about c: M columns are left, out of the chest, up."""
    nz = Noise3(1.0, seed)
    t = config.fdm_pick(0.38, 0.58)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        waist = 1.0 - 0.16 * np.exp(-((w + 1.7) / 0.9) ** 2) + 0.05 * np.clip(-w - 2.2, 0, 1)
        rx, ry = 2.55 * waist, 1.75 * waist + 0.22 * np.exp(-(u / 0.35) ** 2)  # keeled down the middle
        wt = np.clip(w - 0.6, 0, None)
        k0 = np.sqrt((u / rx) ** 2 + (v / ry) ** 2 + (wt / 3.1) ** 2) + 1e-6
        k1 = np.sqrt((u / rx ** 2) ** 2 + (v / ry ** 2) ** 2 + (wt / 9.6) ** 2) + 1e-6
        shell = np.abs(k0 * (k0 - 1.0) / k1)  # distance to the mid-surface
        neck = np.sqrt(u * u + (w - 3.5) ** 2) - 1.2
        arms = np.sqrt((np.abs(u) - 2.85) ** 2 + ((w - 1.9) / 1.35) ** 2) - 0.95
        made = np.maximum(np.maximum(0.2 - v, np.abs(w) - 3.0), np.maximum(-neck, -arms))  # the armourer's edges
        eaten = 10.0
        for hu, hw, hr in ((0.95, 0.3, 0.6), (-1.15, -0.7, 0.7), (0.25, -1.75, 0.4), (-0.45, 1.05, 0.34), (1.7, -2.5, 0.75)):
            eaten = np.minimum(eaten, np.sqrt((u - hu) ** 2 + (w - hw) ** 2) - hr)
        edge = np.maximum(made, -(eaten + 0.3 * nz(X, Y, Z)))
        r = t + 0.1 * np.clip(1 + (made + t) / 0.35, 0, 1)  # rolled rims
        # a slab with round edges, so no rim or hole ends in a wedge
        return (np.sqrt(np.maximum(edge + t, 0) ** 2 + shell ** 2) - r) * 0.75 + 0.02 * nz(X * 2, Y * 2, Z * 2)
    return Func(fn, c - 4.4, c + 4.4)


def build(seed=2531):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    rf = config.r_feature
    crust, patch, sag, fold = crust_fn(seed, amp=0.2, crack=0.09, cell=1.2), Noise3(3.2, seed + 3), Noise3(1.7, seed + 4), Noise3(2.6, seed + 5)

    def skin(X, Y, Z):
        """Stone crust in patches high on the mound; below, folds that sag downhill."""
        z = Z - H
        a = np.arctan2(X, Y - 2.0)
        top = np.clip(patch(X, Y, Z) * 1.6 + (z - 4.2) * 0.3, 0, 1)
        run = 0.2 * np.sin(1.75 * z + 2.3 * fold(X, Y, Z * 0.5) + 0.9 * np.sin(3 * a)) * np.clip((6.5 - z) / 3.0, 0, 1)
        rope = 0.12 * np.sin(11 * a + 3.0 * sag(X, Y, Z * 0.35))
        return crust(X, Y, Z) * top + (run + rope) * (1 - top)
    pod = lambda X, Y, Z: 0.7 * crust(X, Y, Z) * np.clip(patch(X, Y, Z) + 0.35, 0, 1) + 0.09 * sag(X, Y, Z)  # noqa: E731
    ops = [("add", _slick(H, seed), 0.0),
           ("add", Displace(Ellipsoid((0.0, 2.2, H + 1.8), (6.5, 5.7, 3.4)), skin, 0.5), 1.8),
           ("add", Displace(Ellipsoid((-0.8, 2.8, H + 4.4), (4.0, 3.7, 3.0)), skin, 0.5), 1.8)]
    # ---- pseudopods
    main = [(-0.6, 2.4, H + 4.6), (-1.2, 2.2, H + 8.6), (-1.5, 0.6, H + 12.2), (-1.2, -2.8, H + 14.0), (-0.7, -5.9, H + 12.6), (-0.5, -7.0, H + 10.2)]
    ops.append(("add", Displace(_limb(main, [3.1, 2.3, 1.75, 1.45, 1.35, 1.75]), pod, 0.35), 1.5))
    tip = np.array(main[-1])
    ops.append(("add", Displace(Ellipsoid(tip + (0, -0.1, -0.2), (1.95, 1.9, 2.05)), pod, 0.35), 0.8))
    # brain-like lobes on the tip: two swollen lobes either side of a groove
    for dx in (-0.95, 0.95):
        ops.append(("add", Displace(Ellipsoid(tip + (dx, -0.25, 1.25), (1.2, 1.25, 1.05)), pod, 0.3), 0.5))
    ops.append(("add", Displace(_limb([(3.0, 4.6, H + 3.0), (4.4, 5.2, H + 6.0), (4.5, 5.0, H + 8.4), (3.4, 4.2, H + 9.4)], [1.7, 1.15, 0.85, 0.95]), pod, 0.35), 1.2))
    # ---- ropes of slime: off the tip, and slung from the bend back to the mound
    for x, y, z, ln, r0 in ((-1.3, -7.2, 9.0, 2.4, 0.75), (0.4, -7.6, 8.9, 1.5, 0.62), (0.2, -6.2, 8.9, 1.9, 0.6)):
        q = np.array([x, y, H + z])
        ops.append(("add", _limb([q + (0, 0, 0.8), q, q - (0, 0, ln * 0.6), q - (0, 0, ln)], [r0 * 1.2, r0, rf(0.36), rf(0.46)]), 0.5))
    for a_, m_, b_ in (((-1.6, -1.4, 12.7), (-2.0, -1.5, 8.4), (-2.4, -1.2, 5.6)), ((-0.6, -0.4, 11.6), (0.2, -0.4, 8.6), (0.9, -0.5, 6.0))):
        p0, p1, p2 = (np.array([q[0], q[1], H + q[2]]) for q in (a_, m_, b_))
        ops.append(("add", _limb([p0, (p0 + p1) / 2, p1, (p1 + p2) / 2, p2], [0.95, 0.5, config.fdm_pick(0.4, 0.58), 0.55, 1.0]), 0.6))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), h)
    f.apply_ops(ops)
    # ---- blisters and burst craters
    for az, el, r in ((-62, 30, 0.85), (-40, 12, 0.6), (30, 52, 0.7), (75, 18, 0.9), (150, 40, 0.8), (172, 22, 0.6), (-140, 35, 0.9), (-110, 15, 0.6)):
        a, e = math.radians(az), math.radians(el)
        d = np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])
        tp = f.surface_point(np.array([0, 2.2, H + 2.2]), d, t_max=6.8)
        if tp is not None:
            f.add(Sphere(tp - d * r * 0.3, r), k=0.35)
    for az, el, r in ((52, 38, 1.0), (-160, 48, 0.8)):
        a, e = math.radians(az), math.radians(el)
        d = np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])
        cp = f.surface_point(np.array([0, 2.2, H + 2.2]), d, t_max=6.8)
        if cp is not None:
            f.add(Torus(cp - d * 0.1, d, r, config.fdm_pick(0.44, 0.62)), k=0.35)
            f.sub(Ellipsoid(cp + d * 0.2, (r * 0.72, r * 0.72, r * 0.8)), k=0.2)
    # ---- victims
    out = _n(np.array([0.62, -0.62, 0.48]))
    left = _n(np.cross((0, 0, 1.0), out))
    M = np.stack([left, out, np.cross(out, left) * -1.0], 1)
    if M[2, 2] < 0:
        M[:, 2] *= -1
    f.add(_breastplate(np.array([5.0, -3.9, H + 3.1]), M, seed + 9), k=0.12)
    # psionic rings: flat rings clamped round the pseudopod, their inner edge sunk into the column
    for z_, cx, cy, R_, r_ in ((9.6, -1.25, 1.8, 2.2, 0.34), (12.6, -1.5, 0.4, 1.6, 0.34)):
        f.add(Torus(np.array([cx, cy, H + z_]), (0, 0, 1.0), R_, config.fdm_pick(0.34, 0.62)), k=0.3)
    sk = np.array([-1.0, -5.6, H + 1.75])
    f.apply_ops(skull_ops(sk, rot_matrix(-16, 14, -14), s=config.fdm_pick(0.82, 0.95), jaw_open=0.0, teeth=not config.FDM)[0])
    f.add(Ellipsoid(sk + (-0.5, 1.6, 0.2), (2.3, 1.7, 1.5)), k=0.6)  # slime closing over the back of the skull
    sd = _n(np.array([-0.13, -0.14, 1.0]))
    sb = np.array([-7.0, -2.4, H + 0.6])  # sword, point down in the slick
    sf = _n(np.cross(sd, (0.35, 1.0, 0)))
    SM = np.stack([sf, np.cross(sd, sf), sd], 1)
    th = config.fdm_pick(0.34, 0.54)
    nb = Noise3(0.8, seed + 12)

    def blade(X, Y, Z):
        d = [X - sb[0], Y - sb[1], Z - sb[2]]
        u, v, w = (SM[0, i] * d[0] + SM[1, i] * d[1] + SM[2, i] * d[2] for i in range(3))
        e = np.clip(nb(X, Y, Z) * 1.3 - 0.1, 0, 1) * np.clip((6.6 - w) / 3.0, 0, 1)
        return smax(np.abs(u) - 0.92 + 0.5 * e, np.maximum(np.abs(v) - th * (1 - 0.3 * np.abs(u)), np.maximum(-w - 0.8, w - 7.4)), 0.1) * 0.8
    f.add(Func(blade, sb - (4, 4, 1.2), sb + (4, 4, 8.4)), k=0.25)
    g0 = sb + sd * 7.4
    f.add(_limb([g0 - SM[:, 0] * 1.75 - sd * 0.3, g0, g0 + SM[:, 0] * 1.75 - sd * 0.3], [0.5, 0.52, 0.5]), k=0.06)
    f.add(Cone(g0, g0 + sd * 2.4, 0.46, 0.42), k=0.05)
    for j in range(4):
        f.add(Torus(g0 + sd * (0.6 + 0.5 * j), sd, 0.36, rf(0.2)), k=0.04)
    f.add(Ellipsoid(g0 + sd * 2.9, (0.68, 0.68, 0.62)), k=0.05)
    for w_, ln in ((3.4, 1.5), (5.4, 1.1)):  # slime hanging on the blade
        q = sb + sd * w_
        f.add(_limb([q + SM[:, 0] * 0.6, q + SM[:, 0] * 0.75 - (0, 0, ln * 0.5), q + SM[:, 0] * 0.7 - (0, 0, ln)], [0.55, 0.45, rf(0.4)], 3), k=0.25)
    f.add(Ellipsoid(sb + (0, 0, 0.1), (1.7, 1.5, 0.9)), k=0.5)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    tp = f.surface_point(np.array([1.6, 4.4, H + 3.0]), (0, 0, 1), t_max=5.0)
    TOP = float(tp[2] - H) if tp is not None else 7.2
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- split cobbles: a crack rim and pitted stones
    rng = np.random.default_rng(seed)
    stone = crust_fn(seed, amp=0.22, crack=0.07, cell=1.1)
    gops = []
    for j in range(5):
        a = math.radians(200 + 30 * j)
        q = np.array([0.0, 2.0, H]) + np.array([math.cos(a), math.sin(a), 0]) * 9.9
        gops.append(("add", Displace(Box(q + np.array([0, 0, 0.35]), np.array([1.1, 0.9, 0.5]), 0.3, rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), math.degrees(a))), stone, 0.2), 0.1))  # heaved cobbles
    ground = field_from_ops(gops, config.vox(0.085), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the mound above the base top (pseudopod excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/psychic_gray_ooze.py",
#  "items": [
#   {"id": "detail:psychic_gray_ooze", "name": "Psychic Gray Ooze", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/psychic_gray_ooze.jpg", "hp": 37, "armor_class": 9, "challenge": 1.0, "stat_block": "Psychic Gray Ooze (Monster Manual 2024)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "psychic"],
#     "environment": ["caves", "sewer", "underdark"],
#     "features": ["amoeboid", "blisters", "brain-lobed tip", "pseudopod", "psionic rings", "stone camouflage"],
#     "gear": ["corroded breastplate", "corroded sword", "skull"],
#     "pose": ["welling from a crack, pseudopod rearing with psionic rings"],
#     "race": ["psychic gray ooze"],
#     "resistance": ["acid", "cold", "fire", "psychic"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod", "psychic crush"]}}
#  ]}
# ///
