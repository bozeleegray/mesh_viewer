"""Chasme, Large, 50 mm base: a fly demon of the Abyss come down off a broken parapet onto a sentry its drone has
put to sleep.

It clings head down: hind feet hooked over the wall, front feet on the paving either side of the sleeper, the horned
proboscis poised over his chest and two small barbed arms reaching for him.

Head: bulging faceted eyes in a gaunt, half-human face with a heavy brow; a ridged, horn-like proboscis where the nose
should be; a slack, needle-toothed mouth under it; short antennae.
Body: a bristled, humped thorax, a bare ribbed breast and a bloated abdomen of lapped plates curling over the wall.
Wings: two, raised and swept back, with a thick leading vein, raised veins on both faces and a tattered trailing edge.
Limbs: four long `arthro` legs with spurs and hooked double claws; two short arms ending in hooks.

Base (flagstone): a breached wall of coursed blocks, fallen stones, the sentry on his back in mail and a tabard with
his spear beside him, and his lantern tipped over.

No SRD stat block, so the base is engraved with the name only. Size (Large), the proboscis, the wall climbing and the
drone are from the summary at https://www.aidedd.org/monster/chasme; the pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.arthro import jointed_ops
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Chasme", "diam": 50.0, "size": "L", "height": 25.0, "color": (138, 128, 104)}
TAGS = {"category": "monster", "race": "chasme", "creature_type": "fiend", "role": "flyer",
        "weapons": ["proboscis", "claws"], "gear": ["none"], "armor": "none",
        "features": ["wings", "horned proboscis", "faceted eyes", "bloated abdomen", "four legs", "hooked arms",
                     "sleeping sentry", "broken wall"],
        "pose": "climbing head down off a broken wall over a sleeping sentry"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _taper(r0, r1, n, p=1.4):
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** p


def _horn(f, pts, r0, r1, k=0.15, p=1.4, n=6):
    q = spline(pts, n)
    f.add(Tube(q, _taper(r0, _tip(r1), len(q), p)), k)
    return q


# ------------------------------------------------------------------ wings
def _wing(f, sx, root, tip, back, seed):
    """Membrane from root to tip, its chord toward `back`. (t, v): t along the leading edge, v across the chord."""
    ax = tip - root
    L = float(np.linalg.norm(ax))
    a = ax / L
    w = _n(back - a * float(back @ a))
    n = _n(np.cross(a, w))
    rng = np.random.default_rng(seed)
    nicks = [(0.3, 0.16, 0.03), (0.47, 0.22, 0.035), (0.66, 0.17, 0.03), (0.83, 0.2, 0.03)]

    def chord(t):
        c = 11.5 * np.sin(np.pi * np.clip(0.06 + 0.935 * t, 0, 1)) ** 0.6 * (1.0 - 0.28 * t)
        for t0, d, s in nicks:  # torn notches in the trailing edge
            c = c * (1 - d * np.exp(-((t - t0) / s) ** 2))
        return c * (1 + 0.025 * np.sin(31 * t + sx))

    def pt(t, v):
        c = float(chord(t))
        camber = 1.5 * math.sin(math.pi * min(v, 1.0)) * math.sin(math.pi * t) + 1.5 * t * t
        ripple = 0.22 * v * math.sin(17 * t)
        return root + a * L * t + w * (v * c - 1.6 * math.sin(math.pi * t)) + n * (camber + ripple) * n_sign
    n_sign = 1.0 if n[2] > 0 else -1.0
    half = config.fdm_pick(0.42, 0.6)
    pts = []
    for t in np.linspace(0, 1, int(L / 0.2)):
        for v in np.linspace(0, 1, max(3, int(float(chord(t)) / 0.2))):
            pts.append(pt(t, v))
    pts = np.array(pts)
    tree = cKDTree(pts)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, _ = tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=3.0, workers=-1)
        return np.where(np.isfinite(d), d, 3.0).reshape(X.shape) - half
    f.add(Func(fn, pts.min(0) - half, pts.max(0) + half), 0.5)
    lead = [pt(t, 0.0) for t in np.linspace(0, 1, 26)]
    f.add(Tube(lead, _taper(1.25, 0.55, 26, 0.8)), 0.25)
    veins = [[(0.0, 0.1), (0.25, 0.2), (0.6, 0.2), (0.94, 0.3)], [(0.0, 0.2), (0.25, 0.42), (0.55, 0.5), (0.77, 0.94)],
             [(0.0, 0.35), (0.2, 0.62), (0.4, 0.95)], [(0.27, 0.42), (0.42, 0.7), (0.58, 0.94)],
             [(0.4, 0.2), (0.42, 0.45)], [(0.66, 0.21), (0.67, 0.68)], [(0.0, 0.5), (0.1, 0.7), (0.2, 0.95)]]
    vr = config.fdm_pick(0.5, 0.6)
    for line in veins:
        q = np.array(spline([np.array([t, v, 0.0]) for t, v in line], 7))
        P = [pt(t, v) for t, v, _z in q]
        f.add(Tube(P, _taper(half + vr * 0.75, half + 0.22, len(P), 1.0)), 0.12)


# ------------------------------------------------------------------ the sleeper
def _sentry(f, P, fdm):
    """A man asleep on his back along x, head to -x, on the pavement in front of the wall."""
    y0 = -14.2
    S = lambda x, y, z: P(x, y0 + y, z)  # noqa: E731
    mail = lambda X, Y, Z: (config.fdm_pick(0.13, 0.0) * np.cos(2 * np.pi * X / 0.95) * np.cos(2 * np.pi * (Y + Z) / 0.95))  # noqa: E731
    # trunk: chest, belly, hips, then the tabard lying over them
    for c, r in (((-4.2, 0, 2.5), (3.6, 3.5, 2.5)), ((-0.6, 0, 2.2), (3.0, 3.0, 2.2)), ((2.4, 0, 2.2), (2.4, 3.2, 2.3))):
        f.add(Displace(Ellipsoid(S(*c), r), mail, 0.2), 0.9)
    fold = lambda X, Y, Z: 0.16 * np.sin(1.9 * (Y - y0 - 0) + 0.25 * X)  # noqa: E731
    f.add(Displace(Box(S(-1.4, 0.0, 3.55), (4.9, 1.95, 1.3), 0.7, rot_matrix(0, 7, 0)), fold, 0.2), 0.12)
    f.add(Torus(S(0.9, 0, 2.3), (1, 0, 0.1), 2.65, 0.55), 0.12)  # belt
    f.add(Box(S(0.8, 0, 4.9), (0.75, 0.8, 0.45), 0.2), 0.08)
    # legs: his left stretched out, his right (toward the viewer) bent up at the knee
    legs = ((S(3.2, 1.5, 2.1), S(8.4, 2.4, 2.2), S(13.6, 2.6, 1.5), (0.25, 0.25, 1.0)),
            (S(3.2, -1.5, 2.2), S(7.6, -2.3, 6.0), S(10.6, -2.0, 1.4), (1.0, -0.15, 0.15)))
    for hip, kn, an, toe in legs:
        f.add(Cone(hip, kn, 1.75, 1.3), 0.5)
        f.add(Cone(kn, an, 1.3, 1.0), 0.25)
        f.add(Ellipsoid(kn, (1.45, 1.45, 1.45)), 0.2)
        d = _n(an - kn)
        f.add(Torus(kn + d * 1.9, d, 1.12, 0.45), 0.12)  # boot cuff
        t = _n(np.array(toe))
        f.add(Ellipsoid(an + d * 0.35, (1.15, 1.15, 1.15)), 0.2)
        f.add(Cone(an + d * 0.45, an + d * 0.35 + t * 2.3, 1.05, 0.8), 0.25)
    # arms: one flung out over his head's side, one across the belly
    for sh, el, wr in ((S(-5.4, -3.0, 2.6), S(-2.6, -4.9, 1.5), S(0.4, -3.2, 3.9)),
                       (S(-5.4, 3.0, 2.6), S(-8.2, 5.8, 1.5), S(-12.2, 6.4, 1.3))):
        f.add(Displace(Ellipsoid(sh, (1.8, 1.7, 1.7)), mail, 0.2), 0.4)
        f.add(Displace(Cone(sh, el, 1.4, 1.15), mail, 0.2), 0.3)
        f.add(Cone(el, wr, 1.15, 0.85), 0.2)
        d = _n(wr - el)
        f.add(Torus(wr - d * 0.5, d, 0.85, 0.35), 0.08)
        f.add(Ellipsoid(wr + d * 1.0, (1.1, 0.95, 0.75)), 0.2)
        s = _n(np.cross(d, UP))
        for j in range(4):
            b = wr + d * 1.4 + s * (j - 1.5) * 0.56
            _horn(f, [b, b + d * 0.9 + UP * 0.1, b + d * 1.6 - UP * 0.35], 0.42, 0.36, 0.08, 1, 3)
    # head on his rolled cloak, turned a little to the viewer, mouth open
    f.add(Displace(Cone(S(-10.4, -3.4, 1.0), S(-10.0, 3.0, 1.0), 1.5), lambda X, Y, Z: 0.16 * np.sin(2.6 * Y + 1.2 * Z), 0.2), 0.2)
    hc = S(-10.2, -0.4, 4.2)
    K = Local(hc, rot_matrix(24, 0, 0) @ np.array([[0, 0, -1.0], [-1, 0, 0], [0, 1, 0]]).astype(float))
    # K: local x = his left (-y), local -... y down out of the back of his head, z the crown
    E = lambda q: hc + rot_matrix(24, 0, 0) @ np.array([-q[2], q[0], q[1]], float)  # noqa: E731  (side, face, crown)
    f.add(Cone(S(-6.6, 0, 3.0), E((0, -0.2, -1.4)), 1.35, 1.2), 0.3)
    for c, r in (((0, 0, 0.3), 1.95), ((0, 0.35, -0.8), 1.5)):
        f.add(Sphere(E(c), r), 0.4)
    f.add(Cone(E((0, 1.8, 0.3)), E((0, 2.25, -0.35)), 0.34, 0.45), 0.12)  # nose
    f.add(Tube([E((x, 1.72 - 0.12 * x * x, 0.72)) for x in np.linspace(-1.2, 1.2, 7)], np.full(7, 0.34)), 0.12)  # brow
    for sx in (-1, 1):
        f.add(Sphere(E((sx * 0.72, 1.36, 0.22)), 0.46), 0.1)  # closed lid
        f.add(Sphere(E((sx * 1.9, 0, -0.1)), 0.5), 0.12)
    f.add(Sphere(E((0, 1.25, -1.75)), 0.72), 0.2)  # chin
    f.sub(Ellipsoid(E((0, 1.95, -1.05)), (0.36, 0.5, 0.45)), 0.08)
    # kettle hat, slipped back off his crown
    h1 = _n(E((0, -0.25, 1)) - hc)
    bc = E((0, -0.15, 1.15))
    f.add(Cone(bc, bc + h1 * 0.9, 2.3, 1.85), 0.08)
    f.add(Func(lambda X, Y, Z: _plate(X, Y, Z, bc, h1, 3.05, 0.42), bc - 3.6, bc + 3.6), 0.25)
    f.add(Torus(bc, h1, 3.0, 0.46), 0.1)
    f.add(Sphere(bc + h1 * 2.75, 0.5), 0.1)
    # his spear on the ground before him, in front of the body
    a, b = P(-9.4, -19.9, 0.55), P(9.6, -19.7, 0.55)
    d = _n(b - a)
    f.add(Cone(a, b, config.r_haft(0.55)), 0.08)
    M = np.stack([np.cross(UP, d), UP, d], 1)
    f.add(Torus(b, d, 0.55, 0.35), 0.05)
    f.add(Ellipsoid(b + d * 2.2, (1.15, 0.6, 2.6), M), 0.1)


def _wall(f, P, seed):
    """Breached parapet along x at the back: three courses of worn blocks, stepping down at both ends."""
    rng = np.random.default_rng(seed)
    grit, pit = Noise3(1.3, seed + 1), Noise3(0.5, seed + 2)
    rough = lambda X, Y, Z: 0.24 * grit(X, Y, Z) + 0.09 * pit(X, Y, Z)  # noqa: E731
    courses = [[-15.4, -10.6, -5.2, 0.4, 5.6, 10.4, 15.2], [-13.4, -8.2, -2.6, 3.4, 8.6, 13.4], [-12.2, -7.2, None, 7.0, 12.4]]
    hgt = 2.9
    f.add(Displace(Box(P(0, 14.6, 2.7), (12.0, 2.2, 3.1), 0.4), lambda X, Y, Z: 2.2 * rough(X, Y, Z), 0.8), 0.0)  # mortar core
    for j, xs in enumerate(courses):
        g = [x for x in xs if x is not None]
        for x in g:
            w = 2.55 if j < 2 else 2.35
            c = P(x + rng.uniform(-0.15, 0.15), 14.6 + rng.uniform(-0.2, 0.2), hgt * (j + 0.5) - 0.1)
            f.add(Displace(Box(c, (w, 2.65, hgt / 2 - 0.05), 0.55, rot_matrix(*rng.uniform(-2.5, 2.5, 3))), rough, 0.4), 0.06)
    for x, y, s, r in ((18.6, 7.6, 1.5, 20), (-18.2, 7.4, 1.7, 50), (1.0, 9.9, 1.3, 35), (-4.6, 10.4, 1.0, 70), (20.4, 2.4, 1.0, 10),
                       (-20.6, 2.0, 1.1, 30), (6.2, 10.2, 0.9, 15)):  # fallen stones
        f.add(Displace(Box(P(x, y, s * 0.6), (s * 1.3, s, s * 0.85), 0.4, rot_matrix(12, -9, r)), rough, 0.4), 0.1)


def build(seed=1113):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fdm = config.FDM
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 42.0), config.vox(config.fdm_pick(0.17, 0.175)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # ---- thorax: humped back, ribbed breast below; its frame leans head down
    th = P(0, 2.5, 19.5)
    T = Local(th, rot_matrix(20, 0, 0))
    f.add(T.ell((0, 0, 0), (5.2, 6.0, 5.0)), 0.5)
    f.add(T.ell((0, 0.4, 2.2), (4.4, 4.9, 3.9)), 0.8)
    f.add(T.ell((0, 4.4, 3.6), (2.6, 1.9, 1.5)), 0.5)  # scutellum
    for sx in (-1, 1):
        f.add(T.ell((sx * 3.6, -1.0, 1.8), (2.3, 3.2, 2.7)), 0.5)
        for j in range(4):  # ribs down the breast
            y = -3.6 + 1.75 * j
            q = [T.p(((4.9 - 0.15 * j) * math.sin(a) * sx * 1.02, y - 0.7 * math.cos(a), -5.0 * math.cos(a) * 0.98))
                 for a in np.linspace(0.12, 1.25, 12)]
            f.add(Tube(q, _taper(0.62, 0.5, 12)), 0.3)
    # ---- abdomen: lapped plates on a drooping curve, the end hanging over the back of the wall
    ab = np.array(spline([P(0, 6.0, 20.6), P(0, 11.0, 21.4), P(0, 16.6, 19.4), P(0, 20.0, 15.2), P(0, 20.8, 11.4)], 16))
    rad = np.interp(np.linspace(0, 1, len(ab)), [0, 0.1, 0.3, 0.52, 0.75, 0.92, 1], [2.6, 4.0, 5.9, 5.8, 4.2, 2.3, 1.1])
    rad = np.minimum(rad, 24.3 - ab[:, 1] + 0.7)
    f.add(Tube(ab, rad), 0.6)
    tan = np.gradient(ab, axis=0)
    for i in range(12, len(ab) - 4, 9):  # rear rim of each plate, highest on the back, fading underneath
        t = _n(tan[i])
        v = _n(np.cross(t, (1.0, 0, 0)))
        v = v if v[2] > 0 or v[1] > 0 else -v
        for lo, hi, dr, r in ((-2.25, 2.25, -0.25, 0.8), ):
            q = [ab[i] + (np.array([1.0, 0, 0]) * math.sin(a) + v * math.cos(a)) * (rad[i] + dr) for a in np.linspace(lo, hi, 40)]
            f.add(Tube(q, r * (0.35 + 0.65 * np.cos(np.linspace(-1.25, 1.25, 40)))), 0.35)
        for a in (-1.0, -0.35, 0.35, 1.0):  # bristles on the rims
            u = np.array([1.0, 0, 0]) * math.sin(a) + v * math.cos(a)
            b = ab[i] + u * (rad[i] + 0.2)
            f.add(Cone(b, b + _n(u + t * 1.3) * 1.7, 0.52, _tip(0.25)), 0.15)
    # ---- head, slung low
    hc = P(0, -6.6, 16.6)
    K = Local(hc, rot_matrix(24, 0, 0))
    f.add(Cone(T.p((0, -4.4, 0)), K.p((0, 1.5, 0)), 3.1, 2.6), 0.7)
    f.add(K.ell((0, 0, 0), (3.6, 3.2, 3.5)), 0.4)
    f.add(K.ell((0, -1.2, -2.6), (2.35, 2.2, 2.3)), 0.6)  # muzzle and jaw
    for sx in (-1, 1):
        f.add(K.ell((sx * 2.0, -2.1, -1.5), (1.05, 1.0, 0.8)), 0.35)  # cheekbone
        ec = K.p((sx * 2.9, -0.7, 1.0))
        en = _n(K.R @ np.array([sx, -0.6, 0.25]))
        er = 2.35
        f.add(Sphere(ec, er), 0.08)
        u = _n(np.cross(en, UP))
        v = np.cross(u, en)
        for ring, m in ((0.0, 1), (0.36, 6), (0.71, 11), (1.06, 16), (1.4, 19)):
            for j in range(m):
                a = 2 * math.pi * (j + 0.5 * (m % 2)) / m
                w = en * math.cos(ring) + (u * math.cos(a) + v * math.sin(a)) * math.sin(ring)
                f.add(Sphere(ec + w * (er - 0.2), 0.47), 0.04)
        # scowling brow over the eye
        _horn(f, [K.p((sx * 0.3, -3.2, 0.7)), K.p((sx * 1.5, -3.3, 1.9)), K.p((sx * 2.9, -2.2, 3.2)), K.p((sx * 3.9, -0.4, 3.7))],
              0.85, 0.5, 0.25, 1)
        # antenna: a short club and its bristle
        _horn(f, [K.p((sx * 0.9, -2.5, 2.5)), K.p((sx * 1.4, -4.1, 3.7)), K.p((sx * 1.9, -5.0, 3.3))], 0.65, 0.75, 0.2, 1)
        q = K.p((sx * 1.5, -4.1, 3.9))
        _horn(f, [q, q + [sx * 1.0, -0.5, 1.5], q + [sx * 2.4, -0.4, 2.5]], 0.5, 0.3, 0.1)
    # proboscis: a ridged horn, leaning down to the sleeper's chest
    pq = np.array(spline([K.p((0, -1.8, -0.2)), K.p((0, -4.6, -0.8)), K.p((0, -7.6, -3.0)), P(-2.6, -14.1, 6.4)], 12))
    pr = _taper(1.75, _tip(0.3), len(pq), 1.15)
    f.add(Tube(pq, pr), 0.35)
    for i in range(7, 29, 4):
        f.add(Torus(pq[i], pq[i + 1] - pq[i - 1], pr[i] * 0.92, 0.36), 0.12)
    # mouth under it, slack, with needle teeth
    f.sub(K.ell((0, -3.4, -3.2), (1.5, 1.35, 1.05)), 0.15)
    for x in (-1.15, -0.4, 0.4, 1.15):
        z = 0.12 * x * x
        f.add(Cone(K.p((x, -2.95, -2.1 - z)), K.p((x * 0.95, -3.25, -3.35 - z)), 0.45, _tip(0.24)), 0.06)
        f.add(Cone(K.p((x, -2.7, -4.35 + z)), K.p((x * 0.95, -3.2, -3.35 + z)), 0.45, _tip(0.24)), 0.06)
    # ---- legs: coxa, femur, tibia, tarsus, claws
    legs = (  # hip, knee, ankle, foot, claw yaw direction
        ((-3.6, -1.0, -2.6), P(-13.2, -1.2, 21.0), P(-16.6, -4.6, 7.0), P(-17.8, -7.2, 0.9), (-0.25, -1)),
        ((3.6, -1.0, -2.6), P(12.6, -3.2, 22.4), P(16.2, -3.6, 8.0), P(18.0, -5.6, 0.9), (0.4, -1)),
        ((-3.6, 2.8, -2.4), P(-12.2, 8.6, 21.6), P(-13.4, 14.6, 12.4), P(-11.6, 13.8, 9.2), (0.0, -1)),
        ((3.6, 2.8, -2.4), P(12.8, 8.0, 20.4), P(13.6, 14.4, 12.6), P(12.0, 13.6, 9.2), (0.0, -1)))
    for hip, knee, ank, ft, yaw in legs:
        hip = T.p(hip)
        sx = math.copysign(1, hip[0])
        cx = hip + _n(np.array([sx, 0, -0.25])) * 2.4
        ops = []
        jointed_ops(ops, [hip, cx, knee, ank, ft], [(1.9, 2.0, 1.55, 0.5), (1.3, 1.75, 1.05, 0.35), (0.98, 1.15, 0.8, 0.3), (0.75, 0.85, 0.75, 0.5)],
                    up=(0.0, 0.2, 1.0), flat=0.88, k_base=0.6, k_rest=0.15, membrane=0.95, keels=4,
                    keel_amp=config.fdm_pick(0.16, 0.0), square=2.5)
        f.apply_ops(ops)
        f.add(Sphere(knee, 1.18), 0.15)
        o = _n(knee - (cx + ank) / 2)
        _horn(f, [knee, knee + o * 1.5, knee + o * 2.7 + UP * 0.4], 0.85, 0.28, 0.2)
        for t in (0.25, 0.45, 0.65, 0.84):  # tibial spurs
            m = knee * (1 - t) + ank * t
            s = _n(o + (ank - knee) / np.linalg.norm(ank - knee) * 1.0)
            f.add(Cone(m, m + s * 2.5, 0.62, _tip(0.26)), 0.15)
        d = _n(np.array([yaw[0], yaw[1], 0.0]))
        s = np.cross(UP, d)
        f.add(Ellipsoid(ft + d * 0.2, (1.25, 1.25, 0.95)), 0.3)
        for g in (-1, 1):  # double claw, hooked down
            e = _n(d + s * g * 0.75)
            _horn(f, [ft, ft + e * 1.6 + UP * 0.6, ft + e * 3.0 + UP * 0.1, ft + e * 3.6 - UP * 1.0], 0.85, 0.32, 0.15)
        _horn(f, [ft, ft - d * 1.5 + UP * 0.2, ft - d * 2.3 - UP * 0.8], 0.75, 0.32, 0.15)
    # ---- arms: short, bent, ending in three hooks
    for sx, el, wr in ((-1, P(-7.6, -7.4, 11.8), P(-6.4, -12.8, 12.6)), (1, P(7.4, -7.0, 11.4), P(5.4, -12.4, 10.6))):
        sh = T.p((sx * 3.2, -3.8, -2.8))
        ops = []
        jointed_ops(ops, [sh, el, wr], [(1.45, 1.4, 1.05, 0.4), (1.0, 1.25, 0.8, 0.3)], up=(0, 0, 1.0), flat=0.9, k_base=0.5,
                    k_rest=0.15, membrane=0.95)
        f.apply_ops(ops)
        f.add(Sphere(el, 1.1), 0.12)
        d = _n(wr - el)
        _horn(f, [el, el - d * 1.4 - UP * 0.2, el - d * 2.4 + UP * 0.2], 0.75, 0.28, 0.15)
        s = _n(np.cross(d, UP))
        f.add(Ellipsoid(wr + d * 0.5, (1.25, 1.25, 1.0)), 0.25)
        for g in (-1, 0, 1):
            e = _n(d + s * g * 0.7)
            _horn(f, [wr + d * 0.4, wr + d * 0.4 + e * 1.9 + UP * 0.6, wr + d * 0.4 + e * 3.3 - UP * 0.5, wr + d * 0.4 + e * 3.1 - UP * 2.0],
                  0.72, 0.28, 0.12)
    # ---- hide: pits and wrinkles, then bristles on the hump
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    n1, n2 = Noise3(1.4, seed + 3), Noise3(0.6, seed + 4)
    f.d[band] += (0.08 * n1(Xb, Yb, Zb) + 0.05 * n2(Xb, Yb, Zb)).astype(np.float32)
    rng = np.random.default_rng(seed)
    for y in np.linspace(-3.6, 3.4, 5):
        for x in (-3.0, -1.0, 1.0, 3.0):
            o = T.p((0, y * 0.6, 0.8))
            dv = T.R @ _n(np.array([x * 0.33, y * 0.2, 1.0]))
            s = f.surface_point(o, dv, 9.0)
            if s is None:
                continue
            e = _n(dv + T.R @ np.array([rng.uniform(-0.15, 0.15), 0.9, 0.0]))
            f.add(Cone(s - dv * 0.3, s + e * rng.uniform(1.7, 2.4), 0.55, _tip(0.25)), 0.15)
    # ---- wings
    for sx in (-1, 1):
        _wing(f, sx, T.p((sx * 3.2, 1.2, 4.2)), P(sx * 17.0, 10.5, 40.0), np.array([sx * 1.25, 1.0, -0.6]), seed + sx)
        f.add(T.ell((sx * 3.1, 1.2, 3.9), (1.7, 2.0, 1.4)), 0.4)
    # ---- the scene
    _wall(f, P, seed)
    _sentry(f, P, fdm)
    # lantern, tipped over beside him
    L = Local(P(7.6, -6.6, 1.75), rot_matrix(0, 88, 28))
    f.add(L.cone((0, 0, -1.6), (0, 0, 1.4), 1.15), 0.0)
    for z in (-2.0, 1.6):
        f.add(Func(_disc(L, z, 1.7, 0.45), L.p((0, 0, z)) - 2.0, L.p((0, 0, z)) + 2.0), 0.05)
    for j in range(6):
        a = j * math.pi / 3
        f.add(L.cone((1.35 * math.cos(a), 1.35 * math.sin(a), -2), (1.35 * math.cos(a), 1.35 * math.sin(a), 1.6), config.fdm_pick(0.34, 0.5)), 0.05)
    f.add(L.cone((0, 0, 1.7), (0, 0, 2.9), 1.3, 0.6), 0.08)
    f.add(Torus(L.p((0, 0, 3.7)), L.R @ np.array([1.0, 0, 0]), 0.85, 0.36), 0.08)
    if fdm:
        f.d -= 0.12
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    HEAD_TOP = float(T.p((0, 0.4, 6.1))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def _plate(X, Y, Z, c, n, r, t):
    """Round plate of radius r and half thickness t at c, axis n."""
    dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
    a = dx * n[0] + dy * n[1] + dz * n[2]
    q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0))
    return np.maximum(q - r, np.abs(a) - t)


def _disc(L, z0, r, t):
    def fn(X, Y, Z):
        d = X - L.c[0], Y - L.c[1], Z - L.c[2]
        x, y, z = (L.R[0, i] * d[0] + L.R[1, i] * d[1] + L.R[2, i] * d[2] for i in range(3))
        return np.maximum(np.sqrt(x * x + y * y) - r, np.abs(z - z0) - t)
    return fn


def measure_height(m):
    """Top of the humped back, without bristles or wings, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chasme.py",
#  "items": [
#   {"id": "detail:chasme", "name": "Chasme", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/chasme.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["bloated abdomen", "broken wall", "faceted eyes", "four legs", "hooked arms", "horned proboscis", "sleeping sentry", "wings"],
#     "pose": ["climbing head down off a broken wall over a sleeping sentry"],
#     "race": ["chasme"],
#     "role": ["flyer"],
#     "weapons": ["claws", "proboscis"]}}
#  ]}
# ///
