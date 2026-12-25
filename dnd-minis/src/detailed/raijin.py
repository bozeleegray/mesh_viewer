"""Raijin, Medium, 25 mm base: the thunder god of Japanese myth, a fierce, demon-like deity who rides the storm clouds
beating a ring of taiko drums to make thunder, and who is said to eat the navels of children (so they cover their
bellies in a storm); the partner of the wind god Fujin. He strides on a billowing storm cloud inside an arc of linked
taiko drums, his right drumstick raised high over his head and the left drawn back to strike, a broad forked
lightning bolt cracking down from the drums to the cloud, a sash knotted at his back where the drum ring is tied on,
his flame-like mane streaming and his face a snarl.

Built directly as one signed-distance field in the 25 mm frame: the same billowing cloud of puffs and curling wisps
as the Fujin; the Fujin's muscular striding body mirrored (left foot forward where Fujin leads with the right), his
scarf streaming the other way and the whole figure turned 12 degrees toward his partner's side, so the two stand as a
facing pair (Fujin on the viewer's left, Raijin on the right, as on the Sotatsu screens); a tiger-skin loincloth; an
arc (halo) of eight flat-faced taiko drums on a linking ring behind him, each a slightly bellied barrel with flat
heads, an embossed mitsudomoe (three-comma swirl) on the front head, a hoop at each rim and a ring of rivets round the
barrel beside each head; a sash knot (knot, two loops, two flowing ends) where the drum strut meets his back; a head
with a wild, flame-like mane of tapering, curling tongues, two horns, bulging eyes under heavy brows, a broad nose
and a fanged snarl; a broad, flat zig-zag lightning bolt with two forks.

Base (rocky): a stormy peak.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Raijin", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 60, 50)}
TAGS = {"category": "monster", "race": "raijin", "creature_type": "celestial", "role": "thunder god",
        "weapons": ["drumsticks"], "gear": ["taiko drums", "sash"],
        "armor": "none",
        "features": ["ring of drums", "mitsudomoe drum heads", "demon-like god", "forked lightning", "cloud",
                     "flame-like mane", "sash knot", "pairs with fujin"],
        "pose": "striding on a cloud, drumsticks raised, inside a ring of drums, turned toward fujin"}
HEAD_TOP = None
YAW = -12.0  # turned toward the viewer's left, where the Fujin stands


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _drum(c, a, r, h, bulge, e):
    """Flat-faced drum: a barrel of radius r (bellied by `bulge` at the middle) and half-length h along unit axis a,
    flat heads, edges rounded by e."""
    pad = r + bulge + 0.1
    lo, hi = c - pad - h, c + pad + h

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        t = dx * a[0] + dy * a[1] + dz * a[2]
        q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - t * t, 0.0))
        s = np.clip(t / h, -1.0, 1.0)
        rr = r + bulge * (1.0 - s * s)
        u, v = q - rr + e, np.abs(t) - h + e
        return np.sqrt(np.maximum(u, 0) ** 2 + np.maximum(v, 0) ** 2) + np.minimum(np.maximum(u, v), 0) - e
    return Func(fn, lo, hi)


def _tomoe(c, a, up, R, ht):
    """Mitsudomoe embossed by ht on the plane through c with outward normal a: three commas of outer radius R."""
    w = _n(a)
    u = _n(np.cross(up, w))
    v = np.cross(w, u)
    samples = []
    for k in range(3):
        phi = math.radians(90 + 120 * k)
        for s in np.linspace(0, 1, 14):
            ang = phi - math.radians(150) * s
            rad = R * (0.38 + 0.55 * s)
            wid = R * (0.30 * (1 - s) ** 0.8 + 0.07)
            samples.append((rad * math.cos(ang), rad * math.sin(ang), wid))
    lo, hi = c - R - 0.2, c + R + 0.2

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        pu = dx * u[0] + dy * u[1] + dz * u[2]
        pv = dx * v[0] + dy * v[1] + dz * v[2]
        pw = dx * w[0] + dy * w[1] + dz * w[2]
        d2 = None
        for (su, sv, sw) in samples:
            dd = np.sqrt((pu - su) ** 2 + (pv - sv) ** 2) - sw
            d2 = dd if d2 is None else np.minimum(d2, dd)
        return np.maximum(d2, np.abs(pw - ht / 2 + 0.05) - ht / 2 - 0.05)
    return Func(fn, lo, hi)


def _chain_sdf(pu, pv, cl):
    """2D distance to a chain of tapered capsules through the centreline cl = [(u, v, half-width), ...]."""
    d = None
    for (x0, y0, w0), (x1, y1, w1) in zip(cl[:-1], cl[1:]):
        ex, ey = x1 - x0, y1 - y0
        t = np.clip(((pu - x0) * ex + (pv - y0) * ey) / (ex * ex + ey * ey), 0, 1)
        dd = np.sqrt((pu - x0 - ex * t) ** 2 + (pv - y0 - ey * t) ** 2) - (w0 + (w1 - w0) * t)
        d = dd if d is None else np.minimum(d, dd)
    return d


def _slab(O, eu, ev, chains, th, e):
    """Flat ribbon of thickness th: the union of 2D capsule chains in the plane (O; eu, ev), edges rounded by e."""
    en = _n(np.cross(eu, ev))
    allp = np.array([(x, y) for cl in chains for x, y, _ in cl])
    wmax = max(w for cl in chains for _, _, w in cl)
    corners = [O + eu * x + ev * y for x, y in allp]
    lo = np.min(corners, 0) - th - wmax - 0.2
    hi = np.max(corners, 0) + th + wmax + 0.2

    def fn(X, Y, Z):
        dx, dy, dz = X - O[0], Y - O[1], Z - O[2]
        pu = dx * eu[0] + dy * eu[1] + dz * eu[2]
        pv = dx * ev[0] + dy * ev[1] + dz * ev[2]
        pn = dx * en[0] + dy * en[1] + dz * en[2]
        d2 = None
        for cl in chains:
            dd = _chain_sdf(pu, pv, cl)
            d2 = dd if d2 is None else np.minimum(d2, dd)
        a_, b_ = d2 + e, np.abs(pn) - th / 2 + e
        return np.sqrt(np.maximum(a_, 0) ** 2 + np.maximum(b_, 0) ** 2) + np.minimum(np.maximum(a_, b_), 0) - e
    return Func(fn, lo, hi)


def build(seed=10101):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- billowing storm cloud of puffs with curling wisps (as the Fujin's)
    cc = np.array([0.0, 0.5, G + 2.0])
    f.add(Displace(Ellipsoid(np.array([0.0, 0.5, G + 0.8]), (7.4, 6.4, 2.6)), lambda X, Y, Z: 0.15 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.2), k=0.5)
    for j in range(16):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.5, 6.5)
        p = cc + np.array([r * math.cos(a), r * math.sin(a) * 0.8, rng.uniform(-1.5, 1.2)])
        f.add(Displace(Sphere(p, rng.uniform(1.6, 2.4)), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.7)
    for a in (2.74, 1.97, -1.2, -2.4):  # curling cloud wisps, mirrored from the Fujin's and clear of the bolt's foot
        b = cc + np.array([6.5 * math.cos(a), 5.0 * math.sin(a), 0.5])
        f.add(Tube(spline([b, b + np.array([1.0 * math.cos(a), 1.0 * math.sin(a), 1.2]), b + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 2.2])], 2), [0.8, 0.7, 0.6, 0.5, 0.45]), k=0.3)
    C = G + 3.6
    hip = np.array([0.0, 0.5, C + 3.6])
    Rz = rot_matrix(rz=YAW)
    piv = hip.copy()

    def T(p):  # the figure's local frame -> world: turned by YAW about the hip
        return piv + Rz @ (np.asarray(p, float) - piv)

    def TD(d):
        return Rz @ np.asarray(d, float)

    def tube(pts, rs, k):
        f.add(Tube([T(p) for p in pts], list(rs)), k=k)

    def ell(c, rad, k):
        f.add(Ellipsoid(T(c), rad, Rz), k=k)

    def sph(c, r, k, sub=False):
        (f.sub if sub else f.add)(Sphere(T(c), r), k=k)

    def cone(a, b, ra, rb, k):
        f.add(Cone(T(a), T(b), ra, rb), k=k)

    # ---- muscular striding body (the Fujin's stance mirrored: left foot forward)
    for (sx, dy, bend, lift) in ((1, -1.6, 0.8, 0.0), (-1, 1.4, -0.3, 0.0)):
        ft = np.array([sx * 1.6, 0.5 + dy, C + 0.4 + lift])
        kn = (hip + ft) / 2 + np.array([sx * 0.8, -0.6 if dy < 0 else 0.4, bend])
        tube([hip + np.array([sx * 0.8, 0, 0]), kn, ft + np.array([0, 0, 0.5])], [1.0, 0.8, 0.6], 0.3)
        sph(kn, 0.75, 0.15)
        ell(ft + np.array([0, -0.5, 0.2]), (0.6, 1.1, 0.4), 0.15)
    ell(hip + np.array([0, 0, 0.3]), (1.6, 1.2, 1.0), 0.4)
    for j in range(8):  # tiger-skin loincloth
        a = j * 2 * math.pi / 8
        p = hip + np.array([1.5 * math.cos(a), 1.15 * math.sin(a), -0.1])
        cone(p, p + np.array([0.4 * math.cos(a) + 0.25, 0.3 * math.sin(a) + 0.3, -1.4]), 0.45, rf(0.36), 0.12)
    tc = hip + np.array([0, -0.2, 2.6])
    ell(tc, (2.0, 1.5, 2.0), 0.6)
    for sx in (-1, 1):
        ell(tc + np.array([sx * 0.8, -1.25, 0.6]), (0.8, 0.4, 0.6), 0.25)  # pecs
    for z in (-0.3, -0.9):
        ell(tc + np.array([0, -1.4, z]), (0.9, 0.3, 0.28), 0.2)  # abs
    S = spline([tc + np.array([1.0, 0.6, 1.4]), tc + np.array([2.5, 2.0, 0.8]), tc + np.array([3.6, 4.0, 1.6]), tc + np.array([4.4, 5.4, 0.6])], 2)
    tube(S, np.linspace(0.55, 0.45, len(S)), 0.15)  # flying scarf, streaming to his left (the Fujin's to his right)
    # ---- the arc of eight linked flat-faced taiko drums behind him
    hc = tc + np.array([0, -0.6, 2.7])
    rc = hc + np.array([0, 2.4, 0.4])
    RR = 5.2
    ring = [rc + np.array([RR * math.cos(math.radians(a)), 0, RR * math.sin(math.radians(a))]) for a in np.linspace(-20, 200, 23)]
    tube(ring, [0.5] * len(ring), 0.3)  # linking ring
    kn0 = tc + np.array([0, 1.55, 0.9])  # sash knot on his back
    tube([kn0, rc + np.array([0, 0, -0.4])], [0.6, 0.5], 0.3)  # ring strut
    fwd = TD((0, -1, 0))
    for j in range(8):
        a = math.radians(-15 + 210 * j / 7)
        p = T(rc + np.array([RR * math.cos(a), 0, RR * math.sin(a)]))
        hl, rd = 0.72, 1.02
        f.add(_drum(p, fwd, rd, hl, 0.12, 0.08), k=0.05)  # bellied barrel with flat heads
        for sgn in (1, -1):
            f.add(Torus(p + fwd * sgn * (hl - 0.22), fwd, rd + 0.04, fp(0.17, 0.2)), k=0.05)  # rim hoop
            nr = int(fp(10, 8))
            u_, v_, _ = frame(fwd)
            for i in range(nr):  # rivet ring round the barrel beside each head
                t_ = 2 * math.pi * (i + 0.5 * (sgn > 0)) / nr
                q = p + fwd * sgn * (hl - 0.5) + (u_ * math.cos(t_) + v_ * math.sin(t_)) * (rd + 0.06)
                f.add(Sphere(q, fp(0.2, 0.22)), k=0.05)
        up = _n(p - T(rc))
        f.add(_tomoe(p + fwd * hl, fwd, up, 0.85, fp(0.2, 0.22)), k=0.02)  # mitsudomoe on the front head
        f.add(Sphere(p - fwd * (hl + 0.05), 0.3), k=0.05)  # boss on the back head
    # ---- sash knot where the strut meets his back: knot, two loops, two flowing ends
    ell(kn0, (0.6, 0.45, 0.5), 0.15)
    tube([tc + np.array([-1.4, 0.9, 1.6]), kn0 + np.array([-0.3, 0, 0.1]), kn0 + np.array([0.3, 0, -0.1]), tc + np.array([1.5, 0.9, 0.4])], [0.32, 0.36, 0.36, 0.32], 0.12)  # band over his back
    for sx in (-1, 1):
        L = spline([kn0 + np.array([sx * 0.3, 0.1, 0.15]), kn0 + np.array([sx * 0.8, 0.45, 0.65]), kn0 + np.array([sx * 1.45, 0.55, 0.35]),
                    kn0 + np.array([sx * 1.3, 0.5, -0.25]), kn0 + np.array([sx * 0.4, 0.2, -0.15])], 3)
        tube(L, [fp(0.34, 0.34)] * len(L), 0.1)  # bow loop
    for (dx, dz, ln) in ((0.25, 0.0, 1.0), (-0.15, -0.2, 0.8)):
        E = spline([kn0 + np.array([dx, 0.2, -0.3 + dz]), kn0 + np.array([dx + 0.5, 0.75, -1.2 + dz]), kn0 + np.array([dx + 1.3 * ln, 1.3, -1.9 + dz]),
                    kn0 + np.array([dx + 2.3 * ln, 1.55, -2.0 + dz]), kn0 + np.array([dx + 3.0 * ln, 2.0, -1.5 + dz])], 3)
        tube(E, np.linspace(0.4, rf(0.34), len(E)), 0.1)  # flowing ends streaming in the storm wind
    # ---- arms: right drumstick raised high overhead, left drawn back to strike
    arms = {-1: (np.array([-1.3, -0.4, 1.5]), np.array([-0.4, -0.5, 1.9]), np.array([0.7, 0.7, 1.9])),
            1: (np.array([1.6, -0.2, 0.9]), np.array([0.8, 0.0, 1.4]), np.array([1.2, 0.5, 1.9]))}
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.0, -0.2, 1.4])
        de, dh, ds = arms[sx]
        el = sh + de
        hd = el + dh
        tube([sh, el, hd], [0.95, 0.75, 0.65], 0.35)
        sph(hd, 0.7, 0.15)
        tip = hd + ds
        tube([hd - _n(ds) * 0.5, tip], [0.34, 0.34], 0.05)  # drumstick
        sph(tip, 0.42, 0.03)
    # ---- the head: flame-like mane, horns, bulging eyes, fanged snarl
    tube([tc + np.array([0, -0.2, 1.6]), hc + np.array([0, 0.3, -0.8])], [0.8, 0.75], 0.4)
    ell(hc, (1.3, 1.3, 1.4), 0.3)
    ell(hc + np.array([0, -1.05, 0.55]), (1.1, 0.4, 0.3), 0.15)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.5, -1.15, 0.2])
        sph(e, 0.34, 0.03)
        sph(e + np.array([0, -0.27, 0]), 0.15 if rf(0.15) == 0.15 else 0.17, 0.02, sub=True)
        cone(hc + np.array([sx * 0.4, -1.2, 0.62]), hc + np.array([sx * 0.95, -1.05, 0.8]), 0.24, 0.2, 0.06)  # heavy brows
        cone(hc + np.array([sx * 0.5, -0.4, 1.0]), hc + np.array([sx * 0.85, -0.3, 2.2]), 0.34, rf(0.15), 0.03)  # horns
        cone(hc + np.array([sx * 0.5, -1.15, -0.75]), hc + np.array([sx * 0.55, -1.2, -0.25]), 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.12), 0.02)
    cone(hc + np.array([0, -1.2, 0.2]), hc + np.array([0, -1.6, -0.25]), 0.35, 0.45, 0.12)
    f.sub(Ellipsoid(T(hc + np.array([0, -1.1, -0.6])), (0.75, 0.32, 0.25), Rz), k=0.04)  # snarl
    ell(hc + np.array([0, 0.45, 0.35]), (1.35, 1.1, 1.3), 0.3)  # mane mass behind the scalp
    for row, (n, zr, ln) in enumerate(((11, 0.7, 1.0), (8, 0.1, 0.8))):
        for j in range(n):
            a = math.radians(-125 + 250 * j / (n - 1)) + 0.12 * row
            d = np.array([math.sin(a), math.cos(a), 0])
            root = hc + d * 1.0 + np.array([0, 0.35, zr])
            wig = rng.uniform(-0.35, 0.35)
            L = ln * rng.uniform(0.85, 1.2) * (1.0 - 0.25 * abs(math.cos(a)) * (row == 0))
            side = np.array([0.35, 0, 0])  # the mane licks toward his left, in step with the scarf
            pts = [root, root + d * 0.75 + np.array([0, 0.35, 0.8]) * L, root + d * 1.15 + np.array([wig, 0.75, 1.5]) * L + side * 0.5,
                   root + d * 1.05 + np.array([-wig, 1.2, 2.25]) * L + side]
            Q = spline(pts, 3)
            rs = np.linspace(0.55, rf(0.36), len(Q)) * (1.0 + 0.25 * np.sin(np.linspace(0, math.pi, len(Q))))
            tube(Q, np.maximum(rs, rf(0.36)), 0.14)  # tapering, curling flame tongue
    HEAD_TOP = float(T(rc)[2] + RR + 1.2 - H)
    # ---- broad, flat, forked lightning bolt from the lowest drum down to the cloud
    a = math.radians(-15)
    top = T(rc + np.array([RR * math.cos(a), -1.15, RR * math.sin(a) - 0.6]))
    bot_z = G + 1.2
    Lb = top[2] - bot_z
    sv = Lb / 10.7
    eu = TD((1, 0, 0))
    ev = np.array([0, 0, 1.0])
    main = [(0.0, 0.6, 0.85), (1.3, -3.4, 0.75), (-0.4, -4.1, 0.7), (1.0, -7.4, 0.62), (-0.3, -8.1, 0.55), (0.3, -10.9, 0.5)]
    fork1 = [(1.2, -3.5, 0.4), (2.2, -4.7, 0.38), (1.8, -5.0, 0.34), (2.7, -6.4, 0.24)]
    fork2 = [(-0.25, -7.95, 0.38), (-1.3, -9.0, 0.34), (-1.0, -9.3, 0.3), (-1.7, -10.4, 0.24)]
    chains = [[(1.2 * x * sv, y * sv, w) for x, y, w in cl] for cl in (main, fork1, fork2)]
    f.add(_slab(top, eu, ev, chains, fp(0.8, 0.8), 0.12), k=0.05)
    # ---- clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the drum ring above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/raijin.py",
#  "items": [
#   {"id": "detail:raijin", "name": "Raijin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/raijin.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain", "plane-of-air"],
#     "features": ["cloud", "demon-like god", "flame-like mane", "forked lightning", "mitsudomoe drum heads", "pairs with fujin", "ring of drums", "sash knot"],
#     "gear": ["sash", "taiko drums"],
#     "origin": ["japanese"],
#     "pose": ["striding on a cloud, drumsticks raised, inside a ring of drums, turned toward fujin"],
#     "race": ["raijin"],
#     "role": ["thunder god"],
#     "weapons": ["drumsticks"]}}
#  ]}
# ///
