"""Tsurube-otoshi, Medium, 25 mm base: the well-bucket drop of Japanese folklore, a huge head that lurks in the crown of a
roadside pine and comes down on whoever walks beneath, as a bucket drops into a well. It has just landed one: the
traveller is in its mouth to the waist, one toe still scraping the road, the other leg kicking, one hand clawing at its cheek.

Third detail pass (modelled from scratch, an alternative to #1678; before the second pass it was a ball with a small face stuck on, hair like fingers and a lamp-post pine):
- Face: one sculpted form with a crescent mouth as wide as the head, lips, two rows of teeth closing on the traveller,
  a broad nose with wings and nostrils, glaring eyes with cut irises under slanted lids, brows that flare up like flames,
  creased forehead and cheeks, long-lobed ears.
- Hair: it hangs by it, so every strand is dragged up over the skull into a knot and on into the rope, a twist of five
  uneven locks wound round the branch. Loose locks at the temples, jaw and nape stream upward from the drop.
- Traveller: hitched-up kimono, sash, bare thighs, wrapped shins, straw sandals (one has come off).
- Pine: a leaning trunk in deep bark plates, a snag, roots gripping the bank, tiers of needle tufts.
- Road: the straw hat, the snapped staff, the well bucket with its rope, and the skull of an earlier traveller in the roots.

Base (earth): a forest road under the tree.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up (0 = base top while modelling), it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, OpList, Sphere, frame, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import Loft, cord as _cord, curve, lock
from detailed.okubi import Lid

META = {"name": "Tsurube-otoshi", "diam": 25.0, "size": "M", "height": 19.6, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "tsurube-otoshi", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["giant head", "hangs by its hair", "grinning teeth", "lurks in trees", "half-swallowed traveller",
                     "flaring brows", "gnarled pine", "well bucket", "straw hat", "skull"],
        "pose": "dropped from a pine branch on a rope of its own hair, a kicking traveller in its jaws"}
HEAD_TOP = None
HEAD = Local((-1.4, -1.7, 12.6), rot_matrix(9, -7, -9))
SKULL, SKULL_R = np.array([0, 0.9, 1.5]), np.array([5.5, 5.2, 5.1])  # head frame
HOOK = np.array([-1.7, 0.1, 25.2])  # where the rope goes over the branch
TRUNK = curve([(5.6, 5.9, -0.8), (6.0, 6.1, 4.0), (5.1, 6.7, 10.0), (6.3, 6.2, 16.0), (5.2, 5.4, 21.5), (6.2, 5.0, 26.0)], 26)
BRANCH = curve([(5.6, 5.5, 20.6), (3.0, 3.9, 23.4), (0.6, 1.3, 24.4), HOOK, (-3.9, -1.0, 24.9), (-6.0, -2.4, 26.2)], 20)


def cord(pts, rs, fdm=0.55):
    """`loft.cord`, never thinner than 2 * fdm on FDM."""
    return _cord([np.asarray(p, float) for p in pts], [config.fdm_pick(r, max(r, fdm)) for r in rs])


def _local(L, X, Y, Z):
    dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
    return [(L.R[0, i] * dx + L.R[1, i] * dy + L.R[2, i] * dz) / L.s for i in range(3)]


# ------------------------------------------------------------------ face
MW = 4.1  # half width of the mouth


def mouth_z(x):
    """(upper edge, lower edge) of the open mouth: a crescent, corners pulled up."""
    q = np.clip(np.abs(x) / MW, 0, 1)
    return -1.25 + 1.25 * q ** 2, -5.0 + 4.7 * q ** 2.3


def arch_y(x):
    """Front of the tooth row."""
    return -4.75 + 0.155 * x * x


def mouth_cut(L):
    def f(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        hi, lo = mouth_z(x)
        d = smax(np.maximum(z - hi, lo - z) * 0.8, np.abs(x) - MW, 0.25)
        return smax(d, y + 1.4, 0.4)
    c = L.p((0, -4.2, -2.6))
    return Func(f, c - 5.2, c + 5.2)


def face_ops(L):
    o = OpList()
    o.add(L.ell(SKULL, SKULL_R), 0)
    o.add(L.ell((0, -0.5, -2.2), (5.0, 4.5, 4.0)), 1.6)
    o.add(L.ell((0, -3.4, -5.6), (2.4, 1.7, 1.3)), 1.1)
    o.add(L.ell((0, -4.4, -6.1), (1.25, 0.95, 0.8)), 0.6)  # chin
    for s in (-1, 1):
        o.add(L.ell((s * 3.55, -2.95, 0.15), (1.45, 1.35, 1.1), rot_matrix(0, s * 24, 0)), 0.8)  # cheek pushed up by the bite
        o.add(L.ell((s * 4.2, -1.3, -3.4), (1.0, 1.9, 1.8)), 0.8)  # jaw muscle
        o.add(L.ell((s * 1.9, -4.15, 3.35), (1.75, 0.8, 0.6), rot_matrix(0, s * -20, s * 14)), 0.5)  # brow ridge, down at the nose
    # nose
    o.add(Loft([(*L.p(q), a, h, d) for q, a, h, d in (((0, -4.0, 3.0), 0.65, 0.5, 0.7), ((0, -4.75, 1.9), 0.6, 0.6, 0.8), ((0, -5.6, 0.75), 0.85, 0.7, 0.9), ((0, -6.05, 0.1), 0.95, 0.7, 0.8))],
               L.R @ np.array([0, -1.0, 0.25])), 0.5)
    for s in (-1, 1):
        o.add(L.ell((s * 1.1, -5.35, -0.1), (0.7, 0.8, 0.58), rot_matrix(0, 0, s * 20)), 0.25)
        o.sub(L.ell((s * 0.62, -5.85, -0.55), (0.32, 0.45, 0.32)), 0.1)
        o.sub(_cord([L.p((s * 1.35, -5.85, 0.45)), L.p((s * 1.95, -5.2, 0.35)), L.p((s * 1.9, -4.8, -0.4))], [0.1, 0.16, 0.12]), 0.12)
    # ears: a cupped shell, rolled rim, long lobe
    for s in (-1, 1):
        R = rot_matrix(0, s * -8, s * 28)
        c = np.array([s * 5.55, 0.2, 0.9])
        o.add(L.ell(c, (0.55, 1.15, 1.75), R), 0.25)
        o.sub(L.ell(c + R @ (s * 0.55, -0.15, 0.2), (0.5, 0.65, 1.05), R), 0.12)
        o.add(L.cone(c + R @ (s * 0.05, -0.35, -1.5), c + R @ (s * 0.1, -0.35, -2.55), 0.5, 0.6), 0.3)
    return o.ops


def feature_ops(L):
    o, P, fp = OpList(), L.p, config.fdm_pick
    o.sub(mouth_cut(L), 0.18)
    # teeth: big and square, two of them long
    n = fp(8, 6)
    for row in (0, 1):
        m = n - row
        for i in range(m):
            x = (i - (m - 1) / 2) * 7.3 / n * (1 - 0.05 * row)
            z = mouth_z(x)[row]
            gap = mouth_z(x)[0] - z if row else z - mouth_z(x)[1]
            h = min((0.72, 0.6)[row], 0.4 * gap) + (0.22 if row == 0 and i in (1, n - 2) else 0)
            a = math.degrees(math.atan(0.31 * x))
            k = 1 if row else -1
            o.add(L.box((x, arch_y(x) + 0.5, z + k * (h - 0.35)), (7.3 / n / 2 * 0.96, 0.6, h + 0.3), 0.2, rot_matrix(0, k * x * 1.2, a)), 0.0)
    xs = np.linspace(-MW, MW, 13)
    for row in (0, 1):
        q = 1 - (np.abs(xs) / MW) ** 2
        pts = [P((x, arch_y(x) + (0.1 if row else 0.0) - 0.25 * u, mouth_z(x)[row] + (-0.28 if row else 0.28))) for x, u in zip(xs, q)]
        o.add(cord(pts, [0.27 + (0.24 if row else 0.13) * u ** 0.6 for u in q]), 0.4 if row else 0.2)
    for s in (-1, 1):  # folds
        c = curve([P((s * 1.7, -5.0, 0.1)), P((s * 2.9, -4.55, -0.7)), P((s * 4.35, -3.1, -0.55))], 8)
        o.sub(_cord(c, [0.14, 0.2, 0.24, 0.26, 0.25, 0.22, 0.16, 0.08]), 0.25)
    o.sub(_cord([P((-1.4, -4.75, -5.45)), P((0, -5.15, -5.5)), P((1.4, -4.75, -5.45))], [0.08, 0.2, 0.08]), 0.2)
    # eyes
    for s in (-1, 1):
        e = np.array([s * 2.05, -3.75, 1.95])
        o.sub(L.ell(e + (0, -0.8, 0), (1.5, 1.05, 1.15), rot_matrix(0, s * -14, s * 14)), 0.4)
        c = P(e)
        o.add(Sphere(c, 1.28), 0.0)
        look = _n(L.R @ np.array([-s * 0.12, -1.0, -0.2]))
        if not config.FDM:
            o.sub(Torus(c + look * 1.15, look, 0.62, 0.11), 0.04)
        o.sub(Sphere(c + look * 1.36, fp(0.3, 0.42)), 0.04)
        o.add(Lid(c, 1.28, fp(0.32, 0.5), L.R @ np.array([-s * 0.42, 0.15, 1.0]), 0.48), 0.1)
        o.add(Lid(c, 1.28, fp(0.28, 0.5), L.R @ np.array([-s * 0.05, 0.3, -1.0]), 0.68), 0.15)
        for j in (0, 1):  # bags
            o.sub(_cord([P((s * 1.1, -4.95, 0.85 - 0.3 * j)), P((s * 2.2, -4.75, 0.35 - 0.38 * j)), P((s * 3.4, -3.9, 0.75 - 0.35 * j))], [0.06, 0.15, 0.06]), 0.15)
        for z0, z1 in ((2.5, 3.1), (2.0, 2.1), (1.5, 1.1)):
            o.sub(L.cone((s * 3.6, -3.35, z0), (s * 4.5, -2.4, z1), 0.14, 0.07), 0.15)
    for x in (-0.4, 0.4):  # frown
        o.sub(L.cone((x, -4.75, 2.9), (x * 1.6, -4.6, 3.9), 0.15, 0.07), 0.15)
    for i, z in enumerate((4.55, 5.2)):  # forehead creases, dipping to the frown
        o.sub(_cord([P((x, SKULL[1] - 5.2 * math.sqrt(max(0, 1 - (x / 5.5) ** 2 - ((z + w - 1.5) / 5.1) ** 2)) - 0.03, z + w)) for x, w in ((-2.5, 0.0), (-1.3, 0.3), (0, -0.15), (1.3, 0.3), (2.5, 0.0))],
                    [0.06, 0.17, 0.19, 0.17, 0.06]), 0.18)
    return o.ops


def _brows(L):
    """Bushy brows, each of four locks laid outward and flaring up at the end."""
    ops = []
    for s in (-1, 1):
        for i, (x, z, ln, up) in enumerate(((0.5, 2.95, 1.9, 0.35), (1.3, 3.25, 2.4, 0.5), (2.2, 3.65, 2.6, 0.75), (2.9, 3.95, 2.5, 1.0))):
            p = L.p((s * x, -4.75 + 0.14 * x * x, z))
            ops.append(("add", lock(p, L.R @ np.array([s * 1.0, -0.4, up]), ln, 0.55, L.R @ np.array([-s * up * 0.6, 0, 1.0]), L.R @ np.array([s * 0.5, 0.25, 1.0]), t=0.36), 0.08))
    return ops


# ------------------------------------------------------------------ hair
def scalp(L):
    """Hair dragged up over the skull to the knot: every groove runs to the crown."""
    r = SKULL_R + 0.38

    def f(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        q = [x - SKULL[0], y - SKULL[1], z - SKULL[2]]
        k0 = np.sqrt(sum((a / b) ** 2 for a, b in zip(q, r)))
        k1 = np.sqrt(sum((a / b ** 2) ** 2 for a, b in zip(q, r))) + 1e-6
        d = k0 * (k0 - 1) / k1
        az = np.arctan2(q[1], q[0])
        rho = np.hypot(q[0], q[1])
        tw = az + 0.05 * np.sin(q[2] * 0.9 + 3 * az)
        g = 0.62 * np.abs(np.sin(tw * 13)) + 0.38 * np.abs(np.sin(tw * 31 + 1.0))  # sharp valleys between round locks
        d = d - config.fdm_pick(0.34, 0.2) * (g - 0.5) * np.clip(rho / 2.6, 0, 1)
        # knot: the hair gathers into a neck under the rope
        neck = rho - (0.95 + 2.6 * np.exp(-np.maximum(z - 5.6, 0) / 0.75)) - 0.14 * np.sin(az * 9 + z * 1.6)
        d = smin(d, smax(smax(neck * 0.75, z - 8.4, 0.3), 5.0 - z, 0.3), 0.5)
        # hairline: open face, in front of the ears, ragged nape
        top = 5.95 - 0.05 * x * x + 0.18 * np.cos(x * 4.2)
        side = 0.55 + 0.12 * np.cos(z * 4)
        face = smax(z - top, y - (side - 2.3 * np.clip((z - 2.2) / 3.4, 0, 1)), 0.5)
        d = smax(d, -face, 0.15)
        return smax(d, -(z + 4.7 + 0.25 * np.sin(az * 9)), 0.4)
    p = L.p(SKULL)
    return Func(f, p - 8.2, p + 8.2)


def peel(L, az, el, ln, w, sway, lift):
    """A lock that follows the skull upward from azimuth az, elevation el (degrees), then peels off and streams up."""
    a = math.radians(az)
    d, t = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
    rows = []
    q0 = None
    for u in np.linspace(0, 1, 7):
        e = math.radians(el + min(u, 0.5) * ln * 11)
        q = SKULL + (SKULL_R + 0.35) * (d * math.cos(e) + np.array([0, 0, math.sin(e)])) * (0.9 + 0.13 * min(1.0, u / 0.35))
        if u > 0.5:
            v = u - 0.5
            q = q0 + (d * (0.25 + lift) * (1 - 0.8 * v) + np.array([0, 0, 1.0])) * v * ln
        else:
            q0 = q
        q = q + t * sway * math.sin(math.pi * 1.9 * u) * (0.3 + u)
        hw = w * min(1.0, 0.35 + 1.6 * u, 1.62 * (1 - u) + 0.08)
        tip = config.fdm_pick(0.29, 0.5)
        rows.append((*L.p(q), max(tip, config.fdm_pick(0.46, 0.54) * (1 - 0.35 * u ** 2)), max(tip, hw), max(tip, hw)))
    return ("add", Loft(rows, L.R @ t, n=15, blade=True, strand=config.fdm_pick(0.26, 0.0)), 0.06)


def loose_ops(L, rng):
    """Loose locks streaming upward from the drop: two staggered tiers round the head."""
    ops = []
    J = lambda k: k * rng.uniform(-1, 1)  # noqa: E731
    for i, az in enumerate(np.linspace(16, 164, config.fdm_pick(11, 8))):
        ops.append(peel(L, az + J(4), -40 + J(8), 7.4 + J(1.1), 1.25 + J(0.12), 0.6 * (-1) ** i + J(0.2), 0.45 + J(0.15)))
    for i, az in enumerate(np.linspace(-30, 210, config.fdm_pick(11, 8))):
        ops.append(peel(L, az + J(5), 6 + J(8), 6.2 + J(1.2), 1.2 + J(0.12), 0.55 * (-1) ** (i // 2) + J(0.2), 0.15 + J(0.1)))
    return ops


def rope_ops(L, rng):
    """The rope: uneven locks twisted together, wound round the branch, the end blown loose."""
    fp = config.fdm_pick
    a, b = L.p((0, 0.9, 7.0)), HOOK + (0, 0, -0.5)
    ops = [("add", cord([a, (a + b) / 2, b], [0.6] * 3), 0.0)]
    u, v, _w = frame(b - a, (0, 1, 0))
    N = 5
    for i in range(N):
        r = (0.56, 0.44, 0.52, 0.4, 0.5)[i]
        pts = []
        for t in np.linspace(0, 1, 14):
            th = 2 * math.pi * (i / N + 1.15 * t)
            rr = (0.72 + 0.12 * math.sin(5 * t + 2 * i)) * (1.15 - 0.2 * t)
            pts.append(a + (b - a) * t + (u * math.cos(th) + v * math.sin(th)) * rr)
        ops.append(("add", cord(pts, [r] * 14), 0.05))
    # turns round the branch
    k = int(np.argmin(np.linalg.norm(BRANCH - HOOK, axis=1)))
    ax = _n(BRANCH[k + 1] - BRANCH[k - 1])
    u, v, _w = frame(ax)
    pts = []
    for t in np.linspace(0, 1, 30):
        th = 2 * math.pi * 3 * t - 1.5
        pts.append(HOOK + ax * 3.1 * (t - 0.5) + (u * math.cos(th) + v * math.sin(th)) * 1.02)
    ops.append(("add", cord(pts, [fp(0.5, 0.52)] * 30), 0.05))
    for d, ln in (((-0.5, -0.9, 0.1), 3.2), ((-0.3, 0.9, 0.3), 2.8)):
        ops.append(("add", lock(HOOK + _n(d) * 0.8, d, ln, 0.8, (0, 0, 1), (d[0], d[1], 0.9), t=0.42), 0.1))
    return ops


# ------------------------------------------------------------------ the traveller
def traveller_ops(L):
    o, fp = OpList(), config.fdm_pick
    hip = L.p((0.1, -5.7, -3.35))
    ax = _n(hip - L.p((0.0, -2.0, -2.7)))
    # body in the jaws: kimono with folds, sash
    rows = [(*L.p((0, -1.6, -2.7)), 1.35, 0.95, 0.95), (*L.p((0, -4.4, -2.75)), 1.45, 1.05, 1.0), (*(hip + ax * 0.2 + (0, 0, 0.1)), 1.75, 1.25, 1.2), (*(hip + (0, -1.1, -1.0)), 1.75, 1.1, 1.1)]
    body = Loft(rows, L.R @ np.array([0, -0.35, 1.0]), n=16)
    o.add(body, 0.0)
    s_ = L.p((0, -5.35, -2.9))
    o.add(Torus(s_, ax + (0, 0, -0.15), 1.28, fp(0.36, 0.5)), 0.08)  # sash
    # skirts blown off the thighs
    knee = [np.array([-3.05, -9.75, 5.6]), np.array([0.55, -9.7, 4.7])]
    hips = [hip + (-0.75, -0.7, -0.6), hip + (0.75, -0.7, -0.6)]
    for h, k, w in zip(hips, knee, (-1, 1)):
        d = _n(k - h)
        o.add(Cone(h, h + d * 1.7, 1.05, 1.2), 0.25)
        o.add(Torus(h + d * 1.75, d, 1.0, fp(0.27, 0.42)), 0.08)  # hem
        for j in range(5):  # folds
            u, v, _w = frame(d)
            a = 2 * math.pi * j / 5 + w
            r = u * math.cos(a) + v * math.sin(a)
            o.sub(_cord([h + r * 1.1 - d * 0.6, h + d * 0.7 + r * 1.17, h + d * 1.9 + r * 1.25], [0.05, 0.12, 0.16]), 0.35)
        o.add(Loft([(*(h + d * 0.6), 0.9, 0.9, 0.9), (*(h + d * 2.0), 0.82, 0.82, 0.82), (*k, 0.66, 0.66, 0.66)], None, n=8, cap=1.0), 0.05)
    ank = [np.array([-4.35, -9.9, 8.75]), np.array([1.35, -9.15, 1.45])]
    for i, (k, a) in enumerate(zip(knee, ank)):
        d = _n(a - k)
        back = np.array([-0.4, 0.8, 0.2]) if i == 0 else np.array([0, 1.0, 0])
        back = _n(back - (back @ d) * d)
        ln = np.linalg.norm(a - k)
        o.add(Loft([(*k, 0.66, 0.66, 0.66), (*(k + d * ln * 0.35 + back * 0.12), 0.74, 0.74, 0.74), (*a, fp(0.45, 0.56), fp(0.45, 0.56), fp(0.45, 0.56))], None, n=9, cap=1.0), 0.1)
        if not config.FDM:
            for t in (0.3, 0.46, 0.62, 0.78):  # shin wraps
                rr = 0.74 - 0.32 * max(0, t - 0.35)
                o.sub(Torus(k + d * ln * t + back * 0.1, d + back * 0.35 * (-1) ** int(t * 6), rr + 0.03, 0.09), 0.05)
        o.add(Torus(k + d * ln * 0.2 + back * 0.05, d, 0.6, fp(0.2, 0.3)), 0.06)  # tie below the knee
        # foot: toes pointed at the ground, or flung up
        toe = _n(np.array([-0.55, -0.75, 0.55])) if i == 0 else _n(np.array([0.25, -0.62, -0.75]))
        sole = -_n(np.cross(np.cross(toe, d), toe)) if i == 1 else _n(np.cross(np.cross(toe, d), toe))
        sole = sole if sole @ d > 0 else -sole
        w = np.cross(toe, sole)
        R = np.stack([w, toe, sole], 1)
        c = a + d * 0.35 + toe * 0.65
        o.add(Ellipsoid(c, (0.64, 1.25, 0.5), R), 0.18)
        for j in range(-1, 2):
            o.add(Sphere(c + toe * (1.2 - 0.14 * abs(j)) + w * 0.42 * j, fp(0.3, 0.38)), 0.05)
        if i == 1:  # straw sandal
            o.add(Box(c + sole * 0.5 + toe * 0.05, (0.68, 1.35, fp(0.2, 0.32)), 0.18, R), 0.03)
            o.add(Torus(c + toe * 0.1, toe, 0.52, fp(0.18, 0.3)), 0.05)
    # arm out of the corner of the mouth, hand clawing at the cheek
    sh, el, wr = L.p((-2.3, -4.2, -2.3)), L.p((-4.0, -6.4, -2.5)), L.p((-3.9, -5.7, 0.2))
    o.add(cord([sh, (sh + el) / 2, el], [0.62, 0.6, 0.55]), 0.08)
    o.add(cord([el, (el + wr) / 2, wr], [0.55, 0.5, 0.42]), 0.08)
    d = _n(wr - el)
    o.add(Loft([(*(el - d * 0.7), 0.7, 0.7, 0.8), (*(el + d * 0.1), 0.78, 0.65, 1.2), (*(el + d * 0.9), 0.72, 0.6, 1.0)], L.R @ np.array([0, 1.0, 0]), n=7), 0.1)  # sleeve fallen to the elbow
    palm = wr + d * 0.5
    o.add(Ellipsoid(palm, (0.55, 0.34, 0.6), L.R), 0.12)
    for j, (x, z) in enumerate(((-0.75, 0.75), (-0.25, 1.15), (0.3, 1.15), (0.85, 0.7))):
        q = palm + L.R @ np.array([x * 1.15, 0.1, z * 1.0])
        o.add(cord([palm + L.R @ np.array([x * 0.45, 0, 0.2]), q, q + L.R @ np.array([x * 0.25, 0.65, 0.5])], [0.33, 0.32, 0.3], 0.45), 0.05)
    return o.ops


# ------------------------------------------------------------------ pine
class Plates:
    """Pine bark: rounded plates, taller than wide, with deep fissures between them (jittered cells)."""

    def __init__(self, lo, hi, seed, cell=(1.25, 1.25, 2.1), depth=0.34):
        rng = np.random.default_rng(seed)
        self.s = np.asarray(cell, float)
        n = np.ceil((np.asarray(hi) - lo) / self.s).astype(int) + 2
        g = np.stack(np.meshgrid(*[np.arange(k) for k in n], indexing="ij"), -1).reshape(-1, 3) - 0.5
        self.lo, self.depth = np.asarray(lo, float), depth
        self.t = cKDTree(g + rng.uniform(-0.42, 0.42, g.shape))

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([(A.ravel() - self.lo[i]) / self.s[i] for i, A in enumerate((X, Y, Z))], 1)
        d, _i = self.t.query(q, k=2, workers=-1)
        e = d[:, 1] - d[:, 0]
        return (self.depth * (np.exp(-(e / 0.16) ** 2) - 0.35 * np.clip(1 - d[:, 0] / 0.6, 0, 1))).reshape(X.shape)


def tuft(p, out, r, turn):
    """A tuft of pine needles: a fan opening from its bud, the needles as sharp ribs with spiky ends."""
    u, v, w = frame(out)
    n = config.fdm_pick(9, 7)

    def f(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        a, b, h = [k[0] * dx + k[1] * dy + k[2] * dz for k in (u, v, w)]
        rho = np.hypot(a, b)
        rib = np.abs(np.sin((np.arctan2(b, a) + turn) * n / 2))  # 0 between needles
        R = np.sqrt(rho ** 2 + (h * 1.05) ** 2)
        lean = np.arctan2(rho, h + 0.35)
        mid = np.clip(rho / 0.35, 0, 1)
        d = R - r * (1.12 - config.fdm_pick(0.3, 0.24) * mid * (1 - rib ** 0.7) + 0.14 * np.cos(lean * 9))
        return smax(d * 0.75, -h - 0.5, 0.15)
    return Func(f, p - r * 1.35, p + r * 1.35)


def pine_ops(seed, rng):
    fp = config.fdm_pick
    ops = []
    bark = Plates((-8, -4, -2), (12, 12, 30), seed, depth=fp(0.3, 0.26))
    n = len(TRUNK)
    rad = np.interp(np.arange(n) / (n - 1), [0, 0.12, 0.4, 0.75, 1], [2.75, 2.05, 1.75, 1.35, 0.8])
    ops.append(("add", Displace(_cord(TRUNK, rad), bark, 0.35), 0.0))
    for a, ln in ((-172, 5.2), (-128, 5.6), (-88, 5.0), (-35, 3.9), (35, 3.0), (95, 3.4), (150, 4.6)):  # roots gripping the bank
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        t = np.array([-d[1], d[0], 0]) * rng.uniform(-1, 1) * 0.9
        p = np.array([5.7, 6.0, 0])
        c = curve([p + d * 1.0 + (0, 0, 2.6), p + d * 2.0 + (0, 0, 1.0), p + d * (1.9 + ln * 0.35) + t * 0.7 + (0, 0, 0.45), p + d * (1.7 + ln * 0.7) + t + (0, 0, 0.2), p + d * (1.7 + ln) - t * 0.2 + (0, 0, -0.45)], 11)
        ops.append(("add", Displace(_cord(c, np.linspace(1.0, 0.42, 11)), bark, 0.35), 0.35))
    m = len(BRANCH)
    ops.append(("add", Displace(_cord(BRANCH, np.linspace(1.15, 0.5, m)), lambda X, Y, Z: 0.6 * bark(X * 1.3, Y * 1.3, Z), 0.3), 0.4))
    # snag, burl
    ops.append(("add", Displace(_cord([(5.5, 6.4, 11.5), (7.0, 5.6, 12.6), (8.2, 5.0, 13.4)], [0.85, 0.66, 0.6]), bark, 0.35), 0.3))
    ops.append(("add", Displace(Sphere((4.4, 5.6, 7.4), 1.0), bark, 0.35), 0.5))
    # needle pads
    T = TRUNK[-1]
    pads = [(BRANCH[-1] + (-0.4, -0.3, 0.5), 2.3, BRANCH[-1]), (np.array([1.9, 3.6, 25.8]), 1.9, BRANCH[6]), (T + (-0.2, 0.1, 1.1), 2.7, T),
            (np.array([7.9, 4.0, 21.6]), 1.8, TRUNK[19]), (np.array([3.2, 8.6, 20.0]), 2.1, TRUNK[18]), (np.array([7.8, 6.0, 15.9]), 1.5, TRUNK[14])]
    for c, r, root in pads:
        root = np.asarray(root, float)
        mid = (root + c) / 2 + (0, 0, -0.35)
        ops.append(("add", cord([root, mid, c], [0.55, 0.48, 0.42]), 0.2))
        ops.append(("add", Ellipsoid(c + (0, 0, 0.1), (r * 0.8, r * 0.75, 0.55)), 0.2))
        spots = [(0.0, 0.0, 0.55)] + [(0.5 * r * math.cos(t), 0.5 * r * math.sin(t), 0.35) for t in np.arange(4) * math.pi / 2 + 0.4] + [(0.86 * r * math.cos(t), 0.86 * r * math.sin(t), -0.05) for t in np.arange(8) * math.pi / 4]
        for i, (x, y, z) in enumerate(spots):
            ops.append(("add", tuft(c + (x, y, z), _n((0.9 * x / r, 0.9 * y / r, 0.7)), 0.95 + 0.1 * rng.uniform(-1, 1), i), 0.02))
    return ops


# ------------------------------------------------------------------ road
def road_ops():
    o, fp = OpList(), config.fdm_pick
    # straw hat on its rim
    p, ax = np.array([-7.7, -4.6, 0.6]), _n((-0.12, -0.2, 1.0))
    u, v, w = frame(ax)

    def hat(X, Y, Z, u=u, v=v, w=w):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        a, b, h = [k[0] * dx + k[1] * dy + k[2] * dz for k in (u, v, w)]
        r, th = np.hypot(a, b), np.arctan2(b, a)
        top = 1.75 * (1 - r / 2.85) + 0.25
        rel = 0.04 * np.abs(np.cos(th * 11)) + fp(0.06, 0.03) * np.cos(r * 2 * math.pi / 0.62)
        return smax(smax((h - top) * 0.85 - rel, r - 2.75 - 0.03 * np.cos(th * 11), 0.12), -h - fp(0.42, 0.6), 0.1)
    o.add(Func(hat, p - 3.1, p + 3.1), 0.03)
    o.add(Ellipsoid(p + (0.15, 0.1, -0.5), (1.9, 1.9, 0.7)), 0.05)  # turf under it
    o.add(cord([p + u * 2.4 - w * 0.1, (-6.2, -7.0, 0.35), (-5.0, -7.9, 0.3), (-4.4, -7.2, 0.3)], [0.27] * 4, 0.5), 0.06)  # chin cord
    # snapped staff
    for a, b in (((3.6, -8.6, 0.35), (6.6, -6.4, 0.5)), ((7.1, -5.4, 0.35), (9.8, -4.6, 0.75))):
        o.add(cord([a, (np.array(a) + b) / 2, b], [0.42] * 3), 0.03)
        d = _n(np.array(b) - a)
        q = np.array(b) if a[0] < 5 else np.array(a)
        d = d if a[0] < 5 else -d
        for j in (-1, 1):
            o.add(Cone(q, q + d * 0.8 + np.array([-d[1], d[0], 0.3 * j]) * 0.25 * j, fp(0.32, 0.5), fp(0.22, 0.42)), 0.03)
    # lost sandal
    R = rot_matrix(8, 0, 35)
    c = np.array([-3.5, -9.2, 0.35])
    o.add(Box(c, (0.72, 1.4, fp(0.28, 0.55)), 0.25, R), 0.03)
    for s in (-1, 1):
        o.add(cord([c + R @ (0, -0.75, 0.25), c + R @ (s * 0.4, 0, 0.5), c + R @ (s * 0.6, 0.55, 0.25)], [0.31] * 3, 0.45), 0.03)
    # well bucket on its side, rope trailing
    c, ax = np.array([-6.9, 4.3, 1.75]), _n((-0.55, -0.8, 0.12))
    u, v, w = frame(ax)

    def bucket(X, Y, Z, c=c, u=u, v=v, w=w):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a, b, h = [k[0] * dx + k[1] * dy + k[2] * dz for k in (u, v, w)]
        r, th = np.hypot(a, b), np.arctan2(b, a)
        R = 1.65 + 0.11 * h
        d = r - R + fp(0.12, 0.08) * np.exp(-(np.abs(np.sin(th * 6)) / 0.16) ** 2)
        for z in (-1.15, 1.0):
            d = np.minimum(d, smax(r - R - 0.2, np.abs(h - z) - 0.3, 0.1))
        d = smax(d, np.abs(h) - 1.9, 0.08)
        return smax(d, -smax(r - R + fp(0.6, 1.0), -1.2 - h, 0.1), 0.08)
    o.add(Func(bucket, c - 2.9, c + 2.9), 0.03)
    e = c + ax * 1.9
    top = e + (0, 0, 1.75)
    o.add(cord([c + ax * 1.6 + u * 1.75, c + ax * 2.7 + u * 1.2 + (0, 0, -0.5), c + ax * 2.9 + (0, 0, -1.0), c + ax * 2.7 - u * 1.2 + (0, 0, -0.5), c + ax * 1.6 - u * 1.75], [0.33] * 5), 0.05)  # bail
    q = c + ax * 2.9 + (0, 0, -1.2)
    o.add(cord([q, (-9.9, 0.9, 0.3), (-10.3, -0.6, 0.3), (-8.9, -0.9, 0.35), (-7.6, 0.2, 0.3), (-6.6, 1.3, 0.3), (-5.2, 0.9, 0.3)], [0.36] * 7), 0.05)
    # skull in the roots
    S = Local((2.5, 0.5, 0.95), rot_matrix(-8, 14, -22), 0.95)
    o.add(S.ell((0, 0.25, 0.35), (1.15, 1.35, 1.1)), 0.0)
    o.add(S.ell((0, -0.75, -0.5), (0.72, 0.65, 0.6)), 0.3)
    for s in (-1, 1):
        o.add(S.ell((s * 0.7, -0.75, -0.1), (0.4, 0.45, 0.3)), 0.15)
        o.sub(S.ell((s * 0.45, -1.2, 0.12), (0.34, 0.5, 0.34)), 0.08)
    o.sub(S.ell((0, -1.4, -0.33), (0.17, 0.35, 0.24)), 0.05)
    if not config.FDM:
        for x in (-0.36, -0.12, 0.12, 0.36):
            o.sub(S.box((x, -1.4, -0.95), (0.045, 0.25, 0.25), 0.02), 0.03)
    for a, b in (((4.6, -2.4, 0.35), (7.3, -1.2, 0.4)), ):  # thigh bone
        a, b = np.array(a), np.array(b)
        o.add(cord([a, (a + b) / 2, b], [0.4, 0.34, 0.4]), 0.05)
        t = _n(np.cross(b - a, (0, 0, 1)))
        for q, k in ((a, 1), (a, -1), (b, 1), (b, -1)):
            o.add(Sphere(q + t * 0.33 * k, 0.45), 0.1)
    for x, y, a in ((9.3, 0.3, 20), (-2.3, 8.7, 80), (0.6, 6.0, 140)):  # pine cones
        R = rot_matrix(0, 0, a)
        q = np.array([x, y, 0.5])

        def cone(X, Y, Z, q=q, R=R):
            h = (X - q[0]) * R[0, 1] + (Y - q[1]) * R[1, 1]
            s = (X - q[0]) * R[0, 0] + (Y - q[1]) * R[1, 0]
            th = np.arctan2(Z - q[2], s)
            return -0.09 * np.cos(th * 4 + h * 6) * np.cos(th * 4 - h * 6)
        o.add(Displace(Ellipsoid(q, (0.68, 0.95, 0.68), R), cone, 0.1), 0.0)
    return o.ops


def build(seed=6619):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    L = HEAD
    f = Field((-R, -R, -0.7), (R, R, 29.6), config.vox(0.092))
    f.apply_ops(pine_ops(seed, rng))
    f.apply_ops(road_ops())
    hi = f.lo + f.h * (f.n - 1)
    g = Field(f.lo, hi, f.h)  # hair
    g.apply(scalp(L))
    g.apply_ops(rope_ops(L, rng) + loose_ops(L, rng))
    w = Field(f.lo, hi, f.h)  # face
    w.apply_ops(face_ops(L) + feature_ops(L) + _brows(L))
    mc = Field(f.lo, hi, f.h)
    mc.apply(mouth_cut(L))
    g.d = np.maximum(g.d, -mc.d)
    w.d = smin(w.d, g.d, 0.1)
    del g, mc
    t = Field(f.lo, hi, f.h)
    t.apply_ops(traveller_ops(L))
    w.d = smin(w.d, t.d, 0.06)
    del t
    f.d = smin(f.d, w.d, 0.08)
    del w
    f.d = gaussian_filter(np.clip(f.d, -0.8, 0.8), 0.55) - np.float32(config.fdm_pick(0.0, 0.12))
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.5 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    m = base + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(L.p((0, 0.9, 7.0))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in sorted(parts, key=lambda p: p.volume())[-5:]])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the hanging head above the base top (the rope and the pine rise above it)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsurube_otoshi.py",
#  "items": [
#   {"id": "detail:tsurube_otoshi", "name": "Tsurube-otoshi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.6, "preview": "dnd-minis/previews/detail/tsurube_otoshi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["flaring brows", "giant head", "gnarled pine", "grinning teeth", "half-swallowed traveller", "hangs by its hair", "lurks in trees", "skull", "straw hat", "well bucket"],
#     "origin": ["japanese"],
#     "pose": ["dropped from a pine branch on a rope of its own hair, a kicking traveller in its jaws"],
#     "race": ["tsurube-otoshi"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
