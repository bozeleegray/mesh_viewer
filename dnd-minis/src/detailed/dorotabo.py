"""Dorotabo, Medium, 25 mm base: the muddy-field man of Japanese folklore (Toriyama Sekien), the ghost of an old
farmer whose carefully tended rice fields were sold off by his idle son; at night a one-eyed, three-fingered figure of
dripping mud rises from the paddy, wailing "Give me back my field!" It rises waist-deep from the mud of a flooded
paddy, its body sagging and dripping, its single eye glaring, its three-fingered hands reaching out, rice stalks
and a broken scarecrow around it.

Built directly as one signed-distance field in the 25 mm frame: a flooded paddy (a mud slab with a rounded, sloping
edge, smooth wet sheen, soft ripples and mud bubbles) with a low rounded earth dyke curving round the back; the
dorotabo: a sagging torso of glossy, streaked mud rising from a spreading mound, rolls of mud slumping round it in
drooping folds with teardrop drips thinning out of them, long arms reaching forward with three long fingers each and
mud sagging off the elbows and hands, a head with one large bulging eye under a heavy brow and a sagging, wailing
mouth; rice hills of arching leaf blades and stalks with drooping heads of grain; a leaning scarecrow on the dyke in a
two-tier straw mino cape with a ragged hem, a cloth head with a painted face and a conical kasa with a rolled rim.

Base (earth): a flooded rice paddy.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Dorotabo", "diam": 25.0, "size": "M", "height": 15.0, "color": (90, 75, 55)}
TAGS = {"category": "monster", "race": "dorotabo", "creature_type": "undead", "role": "mud ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["made of mud", "one eye", "three fingers", "rice paddy", "rice plants", "earth dyke",
                     "scarecrow", "straw mino cape", "kasa hat", "mud drips"],
        "pose": "rising waist-deep from the mud, arms reaching"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _tr(r):
    """Radius of a thin strand: 0.34 mm (FDM adds its 0.2 mm growth on top)."""
    return max(r, 0.34)


def _flow(nz_lo, nz_st, a_lo, a_st):
    """Wet-mud surface: broad sagging swells plus vertically stretched run streaks (smooth, so it reads glossy)."""
    return lambda X, Y, Z: a_lo * nz_lo(X * 0.7, Y * 0.7, Z * 0.7) + a_st * nz_st(X * 3.2, Y * 3.2, Z * 0.55)


def _slab(c, z_bot, z_top, r_top, r_bot, k):
    """Rotationally symmetric mud slab: flat top, sloping side, rounded shoulder (smooth max, k)."""
    s = (r_bot - r_top) / (z_top - z_bot)
    cs = 1.0 / math.sqrt(1 + s * s)

    def fn(X, Y, Z):
        r = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2)
        a = (r - (r_bot - s * (Z - z_bot))) * cs
        b = Z - z_top
        h = np.clip(0.5 + 0.5 * (a - b) / k, 0, 1)
        return a * h + b * (1 - h) + k * h * (1 - h)
    return Func(fn, (c[0] - r_bot - 0.2, c[1] - r_bot - 0.2, z_bot - 0.3), (c[0] + r_bot + 0.2, c[1] + r_bot + 0.2, z_top + 0.4))


def _frustum(o, u, ex, ey, h0, h1, r0, r1, yscale=1.0, ridge=0.0, n_ridge=0, hem=None):
    """Solid frustum along axis u from o (heights h0..h1, radii r0..r1), optional straw ridges and ragged hem."""
    s = (r0 - r1) / (h1 - h0)
    cs = 1.0 / math.sqrt(1 + s * s)
    R = max(r0, r1) + 0.4

    def fn(X, Y, Z):
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        h = dx * u[0] + dy * u[1] + dz * u[2]
        lx = dx * ex[0] + dy * ex[1] + dz * ex[2]
        ly = (dx * ey[0] + dy * ey[1] + dz * ey[2]) * yscale
        rr = np.sqrt(lx * lx + ly * ly)
        th = np.arctan2(ly, lx)
        rad = r0 - s * (h - h0)
        if n_ridge:
            rad = rad - ridge * np.abs(np.sin(0.5 * n_ridge * th))
        a = (rr - rad) * cs / yscale
        lo = h0 + (hem(th) if hem else 0.0)
        b = lo - h  # the hem: blunt, rounded edge (smooth max) so the straw does not end in a knife edge
        kk = config.fdm_pick(0.35, 0.6)
        w = np.clip(0.5 + 0.5 * (a - b) / kk, 0, 1)
        return np.maximum(a * w + b * (1 - w) + kk * w * (1 - w), h - h1)
    pts = [o + u * hh + ex * sx * R + ey * sy * R for hh in (h0 - 0.6, h1) for sx in (-1, 1) for sy in (-1, 1)]
    return Func(fn, np.min(pts, 0) - 0.2, np.max(pts, 0) + 0.2)


def _kasa(o, u, ex, ey, Rk, hgt, t):
    """Conical straw hat: a shell of thickness t, brim radius Rk, apex height hgt above o along u."""
    s = hgt / Rk
    cs = 1.0 / math.sqrt(1 + s * s)

    def fn(X, Y, Z):
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        h = dx * u[0] + dy * u[1] + dz * u[2]
        lx = dx * ex[0] + dy * ex[1] + dz * ex[2]
        ly = dx * ey[0] + dy * ey[1] + dz * ey[2]
        rr = np.sqrt(lx * lx + ly * ly)
        mid = hgt * (1 - rr / Rk) - 0.5 * t / cs
        shell = np.maximum(np.abs(h - mid) * cs - 0.5 * t, rr - Rk)
        hr = hgt * (Rk - (Rk - 0.35)) / Rk - 0.5 * t / cs  # rolled rim at the brim edge
        rim = np.sqrt((rr - (Rk - 0.35)) ** 2 + (h - hr) ** 2) - config.fdm_pick(0.55, 0.7)
        return np.minimum(shell, rim)
    pts = [o + u * hh + ex * sx * Rk + ey * sy * Rk for hh in (-t - 0.3, hgt + 0.3) for sx in (-1, 1) for sy in (-1, 1)]
    return Func(fn, np.min(pts, 0) - 0.2, np.max(pts, 0) + 0.2)


def _rice_clump(f, b, rng, n_stalk=3, n_leaf=4):
    """A rice hill: narrow, upright leaf blades bending over at the tips, and taller stalks whose ripe heads
    droop over with grain."""
    a0 = rng.uniform(0, 2 * math.pi)
    for j in range(n_leaf):  # leaf blades: two strands side by side, merging at the tip
        a = a0 + j * 2 * math.pi / n_leaf + rng.uniform(-0.3, 0.3)
        d = np.array([math.cos(a), math.sin(a), 0])
        sd = np.array([-d[1], d[0], 0])
        L = rng.uniform(0.85, 1.15)
        P = spline([b, b + d * 0.3 * L + [0, 0, 1.2 * L], b + d * 0.75 * L + [0, 0, 2.3 * L],
                    b + d * 1.3 * L + [0, 0, 3.0 * L], b + d * 1.75 * L + [0, 0, 3.1 * L]], 3)
        n = len(P)
        rs = [_tr(0.36 - 0.1 * i / (n - 1)) for i in range(n)]
        w = [0.18 * math.sin(math.pi * min(1.0, 0.2 + i / (n - 1))) for i in range(n)]
        f.add(Tube(P, rs), k=0.04)
        f.add(Tube([p + sd * wi for p, wi in zip(P, w)], rs), k=0.06)
    for j in range(n_stalk):  # stalks with drooping panicles
        a = a0 + (j + 0.5) * 2 * math.pi / n_stalk + rng.uniform(-0.4, 0.4)
        d = np.array([math.cos(a), math.sin(a), 0])
        sd = np.array([-d[1], d[0], 0])
        hgt = rng.uniform(3.8, 4.5)
        top = b + d * 0.5 + [0, 0, hgt]
        S = spline([b + d * 0.05, b + d * 0.15 + [0, 0, hgt * 0.5], top], 3)
        f.add(Tube(S, [_tr(0.36)] * len(S)), k=0.04)
        Q = spline([top, top + d * 0.55 + [0, 0, 0.3], top + d * 1.05 + [0, 0, -0.15], top + d * 1.3 + [0, 0, -1.0]], 3)
        f.add(Tube(Q, [_tr(0.3)] * len(Q)), k=0.03)
        for i, p in enumerate(Q[1:]):  # grains alternate along the drooping head
            side = 1 if i % 2 else -1
            f.add(Ellipsoid(p + sd * side * 0.25 + [0, 0, -0.08], (0.33, 0.33, 0.42)), k=0.04)


def build(seed=9191):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(config.fdm_pick(0.082, 0.09)))
    nz = Noise3(0.8, seed)
    nlo, nst = Noise3(1.0, seed + 1), Noise3(1.0, seed + 2)
    G = H + 0.2
    M = G + 0.6
    # ---- mud slab with a rounded, sloping edge; smooth wet sheen, ripples and bubbles
    f.add(Displace(_slab((0, 0), H - 0.6, M, R_top - 1.3, R_top - 0.45, 0.45),
                   lambda X, Y, Z: 0.08 * nlo(X * 0.5, Y * 0.5, Z) + 0.025 * nst(X * 2.5, Y * 2.5, Z), 0.12), k=0.05)
    # earth dyke: a low, rounded bank curving round the back, sloping down into the mud at both ends
    angs = np.radians(np.linspace(30, 150, 9))
    rad_d = 8.7
    DP = [np.array([rad_d * math.cos(a), rad_d * math.sin(a), M - 0.2]) for a in angs]
    DR = [0.5, 1.3, 1.7, 1.8, 1.9, 1.8, 1.7, 1.3, 0.5]
    dyke = Tube(DP, DR)
    lo, hi = dyke.bbox()
    f.add(Displace(Func(lambda X, Y, Z: dyke(X, Y, M - 0.2 + (Z - (M - 0.2)) * 1.3) / 1.3, lo, hi),
                   lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.5)
    c = np.array([0.0, 0.5])
    for r, w in ((4.0, 0.28), (5.3, 0.24), (6.6, 0.2)):
        f.add(Torus(np.array([c[0], c[1], M - 0.08]), (0, 0, 1), r, w), k=0.15)  # soft ripples
    for _ in range(9):  # mud bubbles: blisters and a few burst pits
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(3.4, 7.5)
        p = np.array([c[0] + r * math.cos(a), c[1] + r * math.sin(a), M - 0.15])
        if p[1] > 5.5:
            continue
        if rng.random() < 0.65:
            f.add(Sphere(p, rng.uniform(0.35, 0.5)), k=0.12)
        else:
            f.sub(Sphere(p + [0, 0, 0.2], 0.3), k=0.08)
    # rice hills
    for (x, y) in ((-7.0, -3.0), (-6.8, 2.3), (6.8, -2.5), (6.6, 1.9), (-3.4, -7.6), (3.6, -7.4)):
        _rice_clump(f, np.array([x, y, M - 0.25]), rng)
    # ---- the broken scarecrow on the dyke: leaning pole, straw mino cape, painted cloth face, kasa hat
    sa = math.radians(122)
    sc = np.array([rad_d * math.cos(sa), rad_d * math.sin(sa) - 0.3, M + 0.6])
    u = _n(np.array([0.13, -0.04, 1.0]))
    ex = _n(np.cross(np.array([0, -1.0, 0]), u))  # along the crossbar (x); ey toward its back
    ey = _n(np.cross(u, ex))
    if ey[1] < 0:
        ey = -ey
    P = lambda h, x=0.0, y=0.0: sc + u * h + ex * x + ey * y
    f.add(Tube([P(-0.8), P(11.5)], [0.42, 0.36]), k=0.04)  # pole
    f.add(Displace(Ellipsoid(P(-0.1), (1.0, 0.9, 0.5)), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.3)  # heaped earth at its foot
    f.add(Tube([P(6.6, -3.0, 0), P(6.6, 3.0, 0.1)], [0.36, 0.36]), k=0.04)  # crossbar (arms)
    for sx in (-1, 1):  # straw tufts at the arm ends
        for j in range(4):
            a = math.radians(-60 + 40 * j)
            q0 = P(6.6, sx * 2.7, 0)
            f.add(Cone(q0, q0 + ex * sx * (0.6 + 0.15 * j) + u * (-0.6 * math.cos(a) - 0.4) + ey * 0.5 * math.sin(a), 0.36, _tr(0.3)), k=0.05)
    hem = lambda th: 0.35 * np.sin(5 * th) + 0.12 * np.sin(8 * th + 1.3)
    f.add(_frustum(sc, u, ex, ey, 2.4, 5.6, 2.7, 1.5, yscale=1.35, ridge=0.12, n_ridge=26, hem=hem), k=0.1)  # lower mino tier
    f.add(_frustum(sc, u, ex, ey, 4.6, 7.0, config.fdm_pick(2.75, 3.0), 0.9, yscale=1.25, ridge=0.1, n_ridge=22,
                   hem=lambda th: 0.25 * np.sin(4 * th + 0.5) + 0.1 * np.sin(7 * th)), k=0.08)  # shoulder tier
    for j in range(11):  # loose straws hanging from the hem
        th = -math.pi + j * 2 * math.pi / 11 + rng.uniform(-0.15, 0.15)
        rr = 2.7 - 0.375 * (0.4 + hem(th))
        q0 = sc + u * (2.4 + hem(th) + 0.4) + (ex * math.cos(th) + ey * math.sin(th) / 1.35) * (rr - 0.25)
        f.add(Cone(q0, q0 - u * rng.uniform(0.45, 0.7) + (ex * math.cos(th) + ey * math.sin(th)) * 0.15, 0.36, _tr(0.3)), k=0.05)
    hc = P(8.75, 0, 0)
    f.add(Ellipsoid(hc, (1.15, 1.0, 1.2)), k=0.15)  # cloth head
    f.add(Tube([P(7.1, -0.9, 0), P(7.25, 0, -0.9), P(7.1, 0.9, 0)], [0.32] * 3), k=0.1)  # neck tie
    fy = -ey  # face toward the front (-y)
    for sx in (-1, 1):  # painted eyes (raised discs) and brows
        f.add(Ellipsoid(hc + fy * 0.9 + ex * sx * 0.45 + u * 0.05, (0.34, 0.26, 0.27), np.column_stack([ex, fy, u])), k=0.03)
        f.add(Tube([hc + fy * 0.82 + ex * sx * 0.18 + u * 0.5, hc + fy * 0.74 + ex * sx * 0.78 + u * 0.4], [0.15, 0.15]), k=0.02)
    f.add(Sphere(hc + fy * 1.02 - u * 0.3, 0.2), k=0.03)  # nose
    f.add(Tube([hc + fy * 0.84 + ex * -0.45 - u * 0.5, hc + fy * 0.95 - u * 0.66, hc + fy * 0.84 + ex * 0.45 - u * 0.5], [0.14] * 3), k=0.02)  # painted grin
    f.add(_kasa(P(10.55), u, ex, ey, 2.3, 1.5, config.fdm_pick(0.95, 1.2)), k=0.08)  # kasa hat
    f.add(Sphere(P(11.9), 0.32), k=0.05)
    # ---- the dorotabo rising from a spreading mud mound
    body_fx = _flow(nlo, nst, 0.22, 0.1)
    f.add(Displace(Ellipsoid(np.array([c[0], c[1], M]), (3.6, 3.2, 1.3)), body_fx, 0.3), k=0.7)  # mound
    sp = spline([np.array([c[0], c[1], M + 0.5]), np.array([c[0], c[1] - 0.3, M + 3.5]), np.array([c[0], c[1] - 0.8, M + 6.5])], 3)
    rad = [2.4, 2.2, 2.0, 1.9, 1.8, 1.7, 1.6]
    f.add(Displace(Tube(sp, rad), body_fx, 0.3), k=0.6)  # sagging torso

    def surf(z, ang, off=0.0):
        zs = np.array([p[2] for p in sp])
        t = np.clip(z, zs[0], zs[-1])
        cx, cy = np.interp(t, zs, [p[0] for p in sp]), np.interp(t, zs, [p[1] for p in sp])
        r = np.interp(t, zs, rad) + off
        a = math.radians(ang)
        return np.array([cx + r * math.sin(a), cy - r * math.cos(a), z])

    # sagging folds: drooping rolls of mud slumping round the body, lowest between their ends
    for (z0, a0, a1, sag) in ((M + 5.3, -75, 75, 0.7), (M + 3.9, -95, 60, 0.8), (M + 2.5, -60, 100, 0.7),
                              (M + 4.6, 110, 240, 0.6), (M + 2.9, 140, 270, 0.6)):
        pts = []
        for a in np.linspace(a0, a1, 9):
            tt = (a - a0) / (a1 - a0) * 2 - 1
            pts.append(surf(z0 - sag * (1 - tt * tt), a, -0.05))
        f.add(Tube(spline(pts, 2), [0.36] * len(spline(pts, 2))), k=0.4)
    # drips: teardrops that thin out of the folds and swell at the bottom, blended into the body
    for (a, z0, L) in ((-55, 5.0, 2.6), (-12, 3.6, 2.2), (25, 4.8, 3.0), (68, 2.3, 1.6), (150, 4.4, 2.6), (-150, 3.0, 1.8), (200, 4.2, 2.0)):
        p0 = surf(M + z0, a, -0.2)
        p1 = surf(M + z0 - L * 0.55, a, 0.05)
        p2 = surf(M + z0 - L, a, 0.15)
        f.add(Cone(p0, p1, 0.55, 0.36), k=0.35)
        f.add(Cone(p1, p2, 0.36, 0.5), k=0.25)
    # long arms reaching forward with three long fingers
    sh0 = sp[-1]
    arm_fx = _flow(nlo, nst, 0.12, 0.05)
    for sx in (-1, 1):
        sh = sh0 + np.array([sx * 1.8, 0, -0.4])
        el = sh + np.array([sx * 1.0, -2.0, -0.2])
        hd = el + np.array([-sx * 0.2, -2.2, 0.4])
        f.add(Displace(Tube([sh, el, hd], [0.9, 0.7, 0.6]), arm_fx, 0.18), k=0.35)
        f.add(Sphere(hd, 0.6), k=0.15)
        for k_ in range(3):
            a = math.radians(-25 + 25 * k_)
            d = _n(np.array([sx * math.sin(a) * 0.8 + 0.1 * sx, -1.0, -0.2]))
            F = spline([hd, hd + d * 0.9, hd + d * 1.5 + np.array([0, 0, -0.5])], 2)
            f.add(Tube(F, [0.34, 0.32, 0.3, 0.3, _tr(0.25)]), k=0.05)
        for (q, L) in ((el + np.array([0, 0, -0.55]), 0.9), (hd + np.array([0, 0.3, -0.5]), 0.7)):  # mud sagging off the arm
            f.add(Cone(q + [0, 0, 0.2], q - [0, 0, L * 0.5], 0.42, _tr(0.34)), k=0.3)
            f.add(Sphere(q - [0, 0, L], 0.42), k=0.2)
    # lumpy head with one large eye under a heavy brow and a sagging, wailing mouth
    hc = sh0 + np.array([0, -0.5, 2.0])
    f.add(Displace(Ellipsoid(hc, (1.6, 1.5, 1.7)), _flow(nlo, nst, 0.14, 0.05), 0.2), k=0.5)
    e = hc + np.array([0, -1.3, 0.35])
    f.add(Ellipsoid(e + np.array([0, 0.3, 1.0]), (0.95, 0.4, 0.28)), k=0.3)  # brow
    f.add(Sphere(e + np.array([0, 0.05, 0]), 0.84), k=0.05)  # single large bulging eye
    f.sub(Sphere(e + np.array([0, -0.82, 0.03]), 0.32), k=0.04)  # pupil
    mo = hc + np.array([0, -1.2, -0.85])
    f.sub(Ellipsoid(mo, (0.55, 0.5, 0.55)), k=0.06)  # sagging wailing mouth
    f.add(Cone(mo + np.array([-0.35, -0.3, -0.35]), mo + np.array([-0.4, -0.38, -1.2]), 0.3, 0.4), k=0.15)  # mud dripping from the mouth
    HEAD_TOP = float(max(hc[2] + 1.8, P(12.2)[2]) - H)
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the dorotabo's head or the scarecrow hat above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dorotabo.py",
#  "items": [
#   {"id": "detail:dorotabo", "name": "Dorotabo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/dorotabo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "water"],
#     "features": ["earth dyke", "kasa hat", "made of mud", "mud drips", "one eye", "rice paddy", "rice plants", "scarecrow", "straw mino cape", "three fingers"],
#     "origin": ["japanese"],
#     "pose": ["rising waist-deep from the mud, arms reaching"],
#     "race": ["dorotabo"],
#     "role": ["mud ghost"]}}
#  ]}
# ///
