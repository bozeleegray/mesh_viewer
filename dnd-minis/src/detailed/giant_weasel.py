"""Giant Weasel (new monster), Medium, 25 mm base: a long, sinuous weasel caught mid-bound across a
woodland floor, back arched, head raised and jaws open, beside a bird's nest it has knocked down.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Giant
Badger, Giant Lizard and Crocodile): a small flat wedge head with a pointed muzzle, a long neck, a
long tube of a body arched in the middle, narrow hips and a long, full tail. Head (realism pass):
beady eyes with a highlight bump, round ears set low and wide, a nose pad, whisker pads with
whiskers as fine raised strands along the muzzle (resin), the mouth open on small canines. Coat
(realism pass): short, sleek directional lock fur (`canine.fur_pass`) following the body, fluffier
on the tail and finer on its dark tip; the pale belly and throat bib meet the back at a colour-break
line, a shallow step rather than a raised band.

Legs (realism pass): very short, in a bound: the forelegs reaching forward to land, the left one
further ahead, and the hind legs stretched back pushing off with the heels raised; small clawed
feet.

Base (earth, a woodland floor, realism pass): a bird's nest knocked onto its side with a whole egg
and a broken shell spilled from it, fallen leaves, grass tufts, mushrooms, a twig and pebbles.

Engraved HP 9 (SRD 5.1 Giant Weasel).

Conventions: millimetres, Z up, the weasel faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur, limb_regions, spline_regions
from detailed.canine import FlatCone, _n, _smoothstep, capsule_weight, fur_pass
from detailed.parts import bezier_tube_ops

META = {"name": "Giant Weasel", "diam": 25.0, "size": "M", "height": 12.0, "color": (150, 118, 88)}
TAGS = {"category": "monster", "race": "giant weasel", "creature_type": "beast", "role": "hunter",
        "weapons": ["bite"], "gear": ["egg", "nest", "leaves"], "armor": "none",
        "features": ["sleek fur", "whiskers", "long tail", "pale belly"], "pose": "bounding, head raised"}
# realism pass: the body about 1.5 mm lower over shorter legs, stretched into a bound
CTRL = [(-1.4, -10.6, 6.0), (-1.0, -8.8, 6.3), (-0.5, -6.8, 5.0), (0.0, -4.6, 3.7), (0.4, -1.6, 5.0),
        (0.4, 1.4, 6.5), (0.2, 4.0, 5.3), (0.0, 5.8, 3.7), (1.4, 8.0, 2.8), (4.4, 9.4, 2.4), (7.4, 8.0, 2.4),
        (9.0, 5.0, 3.2)]
TOP = None


def catmull(ctrl, n=300):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def profile(u):
    # realism pass: a flatter, broader skull (wider than deep), the neck as thick as the head, a deep
    # chest tapering to the lean loin, and a tail that tapers from a thick root to a softly
    # pointed tip instead of swelling into a club at the end
    k = np.array([(0.0, 0.3, 0.28), (0.03, 0.62, 0.5), (0.05, 0.95, 0.68), (0.09, 1.5, 1.0), (0.14, 1.25, 1.05), (0.22, 1.45, 1.45),
                  (0.32, 1.75, 1.85), (0.42, 1.7, 1.7), (0.52, 1.55, 1.45), (0.6, 1.3, 1.2), (0.66, 0.9, 0.88),
                  (0.8, 0.86, 0.86), (0.92, 0.8, 0.8), (0.97, 0.55, 0.55), (1.0, 0.22, 0.22)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def build(seed=9):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.075, 0.085))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    N = len(pts) - 1
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.25, hh), Rm), 0.45))
    # legs (realism pass): short, in a bound. The forelegs reach forward to land, the left one
    # further ahead; the hind legs stretch back pushing off, heels raised.
    legs, legsegs = [], []
    for ui, front in ((0.24, True), (0.56, False)):
        i = int(ui * N)
        Rm = frame_at(tang[i])
        w, hh = profile(ui)
        for sx in (-1, 1):
            sh = pts[i] + Rm[:, 0] * sx * w * 0.55 - Rm[:, 2] * hh * 0.35
            dz = sh[2] - H
            if front:
                reach = 2.9 if sx == 1 else 2.1
                ft = np.array([sh[0] + sx * 0.45, sh[1] - reach, H + 0.5])
                j1 = np.array([sh[0] + sx * 0.25, sh[1] + 0.35, H + dz * 0.5])  # elbow, tucked back
                j2 = np.array([ft[0], ft[1] + 0.55, H + 0.95])  # wrist, reaching forward
                ops.append(("add", Ellipsoid(sh + Rm[:, 2] * 0.45 + np.array([sx * 0.15, 0.1, 0]), (0.72, 1.1, 1.35),
                                             rot_matrix(-18, 0, 0)), 0.55))  # shoulder blade and triceps
                rr = (0.8, 0.6, 0.42, 0.38)
            else:
                ft = np.array([sh[0] + sx * 0.4, sh[1] + (2.4 if sx == 1 else 1.9), H + 0.5])
                j1 = np.array([sh[0] + sx * 0.3, sh[1] - 0.5, H + dz * 0.5])  # stifle
                j2 = np.array([ft[0], ft[1] + 0.35, H + 1.35])  # hock, stretched back and raised
                ops.append(("add", Ellipsoid(sh + np.array([sx * 0.1, 0.2, 0.4]), (0.75, 1.3, 1.3),
                                             rot_matrix(30, 0, 0)), 0.6))  # thigh
                rr = (1.05, 0.64, 0.42, 0.38)
            ops.append(("add", Cone(sh, j1, rr[0], rr[1]), 0.6))
            if front:
                ops.append(("add", Sphere(j1 + np.array([0, 0.12, 0]), rr[1] * 0.8), 0.3))
            ops.append(("add", Cone(j1, j2, rr[1], rr[2]), 0.3))
            ops.append(("add", Cone(j2, ft + np.array([0, 0.1, 0.25]), rr[2], rr[3]), 0.25))
            ops.append(("add", Ellipsoid(ft + np.array([0, -0.35, -0.08]), (0.55, 0.8, 0.36)), 0.25))
            for tk in range(4):  # toe beads
                tx = (tk - 1.5) * 0.27
                ops.append(("add", Sphere(ft + np.array([tx, -0.95 + 0.08 * abs(tk - 1.5), -0.12]), 0.2), 0.12))
            legs.append((ft, sx))
            legsegs += [(sh, j1, rr[0]), (j1, j2, rr[1]), (j2, ft, rr[2])]
    f = field_from_ops(ops, h, pad=1.6)
    # ---- coat (realism pass): short, sleek lock fur following the body (canine.fur_pass), longer and
    # fluffier on the tail, and a finer, flatter texture on the tail tip (the dark tip, shown by a
    # change of texture)
    regions = spline_regions(pts, u, profile, [
        (0.0, 0.1, 0.18, 0.3, 0.015),   # face
        (0.1, 0.62, 0.3, 0.85, 0.045),  # neck and body: short, sleek
        (0.62, 0.92, 0.42, 1.1, 0.09),  # tail: fluffy
        (0.92, 1.0, 0.2, 0.35, 0.02),   # dark tip: fine
    ], seed, pieces=4, droop=0.3, pad=0.6)
    regions += limb_regions(legsegs, seed + 40, 0.22, 0.4, 0.02)
    body_fur = LockFur([], (0, 0.9, -0.4), 0.3, 0.85, 0.04, seed + 70)
    quiet = [(pts[0], pts[int(0.03 * N)], 0.6)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.5)
    # ---- pale belly and throat bib (realism pass): a colour-break line as a shallow step (the pale
    # underside sits 0.06 mm proud of the darker back), not a raised band
    idx = np.nonzero(np.abs(f.d) < 0.5)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    caps = []
    for i in range(int(0.04 * N), int(0.58 * N), 6):
        Rm = frame_at(tang[i])
        w, hh = profile(u[i])
        caps.append((pts[i] - Rm[:, 2] * hh * 0.85, pts[min(i + 6, N)] - frame_at(tang[min(i + 6, N)])[:, 2] * hh * 0.85, w * 0.62))
    bw = capsule_weight(P, caps)
    f.d[idx] = (f.d[idx] - config.fdm_pick(0.06, 0.0) * _smoothstep(0.45, 0.55, bw)).astype(np.float32)
    # ---- feet claws
    for ft, sx in legs:
        for k in range(4):
            a = math.radians(-30 + 20 * k)
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            b = ft + np.array([(k - 1.5) * 0.27, -1.05, -0.12]) + d * 0.1
            f.add(Cone(b, b + d * 0.5 + np.array([0, 0, -0.22]), rh(0.18), rf(0.08)), k=0.03)
    # ---- head (realism pass): a pointed muzzle with the mouth open on small teeth, beady eyes with a
    # highlight bump, round ears set low, a nose pad, and whiskers (resin)
    ih = int(0.06 * N)
    Rh = frame_at(tang[ih])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    w, hh = profile(u[ih])
    for sx in (-1, 1):
        e = pts[ih] + hx * sx * (w - 0.22) + hz * 0.32
        f.add(Sphere(e, 0.32), k=0.05)
        f.add(Sphere(e + hx * sx * 0.18 - hy * 0.12 + hz * 0.14, 0.14), k=0.02)  # highlight bump
        ea = pts[int(0.11 * N)] + hx * sx * 1.4 + hz * 0.6
        f.add(Ellipsoid(ea, (0.32, 0.55, 0.55), Rh), k=0.15)
        f.sub(Sphere(ea - hy * 0.27 + hx * sx * 0.1, 0.22), k=0.04)
        wp = pts[int(0.02 * N)] + hx * sx * 0.36 - hz * 0.05
        f.add(Sphere(wp, 0.24), k=0.12)  # whisker pad
    if not config.FDM:  # whiskers: fine raised strands laid along the muzzle sides, fanning back
        i0, i1 = int(0.015 * N), int(0.075 * N)
        R0, R1 = frame_at(tang[i0]), frame_at(tang[i1])
        w0, w1 = profile(u[i0])[0], profile(u[i1])[0]
        for sx in (-1, 1):
            for zz0, zz1 in ((0.05, 0.35), (-0.05, 0.0), (-0.15, -0.4)):
                a0 = pts[i0] + R0[:, 0] * sx * (w0 - 0.12) + R0[:, 2] * zz0
                a1 = pts[i1] + R1[:, 0] * sx * (w1 - 0.12) + R1[:, 2] * zz1
                f.add(Cone(a0, a1, rf(0.15), rf(0.15)), k=0.02)
    f.add(Sphere(pts[0] - hy * 0.12 + hz * 0.08, 0.3), k=0.08)  # nose pad
    up = pts[int(0.03 * N)] - hz * 0.32
    f.sub(Ellipsoid(up + hy * 0.15, (0.32, 0.9, 0.18), Rh), k=0.05)  # palate
    hinge = pts[int(0.07 * N)] - hz * 0.45
    ja = math.radians(30.0)
    dj = _n(-hy * math.cos(ja) - hz * math.sin(ja))
    nj = np.cross(hx, -dj)
    jt = hinge + dj * 1.5
    f.add(Cone(hinge, jt, 0.5, rh(0.45)), k=0.2)
    for sx in (-1, 1):
        q = up + hx * sx * 0.25 - hy * 0.55
        f.add(Cone(q, q - hz * 0.45, rf(0.15), rf(0.1)), k=0.02)  # upper canine
        ql = jt + hx * sx * 0.2 + nj * 0.2 - dj * 0.15
        f.add(Cone(ql, ql + nj * 0.4, rf(0.15), rf(0.1)), k=0.02)  # lower canine
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(pts[int(0.4 * len(pts))], (0, 0, 1), t_max=4.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- woodland floor (realism pass): a bird's nest knocked onto its side with a broken shell and a
    # whole egg spilled from it, fallen leaves, grass tufts, a mushroom, a twig and pebbles
    T = H + 0.1
    gops = []
    nc = np.array([-6.6, -6.4, T + 1.2])  # nest on its side, mouth towards the weasel
    Rn = rot_matrix(70, 0, -35)
    nax = Rn[:, 2]
    rng = np.random.default_rng(seed)
    gops.append(("add", Ellipsoid(nc, (1.9, 1.9, 1.2), Rn), 0.0))
    if not config.FDM:  # the cup, 0.6 mm walls (FDM keeps a solid nest, its walls would be too thin)
        gops.append(("sub", Ellipsoid(nc + nax * 0.6, (1.35, 1.35, 1.0), Rn), 0.1))
    for k in range(16):  # woven twigs round the rim and over the outside
        a = 2 * math.pi * k / 16 + rng.uniform(-0.2, 0.2)
        r = 1.95
        c = nc + Rn @ np.array([r * math.cos(a), r * math.sin(a), rng.uniform(-0.6, 0.6)])
        t = Rn @ np.array([-math.sin(a), math.cos(a), rng.uniform(-0.4, 0.4)])
        gops.append(("add", Cone(c - t * 0.9, c + t * 0.9, rh(0.3), rh(0.26)), 0.05))
    for k in range(3):  # stray twigs fallen out
        c = nc + np.array([rng.uniform(-2.5, 2.5), rng.uniform(1.5, 2.8), -1.0])
        a = rng.uniform(0, math.pi)
        t = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("add", Cone(c - t * 0.9, c + t * 0.9, rh(0.28), rh(0.24)), 0.05))
    gops.append(("add", Ellipsoid((-4.0, -9.2, T + 0.9), (0.95, 1.25, 0.95), rot_matrix(80, 0, 20)), 0.0))  # whole egg
    shc = np.array([-8.6, -3.4, T + 0.6])  # broken shell halves
    for k, d in enumerate(((0, 0, 0), (1.5, 1.2, 0))):
        c = shc + np.array(d)
        gops.append(("add", Ellipsoid(c, (0.95, 0.95, 0.75)), 0.0))
        if not config.FDM:
            gops.append(("sub", Ellipsoid(c + np.array([0, 0, 0.55]), (0.4, 0.4, 0.6)), 0.05))  # hollow, 0.55 mm walls
    for k in range(7):  # fallen leaves
        c = np.array([rng.uniform(-9, 9), rng.uniform(-9, 9), T + 0.15])
        if np.hypot(c[0], c[1]) > 10.0 or np.hypot(c[0], c[1]) < 4.0:
            continue
        a = rng.uniform(0, 180)
        gops.append(("add", Ellipsoid(c, (0.9, 1.7, config.fdm_pick(0.3, 0.5)), rot_matrix(0, 0, a)), 0.1))
    for gx, gy in ((7.4, -6.2), (-9.4, 3.6), (4.0, 9.6), (9.6, 2.0)):  # grass tufts
        g0 = np.array([gx, gy, H + 0.05])
        for k in range(7):
            a = 2 * math.pi * k / 7 + rng.uniform(-0.3, 0.3)
            lean = np.array([math.cos(a) * 0.22, math.sin(a) * 0.22, 1.0])
            L = rng.uniform(2.0, 3.0)
            mid = g0 + lean * L * 0.55
            tip = g0 + _n(lean + np.array([math.cos(a) * 0.35, math.sin(a) * 0.35, 0])) * L
            side = np.array([-math.sin(a), math.cos(a), 0.0])  # blade faces outward, flat across the tangent
            t_bl = config.fdm_pick(0.72, 1.1)
            gops.append(("add", FlatCone(g0, mid, config.fdm_pick(0.5, 0.62), config.fdm_pick(0.4, 0.56), t_bl, side, rr=0.08), 0.05))
            gops.append(("add", FlatCone(mid, tip, config.fdm_pick(0.4, 0.56), config.fdm_pick(0.34, 0.54), t_bl, side, rr=0.08), 0.03))
    mc = np.array([8.4, 5.8, H])  # mushroom: a stem, a domed cap with a lip, and a small one beside it
    gops.append(("add", Cone(mc, mc + np.array([0, 0, 1.9]), rh(0.5), rh(0.42)), 0.1))
    gops.append(("add", Ellipsoid(mc + np.array([0, 0, 2.1]), (1.25, 1.25, 0.65)), 0.15))
    if not config.FDM:  # gill hollow under the cap (FDM: solid cap)
        gops.append(("sub", Ellipsoid(mc + np.array([0, 0, 1.55]), (0.95, 0.95, 0.35)), 0.1))
    gops.append(("add", Cone(mc + np.array([0, 0, 0.5]), mc + np.array([0, 0, 2.0]), rh(0.5), rh(0.45)), 0.1))  # stem through the gill cut
    m2 = mc + np.array([-1.3, 0.9, 0])
    gops.append(("add", Cone(m2, m2 + np.array([0, 0, 0.9]), rh(0.45), rh(0.45)), 0.1))
    gops.append(("add", Ellipsoid(m2 + np.array([0, 0, 1.05]), (0.7, 0.7, 0.42)), 0.12))
    gops.append(("add", Cone((6.0, -8.0, T + 0.35), (9.0, -4.0, T + 0.35), rh(0.4), rh(0.3)), 0.1))  # twig
    for (x, y, r) in [(-9.0, -0.5, 0.7), (3.0, -10.0, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.broadcast_to(np.hypot(Xg, Yg), gf.d.shape) - (R_top - 0.2)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the arched back above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_weasel.py",
#  "items": [
#   {"id": "detail:giant_weasel", "name": "Giant Weasel", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/giant_weasel.jpg", "hp": 9, "armor_class": 13, "challenge": 0.125, "stat_block": "Giant Weasel (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["long tail", "pale belly", "sleek fur", "whiskers"],
#     "gear": ["egg", "leaves", "nest"],
#     "pose": ["bounding, head raised"],
#     "race": ["giant weasel"],
#     "role": ["hunter"],
#     "weapons": ["bite"]}}
#  ]}
# ///
