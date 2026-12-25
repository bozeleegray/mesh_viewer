"""Bullywug Bog Sage, Medium, 25 mm base: a fat old toad-mystic holding court on a giant toadstool, calling a
spout of bog water up out of its open left palm.

Body: the Bullywug's anatomy kit (`detailed/bullywug.py`: swept frog legs, webbed feet, wide toad head, warty
skin displaced into the surface) in a new, seated and much heavier build: a great belly resting on the thighs,
knees up beside it, both webbed feet flat on the mud. A wispy moss beard hangs from the chin down the belly.

Dress: a tilted lily-pad hat, notched and veined with a turned-up rim and an open lotus on it; a mantle of two
tiers of overlapping reed strips over the back, falling onto the toadstool; a rope belt with a loincloth.

Right hand: a driftwood staff planted in the mud, a vine winding up it, three root claws closed round a
will-o'-wisp orb. Left hand: palm up with splayed, padded fingers under a twisting funnel of water that breaks into a splash crown.

Base: earth, with the toadstool (warted cap, gills, skirted stem), a small frog on a lily pad listening to the
lesson, a reed bed, two young toadstools and pebbles.

No SRD stat block, so the base carries the name only.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.biped import grip_ops, rays_points, rope_ops, tube
from detailed.bullywug import _arm_ops, _head_details, _head_ops, _leg_ops, _rf, _toad_skin, _webbed_foot
from detailed.canine import _basis, _n
from detailed.folk import mushroom_ops
from detailed.ghoul import _flap
from detailed.kobold import catmull
from detailed.lizardfolk import reed_clump_ops

META = {"name": "Bullywug Bog Sage", "diam": 25.0, "size": "M", "height": 19.6, "color": (104, 132, 92)}
TAGS = {"category": "monster", "race": "bullywug", "creature_type": "fey", "role": "caster",
        "weapons": ["driftwood staff"],
        "gear": ["lily-pad hat", "lotus", "reed mantle", "rope belt", "wisp orb", "toadstool",
                 "lily pad", "reed bed"],
        "armor": "none",
        "features": ["warts", "moss beard", "pot belly", "webbed feet", "bulging eyes", "throat sac", "wide mouth",
                     "water spout", "small frog"],
        "pose": "seated on a toadstool, conjuring water"}

INFO = {}


class LilyPad(Func):
    """Round leaf at c facing n: a wedge notch toward `notch`, a turned-up wavy rim, sunken radial veins."""

    def __init__(self, c, n, notch, R, th, curl=0.5, veins=11, seed=0, wave=0.12):
        M = _basis(n, notch)  # columns: across, toward the notch, normal
        c = np.asarray(c, float)
        ph = np.random.default_rng(seed).uniform(0, 6.28)
        vd = config.fdm_pick(0.1, 0.0)

        def fn(X, Y, Z):
            q = [M[0, i] * (X - c[0]) + M[1, i] * (Y - c[1]) + M[2, i] * (Z - c[2]) for i in range(3)]
            r = np.sqrt(q[0] ** 2 + q[1] ** 2) + 1e-9
            a = np.arctan2(q[0], q[1])  # 0 at the notch
            t = np.clip(r / R, 0, 1.2)
            z0 = curl * t ** 4 + wave * t * t * np.sin(5 * a + ph)
            s = (a + math.pi) / (2 * math.pi) * veins
            dv = np.abs(s - np.round(s)) * 2 * math.pi / veins * r
            groove = vd * np.exp(-(dv / 0.13) ** 2) * np.clip((r - 0.5) / 0.5, 0, 1)
            top = (q[2] - z0) - th + groove
            slab = np.maximum(top, -(q[2] - z0) - th) * 0.9
            edge = r - R * (1 + 0.02 * np.sin(7 * a + ph))
            cut = 0.3 * (q[1] - R * 0.15) - np.abs(q[0])
            rr = 0.25
            u, v = slab + rr, np.maximum(edge, cut) + rr
            return np.sqrt(np.maximum(u, 0) ** 2 + np.maximum(v, 0) ** 2) + np.minimum(np.maximum(u, v), 0) - rr

        e = R * 1.05 + th + curl + 0.3
        super().__init__(fn, c - e, c + e)


def _lotus_ops(c, n, s=1.0):
    """Open lotus: two rings of cupped petals round a seed pod."""
    M = _basis(n, (0, -1.0, 0))
    ops = [("add", Ellipsoid(c + M[:, 2] * 0.35 * s, np.array([0.8, 0.8, 0.6]) * s, M), 0.1)]
    for cnt, lean, ln, off in ((8, 62, 1.45, 0.0), (5, 28, 1.3, 0.35)):
        for i in range(cnt):
            a = 2 * math.pi * (i + off) / cnt
            o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
            d = _n(o * math.sin(math.radians(lean)) + M[:, 2] * math.cos(math.radians(lean)))
            b0 = c + M[:, 2] * 0.15 * s + o * 0.35 * s
            t = config.fdm_pick(0.34, 0.52)
            ops.append(("add", Ellipsoid(b0 + d * ln * 0.55 * s, (0.56 * s, t, ln * 0.72 * s),
                                         _basis(d, np.cross(np.cross(d, o), d) + 1e-4)), 0.06))
    return ops


def _open_hand(ops, wrist, fwd, s=1.0):
    """Palm-up frog hand: a cupped palm, four splayed fingers bending up at the middle joint to round pads.
    Returns the palm centre."""
    up = np.array([0, 0, 1.0])
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, up)
    pc = wrist + fw * 0.95 * s
    ops.append(("add", Ellipsoid(pc, np.array([1.1, 1.2, 0.55]) * s, _basis(up, fw)), 0.3))
    r = config.fdm_pick(0.36, 0.52)
    for ang, ln in ((-82, 1.5), (-30, 1.9), (12, 2.0), (58, 1.7)):
        t = math.radians(ang)
        d = fw * math.cos(t) + sd * math.sin(t)
        k0 = pc + d * 0.65 * s
        k1 = k0 + (d * 0.95 + up * 0.12) * ln * 0.55 * s
        k2 = k1 + (d * 0.65 + up * 0.75) * ln * 0.5 * s
        ops += [("add", Cone(k0, k1, r * 1.15, r), 0.15), ("add", Cone(k1, k2, r, r * 0.92), 0.06),
                ("add", Sphere(k2, r * 1.35), 0.08)]
    return pc


def _spout_ops(c, height):
    """Water spout standing on the palm at c: a twisting funnel with three strands wound round it, opening
    upward into a splash crown of curling tips and drops."""
    ops = []
    up = np.array([0, 0, 1.0])
    r_s = config.fdm_pick(0.4, 0.52)
    prof = lambda t: 0.5 + 1.15 * t ** 1.4  # noqa: E731
    P = lambda t: c + up * height * t + np.array([0.6 * math.sin(3.4 * t), 0.35 * math.sin(2.4 * t), 0.0])  # noqa: E731
    ring = lambda a: np.array([math.cos(a), math.sin(a), 0.0])  # noqa: E731
    ts = np.linspace(0, 1, 30)
    for a, b in zip(ts[:-1], ts[1:]):
        ops.append(("add", Cone(P(a), P(b), prof(a), prof(b)), 0.05))
    ops.append(("sub", Ellipsoid(P(1.0) + up * 1.75, (1.35, 1.35, 1.0)), 0.2))  # hollow of the funnel
    for j in range(3):
        pts = [P(t) + ring(2 * math.pi * (j / 3 + 1.1 * t)) * (prof(t) + 0.05) for t in ts]
        ops += [("add", Cone(a, b, r_s), 0.22) for a, b in zip(pts[:-1], pts[1:])]
    tip = config.fdm_pick(0.3, 0.5)
    for j in range(7):  # splash crown: tapering wavelets curling outward
        a = 2 * math.pi * j / 7 + 0.3
        h = (1.0, 1.7, 1.25)[j % 3]
        w = catmull([P(1.0) + ring(a) * 1.2 + up * 0.2, P(1.0) + ring(a + 0.12) * 1.6 + up * (0.4 + 0.5 * h),
                     P(1.0) + ring(a + 0.28) * 1.85 + up * (0.6 + 0.85 * h), P(1.0) + ring(a + 0.4) * 2.35 + up * (0.6 + h)], 3)
        rs = np.linspace(0.75, tip, len(w))
        ops += [("add", Cone(w[i], w[i + 1], rs[i], rs[i + 1]), 0.25 if i < 3 else 0.1) for i in range(len(w) - 1)]
    return ops


def _staff(f, B, T, seed):
    """Driftwood staff: a crooked, knotted shaft, a vine with leaves winding up it, three root claws round an orb."""
    d = _n(T - B)
    M = _basis(d, (0, -1.0, 0))
    L = float(np.linalg.norm(T - B))
    ts = np.linspace(0, 1, 26)
    nz = Noise3(3.0, seed + 60)
    off = lambda t: (M[:, 0] * 0.22 * math.sin(9 * t) + M[:, 1] * 0.18 * math.sin(13 * t + 1)) * (abs(t - 0.56) > 0.1)  # noqa: E731
    pts = [B + d * L * t + off(t) for t in ts]
    rs = [config.r_haft(0.5 + 0.12 * t + 0.07 * float(nz(*p))) for t, p in zip(ts, pts)]
    tube(f, pts, rs, k=0.2)
    for t, a in ((0.2, 1.0), (0.4, 3.6), (0.76, 5.2)):  # knots and a snapped twig
        o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        p = B + d * L * t
        f.add(Ellipsoid(p + o * 0.35, (0.5, 0.45, 0.65), _basis(d, o)), k=0.2)
        f.add(Cone(p + o * 0.4, p + o * 1.15 + d * 0.5, config.fdm_pick(0.4, 0.55), config.fdm_pick(0.34, 0.5)), k=0.15)
    rv = config.fdm_pick(0.32, 0.5)
    for t0, t1, turns in ((0.02, 0.47, 2.6), (0.65, 0.92, 1.6)):  # vine, broken off where the hand grips
        v = []
        for t in np.linspace(t0, t1, 44):
            a = 2 * math.pi * turns * (t - t0) / (t1 - t0)
            v.append(B + d * L * t + off(t) + (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * 0.62)
        tube(f, v, rv, k=0.08)
        for i in range(8, 44, 11):
            o = _n(v[i] - (B + d * ((v[i] - B) @ d)))
            f.add(Ellipsoid(v[i] + o * 0.5 + d * 0.2, (0.5, config.fdm_pick(0.34, 0.52), 0.8), _basis(_n(o + d * 0.6), d)), k=0.1)
    oc = T + d * 1.75
    f.add(Sphere(oc, 1.6), k=0.1)
    rc = config.fdm_pick(0.42, 0.55)
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.5
        o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        s = np.cross(d, o)
        claw = catmull([T - d * 0.8 + o * 0.2, T + d * 0.35 + o * 1.25, oc + o * 1.75 + s * 0.2, oc + d * 1.35 + o * 1.35 + s * 0.45,
                        oc + d * 2.5 + o * 0.75 + s * 0.3, oc + d * 3.3 + o * 0.95 + s * -0.2], 5)
        tube(f, claw, np.linspace(rc * 1.35, rc * 0.85, len(claw)), k=0.12)


def _toadstool_ops(c, H):
    """Giant toadstool seat at c (x, y): a swelling, skirted stem and a broad cap with gills and flat warts."""
    x, y = c
    z0 = H + 3.7
    C = np.array([x, y, z0])
    R, top = 5.0, 2.7
    ng = config.fdm_pick(30, 16)
    gd = config.fdm_pick(0.35, 0.3)

    def cap(X, Y, Z):
        dx, dy, dz = X - x, Y - y, Z - z0
        r = np.sqrt(dx * dx + dy * dy) + 1e-9
        a = np.arctan2(dy, dx)
        q = np.sqrt((r / R) ** 2 + (dz / top) ** 2)
        up = (q - 1) * top * 0.85
        gill = gd * (0.5 + 0.5 * np.cos(ng * a)) * np.clip((r - 1.9) / 0.8, 0, 1) * np.clip((R - 0.4 - r) / 0.4, 0, 1)
        lo = -(dz - gill + 0.12 * (R - r)) * 0.8
        return -((lambda A, B, k: (lambda h: B * (1 - h) + A * h - k * h * (1 - h))(np.clip(0.5 + 0.5 * (B - A) / k, 0, 1)))(-up, -lo, 0.4))

    e = np.array([R + 0.4, R + 0.4, top + 0.8])
    ops = [("add", Cone((x, y, H - 0.2), (x, y, z0 + 0.6), 2.3, 1.75), 0.0),
           ("add", Ellipsoid((x, y, H + 0.1), (2.9, 2.9, 1.0)), 0.6),
           ("add", Ellipsoid((x, y, H + 2.2), (2.35, 2.35, 0.55)), 0.15),  # skirt ring
           ("add", Func(cap, C - e, C + e), 0.15)]
    rng = np.random.default_rng(4)
    for i in range(26):
        a, t = i * 2.399, math.sqrt((i + 3) / 29) * 0.97
        n = np.array([math.cos(a) * t, math.sin(a) * t, math.sqrt(1 - t * t)])
        r = rng.uniform(0.4, 0.75)
        ops.append(("add", Ellipsoid(C + n * np.array([R, R, top]), (r, r, 0.35), _basis(_n(n / np.array([R, R, top])), (0.3, 0.2, 1.0))), 0.08))
    return ops


def _small_frog_ops(c, yaw, s=1.0):
    """Small frog sitting up and looking at the sage. Local frame: faces -Y."""
    R = rot_matrix(0, 0, yaw)
    c = np.asarray(c, float)
    P = lambda *q: c + s * (R @ np.array(q, float))  # noqa: E731
    E = lambda q, rad, rx=0.0, rz=0.0: Ellipsoid(P(*q), np.array(rad) * s, R @ rot_matrix(rx, 0, rz))  # noqa: E731
    ops = [("add", E((0, 0.3, 0.95), (0.95, 1.4, 0.9), -38), 0.0), ("add", E((0, -0.75, 1.75), (0.95, 0.95, 0.6), -15), 0.25)]
    for sx in (-1, 1):
        ops += [("add", Sphere(P(sx * 0.6, -0.6, 2.2), 0.4 * s), 0.1),
                ("add", E((sx * 1.05, 0.7, 0.6), (0.5, 1.05, 0.6), 0, sx * 25), 0.15),
                ("add", E((sx * 1.3, -0.1, 0.2), (0.45, 0.95, 0.35), 0, sx * -20), 0.12),
                ("add", Cone(P(sx * 0.6, -0.6, 1.0), P(sx * 0.8, -1.2, 0.2), config.fdm_pick(0.34, 0.5)), 0.12)]
    return ops


def _drape(f, axis, rays, z1, r_out, grow=0.1):
    """Points down the outside of f from the first ray: (x, y) = axis + dir * radius, the radius never shrinking,
    so the strand hangs off the widest point above it."""
    out, rad = [], 0.0
    ang, z0 = rays
    d = np.array([math.cos(ang), math.sin(ang), 0.0])
    for z in np.arange(z0, z1 - 1e-6, -0.55):
        p = f.surface_point(np.array([axis[0], axis[1], z]), d, t_max=6.5)
        r = 0.0 if p is None else float((p - np.array([axis[0], axis[1], z])) @ d)
        rad = max(rad + grow * 0.3, r + r_out) if out else r + r_out
        out.append(np.array([axis[0], axis[1], z]) + d * rad)
    return out


def build(seed=23):
    rng = np.random.default_rng(seed)
    fp = config.fdm_pick
    D = META["diam"]
    _R_b, H, R_top = base_dims(D)
    g = H + 0.05
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 30.5), config.vox(fp(0.112, 0.116)))
    n1 = Noise3(0.9, seed + 1)
    skin = lambda X, Y, Z_: 0.035 * n1(X, Y, Z_)  # noqa: E731
    A = 0.04

    # ---- trunk: a great belly slumped on the thighs
    hc = Z(0, -1.0, 16.6)
    ops = [("add", Displace(Ellipsoid(Z(0, 1.6, 7.9), (3.3, 2.8, 2.1)), skin, A), 0.0),
           ("add", Displace(Ellipsoid(Z(0, -0.6, 9.7), (3.75, 3.5, 3.1), rot_matrix(-8, 0, 0)), skin, A), 1.0),
           ("add", Displace(Ellipsoid(Z(0, 0.1, 12.8), (3.5, 2.6, 2.4)), skin, A), 1.0),
           ("add", Displace(Ellipsoid(Z(0, 1.4, 13.5), (3.0, 1.6, 2.0), rot_matrix(-18, 0, 0)), skin, A), 0.7)]
    trunk = Field((-7.0, -7.0, H + 4.0), (7.0, 7.0, H + 17.0), 0.2)  # without limbs: the mantle hangs on this
    trunk.apply_ops(ops)
    sh = {sx: Z(sx * 3.3, 0.2, 13.7) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Displace(Sphere(sh[sx], 1.15), skin, A), 0.6))
        ops += _leg_ops(Z(sx * 2.7, 0.9, 7.6), Z(sx * 5.1, -3.5, 7.7), Z(sx * 4.6, -2.7, 1.4), skin, A)
        _webbed_foot(ops, Z(sx * 4.6, -2.7, 1.4), (sx * 0.3, -1.0, 0), g, s=1.05)
    ops += _head_ops(hc, skin, A)

    # ---- arms: right on the staff, left held out palm up
    B = Z(-8.3, -2.9, -0.2)
    T = B + _n((0.05, -0.04, 1.0)) * 22.6
    d_sp = _n(T - B)
    grip_c = B + d_sp * 22.6 * 0.56
    o_r = _n(np.array([0.35, 1.0, 0.0]) - d_sp * (np.array([0.35, 1.0, 0.0]) @ d_sp))
    rh = 0.58
    elR = Z(-6.3, 1.6, 10.6)
    wrR = grip_c + o_r * (rh + 0.9) - d_sp * 0.3
    ops += _arm_ops(sh[-1], elR, wrR, skin, A)
    elL, wrL = Z(6.3, 0.6, 10.7), Z(7.1, -3.0, 12.4)
    ops += _arm_ops(sh[1], elL, wrL, skin, A)
    palm = _open_hand(ops, wrL, (0.12, -1.0, 0), s=1.15)
    f.apply_ops(ops)

    # ---- head, glands, skin
    eyes, lip, tymps = _head_details(f, hc, rng)
    glands = []
    for sx in (-1, 1):
        nq = _n(np.array([sx * 0.95, 0.75, 0.3]))
        q = f.surface_point(hc + np.array([sx * 0.8, 1.0, 0.3]), nq, t_max=6.0)
        if q is not None:
            lg = np.array([sx * 0.3, 1.0, -0.55])
            lg = _n(lg - nq * (lg @ nq))
            M = np.stack([lg, np.cross(nq, lg), nq], 1)
            f.add(Ellipsoid(q - nq * 0.18, (1.7, 0.8, 0.55), M), k=0.35)
            glands.append((q - nq * 0.18, (1.7, 0.8, 0.55), M))
    belt_c = Z(0, 0.2, 7.75)
    belt = rays_points(f, [(belt_c + np.array([0, 0, 0.35 * math.sin(a)]), (math.cos(a), math.sin(a), 0.0))
                           for a in np.radians(np.arange(180, 361, 9))], off=-0.05, t_max=4.6)
    _toad_skin(f, H, hc, eyes, lip, tymps, glands, seed, gear=[p for p, _ in belt])

    # ---- moss beard from the chin down the belly
    rb = fp(0.4, 0.55)
    bd = np.array([0, -1.0, 0])
    beard = []  # applied together, so that no strand is laid on top of the one before it
    for i, x in enumerate(np.linspace(-1.9, 1.9, fp(6, 4))):
        zt, zb = 14.75 + 0.12 * x * x, 8.7 + 0.85 * abs(x) + rng.uniform(-0.3, 0.3)
        pts, y = [], None
        for z in np.arange(zt, zb, -0.5):
            t = (zt - z) / (zt - zb)
            xx = x * (1.0 - 0.3 * t) + 0.2 * math.sin(4.5 * t + i * 1.7)
            p = f.surface_point(Z(xx, 0.0, z), bd, t_max=8.0)
            if p is None:
                continue
            lift = 0.2 + 0.35 * (i % 2)  # every other strand stands proud
            y = p[1] - lift if y is None else min(p[1] - lift, y + 0.35)
            pts.append(np.array([xx, y, H + z]))
        pts[-1] = pts[-1] + np.array([0.25 * (-1) ** i, -0.1, 0])  # wispy tip
        n = len(pts)
        rs = [max(rb * (1.0 - 0.35 * j / n), _rf(0.3)) for j in range(n)]
        beard += [("add", Cone(pts[j], pts[j + 1], rs[j], rs[j + 1]), 0.08) for j in range(n - 1)]
        beard += [("add", Cone(pts[j] + np.array([0, 0.8, 0]), pts[j + 1] + np.array([0, 0.8, 0]), 0.5), 0.05) for j in range(n - 1)]
    f.apply_ops(beard)

    # ---- belt, loincloth
    loop = [p for p, _ in belt]
    if config.FDM:
        tube(f, loop, 0.55, k=0.06)
    else:
        f.apply_ops(rope_ops(loop, 0.4, twist=3.2))
    ft = f.surface_point(belt_c + np.array([0, 0, -0.2]), bd, t_max=5.0)
    f.add(_flap(ft + np.array([0, 0.1, 0]), np.array([1.0, 0, 0]), bd, 5.3, 1.5, 1.9, fp(1.0, 1.2), fp(0.34, 0.22), 2.6,
                seed + 7, cup=0.1, lean=-0.12, jag=fp(0.5, 0.2)), k=0.15)

    # ---- reed mantle: two tiers of ragged strips over the back, each strip a little proud of or under its neighbour
    ax = np.array([0.0, 0.2])
    mantle = []
    for tier, (z0, z1, n, off) in enumerate(((11.8, 5.9, 13, 0.3), (14.6, 9.2, 12, 0.5))):
        a0 = 24 - 6 * tier
        for i in range(n):
            ang = math.radians(a0 + (180 - 2 * a0) * i / (n - 1) + rng.uniform(-2.5, 2.5))
            pts = _drape(trunk, ax, (ang, H + z0), H + z1 + rng.uniform(-0.9, 0.9), off + (0.32 if i % 2 else 0.0),
                         grow=0.3 + 0.25 * tier)
            sd = np.array([-math.sin(ang), math.cos(ang), 0.0]) * rng.uniform(-0.5, 0.5)  # tips splay sideways
            m = len(pts)
            pts = [p + sd * (k / m) ** 2 for k, p in enumerate(pts)]
            for k in range(m - 1):
                w = [max(0.72 * (1 - 0.55 * ((k + e) / m) ** 3), _rf(0.4)) for e in (0, 1)]
                mantle.append(("add", Cone(pts[k], pts[k + 1], w[0], w[1]), 0.04))
                ins = np.array([ax[0] - pts[k][0], ax[1] - pts[k][1], 0.0])
                ins = _n(ins) * 0.95
                if k < m - 3:
                    mantle.append(("add", Cone(pts[k] + ins, pts[k + 1] + ins, 0.85), 0.1))  # solid backing
    f.apply_ops(mantle)
    collar = [p for p, _ in rays_points(f, [(Z(0, 0.2, 14.35), (math.cos(a), math.sin(a), 0.0))
                                            for a in np.radians(np.arange(-4, 185, 9))], off=0.05, t_max=6.5)]
    if config.FDM:
        tube(f, collar, 0.6, k=0.1)
    else:
        f.apply_ops(rope_ops(collar, 0.5, twist=3.0))

    # ---- staff and hands
    _staff(f, B, T, seed)
    f.apply_ops(grip_ops(grip_c, d_sp, o_r, rh, s=1.2))
    f.apply_ops(_spout_ops(palm + np.array([0.3, -0.1, 0.35]), 4.9))

    # ---- lily-pad hat tipped back on the crown, lotus on it
    nh = _n((0.14, 0.4, 0.9))
    hat = hc + np.array([0.1, 1.5, 2.55])
    th = fp(0.42, 0.58)
    f.add(Ellipsoid(hat - nh * 0.7, (2.3, 2.3, 0.9), _basis(nh, (0, -1.0, 0))), k=0.3)
    f.add(LilyPad(hat, nh, (0.75, -1.0, 0), 4.7, th, curl=0.75, veins=13, seed=seed), k=0.15)
    f.apply_ops(_lotus_ops(hat + nh * th + np.array([-1.0, 0.1, 0.0]), nh, s=1.15))
    INFO["crown"] = float(max(e[2] for e in eyes) + 0.95 - H)

    # ---- ground
    gops = _toadstool_ops((0.0, 2.7), H)
    gops += reed_clump_ops(np.array([-7.0, 6.2]), H, seed)
    pad = Z(0.2, -8.3, 0.25)
    gops.append(("add", LilyPad(pad, (0, 0, 1.0), (0.8, -0.6, 0), 2.6, fp(0.5, 0.6), curl=0.15, seed=seed + 3, wave=0.05), 0.0))
    gops += _small_frog_ops(pad + np.array([0, 0.1, fp(0.4, 0.5)]), 158.0, s=1.0)
    for x, y, s, tl in ((7.6, 4.6, 1.5, 0.1), (8.6, 2.2, 1.05, 0.2)):
        gops += mushroom_ops(Z(x, y, -0.1), (tl, -0.05, 1.0), s=s, cap=1.0, stem=1.5)
    for x, y, r in ((-9.4, -5.0, 0.8), (9.6, -4.6, 0.7), (1.6, 10.0, 0.75), (6.0, 7.9, 0.6), (-3.4, -9.6, 0.55), (4.0, 9.2, 0.45)):
        gops.append(("add", Ellipsoid(Z(x, y, -0.1), (r, r * 0.85, r * 0.65), rot_matrix(0, 0, x * 13)), 0.2))
    gf = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 12.0), config.vox(fp(0.112, 0.116)))
    gf.apply_ops(gops)
    nz = min(gf.d.shape[2], f.d.shape[2])  # same lattice as the figure: join them as fields
    f.d[:, :, :nz] = np.minimum(f.d[:, :, :nz], gf.d[:, :, :nz])
    f.d -= fp(0.0, 0.06)  # FDM: grow the skin a little for the thinnest edges
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Top of the eyes above the base top (hat and staff rise higher)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bullywug_bog_sage.py",
#  "items": [
#   {"id": "detail:bullywug_bog_sage", "name": "Bullywug Bog Sage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.6, "preview": "dnd-minis/previews/detail/bullywug_bog_sage.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["swamp", "water"],
#     "features": ["bulging eyes", "moss beard", "pot belly", "small frog", "throat sac", "warts", "water spout", "webbed feet", "wide mouth"],
#     "gear": ["lily pad", "lily-pad hat", "lotus", "reed bed", "reed mantle", "rope belt", "toadstool", "wisp orb"],
#     "pose": ["seated on a toadstool, conjuring water"],
#     "race": ["bullywug"],
#     "role": ["caster"],
#     "weapons": ["driftwood staff"]}}
#  ]}
# ///
