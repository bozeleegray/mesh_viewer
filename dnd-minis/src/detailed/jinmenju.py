"""Jinmenju, Medium, 25 mm base: the human-faced tree of Japanese folklore (Toriyama Sekien, after Chinese tales), a
tree that grows in deep mountain valleys and bears flowers shaped like human heads, which say nothing but laugh
constantly, and if they laugh too much they fall from the branch. A gnarled old tree spreads its branches over a
valley stream on the left edge of the base, hung with laughing human-headed fruits on stalks round its front and
sides, one fallen fruit lying at the water's edge.

Built directly as one signed-distance field in the 25 mm frame: a gnarled, twisting trunk with roots and bark
ridges; six spreading boughs, each with leaf sprays (fans of flat, pointed ovate leaves on short twigs) and
five-petalled blossoms. Ten head-fruits of different sizes (1.1-1.6) hang on stalks under the boughs, each with a
calyx of five sepals over its crown where the stalk joins, ears, cheeks, a nose, crow's-feet and nasolabial laugh
lines, and one of four expressions: giggling (crescent eyes, small open smile), guffawing (head thrown back,
raised brows, wide-open mouth with teeth and tongue), smirking (one eye half-lidded, lopsided grin, dimple) or
chortling (squeezed eyes, broad toothy grin); some with a hair cap, a tuft or a forelock. The stream is a channel
cut into the base with sloped banks, smooth water, ripple lines and a stepping stone; bank stones line it.

Base (rocky): a mountain valley.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere
from detailed.undead import Tube, spline

META = {"name": "Jinmenju", "diam": 25.0, "size": "M", "height": 19.0, "color": (110, 90, 60)}
TAGS = {"category": "monster", "race": "jinmenju", "creature_type": "plant", "role": "laughing tree",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["human-faced fruit", "gnarled tree", "laughing", "leaf sprays", "flowers", "calyx",
                     "laugh lines", "valley stream", "fallen fruit"],
        "pose": "spreading its boughs hung with laughing faces over a valley stream"}
HEAD_TOP = None
TRUNK_AXIS = np.array([0.5, 2.7])


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rot(v, axis, deg):
    """Rotate v about the unit axis by deg (Rodrigues)."""
    a = math.radians(deg)
    axis = _n(axis)
    return v * math.cos(a) + np.cross(axis, v) * math.sin(a) + axis * (axis @ v) * (1 - math.cos(a))


def _leaf(f, base, a, nrm, ln, w):
    """A flat pointed ovate leaf from base along a (half-length ln, half-width w), face normal nrm."""
    rf = config.r_feature
    t = 0.37
    nn = _n(nrm - a * (nrm @ a))
    sd = np.cross(nn, a)
    c = base + a * ln
    tmin = rf(0.3) * 0.9  # tip half-width, so the point stays printable

    def blade(X, Y, Z):  # pointed ovate outline in the leaf plane, even thickness 2 t, rounded rim
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        u = dx * sd[0] + dy * sd[1] + dz * sd[2]
        v = (dx * a[0] + dy * a[1] + dz * a[2]) / ln
        wv = np.clip(1 - v * v, 0.0, 1.0)
        half = np.maximum(w * np.sqrt(wv) * (1.0 - 0.3 * v), tmin)  # broadest below the middle, drawn out to a blunt tip
        d2 = np.maximum(np.abs(u) - half, (np.abs(v) - 1.0) * ln * 0.5)
        dn = np.abs(dx * nn[0] + dy * nn[1] + dz * nn[2]) - (t - 0.12)
        return np.sqrt(np.maximum(d2 + 0.12, 0) ** 2 + np.maximum(dn, 0) ** 2) + np.minimum(np.maximum(d2 + 0.12, dn), 0) - 0.12
    e = ln + 0.3
    f.add(Func(blade, c - e, c + e), k=0.05)
    f.add(Cone(base - a * 0.2, c - a * ln * 0.75, rf(0.3), rf(0.3)), k=0.05)  # leaf stalk
    if not config.FDM:  # midrib
        f.sub(Cone(c - a * ln * 0.6 + nn * (t + 0.03), c + a * ln * 0.8 + nn * (t + 0.03), 0.08, 0.06), k=0.02)


def _flower(f, c, nrm, s=1.0):
    """A five-petalled blossom centred c facing nrm, with a domed centre."""
    nrm = _n(nrm)
    e1 = _n(np.cross(nrm, [0.3, 0.2, 0.9]) if abs(nrm[2]) < 0.95 else np.cross(nrm, [1.0, 0, 0]))
    e2 = np.cross(nrm, e1)
    for i in range(5):
        ang = 2 * math.pi * i / 5
        d = e1 * math.cos(ang) + e2 * math.sin(ang)
        R = np.stack([np.cross(nrm, d), d, nrm], 1)
        f.add(Ellipsoid(c + d * 0.48 * s + nrm * 0.12 * s, (0.36 * s, 0.42 * s, 0.32), R), k=0.06)
    f.add(Sphere(c + nrm * 0.25 * s, 0.34 * s), k=0.08)
    if not config.FDM:
        for i in range(5):  # stamen beads
            ang = 2 * math.pi * (i + 0.5) / 5
            d = e1 * math.cos(ang) + e2 * math.sin(ang)
            f.sub(Sphere(c + nrm * 0.58 * s + d * 0.2 * s, 0.09), k=0.02)


def _spray(f, p, out, rng, flower):
    """A leaf spray on a short twig from bough point p heading out: a fan of six or seven leaves, and a blossom."""
    rf = config.r_feature
    out = _n(np.array([out[0], out[1], 0.0]))
    q = p + out * 0.9 + np.array([0, 0, 0.9])
    f.add(Tube([p, p + out * 0.5 + np.array([0, 0, 0.6]), q], [rf(0.38), rf(0.32), rf(0.3)]), k=0.12)
    n = int(rng.integers(5, 6)) + 1 * (rng.uniform() < 0.3)
    for i in range(n):
        yaw = -150 + 300 * i / (n - 1) + rng.uniform(-10, 10)
        a = _rot(out, [0, 0, 1], yaw)
        a = _n(a + np.array([0, 0, rng.uniform(-0.3, 0.5)]))
        side = np.cross(a, [0, 0, 1.0])
        nrm = _rot(_rot(np.array([0, 0, 1.0]), side, rng.uniform(-15, 15)), a, rng.uniform(-30, 30))
        _leaf(f, q, a, nrm, rng.uniform(1.35, 1.65), rng.uniform(0.8, 0.95))
    if flower:
        _flower(f, q + np.array([0, 0, 0.85]) + out * 0.3, _n(out * 0.6 + np.array([0, 0, 1.0])), 1.6)
    return q


def _face(f, c, fwd, s, expr, hair, roll=0.0, crown_up=None):
    """A laughing human head-fruit centred c facing fwd, scale s (head radius ~0.95 s).

    expr: giggle (crescent eyes, small open smile, round cheeks), guffaw (head thrown back, wide-open mouth with
    teeth and tongue, raised brows), smirk (one eye laughing, one half-lidded, lopsided grin and a dimple) or
    chortle (squeezed eyes, broad toothy grin). Every face carries crow's-feet laugh lines at the eye corners and
    nasolabial folds. Returns the crown point (where the stalk and calyx meet the head)."""
    rf = config.r_feature
    fwd = _n(fwd)
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    if expr == "guffaw":  # thrown back
        fwd = _n(_rot(fwd, side, 24))
    up = _n(np.cross(side, fwd))
    if roll:
        side, up = _rot(side, fwd, roll), _rot(up, fwd, roll)
    Rh = np.stack([side, fwd, up], 1)
    L = lambda u, w, v: c + side * u * s + fwd * w * s + up * v * s  # noqa: E731
    g = config.fdm_pick(0.07 * s + 0.025, 0.24)  # groove radius
    # head, jaw, cheeks, ears
    f.add(Ellipsoid(c, (0.88 * s, 0.9 * s, 1.0 * s), Rh), k=0.0)
    f.add(Sphere(L(0, 0.38, -0.5), 0.48 * s), k=0.3)  # jaw and chin
    ch = {"giggle": (0.34, -0.12), "guffaw": (0.32, -0.08), "smirk": (0.3, -0.18), "chortle": (0.34, -0.1)}[expr]
    for sx in (-1, 1):
        r_c, v_c = ch
        if expr == "smirk" and sx == 1:
            r_c, v_c = 0.34, -0.06  # the smirking side's cheek pushed up
        f.add(Sphere(L(sx * 0.42, 0.52, v_c), r_c * s), k=0.18)
        f.add(Ellipsoid(L(sx * 0.86, -0.05, 0.0), (max(0.15 * s, rf(0.3) * 0.6), max(0.2 * s, rf(0.3) * 0.7), 0.3 * s), Rh), k=0.08)  # ear
    f.add(Sphere(L(0, 0.88, 0.02), 0.17 * s), k=0.1)  # nose
    f.add(Cone(L(0, 0.84, 0.24), L(0, 0.9, 0.04), max(0.1 * s, rf(0.3) * 0.5), 0.14 * s), k=0.1)  # bridge
    for sx in (-1, 1):
        f.add(Sphere(L(sx * 0.13, 0.82, -0.04), 0.1 * s), k=0.06)  # nostril wings
    if expr == "guffaw":
        for sx in (-1, 1):  # raised brows
            f.add(Tube([L(sx * 0.14, 0.86, 0.44), L(sx * 0.33, 0.82, 0.5), L(sx * 0.5, 0.7, 0.44)], [0.09 * s] * 3), k=0.08)

    def sp(u, v, out=0.0):
        """Point on the surface of the head so far at side u, up v (units of s)."""
        w = math.sqrt(max(0.04, 1 - (u / 0.9) ** 2 - v ** 2))
        d = _n(side * u + fwd * w + up * v)
        q = f.surface_point(c, d, t_max=1.5 * s)
        q = c + d * 0.92 * s if q is None else q
        return q + d * out

    def groove(pts, r):
        f.sub(Tube([sp(u, v) for u, v in pts], [r] * len(pts)), k=config.fdm_pick(0.03, 0.12))

    # eyes
    for sx in (-1, 1):
        if expr == "smirk" and sx == -1:  # half-lidded, open eye
            e = sp(-0.33, 0.2)
            f.sub(Ellipsoid(e, (0.17 * s, 0.1 * s, 0.09 * s), Rh), k=0.03)
            f.add(Sphere(e - fwd * 0.05 * s, 0.09 * s), k=0.02)
            groove([(-0.5, 0.25), (-0.33, 0.31), (-0.16, 0.26)], g * 0.8)  # lid crease
        else:
            sq = 0.12 if expr in ("guffaw", "chortle") else 0.09
            groove([(sx * 0.17, 0.2), (sx * 0.33, 0.2 + sq), (sx * 0.5, 0.2)], g)  # closed, laughing crescent
        # crow's feet: three laugh lines fanning out of the outer eye corner
        for dv in ((0.12, 0.0, -0.12) if not config.FDM else (0.0,)):
            groove([(sx * config.fdm_pick(0.56, 0.64), 0.2 + dv * 0.3), (sx * 0.76, 0.2 + dv)], g * 0.7)
        # nasolabial fold from the nose wing round the cheek to the mouth corner
        mc = 0.42 if not (expr == "smirk" and sx == 1) else 0.46
        groove([(sx * 0.2, 0.0), (sx * 0.34, -0.16), (sx * mc, -0.36)], g * 0.75)
    if expr == "guffaw" and not config.FDM:  # brow creases
        for v in (0.6, 0.7):
            groove([(-0.3, v), (0, v + 0.03), (0.3, v)], g * 0.6)
    # mouths
    if expr == "giggle":
        f.sub(Ellipsoid(sp(0, -0.38), (0.26 * s, 0.22 * s, 0.11 * s), Rh), k=0.04)
        groove([(-0.34, -0.3), (0, -0.48), (0.34, -0.3)], g * 0.8)  # smile line
    elif expr == "guffaw":
        m = sp(0, -0.4)
        f.sub(Ellipsoid(m, (0.32 * s, 0.4 * s, 0.26 * s), Rh), k=0.05)
        f.add(Ellipsoid(m - fwd * 0.2 * s - up * 0.15 * s, (0.2 * s, 0.14 * s, 0.1 * s), Rh), k=0.04)  # tongue
        if not config.FDM:
            f.add(Ellipsoid(m - fwd * 0.12 * s + up * 0.2 * s, (0.24 * s, 0.13 * s, max(0.07 * s, 0.08)), Rh), k=0.03)  # teeth
    elif expr == "smirk":
        groove([(-0.3, -0.42), (-0.05, -0.44), (0.2, -0.38), (0.36, -0.26)], g * 1.1)
        f.sub(Sphere(sp(0.44, -0.3), g * 1.2), k=0.03)  # dimple
    else:  # chortle: broad toothy grin
        f.sub(Tube([sp(u, v) for u, v in ((-0.36, -0.28), (0, -0.44), (0.36, -0.28))], [0.11 * s] * 3), k=0.04)
        if not config.FDM:
            f.add(Tube([sp(u, v, -0.13 * s) for u, v in ((-0.3, -0.3), (0, -0.42), (0.3, -0.3))], [0.07 * s] * 3), k=0.02)  # teeth
    # hair
    cu = _n(up - fwd * 0.25) if crown_up is None else _n(crown_up)
    if hair == "cap":
        f.add(Ellipsoid(c - fwd * 0.12 * s + up * 0.1 * s, (0.92 * s, 0.86 * s, 0.96 * s), Rh), k=0.06)
        if not config.FDM:
            for u in (-0.6, -0.3, 0.0, 0.3, 0.6):
                groove([(u * 0.8, 0.78), (u, 0.55)], g * 0.6)
    elif hair == "tuft":
        b = sp(0.45, 0.62)
        f.add(Cone(b - up * 0.1 * s, b + side * 0.22 * s + up * 0.12 * s, 0.25 * s, rf(0.3)), k=0.1)
    elif hair == "forelock":
        f.add(Tube(spline([sp(0.05, 0.85, -0.05 * s), sp(0.18, 0.7, 0.05 * s), sp(0.1, 0.55, 0.02 * s)], 2), [max(0.14 * s, rf(0.3) * 0.7)] * 5), k=0.06)
    return c + cu * 0.95 * s, cu


def _calyx(f, crown, cu, s):
    """Calyx where the stalk meets the head: a domed cup and five pointed sepals lying over the crown."""
    rf = config.r_feature
    f.add(Sphere(crown + cu * 0.05 * s, 0.26 * s), k=0.05)
    e1 = _n(np.cross(cu, [0.31, 0.53, 0.2]))
    e2 = np.cross(cu, e1)
    for i in range(5):
        ang = 2 * math.pi * i / 5
        d = e1 * math.cos(ang) + e2 * math.sin(ang)
        tip = crown - cu * 0.28 * s + d * 0.6 * s
        f.add(Cone(crown + cu * 0.12 * s + d * 0.12 * s, tip, max(0.16 * s, rf(0.3)), rf(0.3) * 0.9), k=0.03)


def build(seed=8585):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(config.fdm_pick(0.088, 0.096)))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    xc = lambda Y: -5.0 + 0.8 * np.sin(0.45 * Y + 0.5)  # noqa: E731  stream bank line (water at x < xc)
    # ---- stones: on the right, and along the stream bank on the left
    stones = [(7.5, -4.5, 1.2), (4.0, -8.5, 0.9), (-3.0, -8.8, 0.8), (8.4, 2.5, 0.9)]
    for y in (-7.6, -2.2, 2.4, 6.6):
        stones.append((float(xc(y)) + 1.7, y, 0.75 + 0.15 * (int(y * 7) % 3)))
    for (x, y, s) in stones:
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (s * 1.3, s, s * 0.7)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.2)
    # ---- gnarled, twisting trunk with roots
    tb = np.array([0.5, 3.5, G - 0.4])
    T = spline([tb, tb + np.array([-0.8, -0.2, 4.0]), tb + np.array([0.6, -0.6, 8.0]), tb + np.array([0.0, -0.8, 11.0])], 4)
    f.add(Displace(Tube(T, np.linspace(1.9, 1.2, len(T)).tolist()), lambda X, Y, Z: 0.2 * nz(X * 2.5, Y * 2.5, Z * 0.8), 0.25), k=0.3)
    for a in (-150, -90, -30, 30, 90, 150):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = tb + np.array([0, 0, 1.4]) + d * 1.4
        f.add(Tube(spline([b, b + d * 1.6 + np.array([0, 0, -1.0]), b + d * 2.8 + np.array([0, 0, -1.6])], 2), [0.85, 0.7, 0.55, 0.5, 0.45]), k=0.3)
    # ---- spreading boughs, each with leaf sprays and blossoms along it
    top = T[-1]
    boughs = []
    tops = []
    for bi, (dx, dy, dz) in enumerate(((-7.6, -2.4, 0.8), (7.0, -3.0, 1.2), (-4.0, -7.2, 1.6), (3.8, -7.4, 2.0),
                                       (1.2, 3.6, 3.0), (-4.6, 3.0, 2.4))):
        e = top + np.array([dx, dy, dz])
        P = spline([T[-3], T[-3] + np.array([dx * 0.4, dy * 0.4, dz * 0.6 + 0.6]), e], 3)
        f.add(Tube(P, np.linspace(0.9, 0.45, len(P)).tolist()), k=0.3)
        boughs.append(P)
        hd = _n([dx, dy])
        for j, p in enumerate(P[2::2]):
            side = np.array([-hd[1], hd[0]]) * (1 if (j + bi) % 2 else -1)
            out = hd * 0.6 + side * 0.8 if j < len(P[2::2]) - 1 else hd
            q = _spray(f, p, out, rng, flower=(j + bi) % 2 == 0 or j == len(P[2::2]) - 1)
            tops.append(q[2] + 1.4)
    # ---- FDM: thicken the tree and canopy
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- head-fruits on stalks, spread round the front and sides, each with its calyx
    exprs = ["guffaw", "giggle", "smirk", "chortle"]
    hairs = ["cap", "tuft", "forelock", None]
    spec = [  # bough, point index, drop, scale, expression, hair, roll
        (0, 4, 2.3, 1.35, "guffaw", "cap", 0), (0, 8, 2.0, 1.15, "giggle", "tuft", 12),
        (1, 4, 2.6, 1.5, "chortle", "forelock", -8), (1, 8, 2.0, 1.2, "smirk", None, 0),
        (2, 4, 2.4, 1.6, "giggle", "cap", -10), (2, 8, 2.1, 1.1, "guffaw", "forelock", 0),
        (3, 2, 3.2, 1.45, "smirk", "tuft", 8), (3, 8, 2.4, 1.25, "chortle", None, 0),
        (4, 7, 2.2, 1.2, "guffaw", None, 0), (5, 7, 2.3, 1.3, "giggle", "cap", 10),
    ]
    stalk_r = rf(config.fdm_pick(0.3, 0.5))
    for (bi, idx, drop, s, expr, hair, roll) in spec:
        P = boughs[bi]
        p = P[min(idx, len(P) - 1)] - np.array([0, 0, 0.3])
        hd = p[:2] - TRUNK_AXIS
        hd = _n(hd)
        c = p + np.array([hd[0] * 0.5, hd[1] * 0.5, -(drop + 0.95 * s)])
        fwd = _n(np.array([hd[0], hd[1] - 0.9, 0.0]))
        crown, cu = _face(f, c, fwd, s, expr, hair, roll)
        mid = (p + crown) / 2 + np.array([hd[0] * 0.25, hd[1] * 0.25, 0])
        f.add(Tube(spline([p, mid, crown + cu * 0.3 * s], 2), [stalk_r * 1.2] + [stalk_r] * 4), k=0.1)  # stalk
        _calyx(f, crown, cu, s)
    # ---- the fallen fruit at the water's edge, still laughing
    fc = np.array([float(xc(-5.0)) + 1.0, -5.0, H + 0.75])
    crown, cu = _face(f, fc, np.array([0.55, -0.8, 0.55]), 1.3, "giggle", "tuft", 0, crown_up=np.array([-0.9, 0.3, -0.1]))
    _calyx(f, crown, cu, 1.3)
    f.add(Tube([crown + cu * 0.3, crown + cu * 0.9 + np.array([0, 0, 0.1])], [stalk_r, stalk_r]), k=0.08)  # snapped stalk stub
    HEAD_TOP = float(max(tops) - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts))
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    # ---- the valley stream along the left edge: a channel cut into the base with sloped banks, smooth water
    # with ripple lines and a stepping stone; a 1.5 mm lip of rock is left at the rim
    zb = H - 1.0

    def channel(X, Y, Z):
        rr = np.sqrt(X ** 2 + Y ** 2)
        return np.maximum(np.maximum((X - xc(Y) - 1.3 * (Z - zb)) * 0.6, zb - Z), rr - (R_top - config.fdm_pick(1.5, 2.2)))
    lo, hi = np.array([-R_top, -R_top, zb - 0.3]), np.array([-3.0, R_top, H + 1.0])
    cf = Field(lo, hi, config.vox(0.08))
    cf.add(Func(channel, lo, hi))
    base = base - cf.to_manifold()
    WT = H - 0.4
    wf = Field(lo, np.array([-3.0, R_top, H + 1.5]), config.vox(0.09))
    wf.add(Func(lambda X, Y, Z: np.maximum(channel(X, Y, Z) - 0.1, Z - WT), lo, np.array([-3.0, R_top, WT + 0.1])))
    for x0, y0, y1 in ((-6.4, -8.5, -3.0), (-8.4, -5.5, 4.5), (-6.6, 1.5, 8.5), (-9.8, -2.5, 1.5), (-7.4, -1.0, 2.0)):  # ripples
        pts = [np.array([x0 + 0.25 * math.sin(y * 0.9 + x0) + 0.8 * math.sin(0.45 * y + 0.5), y, WT - 0.08]) for y in np.linspace(y0, y1, 9)]
        wf.add(Tube(pts, [rf(config.fdm_pick(0.3, 0.5))] * 9), k=0.05)
    wf.add(Displace(Ellipsoid(np.array([-8.0, 0.0, WT]), (1.1, 0.9, 0.55)), lambda X, Y, Z: 0.08 * nz(X * 3, Y * 3, Z * 3), 0.1), k=0.15)  # stepping stone
    wf.d = np.maximum(wf.d, (zb - 0.2) - np.broadcast_to(wf.grid()[2], wf.d.shape)).astype(np.float32)
    return base + wf.to_manifold() + m


def measure_height(m):
    """Top of the canopy above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jinmenju.py",
#  "items": [
#   {"id": "detail:jinmenju", "name": "Jinmenju", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/jinmenju.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["mountain"],
#     "features": ["calyx", "fallen fruit", "flowers", "gnarled tree", "human-faced fruit", "laugh lines", "laughing", "leaf sprays", "valley stream"],
#     "origin": ["chinese", "japanese"],
#     "pose": ["spreading its boughs hung with laughing faces over a valley stream"],
#     "race": ["jinmenju"],
#     "role": ["laughing tree"]}}
#  ]}
# ///
