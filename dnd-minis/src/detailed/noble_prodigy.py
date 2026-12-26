"""Noble Prodigy (#1146), Medium, 25 mm base: a young aristocrat for whom magic has always been easy, one boot up on a
stack of the family's tomes, chin raised, conjuring a ringed star on one palm without a glance at the book in the other.

- Pose: weight on the straight left leg, right boot on the books, chest out, head tipped back and turned to the spell.
- Head: a young adult face with one raised eyebrow; hair combed back in strands under a jewelled circlet and tied at
  the nape with a ribbon bow, two loose locks at the temples.
- Dress: a double-breasted frock coat with lapels, a stand-up collar and a knotted cravat, fringed epaulettes, deep
  buttoned cuffs with lace at the wrists, a sash belt with a buckle, breeches and turned-down riding boots.
- Half-cape: pinned at the left shoulder with a brooch, blown back and to the left by the magic.
- Right hand: palm up under a small star with a rune-studded ring round it, flames of light rising off it.
- Left hand: an open grimoire, lines of writing on both pages, a boss on the cover.
- Base: polished tiles inside an engraved magic circle with twelve glyphs, two clasped tomes, the tutor's pointed hat dropped on
  the floor and a rolled scroll.

FDM: thicker cape, ring, flames, trim and pages; the finest grooves left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is the left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, rot_matrix
from detailed import bandit_kit as bk
from detailed.assassin import Sheet
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import Skirt, add_strap, sleeve_folds, solve_pose, surface_ring, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Noble Prodigy", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 96, 142)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "noble",
        "weapons": [],
        "gear": ["grimoire", "circlet", "half-cape", "frock coat", "epaulettes", "cravat", "riding boots", "sash belt",
                 "tomes", "pointed hat", "scroll"],
        "armor": "none",
        "features": ["conjured star", "rune ring", "magic circle", "marble floor", "tied-back hair", "raised eyebrow"],
        "pose": "one boot on a stack of tomes, conjuring a star on the open palm"}
INFO = {}
CROWN = 31.0
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731
STEP = 2.75  # height of the stack of books under the right boot


def pose(H):
    s = 1.05
    za = H + 1.25 * s
    p = {"scale": s, "pelvis": (0.2, 0.7, 0.0), "pelvis_rot": (-3, 3, -8), "chest_rot": (-7, -4, -4), "head_rot": (-4, 3, -16),
         "ankle": {1: (2.7, 1.9, za + 0.1), -1: (-2.7, -3.7, za + STEP)},
         "toe": {1: (0.6, -0.8, 0), -1: (-0.22, -1.0, 0)},
         "knee_pole": {1: (0.4, -1.0, 0.0), -1: (-0.35, -1.0, 0.1)},
         "hand": {1: (4.7, -4.7, H + 18.4), -1: (-7.7, -3.6, H + 21.6)},
         "elbow_pole": {1: (0.9, 0.35, -0.6), -1: (-0.6, 0.6, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.2, 0.7, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, {1: H + 0.1, -1: H + STEP}


def hand_ops(*a, **k):
    """bandit_kit's open hand with every finger at least as thick as the print target's minimum."""
    ops = bk.open_hand_ops(*a, **k)
    lo = config.fdm_pick(0.3, 0.54)
    for _op, q, _k in ops:
        if isinstance(q, Cone):
            q.ra, q.rb = max(q.ra, lo), max(q.rb, lo)
    return ops


def hair(f, J, P):
    """Hair combed back over the scalp to the nape, circlet over it, ribbon bow and tail, two loose locks."""
    fp, hs, Rh = config.fdm_pick, J["hs"], J["Rh"]
    cc, cr = V(0, 0.42, 0.38), V(1.9, 2.2, 2.08)
    f.add(Ellipsoid(P(cc), cr * hs, Rh), k=0.25)
    gather = _n(V(0, 0.93, -0.42))
    n = fp(19, 11)
    for i in range(n):
        phi = math.radians(-108 + 216 * i / (n - 1))
        el = math.radians(38 - 21 * min(1.0, abs(phi) / 1.6) ** 1.5)
        u0 = V(math.sin(phi) * math.cos(el), -math.cos(phi) * math.cos(el), math.sin(el))
        om = math.acos(np.clip(u0 @ gather, -1, 1))
        pts, rs = [], []
        for t in np.linspace(0, 1, 13):
            u = (math.sin((1 - t) * om) * u0 + math.sin(t * om) * gather) / math.sin(om)
            quiff = fp(0.15, 0.08) * math.exp(-((t - 0.16) / 0.16) ** 2) * max(0.0, math.cos(phi)) ** 1.5
            pts.append(P(cc + u * cr * (0.985 + quiff + 0.03 * (i % 2) * math.sin(math.pi * t))))
            rs.append(fp(0.36, 0.55) * (0.75 + 0.35 * math.sin(math.pi * min(1, t * 1.2))))
        f.add(Tube(pts, rs), k=fp(0.08, 0.3))
    g = P(cc + gather * cr * 1.08)
    back = Rh @ V(0, 1, 0)
    for k, (o, ln) in enumerate(((-0.42, 4.5), (0.42, 4.9), (0.0, 5.5))):  # tail, blown a little to the left
        a = g + Rh @ V(o * 0.8, 0.0, 0)
        q = spline([a, a + back * 0.75 - UP * 1.2 + V(o * 0.5, 0, 0), a + back * 0.95 - UP * ln * 0.6 + V(0.5 + o * 0.7, 0, 0),
                    a + back * 1.5 - UP * ln + V(1.5 + o, 0, 0)], 5)
        r = np.interp(np.linspace(0, 1, len(q)), [0, 0.4, 1], [0.5, 0.68, fp(0.26, 0.5)])
        f.add(Tube(q, list(r)), k=0.1)
    f.add(Torus(g + back * 0.35 - UP * 0.25, _n(back - UP), 0.62, fp(0.28, 0.42)), k=0.05)
    for sx in (-1, 1):  # ribbon bow
        c = g + back * 0.55 + Rh @ V(sx * 1.05, 0, 0.2)
        f.add(Ellipsoid(c, V(0.95, 0.42, 0.62), Rh @ rot_matrix(0, sx * -18, 0)), k=0.08)
        if not config.FDM:
            f.sub(Ellipsoid(c + back * 0.42 + Rh @ V(sx * 0.15, 0, 0), V(0.5, 0.2, 0.28), Rh), k=0.05)
    f.add(Sphere(g + back * 0.75, 0.5), k=0.05)
    for sx in (-1, 1):  # loose locks lying on the temples
        q = []
        for y, z in ((-0.75, 1.0), (-0.95, 0.45), (-0.85, -0.15), (-0.8, -0.75), (-0.95, -1.35)):
            d = Rh @ _n(V(sx, -0.5, 0))
            a = f.surface_point(P((0, y + 0.6, z)), d, t_max=3.2)
            if a is not None:
                q.append(a + d * 0.12)
        q = spline(q, 5)
        f.add(Tube(q, list(np.linspace(fp(0.36, 0.5), fp(0.22, 0.42), len(q)))), k=0.08)


def circlet(f, J, P):
    fp, Rh = config.fdm_pick, J["Rh"]
    c, ax = P((0, 0.3, 1.0)), Rh @ _n(V(0, 0.2, 1.0))
    fw = Rh @ V(0, -1, 0)
    ring = surface_ring(f, c, ax, fw, 0.0, n=48, out=0.05, t_max=4.5)
    f.add(Tube(ring + ring[:1], [fp(0.3, 0.45)] * (len(ring) + 1)), k=0.04)
    q = ring[0]
    f.add(Ellipsoid(q + fw * 0.12 + ax * 0.22, V(0.4, 0.36, 0.62) * fp(1.0, 1.15), _basis(ax, fw)), k=0.04)
    for i in (5, 43):
        f.add(Sphere(ring[i] + ax * 0.2, fp(0.33, 0.46)), k=0.04)


def grimoire_ops(c, R):
    """Open book at c. R's columns: across the spread, from the foot to the head of the page, out of the page."""
    fp = config.fdm_pick
    W, L = 2.45, 1.85
    ln = fp(0.42, 0.75)

    def loc(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        return [d[0] * R[0, i] + d[1] * R[1, i] + d[2] * R[2, i] for i in range(3)]

    def pages(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        t = np.clip(np.abs(x) / W, 0, 1)
        top = 0.34 + 0.95 * np.sqrt(t + 0.01) * (1 - 0.52 * t)
        q = y / ln
        row = np.abs(q - np.round(q)) * ln
        short = np.where(np.round(q) % 3 == 0, 0.62, 0.84)
        wr = fp(0.09, 0.0) * np.exp(-(row / 0.1) ** 2) * (t > 0.2) * (t < short) * (np.abs(y) < L - 0.3)
        return np.maximum(np.maximum((z - top + wr) * 0.8, -z - 0.05), np.maximum(np.abs(x) - W, np.abs(y) - L))

    e = np.abs(R) @ V(W + 0.2, L + 0.2, 1.5)
    at = lambda x, y, z: c + R @ V(x, y, z)  # noqa: E731
    ops = [("add", Func(pages, c - e, c + e), 0.0)]
    t = fp(0.33, 0.5)
    for sx in (-1, 1):
        ops.append(("add", Box(at(sx * 1.36, 0, -0.12), (1.42, L + 0.22, t), 0.14, R), 0.05))
        for sy in (-1, 1):
            ops.append(("add", Box(at(sx * 2.45, sy * 1.75, -0.16), (0.42, 0.42, t + 0.12), 0.12, R), 0.05))
        ops.append(("add", Ellipsoid(at(sx * 1.45, 0, -0.12 - t), V(0.62, 0.85, 0.24), R), 0.05))
    ops.append(("add", Cone(at(0, -L - 0.15, -0.25), at(0, L + 0.15, -0.25), 0.5), 0.1))
    q = spline([at(0.1, -L, 0.35), at(0.2, -L - 0.55, 0.1), at(0.35, -L - 0.75, -1.0), at(0.1, -L - 0.65, -2.2)], 4)
    ops.append(("add", Tube(q, [fp(0.31, 0.5)] * len(q)), 0.06))  # ribbon marker
    return ops


def star(f, c, ax, seed):
    """The conjured star: a sphere with a pierced, rune-studded ring in the plane normal to ax and flames above."""
    fp = config.fdm_pick
    ax = _n(ax)
    M = _basis(ax, V(0, -1, 0))
    r0, ri, ro, th = 1.72, fp(2.22, 2.2), 3.15, fp(0.36, 0.55)

    def ring(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (d[0] * M[0, i] + d[1] * M[1, i] + d[2] * M[2, i] for i in range(3))
        r = np.sqrt(x * x + y * y)
        a = np.arctan2(y, x) * 4 / (2 * math.pi)
        spoke = np.abs(a - np.round(a)) * 2 * math.pi / 4 * r - fp(0.36, 0.55)
        w = np.abs(r - 0.5 * (ri + ro)) - 0.5 * (ro - ri)
        flat = np.minimum(w, np.maximum(spoke, r - ro))
        u, v = flat + 0.2, np.abs(z) - th + 0.2
        return np.sqrt(np.maximum(u, 0) ** 2 + np.maximum(v, 0) ** 2) + np.minimum(np.maximum(u, v), 0) - 0.2

    f.add(Sphere(c, r0), k=0.12)
    f.add(Func(ring, c - ro - 0.2, c + ro + 0.2), k=0.08)
    n = fp(12, 8)
    for i in range(n):  # runes: raised studs and bars, alternating
        a = 2 * math.pi * (i + 0.5) / n
        o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        t = np.cross(ax, o)
        for sg in (-1, 1):
            q = c + o * 0.5 * (ri + ro) + ax * sg * th
            if i % 2:
                f.add(Ellipsoid(q, V(0.27, 0.27, 0.2) * fp(1, 1.5), M), k=0.03)
            else:
                f.add(Box(q, V(fp(0.15, 0.3), 0.36, 0.17), 0.05, np.stack([t, o, ax], 1)), k=0.03)
    for j in range(5):  # flames
        a = 2 * math.pi * j / 5 + 0.4
        o = V(math.cos(a), math.sin(a), 0)
        s_ = V(-o[1], o[0], 0)
        h = (3.3, 2.3, 2.8, 2.1, 2.6)[j]
        q = spline([c + o * 1.0 + UP * 0.9, c + o * 1.15 + UP * 1.7 + s_ * 0.3, c + o * 0.75 + UP * (1.5 + 0.5 * h) + s_ * 0.5,
                    c + o * 0.95 + UP * (1.5 + h) + s_ * 0.15], 4)
        f.add(Tube(q, list(np.linspace(0.62, fp(0.27, 0.52), len(q)))), k=0.15)


def floor(H, Rw):
    """Polished tiles laid on the diagonal inside a magic circle: a plain band of twelve large glyphs between two rings."""
    fp = config.fdm_pick
    R0, R1 = 7.9, 10.45

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        a, b = (X + Y) / 5.6, (X - Y) / 5.6
        ia, ib = np.floor(a), np.floor(b)
        e = np.minimum(0.5 - np.abs(a - ia - 0.5), 0.5 - np.abs(b - ib - 0.5)) * 3.96
        r = np.sqrt(X * X + Y * Y)
        tiles = 0.3 - 0.13 * ((ia + ib) % 2) - 0.24 * np.clip(1.4 - e / fp(0.2, 0.28), 0, 1)
        top = H + np.where(r < R0, tiles, 0.3)
        m = np.arctan2(Y, X) * 12 / (2 * math.pi)
        k = np.floor(m)
        u, v = (m - k - 0.5) * 2 * math.pi / 12 * 9.18, r - 9.18
        seg = lambda x0, y0, x1, y1: _seg2(u, v, x0, y0, x1, y1)  # noqa: E731
        disc = np.abs(np.sqrt(u * u + v * v) - 0.62)
        moon = np.minimum(disc, seg(-1.3, 0, -0.62, 0))
        tri = np.minimum(np.minimum(seg(-0.85, -0.7, 0.85, -0.7), seg(0.85, -0.7, 0, 0.8)), seg(0, 0.8, -0.85, -0.7))
        bolt = np.minimum(np.minimum(seg(-0.6, 0.8, 0.5, 0.25), seg(0.5, 0.25, -0.5, -0.25)), seg(-0.5, -0.25, 0.6, -0.8))
        fork = np.minimum(np.minimum(seg(0, -0.8, 0, 0.8), seg(0, 0.0, 0.8, 0.75)), seg(0, 0.0, -0.8, 0.75))
        g = np.select([k % 4 == 0, k % 4 == 1, k % 4 == 2], [moon, tri, bolt], fork)
        w = fp(0.22, 0.28)
        for rr in (R0, R1):
            g = np.minimum(g, np.abs(r - rr))
        return np.maximum((Z - top + fp(0.3, 0.2) * np.clip(1.6 - g / w, 0, 1)) * 0.8, r - Rw)

    return Func(fn, V(-Rw, -Rw, H - 0.7), V(Rw, Rw, H + 0.5))


def _seg2(u, v, x0, y0, x1, y1):
    """Distance in the plane to the segment (x0, y0)-(x1, y1)."""
    dx, dy = x1 - x0, y1 - y0
    t = np.clip(((u - x0) * dx + (v - y0) * dy) / (dx * dx + dy * dy), 0, 1)
    return np.sqrt((u - x0 - dx * t) ** 2 + (v - y0 - dy * t) ** 2)


def tome_ops(c, yaw, e):
    """Closed book lying flat: centre c, half sizes e, spine on its -x side."""
    fp = config.fdm_pick
    R = rot_matrix(0, 0, yaw)
    at = lambda x, y, z: c + R @ V(x, y, z)  # noqa: E731
    t = fp(0.22, 0.3)
    ops = [("add", Box(at(0.05, 0, 0), (e[0] - 0.18, e[1] - 0.2, e[2] - 0.1), 0.05, R), 0.0)]
    for sg in (-1, 1):
        ops.append(("add", Box(at(0, 0, sg * (e[2] - t)), (e[0], e[1], t), 0.1, R), 0.03))
        ops.append(("add", Box(at(e[0] - 0.1, sg * e[1] * 0.5, 0), (0.26, 0.36, e[2] + 0.04), 0.1, R), 0.04))  # clasps
    ops.append(("add", Box(at(-e[0], 0, 0), (0.55, e[1], e[2]), 0.42, R), 0.05))  # rounded spine and its raised bands
    for y in (-0.6, -0.2, 0.2, 0.6):
        ops.append(("add", Box(at(-e[0], y * e[1], 0), (0.68, 0.17, e[2] + 0.06), 0.16, R), 0.05))
    if not config.FDM:
        for z in (-0.16, 0.12):
            ops.append(("sub", Cone(at(-e[0] * 0.8, -e[1] + 0.2, z), at(e[0] - 0.4, -e[1] + 0.2, z), 0.07), 0.02))
            ops.append(("sub", Cone(at(-e[0] * 0.8, e[1] - 0.2, z), at(e[0] - 0.4, e[1] - 0.2, z), 0.07), 0.02))
    return ops


def tutor_hat(f, c, g):
    """The tutor's pointed hat, dropped on the floor with its tip folded over."""
    fp = config.fdm_pick

    def brim(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        r = np.sqrt(x * x + y * y)
        a = np.arctan2(y, x)
        z0 = g + 0.2 + 0.34 * (r / 2.9) ** 2 * (1 + np.sin(3 * a + 0.6))
        u, w = np.abs(Z - z0) * 0.85 - fp(0.32, 0.5) + 0.25, r - 2.85 - 0.1 * np.sin(5 * a) + 0.25
        d = np.sqrt(np.maximum(u, 0) ** 2 + np.maximum(w, 0) ** 2) + np.minimum(np.maximum(u, w), 0) - 0.25
        return d

    f.add(Func(brim, V(c[0] - 3.1, c[1] - 3.1, g - 0.5), V(c[0] + 3.1, c[1] + 3.1, g + 1.6)), k=0.05)
    b = V(c[0], c[1], g + 0.4)
    q = spline([b, b + V(0.15, 0.1, 1.5), b + V(0.0, 0.5, 2.9), b + V(0.75, 0.9, 3.9), b + V(1.9, 0.7, 3.7), b + V(2.5, 0.4, 2.9)], 5)
    r = np.interp(np.linspace(0, 1, len(q)), [0, 0.2, 0.42, 0.7, 1], [1.72, 1.42, 1.08, 0.72, fp(0.36, 0.5)])
    f.add(Tube(q, list(r)), k=0.2)
    f.add(Torus(b + V(0.03, 0.02, 0.55), _n(V(0.1, 0.06, 1.0)), 1.6, fp(0.26, 0.36)), k=0.05)
    for (a0, z), r_ in zip(((-1.9, 1.7), (-0.6, 2.3), (-2.9, 2.6)), (0.42, 0.34, 0.32)):  # stars sewn on
        o = V(math.cos(a0), math.sin(a0), 0.2)
        p = f.surface_point(b + UP * z + V(0, 0.25 * (z > 2), 0), o, t_max=3)
        if p is not None:
            M = _basis(o, UP)
            for k in range(5):
                a = 2 * math.pi * k / 5
                f.add(Cone(p, p + (M[:, 1] * math.cos(a) + M[:, 0] * math.sin(a)) * r_ * 1.5, 0.22, 0.14), k=0.03)


def cape(f, J, H):
    """Half-cape from behind the neck over the left shoulder, streaming back and to the left."""
    fp, s, Rc = config.fdm_pick, J["s"], J["Rc"]
    nu, nv = 160, 210
    u, v = np.linspace(0, 1, nu)[:, None], np.linspace(0, 1, nv)[None, :]
    top = spline([V(-1.9, 1.75, 2.75), V(0.4, 2.1, 2.95), V(2.8, 1.75, 3.0), V(4.7, 0.95, 3.15), V(5.6, -0.35, 2.7)], 40)
    top = np.array(top)[np.linspace(0, len(top) - 1, nu).astype(int)] * s
    top = J["chest"] + top @ Rc.T
    hem = np.array(spline([V(-1.3, 7.6, H + 4.4), V(1.6, 9.2, H + 3.9), V(4.8, 8.8, H + 4.9), V(7.8, 6.4, H + 6.8), V(8.8, 3.4, H + 9.6)], 40))
    hem = hem[np.linspace(0, len(hem) - 1, nu).astype(int)]
    out = np.stack([0.75 * u[:, 0], 1.1 - 0.8 * u[:, 0], 0 * u[:, 0]], 1)
    mid = 0.5 * (top + hem) + out * 1.5 + UP * 0.6
    S = ((1 - v) ** 2)[..., None] * top[:, None] + (2 * v * (1 - v))[..., None] * mid[:, None] + (v ** 2)[..., None] * hem[:, None]
    fold = v ** 1.1 * (0.95 * np.sin(15 * u + 1.8 * v + 0.5) + 0.3 * np.sin(29 * u - 1.5 * v))
    nrm = out / np.linalg.norm(out, axis=1)[:, None]
    S = S + fold[..., None] * nrm[:, None]
    f.add(Sheet(S, fp(0.8, 1.3)), k=0.2)
    for e in (S[0, ::10], S[-1, ::10], S[::6, -1]):  # corded edges
        f.add(Tube(e, [fp(0.45, 0.6)] * len(e)), k=0.08)
    f.add(Tube(S[::8, 1], [0.6] * len(S[::8, 1])), k=0.35)
    return S


def build(seed=1146):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    p, ground = pose(H)
    J = solve_pose(p)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    INFO["crown"] = float(J["crown"][2] - H)
    INFO["miss"] = [round(float(np.linalg.norm(J[(k, sx)] - V(*p[k][sx]))), 2) for k in ("ankle", "hand") for sx in (-1, 1)]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    up_c, up_p = Rc @ UP, Rp @ UP
    fwd_c, fwd_p = Rc @ V(0, -1, 0), Rp @ V(0, -1, 0)
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 33.5), config.vox(fp(0.121, 0.123)))

    # ---- body, boots, head
    ops, det = torso_ops(J, chest_mul=0.96) + bk.torso_extra_ops(J) + bk.garment_ops(J, chest=0.95), []
    for sx in (-1, 1):
        ops += bk.leg_ops(J, sx, trouser=1.06) + bk.arm_ops(J, sx, sleeve=1.14)
        b, d = bk.boot_ops(J, sx, ground=ground[sx], top=0.66, sole_fdm=0.3)
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, hair=None, jaw=0.9)
    f.apply_ops(ops + hb)

    # ---- frock coat: full skirts to the knee, open over the raised leg
    pz = J["pelvis"][2]
    f.add(Skirt((J["pelvis"][0], J["pelvis"][1] + 0.1, 0), 2.95 * s, 2.35 * s, pz + 1.3, pz - 7.2 * s, fp(0.85, 1.3), flare=0.27,
                open0=0.04, open1=0.85, folds=(0.36, 11), hem_amp=0.25, vent=0.0, yaw=-8), k=0.25)
    f.apply_ops(det + hd)
    for sx, dz in ((-1, 0.0), (1, 0.2)):  # eyebrows, the left one raised
        q = spline([P((sx * 0.24, -2.2, 0.4 + 0.3 * dz)), P((sx * 0.6, -2.16, 0.52 + dz)), P((sx * 0.95, -1.98, 0.53 + dz)), P((sx * 1.22, -1.76, 0.4 + dz))], 4)
        f.add(Tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, 0.4, 1], [fp(0.13, 0.28), fp(0.16, 0.32), fp(0.09, 0.26)]))), k=0.1)
    f.add(Ellipsoid(P((0, -1.95, -1.86)), V(0.55, 0.28, 0.2) * hs, Rh), k=0.12)  # fills the pits the kit leaves above the chin

    for sx in (-1, 1):  # flared boot cuffs, stripe and folds of the breeches
        an, kn, hp = J[("ankle", sx)], J[("knee", sx)], J[("hip", sx)]
        ax = _n(kn - an)
        tp = an + (kn - an) * 0.66
        f.add(Cone(tp - ax * 0.75 * s, tp + ax * 0.15 * s, 1.16 * s, 1.36 * s), k=0.04)
        for o, r_ in ((-0.8, 1.14), (0.3, 1.36)):
            f.add(Torus(tp + ax * o * s, ax, r_ * s, fp(0.27, 0.42)), k=0.05)
        out = V(sx, 0.1, 0)
        line = [f.surface_point(hp + (kn - hp) * t, out, t_max=2.0) for t in np.linspace(0.25, 1.0, 9)]
        line = [q - out * 0.12 for q in line if q is not None]
        if sx < 0:  # the coat covers the left thigh
            f.add(Tube(line, [fp(0.27, 0.42)] * len(line)), k=0.06)
        sleeve_folds(f, kn, hp, 1.12 * s, n=fp(3, 1), s=s, side=an - kn)

    # ---- collar, cravat, lapels, buttons
    nk = J["neck"]
    cb = nk - up_c * 0.95 * s + Rc @ V(0, 0.35, 0)
    col = []
    for a in np.radians(np.linspace(38, 322, 40)):
        o = Rc @ V(math.sin(a), -math.cos(a), 0)
        col.append([cb + o * (1.95 + 0.55 * t) * s + up_c * (2.05 * t) * s for t in np.linspace(0, 1, 22)])
    col = np.array(col)
    fine = np.array([np.array([np.interp(np.linspace(0, 39, 160), np.arange(40), col[:, j, k]) for k in range(3)]).T for j in range(22)])
    f.add(Sheet(fine, fp(0.7, 1.1)), k=0.12)
    f.add(Tube(col[:, -1], [fp(0.4, 0.58)] * len(col)), k=0.06)
    q = f.surface_point(nk - up_c * 0.5 * s, fwd_c, t_max=6)
    for z, w in ((0.45, 1.15), (0.0, 1.3)):  # wound cravat
        rg = surface_ring(f, nk + up_c * (z - 0.55) * s, up_c, fwd_c, 0.0, n=13, arc=(-0.75, 0.75), t_max=3.2)
        f.add(Tube(rg, [fp(0.36, 0.5)] * len(rg)), k=0.08)
    f.add(Ellipsoid(q + fwd_c * 0.25, V(0.62, 0.52, 0.55), Rc), k=0.06)
    for o, l_ in ((-0.55, 2.2), (0.5, 2.6), (0.0, 1.9)):  # its ends, falling in folds
        a = f.surface_point(Pc((o * 0.5, 0, 2.1)), fwd_c, t_max=6)
        b = f.surface_point(Pc((o, 0, 2.6 - l_)), fwd_c, t_max=6)
        f.add(Tube([q + fwd_c * 0.2, a + fwd_c * 0.25, b + fwd_c * 0.15], [0.42, 0.52, fp(0.6, 0.65)]), k=0.12)

    def on_chest(x, z, out=0.0):
        d_ = _n(Rc @ V(x * 0.22, -1.0, 0))
        a = f.surface_point(Pc((x, 0.2, z)), d_, t_max=6)
        return None if a is None else a + d_ * out

    zz = np.linspace(2.75, -1.9, 44)
    for sx in (-1, 1):  # lapels: a folded-back facing, widest at the chest, notched under the collar
        out = np.interp(zz, [-1.9, 1.2, 1.55, 1.75, 2.75], [0.62, 2.55, 2.1, 2.5, 1.75])
        inn = np.interp(zz, [-1.9, 2.75], [0.4, 0.95])
        S = []
        for z, a, b in zip(zz, inn, out):
            row = [on_chest(sx * x, z, 0.16) for x in np.linspace(a, b, 15)]
            if all(q_ is not None for q_ in row):
                S.append(row)
        S = np.array(S)
        f.add(Sheet(S, fp(0.62, 1.05)), k=0.03)
        f.add(Tube(S[::3, -1], [fp(0.33, 0.52)] * len(S[::3, -1])), k=0.06)
    seam = [on_chest(0.0, z, 0.0) for z in np.linspace(-1.7, -3.6, 7)]
    if not fdm:
        for a, b in zip(seam[:-1], seam[1:]):
            f.sub(Cone(a, b, 0.12), k=0.05)
    for z in fp((-0.2, -1.4, -2.55, -3.6), (-0.3, -1.9, -3.4)):  # two rows of buttons, closer at the waist
        for sx in (-1, 1):
            a = on_chest(sx * (1.25 + 0.36 * (z + 3.6)), z, 0.08)
            if a is not None:
                f.add(Sphere(a, fp(0.4, 0.54)), k=0.03)

    # ---- sash belt and buckle
    wc = Pp((0, 0, 1.55))
    ring = surface_ring(f, wc, up_p, fwd_p, 0.4, n=44, out=0.1, t_max=6.0)
    add_strap(f, ring, wc, 1.35 * s, config.fdm_min(0.45, 1.0), k=0.08)
    rr = [a - up_p * 0.62 for a in ring]
    f.add(Tube(rr + rr[:1], [fp(0.3, 0.45)] * (len(rr) + 1)), k=0.06)
    fr = ring[0]
    Mb = np.stack([np.cross(fwd_p, up_p), fwd_p, up_p], 1)
    f.add(Ellipsoid(fr + fwd_p * 0.2, V(1.05, 0.5, 0.95), Mb), k=0.05)
    f.add(Torus(fr + fwd_p * 0.42, fwd_p, 0.72, fp(0.2, 0.28)), k=0.04)

    # ---- cuffs with lace, sleeve folds
    for sx in (-1, 1):
        el, wr, hd_ = J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        ax = _n(wr - el)
        a, b = wr - ax * 2.2 * s, wr - ax * 0.35 * s
        f.add(Cone(a, b, 1.0 * s, 1.12 * s), k=0.08)
        f.add(Torus(a + ax * -0.4, ax, 1.12 * s, fp(0.3, 0.42)), k=0.06)
        f.add(Torus(b + ax * 0.55, ax, 1.2 * s, fp(0.26, 0.4)), k=0.06)
        M = _basis(ax, UP)
        for i in range(fp(9, 6)):  # lace: a scalloped frill
            t = 2 * math.pi * i / fp(9, 6)
            o = M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)
            f.add(Ellipsoid(wr + ax * 0.55 * s + o * 0.82 * s, V(0.4, 0.34, 0.62) * fp(1, 1.25), _basis(_n(ax + o * 0.45), o)), k=0.1)
        side = _n(np.cross(ax, UP)) * sx
        for t in (0.35, 0.75):
            q_ = f.surface_point(a + (b - a) * t, side, t_max=3)
            f.add(Sphere(q_, fp(0.32, 0.5)), k=0.03)
        f.add(Cone(wr, hd_, 0.55 * s, 0.6 * s), k=0.12)
        sleeve_folds(f, el, J[("sh", sx)], 1.0 * s, n=fp(3, 1), s=s, side=wr - el)

    # ---- cape, then epaulettes over it
    S = cape(f, J, H)
    for sx in (-1, 1):
        sh = J[("sh", sx)] + up_c * (1.15 + (0.35 if sx > 0 else 0.0)) * s + Rc @ V(sx * 0.35, 0, 0)
        M = Rc @ rot_matrix(0, sx * 22, 0)
        c = sh
        f.add(Ellipsoid(c, V(1.7, 1.5, 0.55) * s, M), k=0.06)
        f.add(Box(c - M[:, 0] * sx * 1.5 * s + M[:, 2] * 0.12, V(1.3, 0.62, 0.36) * s, 0.2, M), k=0.08)  # shoulder strap
        n = fp(13, 8)
        for i in range(n):
            a = math.radians(-105 + 210 * i / (n - 1))
            o = M @ V(sx * math.cos(a) * 1.55, math.sin(a) * 1.38, 0) * s
            q0 = c + o
            f.add(Tube([q0, q0 + _n(o) * 0.22 - up_c * 0.75, q0 + _n(o) * 0.2 - up_c * 1.55], [fp(0.3, 0.5)] * 3), k=0.05)
        rim = [c + M @ V(math.cos(a) * 1.62, math.sin(a) * 1.44, 0.05) * s for a in np.linspace(0, 2 * math.pi, 25)]
        f.add(Tube(rim, [fp(0.3, 0.42)] * 25), k=0.05)
    for o, r_ in ((V(2.75, 0, 2.05), 0.8),):  # brooch that pins the cape
        q = f.surface_point(Pc(o), fwd_c, t_max=6)
        f.add(Ellipsoid(q + fwd_c * 0.1, V(r_, 0.5, r_), Rc), k=0.05)
        f.add(Torus(q + fwd_c * 0.4, fwd_c, r_ * 0.72, fp(0.2, 0.28)), k=0.04)
        f.add(Sphere(q + fwd_c * 0.5, fp(0.34, 0.5)), k=0.04)

    # ---- hair, circlet
    hair(f, J, P)
    circlet(f, J, P)

    # ---- right hand and the star; left hand and the grimoire
    hr = J[("hand", -1)]
    fw = _n(_n(hr - J[("wrist", -1)]) * V(1, 1, 0.3))
    pr = _n(UP - fw * (UP @ fw))
    f.apply_ops(hand_ops(hr, fw, pr, s=1.08 * s, curl=0.55, spread=0.3))
    c = hr + pr * 2.0 + fw * 0.35
    star(f, c, V(0.42, -0.35, 1.0), seed)
    hl = J[("hand", 1)]
    fl = _n(_n(hl - J[("wrist", 1)]) * V(1, 1, 0.3))
    pl = _n(V(-0.08, 0.42, 1.0))
    f.apply_ops(hand_ops(hl, fl, pl - fl * (pl @ fl), s=1.08 * s, curl=0.25, spread=0.25))
    head_ = _n(V(0.12, -1.0, 0.0) - pl * (V(0.12, -1.0, 0.0) @ pl))
    f.apply_ops(grimoire_ops(hl + pl * 0.95 + fl * 0.35, np.stack([np.cross(head_, pl), head_, pl], 1)))

    # ---- floor and what lies on it
    f.add(floor(H, R_top - 0.05), k=0.0)
    f.apply_ops(tome_ops(V(-3.0, -5.1, H + 0.2 + 0.68), 12, V(2.55, 3.1, 0.72)))
    f.apply_ops(tome_ops(V(-3.05, -5.0, H + STEP - 0.6), -9, V(2.2, 2.75, 0.68)))
    tutor_hat(f, V(5.7, -6.1), H + 0.2)
    c0, ax = V(-6.9, 4.0, H + 1.0), _n(V(0.45, 1.0, 0))
    f.add(Cone(c0 - ax * 2.1, c0 + ax * 2.1, 0.78), k=0.05)
    f.add(Torus(c0, ax, 0.8, fp(0.24, 0.4)), k=0.05)
    for sg in (-1, 1):
        f.add(Torus(c0 + ax * sg * 2.45, ax, fp(0.62, 0.5), fp(0.26, 0.45)), k=0.06)
    side = np.cross(UP, ax)
    f.add(Ellipsoid(c0 + side * 0.95 - UP * 0.35, V(0.62, 0.62, 0.5)), k=0.06)  # wax seal

    # ---- clip and join
    X, Y, Zg = f.grid()
    r_ = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, r_ - (R_top - 0.05) - 0.8 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids filled"] = f.fill_voids()
    parts = sorted(f.to_manifold().decompose(), key=lambda q_: -q_.volume())
    INFO["dropped"] = [(round(q_.volume(), 3), [round(x, 1) for x in q_.bounding_box()]) for q_ in parts[1:]]
    print(INFO)
    return bevel_base(D) + parts[0]


def measure_height(m):
    """Crown of the skull above the base top (hair and circlet rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/noble_prodigy.py",
#  "items": [
#   {"id": "detail:noble_prodigy", "name": "Noble Prodigy", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/noble_prodigy.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["urban"],
#     "features": ["conjured star", "magic circle", "marble floor", "raised eyebrow", "rune ring", "tied-back hair"],
#     "gear": ["circlet", "cravat", "epaulettes", "frock coat", "grimoire", "half-cape", "pointed hat", "riding boots", "sash belt", "scroll", "tomes"],
#     "pose": ["one boot on a stack of tomes, conjuring a star on the open palm"],
#     "race": ["human"],
#     "role": ["noble"]}}
#  ]}
# ///
