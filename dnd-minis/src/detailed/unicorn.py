"""Unicorn, Large, 50 mm base: a proud white unicorn stepping through a woodland glade, its left foreleg
raised and its head held high, the long spiral horn pointing forward. It has a flowing mane, a goat-like
tuft of beard, a lion's tasselled tail and cloven hooves.

Body on the Horse kit (`horse.horse_ops`) with the left foreleg raised and the neck carried high.

Detail pass:
- Horn: one fluted, tapering spiral (a two-start twist cut into the cone itself), half as long again as the
  old cone with a ridge wound round it.
- Mane: locks of three wavy strands each that root along the crest and lie down the side of the neck, every
  point laid on the neck's surface, most to the left and a few to the right; a forelock parted round the horn.
- Tail: a lion's, smooth and slim, curving down to a full brush of wavy strands. Goat's beard of five strands.
- Hooves: deeper clefts, the raised one with a flat sole, and feathering at every fetlock.
- Head and body: leaf-shaped, cupped ears; the loin and belly filled so the barrel has no ledge under it.
- Base: a fallen log with bark ridges, end grain, a snapped limb and moss; ferns; daisies and toadstools.

Base (earth): a woodland glade.

Engraved HP 67 (SRD 5.1 Unicorn).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.horse import horse_ops
from detailed.undead import Tube

META = {"name": "Unicorn", "diam": 50.0, "size": "L", "height": 34.0, "color": (232, 230, 222)}
TAGS = {"category": "monster", "race": "unicorn", "creature_type": "celestial", "role": "guardian",
        "weapons": ["horn", "hooves"], "gear": [], "armor": "none",
        "features": ["spiral horn", "flowing mane", "goat beard", "lion tail", "cloven hooves", "horse", "feathered fetlocks"],
        "pose": "stepping, foreleg raised, head high"}
HEAD_TOP = None


def _curve(pts, n=5):
    """Catmull-Rom through pts, n steps a span."""
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-1]])


def _tube(pts, r0, r1, n=5, belly=0.0):
    Q = _curve(pts, n)
    t = np.linspace(0, 1, len(Q))
    return Tube(Q, r0 + (r1 - r0) * t + belly * np.sin(math.pi * t), exact=True)


def _horn(base, d, L, r0, r1):
    """Fluted spiral horn: a cone whose section is a two-lobed twist."""
    u, v, w = frame(d)
    turns = config.fdm_pick(5.0, 4.0)

    def fn(X, Y, Z):
        dx, dy, dz = X - base[0], Y - base[1], Z - base[2]
        h = dx * w[0] + dy * w[1] + dz * w[2]
        x, y = dx * u[0] + dy * u[1] + dz * u[2], dx * v[0] + dy * v[1] + dz * v[2]
        t = np.clip(h / L, 0.0, 1.0)
        r = r0 + (r1 - r0) * t
        a = np.arctan2(y, x)
        lobe = np.abs(np.sin(a - math.pi * 2 * turns * t ** 0.92))
        tip = np.sqrt(x * x + y * y + np.maximum(h - L, 0.0) ** 2)
        return np.maximum(tip - r * (0.84 + 0.3 * lobe), -h - 1.2) * 0.75
    return Func(fn, base - L - 1.5, base + L + 1.5)


def build(seed=1531):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.117)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 3.5
    S = lambda q: np.array([q[0] * s, y0 + q[1] * s, H + q[2] * s])  # noqa: E731
    ops, info = horse_ops(H, raise_fore=1, head_pitch=58.0, neck_up=1.0, s=s, y0=y0)
    hR, poll, muz = info["head_R"], info["poll"], info["muzzle"]
    fwd, up, side = _n(muz - poll), hR[:, 2], hR[:, 0]
    # ---- fill the loin and the belly line, and set the muscles of the shoulder and quarter
    ops += [("add", Ellipsoid(S((0, 3.6, 16.4)), np.array([3.8, 6.0, 3.6]) * s), 1.6),
            ("add", Ellipsoid(S((0, 0.4, 13.2)), np.array([3.8, 8.6, 3.0]) * s), 1.6)]
    for sx in (-1, 1):
        ops += [("add", _tube([S((sx * 2.2, -5.6, 19.0)), S((sx * 3.5, -7.2, 16.6)), S((sx * 3.2, -8.8, 13.6)), S((sx * 2.6, -7.8, 11.4))], 0.7, 0.8, belly=0.5), 1.0),
                ("add", Ellipsoid(S((sx * 3.1, -5.4, 13.0)), np.array([1.2, 1.7, 2.3]) * s, rot_matrix(25, 0, 0)), 0.9),  # triceps
                ("add", Ellipsoid(S((sx * 3.3, 6.0, 14.8)), np.array([1.2, 2.0, 3.4]) * s, rot_matrix(-24, 0, 0)), 1.0),  # quadriceps
                ("add", Ellipsoid(S((sx * 2.6, 9.6, 14.6)), np.array([1.3, 1.6, 2.8]) * s, rot_matrix(12, 0, 0)), 0.9)]  # hamstring
        # leaf-shaped ears, cupped forward and out
        er = hR @ rot_matrix(8, sx * 16, sx * 28)
        ec = poll + (muz - poll) * -0.06 + (side * sx * 0.95 + up * 2.2) * s
        t = config.fdm_pick(0.36, 0.55)
        ops += [("add", Ellipsoid(ec, np.array([0.62, t, 1.5]) * s, er), 0.2),
                ("sub", Ellipsoid(ec + er @ np.array([0, -t * 1.0, 0.1]) * s, np.array([0.36, t * 0.75, 1.0]) * s, er), 0.08)]
    hb = poll + (muz - poll) * 0.17 + up * 1.15 * s
    hd = _n(np.array([0, -0.6, 0.8]))
    ops.append(("add", _horn(hb, hd, 11.5, 0.95, config.fdm_pick(0.36, 0.52)), 0.22))
    f = field_from_ops(ops, h, pad=5.5)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.02 * Noise3(0.5, seed)(Xb, Yb, Zb)).astype(np.float32)
    skin = type(f).__new__(type(f))  # the bare neck: locks are laid on this, not on each other
    skin.h, skin.lo, skin.n, skin.d = f.h, f.lo, f.n, f.d.copy()
    r_s = lambda r: max(r, config.fdm_pick(0.34, 0.5))  # noqa: E731
    # ---- mane
    crest = _curve(info["crest"], 6)[4:]
    T = np.gradient(crest, axis=0)

    def lock(i, sx, ln, seed_):
        g = np.random.default_rng(seed_)
        root = crest[i]
        inward = _n(np.cross(T[i], (1.0, 0, 0)))
        if inward[2] > 0:
            inward = -inward
        top = skin.surface_point(root + inward * 1.2, -inward, t_max=3.0)
        root = root if top is None else top + inward * 0.05
        fall = _n(inward * 0.55 + np.array([0, 0.18, -1.0]))
        ph, amp = g.uniform(0, 2 * math.pi), g.uniform(0.35, 0.7)
        for m in range(3):  # three strands, braiding loosely past each other
            pts = [root + T[i] / np.linalg.norm(T[i]) * (m - 1) * 0.4 + (sx * 0.15, 0, 0)]
            l_ = ln * (1.0, 0.86, 1.1)[m]
            for q in np.linspace(0.1, 1.0, 8):
                p = root + inward * 0.12 + fall * l_ * q
                p = p + np.array([0, 1.0, 0.25]) * (amp * math.sin(ph + 5.2 * q) * q ** 0.5 + (m - 1) * 0.42 * math.cos(3.6 * q + m) + 0.5 * q * q)
                o = np.array([0.0, p[1], p[2]])
                c = skin.surface_point(o, (sx, 0, 0), t_max=7.0) if skin.sample([o])[0] < 0 else None
                x = max(abs(c[0]) + 0.22, 0.5) if c is not None else abs(pts[-1][0]) * 0.96
                pts.append(np.array([sx * x, p[1], p[2]]))
            f.add(_tube(pts, r_s(0.5), r_s(0.3), 4, belly=0.14), k=0.14)
    n = len(crest)
    for j in range(17):
        t = j / 16
        lock(int(t * (n - 2)), 1, 6.6 + 3.6 * math.sin(math.pi * (0.25 + 0.6 * t)) + rng.uniform(-0.7, 0.7), seed + j)
        if j % 2 == 0:
            lock(int(t * (n - 3)), -1, 3.2 + rng.uniform(-0.4, 1.0), seed + 50 + j)
    for j, x in enumerate((-1.0, -0.55, 0.6, 1.05)):  # forelock, parted by the horn
        a = poll + up * 1.35 * s + side * x * 0.45
        f.add(_tube([a, a + fwd * 1.6 + side * x * 0.75 + up * 0.15, a + fwd * 3.3 + side * x * 1.0 - up * 0.35,
                     a + fwd * (4.7 + 0.5 * (j % 2)) + side * x * 0.75 - up * 0.55], r_s(0.5), r_s(0.28)), k=0.15)
    # ---- goat's beard
    ch = poll + (muz - poll) * 0.6 - up * 1.45 * s
    for j in range(5):
        x = (j - 2) * 0.3
        f.add(_tube([ch + side * x + fwd * 0.1 * abs(j - 2) + up * 0.4, ch + side * x * 1.1 + np.array([0, -0.15, -1.2]),
                     ch + side * x * 0.8 + np.array([0, 0.25, -2.4]), ch + side * x * 0.5 + np.array([0, -0.1, -3.6 + 0.5 * abs(j - 2)])],
                    r_s(0.45), r_s(0.26)), k=0.15)
    # ---- lion's tail
    tr = info["tail_root"]
    tl = _curve([tr - (0, 0.8, 0), tr + (0.1, 1.5, 0.0), tr + (0.7, 2.7, -3.6), tr + (1.7, 2.0, -8.0), tr + (2.9, 1.6, -11.6)], 8)
    f.add(Tube(tl, np.interp(np.linspace(0, 1, len(tl)), [0, 0.2, 1], [0.95, 0.8, 0.62]), exact=True), k=0.4)
    e, d = tl[-1], _n(tl[-1] - tl[-4])
    eu, ev, _ = frame(d)
    f.add(Ellipsoid(e + d * 1.9, (0.95, 0.95, 2.2), np.stack([eu, ev, d], 1)), k=0.4)
    for j in range(11):
        a = 2 * math.pi * j / 11
        o = eu * math.cos(a) + ev * math.sin(a)
        wv = eu * math.cos(a + 1.2) + ev * math.sin(a + 1.2)
        L = 5.2 + 0.9 * math.sin(2.3 * j)
        f.add(_tube([e - d * 0.4 + o * 0.3, e + d * 1.4 + o * 0.95, e + d * L * 0.6 + o * 1.0 + wv * 0.4, e + d * L + o * 0.45 + wv * 0.3 + (0.5, 0.3, 0.4)],
                    r_s(0.45), r_s(0.28), belly=0.12), k=0.15)
    # ---- hooves: cloven, feathered; the raised one gets a flat sole
    for key, hc in info["hooves"].items():
        raised = key == ("fore", 1)
        fl = S((key[1] * 2.3, -10.0, 5.2)) if raised else hc + np.array([0, 0.75 if key[0] == "fore" else 0.6, 1.75]) * s
        ax = _n(hc - fl) if raised else np.array([0, 0, -1.0])
        front = _n(np.cross(ax, (1.0, 0, 0)))
        front = front if front[1] < 0 else -front
        M = np.stack([np.cross(front, ax), front, ax], 1)
        if raised:
            f.add(Cone(hc - ax * 0.7 * s, hc + ax * 0.35 * s, 0.9 * s, 1.1 * s), k=0.15)
            f.sub(Box(hc + ax * (0.55 * s + 2.0), (3.0, 3.0, 2.0), 0.0, M), k=0.12)
        f.sub(Box(hc + front * 1.15 * s - ax * 0.55 * s, np.array([config.fdm_pick(0.14, 0.2), 0.75, 1.15]) * (1, s, s), 0.05, M), k=0.1)
        for j in range(7):  # feathering behind and at the sides of the fetlock
            a = math.radians(-105 + 35 * j)
            o = -front * math.cos(a) + np.array([1.0, 0, 0]) * math.sin(a)
            f.add(_tube([fl + o * 0.6 * s - ax * 0.4, fl + o * 1.0 * s + ax * 0.55, fl + o * (1.2 + 0.1 * (j % 2)) * s + ax * (1.45 + 0.25 * (j % 2))],
                        r_s(0.44), r_s(0.27)), k=0.16)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R - 0.2)).astype(np.float32)
    HEAD_TOP = float(poll[2] + 1.6 * s - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "earth", seed=seed)
    return base + _glade(H, R_top, rng, seed) + m_fig


def _glade(H, R_top, rng, seed):
    """Fallen log, ferns, daisies, toadstools and stones."""
    rf = config.r_feature
    gops = []
    A, B = np.array([9.0, 17.6, H + 1.35]), np.array([18.8, 5.6, H + 1.2])
    w = _n(B - A)
    lu, lv, _ = frame(w)
    L = float(np.linalg.norm(B - A))
    nz = Noise3(1.8, seed + 5)

    def log(X, Y, Z):
        dx, dy, dz = X - A[0], Y - A[1], Z - A[2]
        h = dx * w[0] + dy * w[1] + dz * w[2]
        x, y = dx * lu[0] + dy * lu[1] + dz * lu[2], dx * lv[0] + dy * lv[1] + dz * lv[2]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        q = nz(X, Y, Z)
        bark = 0.2 * np.abs(np.sin(6.5 * a + 1.8 * q)) + 0.12 * q
        ends = np.maximum(-h, h - L) + 0.25 * np.sin(5 * a) * (h > L / 2)  # sawn end, splintered end
        rings = 0.12 * (np.sin(r * 9.0) > 0.2)
        return smax(r - (1.95 - 0.02 * h) + bark, ends + rings, 0.12) * 0.85
    gops.append(("add", Func(log, np.minimum(A, B) - 2.6, np.maximum(A, B) + 2.6), 0.0))
    m = A + w * L * 0.42
    gops.append(("add", Tube([m, m + (-1.4, -1.2, 1.3), m + (-2.0, -1.9, 3.0)], [0.9, 0.7, 0.55]), 0.3))  # snapped limb
    for t, o in ((0.62, -0.5), (0.7, 0.3), (0.55, 0.4), (0.8, -0.1), (0.2, 0.5)):  # moss cushions
        c = A + w * L * t + lu * o + np.array([0, 0, 1.65])
        gops.append(("add", Ellipsoid(c, (1.1, 0.95, 0.5)), 0.3))
    keep = [(9, 17), (14, 11.5), (18.5, 5.5), (-3, -8.7), (3, -11), (-3.2, 14.3), (3.2, 14.3), (5, 19), (3, -5)]

    def spot(rmin, gap):
        for _ in range(300):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(rmin, R_top - 2.2)
            p = (r * math.cos(a), r * math.sin(a))
            if all(math.hypot(p[0] - x, p[1] - y) > gap for x, y in keep):
                keep.append(p)
                return np.array([p[0], p[1], H])
        return None
    for x, y, hh, rc in ((-16.4, 8.6, 3.4, 1.75), (-14.6, 11.4, 2.3, 1.3), (-18.4, 5.6, 1.8, 1.1), (16.6, -7.8, 2.5, 1.4), (18.4, -5.2, 1.7, 1.0)):  # toadstools
        keep.append((x, y))
        q = np.array([x, y, H - 0.2])
        t = q + (0.3, -0.2, hh)
        gops += [("add", Tube([q, (q + t) / 2 + (0.2, 0.1, 0), t], [0.62, 0.5, 0.48]), 0.15), ("add", Ellipsoid(t + (0, 0, 0.1), (rc, rc, rc * 0.72)), 0.12),
                 ("sub", Ellipsoid(t - (0, 0, rc * 0.62), (rc * 1.1, rc * 1.1, rc * 0.5)), 0.1), ("add", Cone(q, t, 0.55, 0.48), 0.1)]
        for j in range(5):
            a = 2 * math.pi * j / 5 + x
            gops.append(("add", Sphere(t + (rc * 0.55 * math.cos(a), rc * 0.55 * math.sin(a), 0.1 + rc * 0.58), rf(0.2)), 0.05))
    for _ in range(4):  # ferns: arched fronds with paired leaflets
        c = spot(12.0, 3.8)
        if c is None:
            continue
        for j in range(5):
            a = 2 * math.pi * j / 5 + rng.uniform(-0.3, 0.3)
            d, e = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
            Q = _curve([c - (0, 0, 0.3), c + d * 0.7 + (0, 0, 1.3), c + d * 1.9 + (0, 0, 1.7), c + d * 2.9 + (0, 0, 0.9)], 5)
            gops.append(("add", Tube(Q, np.linspace(rf(0.36), rf(0.3), len(Q))), 0.08))
            for i in range(4, len(Q) - 1, 2):
                gops.append(("add", Tube([Q[i] - e * 0.8 * (1.15 - i / 22) - (0, 0, 0.15), Q[i], Q[i] + e * 0.8 * (1.15 - i / 22) - (0, 0, 0.15)],
                                         [rf(0.24), rf(0.3), rf(0.24)]), 0.06))
    for _ in range(8):  # daisies
        c = spot(8.0, 2.9)
        if c is None:
            continue
        tip = c + (rng.normal() * 0.3, rng.normal() * 0.3, rng.uniform(1.5, 2.3))
        n = _n(np.array([rng.normal() * 0.25, -0.45, 1.0]))
        u, v, _ = frame(n)
        gops.append(("add", Cone(c - (0, 0, 0.3), tip, 0.45, rf(0.4)), 0.1))
        for j in range(7):
            a = 2 * math.pi * j / 7
            o = u * math.cos(a) + v * math.sin(a)
            gops.append(("add", Ellipsoid(tip + o * 0.75 + n * 0.05, (0.62, rf(0.27), rf(0.26)), np.stack([o, np.cross(n, o), n], 1)), 0.05))
        gops.append(("add", Sphere(tip + n * 0.22, 0.42), 0.04))
    for c, r in (((-18.0, -6.0), 1.4), ((5.0, -20.0), 1.0), ((-6.0, 19.0), 1.1)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.2), (r * 1.3, r, r * 0.75), rot_matrix(0, 8, 30 * r)), 0.2))
    g = field_from_ops(gops, config.vox(0.112), pad=0.8)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)).astype(np.float32)
    return g.to_manifold()


def measure_height(m):
    """Top of the poll above the base top (horn excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/unicorn.py",
#  "items": [
#   {"id": "detail:unicorn", "name": "Unicorn", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/unicorn.jpg", "hp": 67, "armor_class": 12, "challenge": 5.0, "stat_block": "Unicorn (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "jungle"],
#     "features": ["cloven hooves", "feathered fetlocks", "flowing mane", "goat beard", "horse", "lion tail", "spiral horn"],
#     "immunity": ["poison"],
#     "origin": ["greek", "roman"],
#     "pose": ["stepping, foreleg raised, head high"],
#     "race": ["unicorn"],
#     "role": ["guardian"],
#     "weapons": ["hooves", "horn"]}}
#  ]}
# ///
