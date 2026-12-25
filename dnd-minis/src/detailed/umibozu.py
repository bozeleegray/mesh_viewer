"""Umibozu, Large, 50 mm base: the sea monk of Japanese folklore, a vast, smooth, black shape that rises out
of a calm night sea to capsize boats. Its bald dome of a head bears down on a fishing boat; one huge hand has
the boat by the stern and is dragging it under, the other rears out of the swell to strike.

Detail pass:
- Body: every mass goes through `Field.apply_ops`, which widens each window to the blends that reach it. The
  old one-at-a-time blends stopped at the window edges and left ledges across the chest, flanks and back.
- Face: round, bulging eyes under lids that wrap the eyeball and slant to the brow (they were flat plates
  hovering in front of it), and the barest crease for a mouth.
- Water: runnels sheeting down the skull, shoulders and arms, drips under the raised forearm.
- Arms: two, with real hands (palm, thumb, four jointed fingers, slight webs).
- Sea: a heightfield of sharp-crested wavelets heaped up round the body, with ragged foam at the waterline.
- Boat: a lapstrake hull, bow kicked up and stern awash, with thwarts, a snapped mast and a boatman cowering
  under his straw hat. The legend's ladle (it asks for one, to swamp the boat) and a bucket are adrift.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.undead import Tube

META = {"name": "Umibozu", "diam": 50.0, "size": "L", "height": 28.0, "color": (52, 60, 70)}
TAGS = {"category": "monster", "race": "umibozu", "creature_type": "elemental", "role": "omen",
        "weapons": ["slam"], "gear": ["ladle"], "armor": "none",
        "features": ["giant bald head", "glowing eyes", "sea", "boat", "boatman", "grasping hand"],
        "pose": "rising from the sea, dragging a boat under"}
HEAD_TOP = None
BC = np.array([1.5, 7.0])  # where the body breaks the surface


def _bend(pts, n=6):
    """Catmull-Rom through pts, n steps a span."""
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return out + [P[-1]]


def _limb(pts, rs, n=6):
    Q = _bend(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _hand(wr, d, nrm, side, curl, spread, s=1.0):
    """A huge blunt hand. d: along the hand; nrm: out of the back of the hand; side: +1 if the thumb lies toward
    d x nrm. curl: degrees each joint folds toward the palm."""
    d = _n(d)
    nrm = _n(np.asarray(nrm, float) - d * float(np.dot(nrm, d)))
    x = np.cross(d, nrm) * side  # toward the thumb
    M = np.stack([x, d, nrm], 1)
    pal = wr + d * 2.0 * s
    ops = [("add", Ellipsoid(pal, np.array([2.1, 2.3, 1.05]) * s, M), 0.9),
           ("add", Ellipsoid(pal + (x * 1.3 - d * 0.6 - nrm * 0.35) * s, np.array([0.95, 1.4, 0.85]) * s, M), 0.5)]
    for j in range(4):
        t = (1.5 - j) / 1.5
        b = pal + (x * 1.45 * t + d * (1.75 - 0.35 * t * t)) * s
        dr = _n(d + x * math.tan(math.radians(spread * t)))
        L = np.array([1.75, 1.35, 1.1]) * s * (0.88, 1.0, 1.0, 0.82)[j]
        pts, ang = [b - dr * 0.8 * s, b], 0.0
        for i in range(3):
            ang += math.radians(curl * (0.6, 1.1, 1.0)[i])
            pts.append(pts[-1] + (dr * math.cos(ang) - nrm * math.sin(ang)) * L[i])
        ops.append(("add", _limb(pts, np.array([0.8, 0.82, 0.76, 0.66, 0.5]) * s, 4), 0.4))
        ops.append(("add", Ellipsoid(b + nrm * 0.35 * s, np.array([0.7, 0.8, 0.6]) * s, M), 0.35))  # knuckle
    tb = pal + (x * 1.7 - d * 0.3 - nrm * 0.3) * s
    td = _n(x * 0.75 + d * 0.65 - nrm * 0.25)
    ops.append(("add", _limb([tb, tb + td * 1.5 * s, tb + _n(td - nrm * 0.5 + d * 0.3) * 2.7 * s], np.array([0.95, 0.8, 0.55]) * s, 4), 0.5))
    return ops


def _runnels(axis, seed, z0, z1, amp, n):
    """Water sheeting down a body about a vertical axis: wandering ridges, broken along their length."""
    nz, nb = Noise3(3.0, seed), Noise3(2.2, seed + 1)

    def fn(X, Y, Z):
        a = np.arctan2(X - axis[0], -(Y - axis[1]))
        ph = n * a + 1.5 * nz(X, Y, Z)
        ridge = np.clip(np.cos(ph), 0.0, 1.0) ** 3
        return -amp * ridge * np.clip(nb(X, Y, Z) * 2.0 + 0.45, 0, 1) * np.clip((z1 - Z) / 4.0, 0, 1) * np.clip((Z - z0) / 2.0, 0, 1)
    return fn


def _sea(H, seed):
    """Height of the water at (x, y): trochoid-like wavelets, heaped up round the body, with foam at its waterline."""
    n1, n2, n3, n4 = Noise2(7.0, seed), Noise2(2.2, seed + 1), Noise2(0.75, seed + 2), Noise2(3.0, seed + 3)

    def z(X, Y):
        w = n1(X, Y) * 2.6
        c1 = 1.0 - np.abs(np.sin(0.36 * X + 0.17 * Y + w))
        c2 = 1.0 - np.abs(np.sin(-0.22 * X + 0.47 * Y + 0.8 * w + 1.0))
        rb = np.sqrt(((X - BC[0]) / 13.4) ** 2 + ((Y - BC[1]) / 9.4) ** 2)
        heap = np.exp(-np.maximum(rb - 0.8, 0.0) ** 2 / 0.05)
        foam = np.exp(-((rb - 1.03 - 0.07 * n4(X, Y)) / 0.085) ** 2)
        rim = np.clip((np.sqrt(X * X + Y * Y) - 20.0) / 4.0, 0.0, 1.0)
        return H + 2.2 + (0.95 * c1 ** 2 + 0.6 * c2 ** 2 + 0.16 * n2(X, Y)) * (1 - 0.5 * rim) + 1.3 * heap \
            + foam * (0.35 + 0.5 * np.abs(n3(X, Y))) - 0.5 * rim
    return z


def _boat(c, M, L=7.4):
    """Lapstrake fishing boat in the frame M (u to the bow, v across, w up) about c."""
    wall = config.fdm_pick(0.8, 1.6)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        u, v, w = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        t = np.clip(u / L, -1.0, 1.0)
        half = 2.75 * np.where(t > -0.2, np.sqrt(np.clip(1.0 - ((t + 0.2) / 1.2) ** 2, 0, 1)), 1.0 - 0.35 * (t + 0.2) ** 2)
        keel = -1.7 + 1.5 * np.clip(t, 0, 1) ** 3  # the forefoot rises to the stem
        top = 1.15 + 1.35 * np.clip(t + 0.1, 0, 2) ** 2 + 0.3 * t * t
        q = np.clip((w - keel) / np.maximum(top - keel, 0.3), 0.0, 1.0)
        lap = 0.16 * (1.0 - np.mod(q * 4.0, 1.0))
        hb = half * q ** 0.42
        out = smax(smax(np.abs(v) - hb - lap, keel - w, 0.1), np.maximum(w - top, np.abs(u) - L), 0.1)
        inn = np.maximum(np.maximum(np.abs(v) - hb + wall, keel + 0.9 - w), np.abs(u + 0.2) - L + wall + 0.2)
        return smax(out, -inn, 0.1) * 0.75
    P = lambda q: c + M @ np.asarray(q, float)  # noqa: E731
    r = config.r_feature
    ops = [("add", Func(fn, c - L - 1.5, c + L + 1.5), 0.0),
           ("add", Tube([P((L * 0.86, 0, -0.4)), P((L * 0.97, 0, 1.2)), P((L * 1.04, 0, 3.4))], config.fdm_pick([0.5, 0.5, 0.42], [0.65, 0.65, 0.6])), 0.12)]  # stem post
    for u in (-1.2, 3.3):  # thwarts
        hw = 2.75 * math.sqrt(1 - ((u / L + 0.2) / 1.2) ** 2) - 0.2
        ops.append(("add", Tube([P((u, -hw, 0.75)), P((u, hw, 0.75))], [config.fdm_pick(0.42, 0.56)] * 2), 0.08))
    m0 = P((1.9, 0, -0.9))
    ops.append(("add", Tube([m0, P((1.75, 0.1, 3.0)), P((1.6, 0.2, 5.0))], [0.5, 0.46, 0.42]), 0.12))  # snapped mast
    for a, b, h in ((0.22, 0.1, 6.1), (-0.2, -0.12, 5.7), (0.0, 0.26, 5.5)):
        ops.append(("add", Cone(P((1.6 + a * 0.5, 0.2 + b * 0.5, 4.7)), P((1.55 + a, 0.2 + b, h)), r(0.3), r(0.2)), 0.05))
    # the boatman, crouched against the forward thwart, his hat tipped back to look up
    k = P((3.7, 0.1, 0.9))
    up = np.array([0, 0, 1.0])
    ops += [("add", Ellipsoid(k + up * 0.5, (0.95, 0.9, 1.35)), 0.15), ("add", Sphere(k + up * 2.0, 0.66), 0.12)]
    for sx in (-1, 1):  # arms flung over the head
        sh = k + up * 1.25 + M[:, 1] * 0.75 * sx
        ops.append(("add", Tube([sh, sh + M[:, 1] * 0.75 * sx + up * 0.5, sh + M[:, 1] * 0.45 * sx + up * 1.55 - M[:, 0] * 0.5], [r(0.36)] * 3), 0.1))
    ax = _n(np.array([0.3, -0.25, 1.0]))
    hc = k + up * 2.35
    for i in range(6):  # conical straw hat, stepped by its courses
        ops.append(("add", Ellipsoid(hc + ax * 0.2 * i, (1.5 - 0.23 * i, 1.5 - 0.23 * i, 0.3), np.stack(frame(ax), 1)), 0.05))
    return ops


def build(seed=1650):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    W = H + 3.0  # mean waterline
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.0), config.vox(0.12))
    # ---- body: the dome bowed forward over sloping shoulders
    hc = np.array([0.6, 2.8, W + 18.6])
    hR = rot_matrix(12, 0, -14)
    ax = np.array([0.8, 5.0])
    wet = _runnels(ax, seed + 11, W - 1.0, W + 23.5, config.fdm_pick(0.42, 0.38), 13)
    ops = [("add", Displace(Ellipsoid(hc, (6.5, 6.4, 7.4), hR), wet, 0.45), 0.0),
           ("add", Displace(Ellipsoid(hc + np.array([0.1, 2.0, -5.0]), (6.6, 6.2, 5.6)), wet, 0.45), 3.0),  # thick neck
           ("add", Displace(Ellipsoid((BC[0], BC[1] - 0.6, W + 7.6), (11.2, 7.0, 7.6)), wet, 0.45), 4.5),  # shoulders and chest
           ("add", Displace(Ellipsoid((BC[0], BC[1], W + 0.6), (12.4, 8.4, 5.4)), wet, 0.45), 3.0)]
    # ---- right arm: down over the boat's stern
    awet = _runnels((0.0, 5.0), seed + 21, W + 2.0, W + 14.0, 0.25, 26)
    wr = np.array([-14.2, -7.4, W + 6.9])
    ops.append(("add", Displace(_limb([(-7.5, 5.0, W + 10.4), (-13.2, 1.8, W + 11.2), (-15.4, -3.0, W + 9.6), tuple(wr)], [3.7, 3.1, 2.5, 1.75]), awet, 0.3), 2.0))
    ops += _hand(wr, (0.12, -0.8, -0.6), (0.05, -0.6, 0.8), 1, 27, 13, 1.12)
    # ---- left arm: reared out of the water, hand open above the boat's bow
    wl = np.array([15.6, -5.6, W + 13.2])
    bwet = _runnels((0.0, 5.0), seed + 31, W + 3.0, W + 15.0, 0.25, 26)
    ops.append(("add", Displace(_limb([(10.0, 5.5, W + 9.6), (15.0, 3.2, W + 7.6), (16.6, -1.4, W + 9.2), tuple(wl)], [3.7, 3.0, 2.4, 1.7]), bwet, 0.3), 2.0))
    ops += _hand(wl, (-0.25, -0.45, 0.86), (0.2, 0.85, 0.5), -1, 22, 17, 1.08)
    # ---- face
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, -5.0, 2.6)), (3.9, 1.5, 0.9), hR), 1.2))  # brow bank
    re = 1.75
    for sx in (-1, 1):
        ec = P((sx * 2.55, -4.75, 0.3))
        ops.append(("sub", Sphere(ec + hR @ np.array([0, -0.9, 0]), re + 0.45), 0.5))
        ops.append(("add", Sphere(ec, re), 0.08))
        tilt = hR @ rot_matrix(0, -sx * 17, 0)
        for keep, r_, cut in ((1.0, re + 0.42, 0.55), (-1.0, re + 0.32, 1.05)):  # upper and lower lids: caps of a shell on the eyeball
            n_ = tilt @ _n(np.array([0, 0.18 if keep > 0 else 0.0, keep]))

            def lid(X, Y, Z, ec=ec, n_=n_, r_=r_, cut=cut):
                dx, dy, dz = X - ec[0], Y - ec[1], Z - ec[2]
                return smax(np.sqrt(dx * dx + dy * dy + dz * dz) - r_, cut - (dx * n_[0] + dy * n_[1] + dz * n_[2]), 0.25)
            ops.append(("add", Func(lid, ec - r_, ec + r_), 0.25))
    ops.append(("sub", _limb([P((-2.1, -5.75, -3.9)), P((-0.9, -6.1, -3.45)), P((0.9, -6.1, -3.45)), P((2.1, -5.75, -3.9))], [0.12, 0.26, 0.26, 0.12]), 0.25))
    f.apply_ops(ops)
    # ---- drips running off the raised forearm and elbow
    for x, y, ln in ((16.4, -0.4, 2.6), (15.4, 1.8, 1.8), (16.2, -2.6, 1.7), (-15.2, -2.0, 2.3), (-15.0, -4.4, 1.6)):
        z0 = W + (8.6 if x > 0 else 9.4)
        q = f.surface_point((x, y, z0), (0, 0, -1.0), t_max=5.0)
        if q is not None:
            f.add(Tube([q + (0, 0, 0.7), q - (0, 0, ln * 0.5), q - (0, 0, ln)], [0.75, rf(0.36), rf(0.42)]), k=0.4)
    # ---- sea
    sea = _sea(H, seed)
    X, Y, Z = f.grid()
    zs = sea(np.broadcast_to(X, f.d.shape[:2] + (1,)), np.broadcast_to(Y, f.d.shape[:2] + (1,)))
    water = (Z - zs) * 0.82
    k = 0.5
    t = np.clip(0.5 + 0.5 * (water - f.d) / k, 0, 1)
    f.d = (water * (1 - t) + f.d * t - k * t * (1 - t)).astype(np.float32)
    zw = lambda x, y: float(sea(np.array([[x]]), np.array([[y]]))[0, 0])  # noqa: E731
    for j in range(26):  # spray thrown up at the waterline
        a = 2 * math.pi * j / 26 + rng.uniform(-0.1, 0.1)
        x, y = BC[0] + math.sin(a) * 13.9, BC[1] - math.cos(a) * 9.8
        if math.hypot(x, y) > R_top - 1.5:
            continue
        d = np.array([math.sin(a) * 0.5, -math.cos(a) * 0.5, 1.0]) * rng.uniform(0.7, 1.7)
        b = np.array([x, y, zw(x, y) - 0.3])
        f.add(Tube([b, b + d * 0.6, b + d + (d[0] * 0.3, d[1] * 0.3, -0.1)], [0.75, config.fdm_pick(0.5, 0.65), config.fdm_pick(0.34, 0.56)]), k=0.35)
    # ---- boat: yawed across the front, stern dragged under, bow kicked up, heeled toward the viewer
    u = _n(np.array([0.95, -0.2, 0.26]))
    v = _n(np.cross((0.0, -0.22, 1.0), u))
    M = np.stack([u, v, np.cross(u, v)], 1)
    f.apply_ops(_boat(np.array([-6.8, -12.6, W + 1.75]), M))
    # ---- the ladle and a bucket, adrift
    a, b = np.array([8.2, -15.6, 0.0]), np.array([12.6, -13.0, 0.0])
    a[2], b[2] = zw(*a[:2]) + 0.35, zw(*b[:2]) + 0.75
    f.add(Tube([a, b], [rf(0.4), rf(0.36)]), k=0.1)
    f.add(Cone(a + (-0.6, -0.4, -0.5), a + (-0.75, -0.45, 0.75), 1.15, 1.25), k=0.1)
    f.sub(Cone(a + (-0.75, -0.45, 0.9), a + (-0.85, -0.5, 2.4), config.fdm_pick(0.72, 0.5), config.fdm_pick(0.8, 0.55)), k=0.05)
    bk, bn = np.array([18.0, -8.0, zw(18.0, -8.0) + 0.5]), _n(np.array([0.45, -0.5, 0.75]))
    fu, fv, _ = frame(bn)

    def pail(X, Y, Z):
        dx, dy, dz = X - bk[0], Y - bk[1], Z - bk[2]
        w = dx * bn[0] + dy * bn[1] + dz * bn[2]
        p, q = (dx * e[0] + dy * e[1] + dz * e[2] for e in (fu, fv))
        r = np.sqrt(p * p + q * q)
        stave = 0.09 * np.abs(np.sin(6 * np.arctan2(q, p)))
        hoop = 0.16 * (np.abs(np.abs(w) - 0.85) < 0.28)
        ro = 1.55 + 0.12 * w
        return smax(smax(r - ro + stave - hoop, np.abs(w) - 1.5, 0.1), -np.maximum(r - ro + config.fdm_pick(0.68, 1.0), -0.6 - w), 0.1) * 0.85
    f.add(Func(pail, bk - 3.0, bk + 3.0), k=0.1)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1.0), t_max=12.0)
    HEAD_TOP = float(top[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/umibozu.py",
#  "items": [
#   {"id": "detail:umibozu", "name": "Umibozu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/umibozu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["water"],
#     "features": ["boat", "boatman", "giant bald head", "glowing eyes", "grasping hand", "sea"],
#     "gear": ["ladle"],
#     "origin": ["japanese"],
#     "pose": ["rising from the sea, dragging a boat under"],
#     "race": ["umibozu"],
#     "role": ["omen"],
#     "weapons": ["slam"]}}
#  ]}
# ///
