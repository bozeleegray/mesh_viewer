"""Bennu, Medium, 25 mm base: the sun bird of Egyptian myth, linked with Ra, creation and rebirth, drawn
in New Kingdom art as a great grey heron with a long beak and a crest of two feathers. It stands on
the benben stone, the first mound of creation, with a sun disc on its head.

Detail pass:
- Neck: one smooth, tapering S (it was four straight pipes), the head turned a little to its left.
- Head: a dagger beak that tapers to its tip, with a gape line and nostril; eyes under a brow; the crest is two
  long, curved plumes.
- Plumage: folded wings shingled in four rows of coverts over long secondaries and primaries, scapulars over the
  back, a layered tail and a fall of lanceolate plumes from the breast.
- Legs: heron's legs with swollen ankles, feathered thighs, scutes down the shank (resin), jointed toes and claws.
- Sun disc: a thick disc with a raised rim, held between two short horns.
- Base: the benben as dressed stone, coursed, its edges chipped, a winged sun carved on the front face. A clump of
  papyrus and an open lotus stand by it.

Base (flagstone): the benben stone, a truncated pyramid.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Bennu", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 156, 160)}
TAGS = {"category": "monster", "race": "bennu", "creature_type": "celestial", "role": "sun bird",
        "weapons": ["beak"], "gear": ["sun disc", "benben stone"], "armor": "none",
        "features": ["heron", "layered plumage", "long beak", "two-feathered crest", "folded wings", "long legs"], "pose": "standing on the benben stone"}
HEAD_TOP = None
Y0, W0, W1, HT = 1.2, 4.6, 1.7, 4.2  # benben: centre y, half width at foot and top, height


def _curve(pts, n=6):
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-1]])


def _tube(pts, rs, n=6):
    Q = _curve(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _feather(p, d, nrm, L, w, t):
    """A feather lying from p along d, its face toward nrm: a pointed lens with a raised shaft."""
    w = config.fdm_pick(w, max(w, 0.6))
    d = _n(d)
    nrm = _n(np.asarray(nrm, float) - d * float(np.dot(nrm, d)))
    x = np.cross(d, nrm)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        u, v, h = (dx * e[0] + dy * e[1] + dz * e[2] for e in (x, d, nrm))
        q = np.clip(v / L, 0.0, 1.0)
        half = w * np.minimum(1.0, 1.5 * np.sqrt(np.clip(1.0 - q, 0, 1))) * (0.55 + 0.45 * np.minimum(1, q * 3))
        shaft = 0.09 * np.clip(1 - np.abs(u) / 0.13, 0, 1)
        return smax(smax(np.abs(u) - half, np.maximum(-v, v - L), 0.08), np.abs(h) - t * (1 - 0.45 * (u / w) ** 2) - shaft, 0.12) * 0.8
    m = L + w + 0.3
    c = p + d * L / 2
    r = L / 2 + w + 0.3
    return Func(fn, np.maximum(c - r, p - m), np.minimum(c + r, p + m))


def frustum(H, seed):
    b = (W0 - W1) / HT
    k = math.sqrt(1 + b * b)
    n1, n2 = Noise3(1.3, seed), Noise3(0.45, seed + 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        w = W0 - b * z
        q = n1(X, Y, Z)
        fx, fy = (np.abs(X) - w) / k, (np.abs(Y - Y0) - w) / k
        d = smax(fx + 0.12 * q, fy - 0.12 * q, 0.35)  # worn arrises
        d = smax(d, z - HT, 0.2)
        groove = np.zeros_like(d)
        for zc in (1.35, 2.75):
            groove = np.maximum(groove, 0.17 * np.clip(1 - np.abs(z - zc) / 0.13, 0, 1))
        for side, along in ((fy, X), (fx, Y - Y0)):  # upright joints, breaking bond from course to course
            for lo, hi, js in ((-1, 1.35, (-1.7, 1.7)), (1.35, 2.75, (0.0,)), (2.75, 9, ())):
                for j in js:
                    groove = np.maximum(groove, 0.15 * np.clip(1 - np.abs(along - j) / 0.12, 0, 1) * (z > lo) * (z < hi) * (side > -0.4))
        return np.maximum(d + groove + 0.05 * q + 0.03 * n2(X, Y, Z), (H - 0.6) - Z)
    return Func(fn, (-W0 - 0.5, Y0 - W0 - 0.5, H - 0.7), (W0 + 0.5, Y0 + W0 + 0.5, H + HT + 0.5))


def _winged_sun(f, H):
    """A sun disc between two wings, raised on the front face of the stone."""
    b = (W0 - W1) / HT
    n = _n(np.array([0, -1.0, b]))
    up = _n(np.array([0, b, 1.0]))
    zc = 2.05
    c = np.array([0, Y0 - (W0 - b * zc), H + zc])
    x = np.array([1.0, 0, 0])
    f.sub(Ellipsoid(c + n * 0.35, (2.35, 0.95, 0.5), np.stack([x, up, n], 1)), k=0.1)
    f.add(Ellipsoid(c, (0.62, 0.62, 0.36), np.stack([x, up, n], 1)), k=0.05)
    for sx in (-1, 1):
        for j in range(4):
            a = math.radians(12 - 17 * j)
            d = x * sx * math.cos(a) + up * math.sin(a)
            o = c + x * sx * 0.6 + up * (0.2 - 0.12 * j) - n * 0.08
            f.add(Cone(o, o + d * (1.45 - 0.22 * j), config.r_feature(0.22), config.r_feature(0.16)), k=0.05)


def build(seed=8383):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, rh = config.r_feature, config.r_haft
    B = H + HT
    t_f = config.fdm_pick(0.26, 0.62)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, B + 20.5), config.vox(0.072))
    f.add(frustum(H, seed), k=0.0)
    _winged_sun(f, H)
    # ---- body, pitched up toward the breast
    Rb = rot_matrix(-38, 0, 0)
    bc = np.array([0, 1.9, B + 7.6])
    P = lambda q: bc + Rb @ np.asarray(q, float)  # noqa: E731
    V = lambda q: Rb @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r, k: ("add", Ellipsoid(P(q), r, Rb), k)  # noqa: E731
    neck = [P((0, -2.2, 0.7)), P((0, -3.7, 1.5)), np.array([0.0, -2.1, B + 12.0]), np.array([0.05, -0.7, B + 13.7]),
            np.array([0.1, -0.5, B + 15.3]), np.array([0.2, -1.5, B + 16.4])]
    ops = [E((0, 0, 0), (1.85, 3.9, 2.0), 0.0), E((0, -2.4, 0.2), (1.6, 1.8, 1.7), 0.8), E((0, 3.2, -0.2), (1.1, 1.8, 0.9), 0.8),
           ("add", _tube(neck, [1.6, 1.32, 0.92, 0.68, 0.6, 0.58], 8), 0.8)]
    # ---- legs
    for sx, dy in ((-1, 0.35), (1, -0.35)):
        ft, ak, kn = np.array([sx * 0.95, 1.3 + dy, B + 0.3]), np.array([sx * 0.9, 1.95 + dy, B + 3.7]), np.array([sx * 0.8, 1.2 + dy, B + 6.2])
        ops += [("add", _tube([ft, (ft + ak) / 2 + (0, 0.05, 0), ak], [rh(0.36), rh(0.33), rh(0.36)]), 0.08),
                ("add", _tube([ak, (ak + kn) / 2 + (0, 0.12, 0), kn], [rh(0.36), 0.52, 1.0]), 0.15),
                ("add", Ellipsoid(ak, (rh(0.47), 0.55, 0.62)), 0.12)]
        for j in range(6):  # thigh feathers
            a = 2 * math.pi * j / 6
            d = np.array([math.cos(a), math.sin(a), 0])
            q = kn * 0.8 + ak * 0.2
            ops.append(("add", _tube([kn + d * 0.55, q + d * 0.72 - (0, 0, 0.2), q + d * 0.42 - (0, 0, 1.0)], [0.42, 0.36, rf(0.24)], 3), 0.12))
        if not config.FDM:  # scutes down the front of the shank
            for j in range(7):
                q = ft + (ak - ft) * (0.16 + 0.1 * j)
                ops.append(("sub", Torus(q, _n(ak - ft), rh(0.35) + 0.03, 0.07), 0.03))
        for a, L in ((-40, 1.75), (0, 2.05), (40, 1.75), (180, 1.15)):  # jointed toes, claws hooked over the edge
            d = rot_matrix(0, 0, a) @ np.array([sx * 0.08, -1.0, 0])
            e = ft + d * L
            drop = 0.28 if a != 180 else 0.12
            ops.append(("add", _tube([ft + (0, 0, 0.12), ft + d * L * 0.5 + (0, 0, 0.12), e - (0, 0, 0.05)], [rh(0.33), rh(0.3), rh(0.27)], 4), 0.1))
            ops.append(("add", Sphere(ft + d * L * 0.52 + (0, 0, 0.12), rh(0.34)), 0.08))
            ops.append(("add", _tube([e, e + d * 0.4 - (0, 0, drop)], [rf(0.24), rf(0.13)], 2), 0.05))
    # ---- tail: seven layered feathers
    for j in (-3, 3, -2, 2, -1, 1, 0):
        d = V((0.12 * j, 1.0, -0.04 - 0.02 * abs(j)))
        ops.append(("add", _feather(P((0.2 * j, 3.2, 0.25 - 0.1 * abs(j))), d, V((0.12 * j, 0, 1.0)), 3.7 - 0.22 * abs(j), 0.5, t_f), 0.04))
    # ---- wings: a folded slab each, primaries under secondaries under coverts
    wx = lambda y, z: 1.62 + 0.55 * math.sqrt(max(0.0, 1 - ((y - 0.4) / 3.9) ** 2 - ((z - 0.35) / 1.95) ** 2))  # noqa: E731
    for sx in (-1, 1):
        ops.append(E((sx * 1.35, 0.4, 0.35), (0.75, 3.6, 1.7), 0.3))
        ops.append(("add", _tube([P((sx * 1.55, -2.75, 1.55)), P((sx * 1.98, -2.5, 0.4)), P((sx * 1.75, -1.9, -1.25))], [0.5, 0.62, 0.45]), 0.25))  # leading edge, over the roots of the coverts
        for j in range(5):  # primaries, crossing over the rump
            ops.append(("add", _feather(P((sx * (1.45 - 0.1 * j), 1.6, 0.85 - 0.36 * j)), V((-sx * 0.2, 1.0, 0.02 + 0.02 * j)), V((sx * 1.0, 0.1, 0.45)), 5.2 - 0.35 * j, 0.42, t_f), 0.04))
        for j in range(6):  # secondaries
            z = 1.35 - 0.46 * j
            ops.append(("add", _feather(P((sx * wx(0.6, z) - sx * 0.1, 0.3, z)), V((-sx * 0.14, 1.0, -0.16)), V((sx, 0, 0.25 * z)), 3.4 - 0.16 * j, 0.44, t_f), 0.03))
        for r_ in range(4):  # coverts, overlapping toward the tail like shingles
            row = 3 - r_
            y = -2.5 + 0.88 * row
            zs = np.linspace(1.35, -1.3 + 0.12 * row, 6) + (0.2 if row % 2 else 0.0)
            for z in zs:
                sh = max(0.0, 1 - ((y - 0.4) / 3.9) ** 2 - ((z - 0.35) / 1.95) ** 2)
                if sh <= 0.02:
                    continue
                ops.append(("add", _feather(P((sx * (wx(y, z) + 0.02), y, z)), V((sx * 0.06, 1.0, -0.22)), V((sx, -0.12, 0.3 * z)), 1.25 + 0.16 * row, 0.36 + 0.02 * row, t_f), 0.03))
        for j in range(4):  # scapulars over the back
            ops.append(("add", _feather(P((sx * (0.45 + 0.12 * j), -1.6 + 0.9 * j, 1.95 - 0.1 * j)), V((sx * 0.1, 1.0, -0.1)), V((sx * 0.35, 0, 1.0)), 2.2, 0.42, t_f), 0.05))
    # ---- breast plumes in two layers
    for layer, (n, L, z0) in enumerate(((7, 3.5, 0.0), (6, 2.5, 0.55))):
        for j in range(n):
            t = (j - (n - 1) / 2) / ((n - 1) / 2)
            a = P((t * 1.05, -3.35 + 0.55 * t * t, 0.15 + z0))
            l_ = L * (1 - 0.22 * t * t)
            ops.append(("add", _tube([a + (0, 0.35, 0.1), a + (t * 0.12, -0.32 - 0.12 * layer, -0.35 * l_), a + (t * 0.05, -0.1 - 0.1 * layer, -l_)],
                                     [0.36, 0.32, rf(0.2)], 4), 0.1))
    # ---- head
    hR = rot_matrix(6, 0, 16)
    hc = np.array([0.3, -2.0, B + 16.75])
    Q = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(hc, (0.72, 1.15, 0.72), hR), 0.35), ("add", Ellipsoid(Q((0, -0.75, -0.08)), (0.5, 0.8, 0.5), hR), 0.25)]
    bw = config.fdm_pick(0.0, 0.14)
    ops.append(("add", _tube([Q((0, -1.0, -0.06)), Q((0, -2.6, -0.2)), Q((0, -4.9, -0.5))], [0.45 + bw, 0.36 + bw, rf(0.2) + bw / 2], 5), 0.12))
    for sx in (-1, 1):
        ops += [("sub", Sphere(Q((sx * 0.72, -0.5, 0.12)), 0.32), 0.08), ("add", Sphere(Q((sx * 0.54, -0.5, 0.12)), 0.27), 0.03),
                ("add", _tube([Q((sx * 0.42, -0.95, 0.3)), Q((sx * 0.64, -0.5, 0.42)), Q((sx * 0.6, 0.05, 0.34))], [rf(0.14)] * 3, 3), 0.08)]
        if not config.FDM:
            ops.append(("sub", _tube([Q((sx * 0.5, -0.9, -0.16)), Q((sx * 0.42, -2.2, -0.24)), Q((sx * 0.3, -3.9, -0.4))], [0.07] * 3, 4), 0.03))  # gape
            ops.append(("sub", Cone(Q((sx * 0.4, -1.5, 0.08)), Q((sx * 0.38, -1.9, 0.04)), 0.07), 0.03))  # nostril
        ops.append(("add", _tube([Q((sx * 0.18, 0.6, 0.4)), Q((sx * 0.3, 1.9, 0.75)), Q((sx * 0.45, 3.4, 0.3)), Q((sx * 0.6, 4.7, -0.9))],
                                 [rf(0.36), rf(0.34), rf(0.3), rf(0.22)]), 0.1))  # crest plume
        # short horns cradling the disc
        ops.append(("add", _tube([Q((sx * 0.25, 0.1, 0.55)), Q((sx * 1.0, 0.1, 0.95)), Q((sx * 1.5, 0.1, 1.75)), Q((sx * 1.45, 0.1, 2.6))],
                                 [rf(0.32), rf(0.32), rf(0.3), rf(0.2)]), 0.1))
    dc, dn = Q((0, 0.1, 2.1)), hR @ np.array([0, -1.0, 0])
    th = config.fdm_pick(0.36, 0.52)

    def disc(X, Y, Z):
        dx, dy, dz = X - dc[0], Y - dc[1], Z - dc[2]
        h = dx * dn[0] + dy * dn[1] + dz * dn[2]
        r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - h * h, 0))
        return smax(r - 1.45, np.abs(h) - th - 0.12 * (r > 1.12) + 0.05 * (r < 1.0) * (r / 1.45) ** 2, 0.12)
    ops.append(("add", Func(disc, dc - 1.8, dc + 1.8), 0.06))
    f.apply_ops(ops)
    # ---- papyrus and lotus
    rng = np.random.default_rng(seed)
    for x, y, L, lean in ((-7.6, 4.4, 10.2, (-0.6, 0.5)), (-8.6, 2.2, 7.4, (-0.6, -0.5)), (-6.6, 6.6, 7.8, (0.2, 1.0))):
        a = np.array([x, y, H - 0.1])
        e = a + np.array([lean[0], lean[1], L])
        f.add(_tube([a, (a + e) / 2 - np.array([lean[0], lean[1], 0]) * 0.25, e], [0.62, 0.5, 0.46]), k=0.15)
        for j in range(9):  # umbel
            t = 2 * math.pi * j / 9
            d = np.array([math.cos(t), math.sin(t), 0])
            f.add(_tube([e - (0, 0, 0.3), e + d * 0.6 + (0, 0, 0.9), e + d * 1.35 + (0, 0, 1.5 + 0.12 * (j % 2))], [config.fdm_pick(0.4, 0.56), config.fdm_pick(0.34, 0.54), config.fdm_pick(0.34, 0.54)], 3), k=0.15)
        f.add(Ellipsoid(e + (0, 0, 0.7), (0.75, 0.75, 0.85)), k=0.2)
        for j in range(3):  # sheath leaves at the foot
            t = 2 * math.pi * j / 3 + rng.uniform(0, 1)
            d = np.array([math.cos(t), math.sin(t), 0])
            f.add(_tube([a + d * 0.3, a + d * 0.75 + (0, 0, 1.0), a + d * 1.15 + (0, 0, 2.0)], [config.fdm_pick(0.42, 0.62), config.fdm_pick(0.4, 0.6), config.fdm_pick(0.3, 0.54)], 3), k=0.12)
    lc = np.array([7.4, -3.6, H + 0.25])
    for r0, n, tilt, L in ((0.9, 8, 62, 1.75), (0.5, 6, 30, 1.7)):
        for j in range(n):
            t = 2 * math.pi * j / n + r0
            d = np.array([math.cos(t), math.sin(t), 0])
            ax = d * math.sin(math.radians(tilt)) + np.array([0, 0, math.cos(math.radians(tilt))])
            tn = np.array([-d[1], d[0], 0])
            f.add(Ellipsoid(lc + d * r0 * 0.4 + ax * L * 0.62, (0.5, L * 0.72, config.fdm_pick(0.36, 0.7)), np.stack([tn, ax, np.cross(tn, ax)], 1)), k=0.06)
    f.add(Ellipsoid(lc + (0, 0, 0.35), (0.9, 0.9, 0.8)), k=0.15)
    f.add(Ellipsoid(lc + (0.5, 2.9, 0.0), (1.5, 1.35, 0.42), rot_matrix(0, 0, 25)), k=0.12)  # lily pad
    f.sub(Cone(lc + (0.4, 2.9, 0.5), lc + (2.2, 3.4, 0.5), 0.16, 0.36), k=0.05)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.25
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.012 * Noise3(0.6, seed)(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    HEAD_TOP = float(hc[2] + 0.72 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        # the papyrus and the lotus stand on the plate by themselves; anything not rooted in it is a sliver
        m = Manifold.batch_boolean([q for q in parts if q.bounding_box()[2] < H], OpType.Add)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top (sun disc excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bennu.py",
#  "items": [
#   {"id": "detail:bennu", "name": "Bennu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/bennu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple"],
#     "features": ["folded wings", "heron", "layered plumage", "long beak", "long legs", "two-feathered crest"],
#     "gear": ["benben stone", "sun disc"],
#     "origin": ["egyptian"],
#     "pose": ["standing on the benben stone"],
#     "race": ["bennu"],
#     "role": ["sun bird"],
#     "weapons": ["beak"]}}
#  ]}
# ///
