"""Bull of Heaven (Gugalanna), Large, 50 mm base: the bull that Ishtar led down against Uruk in the Epic of Gilgamesh.
At its snort the ground split open and a hundred men of the city fell in.

Detail pass: sculpted from scratch (it was the Gorgon's kit on stacked-ball legs, beside a small crater).
- Body: a fighting bull, all hump and forequarter, on braced hind legs with the left forehoof raised to stamp;
  shoulder, triceps, haunch and gaskin muscles, dewlap, tendons, cloven hooves with dewclaws, a lashing tail.
- Coat: Mesopotamian spiral curls over the poll, neck, hump and chest, as on Assyrian gate bulls; combed hair behind.
- Head: lowered and turned to its left, bellowing, with long ringed horns and the eight-pointed star of Ishtar.
- Base: the brick paving of Uruk torn open by the steam from its nostrils, which rolls up out of the chasm in scrolls; the pavement heaves and tilts along the
  chasm, two men hang from its edge and a third falls in head first. Behind stands a broken length of the city wall, with stepped
  merlons and cone mosaic. The city is at a smaller scale than the bull: it is the size of the myth.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter, label
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.thunderbird import _limb
from detailed.undead import Tube, spline

META = {"name": "Bull of Heaven", "diam": 50.0, "size": "L", "height": 31.0, "color": (150, 104, 72)}
TAGS = {"category": "monster", "race": "bull of heaven", "creature_type": "celestial", "role": "brute",
        "weapons": ["gore", "hooves", "breath"], "gear": [], "armor": "none",
        "features": ["horns", "hump", "curled coat", "cloven hooves", "tail tuft", "breath", "chasm", "city wall"],
        "pose": "stamping, head lowered, snorting a chasm open"}
HEAD_TOP = None
HS = 1.22     # size of the head
LEDGE = 3.4   # height of the paving above the base top
FLOOR = 1.7   # z of the chasm floor, inside the base
BACK = 1.9    # the bull stands this far back from the middle of the base
FEET = {("f", 1): (4.6, -9.6, 4.6), ("f", -1): (-4.3, -6.6, 0.0), ("h", 1): (4.7, 12.2, 0.0), ("h", -1): (-4.7, 8.2, 0.0)}
RIFT = np.array([(-21.5, -10.5, 1.2), (-14.5, -11.6, 1.9), (-8.0, -14.8, 2.8), (0.0, -16.0, 4.0), (7.0, -14.6, 4.6), (12.0, -8.8, 3.6),
                 (13.4, -1.6, 2.6), (17.0, 4.6, 1.7), (17.6, 10.5, 0.7), (21.5, 15.0, 0.4)])  # x, y, half-width


# ---------------------------------------------------------------- ground
def _rift(X, Y):
    """Distance to the lip of the chasm (negative inside)."""
    best = None
    for a, b in zip(RIFT[:-1], RIFT[1:]):
        d = b[:2] - a[:2]
        t = np.clip(((X - a[0]) * d[0] + (Y - a[1]) * d[1]) / float(d @ d), 0, 1)
        v = np.hypot(X - a[0] - d[0] * t, Y - a[1] - d[1] * t) - (a[2] + (b[2] - a[2]) * t)
        best = v if best is None else np.minimum(best, v)
    return best


def _side(X, Y):
    """Positive on the outer side of the chasm (front and left), negative on the bull's side."""
    best = side = None
    for a, b in zip(RIFT[:-1], RIFT[1:]):
        d = b[:2] - a[:2]
        t = np.clip(((X - a[0]) * d[0] + (Y - a[1]) * d[1]) / float(d @ d), 0, 1)
        v = np.hypot(X - a[0] - d[0] * t, Y - a[1] - d[1] * t)
        c = (d[1] * (X - a[0]) - d[0] * (Y - a[1])) / np.hypot(*d)
        side = c if best is None else np.where(v < best, c, side)
        best = v if best is None else np.minimum(best, v)
    return side


def _ground(f, H, R_top, seed):
    rng = np.random.default_rng(seed)
    g = H + LEDGE
    i0 = np.zeros(3, int)
    i1 = f.n.copy()
    i1[2] = int((g + 3.0 - f.lo[2]) / f.h)
    X, Y, Z = f.grid(i0, i1)
    x, y = np.broadcast_arrays(X[:, :, 0], Y[:, :, 0])
    lip = _rift(x, y) + 0.45 * Noise2(1.7, seed)(x, y) + 0.25 * Noise2(0.7, seed + 1)(x, y)
    # blocks of paving, heaved and tilted near the chasm
    c = np.arange(-27, 28, 6.4)
    pts = np.array([(a, b) for a in c for b in c]) + rng.uniform(-2.3, 2.3, (len(c) ** 2, 2))
    q = np.stack([x.ravel(), y.ravel()], 1)
    dd, ii = cKDTree(pts).query(q, k=2)
    cell, gap = ii[:, 0].reshape(x.shape), (dd[:, 1] - dd[:, 0]).reshape(x.shape)
    foot = np.min([np.hypot(x - p[0], y - BACK - p[1]) for k, p in FEET.items() if p[2] == 0], 0)
    calm = np.clip((foot - 1.9) / 1.6, 0, 1)
    heave = np.clip(1 - _rift(x, y) / 9.0, 0, 1) * calm
    tilt = rng.uniform(-0.2, 0.2, (len(pts), 2))
    off = rng.uniform(-0.2, 0.75, len(pts))
    top = heave * (off[cell] + tilt[cell, 0] * (x - pts[cell, 0]) + tilt[cell, 1] * (y - pts[cell, 1]))
    crack = np.clip(1 - gap / 0.55, 0, 1) * np.clip(1.25 - _rift(x, y) / 12.0, 0, 1) * calm
    # bricks in running bond
    a = math.radians(24)
    u, v = x * math.cos(a) + y * math.sin(a), -x * math.sin(a) + y * math.cos(a)
    row = np.floor(v / 1.75)
    uu = u / 3.3 + 0.5 * (row % 2)
    col = np.floor(uu)
    ju, jv = np.abs(uu - col - 0.5) * 3.3, np.abs(v / 1.75 - row - 0.5) * 1.75
    edge = np.minimum(1.65 - ju, 0.875 - jv)
    lot = np.random.default_rng(seed + 3).uniform(0, 1, (64, 64))[(row.astype(int) % 64), (col.astype(int) % 64)]
    top = top + 0.13 * (lot - 0.5) - 0.3 * np.clip(1 - edge / 0.24, 0, 1) - 0.9 * crack
    top = top - np.where((lot > 0.88) & (calm > 0.99), 0.45, 0)  # bricks missing
    top = top + 0.05 * Noise2(0.6, seed + 4)(x, y)
    top = gaussian_filter(top, 0.35 if config.QUALITY == "print" else 0.3)  # no saw teeth at the brick edges
    outer = np.clip((_side(x, y) + 0.5) / 1.0, 0, 1)  # the city side has dropped, and leans away from the bull
    top = top - outer * (1.7 + 0.10 * np.clip(_rift(x, y), 0, 6))
    # chasm walls and the broken outer edge, stepped along the courses of the fill
    r = np.hypot(x, y)
    rim = r - 22.3 + 0.6 * Noise2(3.0, seed + 5)(x, y) + 0.3 * Noise2(1.0, seed + 6)(x, y)
    n3 = Noise3(1.5, seed + 7)
    bed = np.sin((Z + 0.35 * Noise2(4.0, seed + 8)(x, y)[:, :, None]) * 2 * math.pi / 1.25)
    rough = 0.2 * bed * np.clip(0.55 + Noise2(3.0, seed + 9)(x, y), 0, 1)[:, :, None] + 0.4 * n3(X, Y, Z)
    depth = np.clip((g - Z) / (g - FLOOR), 0, 1)
    hole = np.maximum(lip[:, :, None] + 0.9 * depth ** 1.5 + rough, FLOOR + 0.3 + 0.4 * n3(X, Y, Z * 0) - Z)
    d = np.maximum(Z - (g + top[:, :, None]), rim[:, :, None] - 0.9 * depth + rough)
    d = np.minimum(d, np.maximum(Z - (H - 0.12), r[:, :, None] - (R_top - 0.15)))
    d = smax(d, -hole, 0.12)
    d = np.minimum(d, np.maximum(np.maximum(Z - (H - 0.12), r[:, :, None] - (R_top - 0.15)), (R_top - 1.3) - r[:, :, None]))  # the rim stays whole
    sl = tuple(slice(0, n) for n in i1)
    f.d[sl] = np.minimum(f.d[sl], (d * 0.85).astype(np.float32))


def _rubble(f, H, seed):
    """Bricks thrown out along the lip, and slabs wedged in the chasm."""
    rng = np.random.default_rng(seed + 20)
    g = H + LEDGE
    for x, y, z in ((-9.5, -11.6, 0.4), (-13.6, -12.0, 0.3), (-1.6, -11.6, 0.3), (9.4, -3.0, 0.5), (18.0, -3.4, 0.4), (17.4, -5.8, 0.3), (10.6, 4.6, 0.3), (16.8, 9.8, 0.3),
                    (-15.5, 2.4, 0.4), (-12.2, 4.8, 0.35), (-14.4, 5.6, 0.9), (13.8, -13.4, 0.4), (-8.4, 16.6, 0.4), (-10.6, 14.9, 0.4), (6.0, 17.6, 0.3)):
        p = f.surface_point((x, y, 1.6), (0, 0, 1), t_max=8.0)
        f.add(Box((x, y, (g if p is None else p[2]) + z - 0.1), (1.45, 0.78, 0.55), 0.14, rot_matrix(*rng.uniform(-24, 24, 2), rng.uniform(0, 180))), k=0.06)
    for x, y, z, s in ((-6.0, -16.4, -3.0, 1.5), (7.4, -15.2, -3.6, 1.7), (12.2, -7.4, -3.2, 1.5), (-11.0, -15.6, -2.6, 1.2), (13.4, -0.6, -3.6, 1.3)):
        f.add(Box((x, y, g + z), (s, s * 0.8, 0.7), 0.12, rot_matrix(rng.uniform(20, 45), rng.uniform(-30, 30), rng.uniform(0, 180))), k=0.1)


def _wall(f, H, seed):
    """A broken length of the wall of Uruk: buttressed, with stepped merlons and bands of cone mosaic."""
    g = H + LEDGE
    fp = config.fdm_pick
    c, R = np.array([-15.3, 6.6, g]), rot_matrix(0, 0, -56)
    n = Noise2(1.9, seed + 30)
    n3 = Noise3(0.8, seed + 31)

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        u, v = R[0, 0] * dx + R[1, 0] * dy, R[0, 1] * dx + R[1, 1] * dy
        u, v, z = np.broadcast_arrays(u, v, Z - c[2])
        # niches between the buttresses
        p = np.abs((u + 20) / 4.2 - np.floor((u + 20) / 4.2) - 0.5) * 4.2
        half = 1.75 - 0.5 * np.clip((p - 1.05) / 0.2, 0, 1) * np.clip((7.0 - z) / 0.15, 0, 1) - 0.028 * z
        # courses of brick
        cz = z / 0.95
        row = np.floor(cz)
        s = u / 2.1 + 0.5 * (row % 2)
        j = np.minimum((0.5 - np.abs(cz - row - 0.5)) * 0.95, (0.5 - np.abs(s - np.floor(s) - 0.5)) * 2.1)
        plain = z < 4.9
        half = half - 0.16 * np.clip(1 - j / 0.2, 0, 1) * plain
        # cone mosaic: studs in a staggered grid
        a, b = u / 0.95, (z - 4.95) / 0.95
        rb = np.floor(b)
        a = a + 0.5 * (rb % 2)
        stud = np.hypot((a - np.floor(a) - 0.5) * 0.95, (b - rb - 0.5) * 0.95)
        half = half + (0.24 * np.sqrt(np.clip(1 - (stud / 0.42) ** 2, 0, 1)) - 0.08) * ((z >= 4.95) & (z < 6.85))
        half = half + 0.3 * np.clip(np.minimum(z - 6.8, 7.8 - z) / 0.2, 0, 1)  # string course
        # stepped merlons
        m = np.abs((u + 20) / 4.2 - np.floor((u + 20) / 4.2) - 0.5) * 4.2
        crown = 8.7 + 1.1 * (m < 1.55) + 1.1 * (m < 1.0) + 1.0 * (m < 0.5)
        broken = np.interp(u, [-6.2, -4.4, -2.6, 0.4, 2.2, 3.6, 5.2, 6.4], [13, 13, 13, 12.4, 8.6, 6.4, 3.4, 1.2]) + 0.7 * np.floor(2 * n(u, z * 0)) * 0.5
        jag = np.maximum(z - broken - 0.35 * n3(u, v, z), 0.6 * (z - crown))
        d = np.maximum(np.abs(v) - half, np.maximum(z - crown, jag))
        return np.maximum(np.maximum(d, np.abs(u) - 6.4), -z - 1.4) * 0.8 + 0.03 * n3(X, Y, Z)
    f.add(Func(fn, c - (7.2, 7.2, 1.4), c + (7.2, 7.2, 12.8)), k=fp(0.06, 0.06))


# ---------------------------------------------------------------- the bull
def _claws(f, so, ax, front, r):
    """Cloven hoof: two claws side by side, sole centre `so`, ax up the pastern, front to the toe."""
    ax = _n(ax)
    front = _n(front - ax * float(front @ ax))
    M = np.stack([np.cross(front, ax), front, ax], 1)
    h = 1.9 * r

    def fn(X, Y, Z):
        dx, dy, dz = X - so[0], Y - so[1], Z - so[2]
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        q = np.clip(z / h, 0, 1)
        y = y + 0.5 * r * q
        ax_ = np.abs(x)
        lobe = np.sqrt(((ax_ - 0.56 * r - 0.1 * r * np.clip(y / r, 0, 1)) / 0.62) ** 2 + (y / 1.3) ** 2)
        d = (lobe - r * (1.0 - 0.18 * q)) * 0.62 - 0.07 * r * np.clip(1 - np.abs(q - 0.9) / 0.12, 0, 1)
        d = d + 0.03 * np.clip(1 - np.abs(q * 4 - np.round(q * 4)) / 0.16, 0, 1) * (q < 0.8)  # growth rings
        return smax(d, np.maximum(-z, z - h), 0.18) * 0.9
    f.add(Func(fn, so - 2.6 * r, so + 2.6 * r), k=0.12)
    for sx in (-1, 1):
        a = so + M @ np.array([sx * 0.62 * r, -1.2 * r, 2.05 * r])
        f.add(_limb([a, a + M @ np.array([0, -0.32 * r, -0.5 * r])], [0.48, 0.42], 2), k=0.12)  # dewclaws


BY = np.array([-10.5, -8.0, -5.0, -1.5, 2.5, 6.0, 9.5, 12.5, 14.8, 15.9])
BT = np.array([25.0, 27.2, 28.0, 25.6, 22.8, 21.9, 22.6, 22.4, 20.6, 18.2])
BB = np.array([10.6, 8.3, 7.6, 8.0, 8.9, 10.0, 11.3, 12.4, 14.2, 16.6])
BW = np.array([3.6, 5.0, 5.7, 6.0, 6.0, 5.5, 5.3, 4.9, 3.7, 1.4])


def _bend(y):
    return 0.011 * (y - 2.0) ** 2


def _bull(f, g):
    fp = config.fdm_pick
    S = lambda x, y, z: np.array([x + _bend(y), y, g + z], float)  # noqa: E731
    ops = []
    A = lambda pts, rs, k=0.6, n=6: ops.append(("add", _limb(pts, rs, n), k))  # noqa: E731
    E = lambda c, r, R=None, k=0.8: ops.append(("add", Ellipsoid(c, r, R), k))  # noqa: E731
    ys = np.linspace(BY[0], BY[-1], 160)
    T_, B_, W_ = (PchipInterpolator(BY, a)(ys) for a in (BT, BB, BW))

    def trunk(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        t, b, w = (np.interp(Y, ys, a) for a in (T_, B_, W_))
        zc = g + b + (t - b) * 0.46
        x, z = np.abs(X - _bend(Y)), Z - zc
        h = np.where(z > 0, g + t - zc, zc - g - b)
        w = w * np.where(z > 0, 1 - 0.16 * np.clip(z / h, 0, 1), 1.0)
        k0 = np.sqrt((x / w) ** 2 + (z / h) ** 2)
        k1 = np.sqrt((x / w ** 2) ** 2 + (z / h ** 2) ** 2) + 1e-6
        return smax(k0 * (k0 - 1) / k1, np.maximum(Y - BY[-1], BY[0] - Y), 1.2) * 0.75
    ops.append(("add", Func(trunk, (-6.5, BY[0], g + 6.5), (9.0, BY[-1], g + 28.5)), 0))
    # ---- shoulder, chest and haunch
    for sx in (-1, 1):
        A([S(sx * 2.2, -4.4, 25.4), S(sx * 4.6, -5.4, 20.6), S(sx * 5.0, -7.6, 15.4)], [1.7, 2.3, 2.0], 0.8)  # shoulder blade
        A([S(sx * 5.0, -7.6, 15.2), S(sx * 5.4, -4.4, 12.8)], [2.0, 1.8], 0.6)  # upper arm
        E(S(sx * 5.0, -3.2, 15.4), (1.8, 2.6, 3.2), rot_matrix(-28, 0, 0), 0.6)  # triceps
        E(S(sx * 2.1, -9.2, 13.0), (2.4, 2.2, 3.8), rot_matrix(14, 0, 0), 0.7)  # breast
        A([S(sx * 3.2, 7.6, 21.2), S(sx * 4.8, 7.2, 18.4)], [1.2, 1.3], 1.4)  # hook bone
        E(S(sx * 4.0, 10.4, 17.6), (2.2, 4.4, 4.8), rot_matrix(18, 0, 0), 1.5)  # haunch
        A([S(sx * 1.7, 13.4, 21.0), S(sx * 1.9, 15.2, 19.6)], [1.2, 1.0], 1.2)  # pin bone
        for a in range(5):  # a trace of ribs
            y = -0.4 + 1.55 * a
            ops.append(("sub", _limb([S(sx * 6.4, y, 18.0), S(sx * 6.75, y + 0.6, 15.0), S(sx * 6.0, y + 0.3, 11.6)], [0.25, 0.42, 0.25]), 0.7))
    A([S(0, -11.4, 14.6), S(0, -10.2, 10.0), S(0, -7.0, 7.0), S(0, -3.5, 7.2)], [0.9, 1.2, 1.3, 0.8], 0.9)  # dewlap and brisket
    # ---- legs
    hooves = []
    for (fh, sx), (x, y, z) in FEET.items():
        so = np.array([x, y, g + z])
        if fh == "f":
            el = S(sx * 4.9, -4.4, 12.2)
            kn, fl = (S(5.2, -9.8, 11.0), np.array([4.9, -8.2, g + 6.5])) if z else (np.array([x - 0.3, y - 0.3, g + 6.9]), np.array([x, y + 0.5, g + 2.7]))
            up = fl - so if not z else np.array([0.1, 0.62, 0.9])
            A([el + (0, 0, 1.4), el * 0.6 + kn * 0.4, kn], [2.5, 1.95, 1.35], 0.8)  # forearm
            A([el + (sx * 0.7, -0.4, 0), el * 0.5 + kn * 0.5 + (sx * 0.6, 0, 0.1)], [1.3, 0.8], 0.4)
            E(kn, (1.4, 1.42, 1.6), None, 0.6)
            A([kn, fl], [1.25, 1.08], 0.5)
            bk = np.array([0, 1.0, 0.0]) if not z else np.array([0, 0.75, -0.6])
            A([kn + bk * 0.8 + (fl - kn) * 0.15, fl + bk * 0.85], [0.6, 0.62], 0.2)  # tendon
        else:
            hip = S(sx * 3.7, 9.6, 17.6)
            st = np.array([sx * 5.5 + 1.0 * (sx > 0) * 0.3, y * 0.45 + 2.4, g + 12.6])
            hk = np.array([x, y + 1.7, g + 7.7])
            fl = np.array([x, y + 0.7, g + 2.7])
            up = fl - so
            A([hip, (hip + st) / 2 + (sx * 0.5, 0.8, 0), st], [3.4, 3.0, 2.0], 1.5)  # thigh
            A([hip + (0, 3.0, -0.6), np.array([x, y * 0.6 + 5.6, g + 13.0]), hk + (0, 0.2, 2.2)], [2.2, 1.9, 0.9], 0.7)  # hamstrings
            A([st, st * 0.55 + hk * 0.45, hk], [1.95, 1.85, 1.2], 0.6)  # gaskin
            A([hk + (0, 0.7, 3.0), hk + (0, 1.2, 0.5)], [0.7, 0.75], 0.25)  # hamstring tendon
            A([st + (0, 0, 0.4), S(sx * 4.4, 4.2, 12.6), S(sx * 3.4, 2.0, 11.0)], [1.4, 1.3, 1.0], 1.1)  # fold of the flank
            E(st + (sx * 0.2, -0.6, 0.1), (1.2, 1.1, 1.5), None, 0.6)
            E(hk + (0, 0.2, 0), (1.35, 1.65, 1.5), None, 0.35)
            A([hk, fl], [1.2, 1.05], 0.3)
            A([hk + (0, 1.0, -0.8), fl + (0, 0.8, 0.3)], [0.6, 0.62], 0.2)
        E(fl, (1.32, 1.35, 1.3), None, 0.25)
        A([fl, so + _n(up) * 1.7], [1.1, 1.2], 0.2, 3)
        hooves.append((so, up, np.array([0, -1.0, 0]) if not z else np.array([0.05, -0.9, 0.62])))
    # ---- neck
    poll = np.array([2.6, -12.6, g + 21.6])
    fwd = _n(np.array([0.34, -0.60, -0.72]))
    crest = [S(0, -4.0, 26.6), S(0, -8.4, 26.6), poll + (-0.3, 1.8, 0.9), poll + (0.1, 0.2, 0.7)]
    under = [S(0, -7.0, 10.0), S(0, -10.8, 12.0), poll + (-0.3, 0.2, -8.0), poll + fwd * 3.6 + (0, 1.2, -3.2)]
    C, U = np.array(spline(crest, 6)), np.array(spline(under, 6))
    for i in range(0, len(C), 2):
        t = i / (len(C) - 1)
        c, a = (C[i] + U[i]) / 2, C[i] - U[i]
        r = np.linalg.norm(a) / 2
        a = _n(a)
        sd = _n(np.array([1.0, 0.42 * t, 0]))
        w = _n(np.cross(sd, a))
        E(c, (5.0 - 2.1 * t, r, 2.6), np.stack([np.cross(a, w), a, w], 1), 1.2)
    # ---- head
    L = 10.4 * HS
    side = _n(np.cross((0, 0, 1.0), fwd))
    side = side if side[0] > 0 else -side
    side = _n(side + np.array([0, 0, 0.10]))
    up = np.cross(side, -fwd)
    up = up if up[2] > 0 else -up
    hR = np.stack([side, -fwd, up], 1)
    P = lambda t, x=0.0, z=0.0: poll + fwd * L * t + (side * x + up * z) * HS  # noqa: E731
    jaw = rot_matrix(11, 0, 0)
    J = lambda t, x=0.0, z=0.0: P(0.22, 0, -1.8) + hR @ (jaw @ np.array([x * HS, -(t - 0.22) * L, (z + 1.8) * HS]))  # noqa: E731
    # head parts are drawn at unit size and scaled by HS
    EH = lambda c, r, R=None, k=0.8: E(c, np.array(r) * HS, R, k)  # noqa: E731
    AH = lambda pts, rs, k=0.6: A(pts, np.array(rs) * HS, k)  # noqa: E731
    EllH = lambda c, r, R: Ellipsoid(c, np.array(r) * HS, R)  # noqa: E731
    _limH = lambda pts, rs: _limb(pts, np.array(rs) * HS)  # noqa: E731
    EH(P(0.1), (2.75, 2.5, 2.3), hR, 0.8)
    EH(P(0.2, 0, 0.5), (2.35, 3.0, 1.75), hR, 0.6)  # broad forehead
    AH([P(0.25, 0, 0.35), P(0.55, 0, 0.35), P(0.82, 0, 0.0)], [1.95, 1.6, 1.55], 0.5)
    EH(P(0.9, 0, -0.3), (2.05, 1.35, 1.35), hR, 0.45)  # muzzle
    AH([J(0.26, 0, -2.5), J(0.6, 0, -2.2), J(0.88, 0, -2.0)], [1.5, 1.05, 0.95], 0.4)
    EH(J(0.92, 0, -2.0), (1.4, 1.0, 0.8), hR @ jaw, 0.3)  # chin
    for sx in (-1, 1):
        EH(P(0.27, sx * 1.35, -1.5), (1.15, 2.4, 2.2), hR, 0.4)  # cheek
        AH([P(0.14, sx * 1.9, 1.15), P(0.27, sx * 2.05, 1.6), P(0.4, sx * 1.7, 1.1)], [0.45, 0.5, 0.3], 0.4)  # brow
        AH([P(0.36, sx * 1.95, -0.2), P(0.62, sx * 1.35, -0.35)], [0.5, 0.2], 0.5)  # cheekbone
        AH([P(0.83, sx * 0.75, 0.85), P(0.93, sx * 1.25, 0.75), P(0.975, sx * 1.55, 0.1)], [0.5, 0.62, 0.5], 0.15)  # flared nostril
        ops.append(("sub", EllH(P(0.965, sx * 1.02, 0.25), (0.5, 0.75, 0.52), hR @ rot_matrix(20, 0, 0)), 0.1))
    for sx in (-1, 1):  # eyes, last: a socket, the ball in it, and heavy lids
        ops.append(("sub", EllH(P(0.31, sx * 3.0, 0.3), (0.75, 1.3, 1.0), hR), 0.25))
        E(P(0.31, sx * 2.25, 0.3), np.array((0.72, 0.95, 0.8)) * HS, hR, 0.03)
        AH([P(0.2, sx * 2.35, 0.6), P(0.29, sx * 2.55, 1.15), P(0.4, sx * 2.2, 0.75)], [0.2, 0.27, 0.2], 0.08)
        AH([P(0.2, sx * 2.3, -0.1), P(0.31, sx * 2.45, -0.62), P(0.4, sx * 2.15, -0.1)], [0.18, 0.22, 0.18], 0.08)
    ops.append(("sub", _limH([P(0.52, 0, -1.55), P(0.75, 0, -1.8), P(1.0, 0, -2.1)], [0.35, 0.72, 0.95]), 0.2))  # mouth
    AH([P(0.36, 0, -1.2), P(0.45, 0, -1.6), J(0.5, 0, -2.0)], [1.6, 1.4, 1.2], 0.4)  # corner of the mouth
    AH([J(0.5, 0, -1.6), J(0.72, 0, -1.25), J(0.87, 0, -1.2)], [0.7, 0.62, 0.5], 0.05)  # tongue
    # ---- ears
    for sx in (-1, 1):
        ea, eb = P(0.1, sx * 2.5, 0.0), P(0.12, sx * 6.0, -0.9)
        d = _n(eb - ea)
        face = _n(fwd * 0.75 + up * 0.35 - d * 0.2)
        face = _n(face - d * float(face @ d))
        eR = np.stack([np.cross(d, face), face, d], 1)
        t = fp(0.5, 0.66)
        ops += [("add", EllH((ea + eb) / 2, (1.15, t, 2.1), eR), 0.3), ("sub", EllH((ea + eb) / 2 + face * (t * HS + 0.12) + d * 0.2, (0.62, 0.4, 1.35), eR), 0.1)]
    f.apply_ops(ops)
    for h in hooves:
        _claws(f, *h, 1.42)
    return {"P": P, "J": J, "hR": hR, "up": up, "fwd": fwd, "side": side, "poll": poll, "S": S}


def _hide(f, g, info, seed):
    """Combed hair over the hindquarters and legs (engraved into the surface of the body)."""
    X, Y, Z = f.grid()
    i = np.nonzero(np.abs(f.d) < 0.4)
    x, y, z = (np.broadcast_to(a, f.d.shape)[i] for a in (X, Y, Z))
    zz = z - g
    n1, n2 = Noise3(1.0, seed + 40), Noise3(1.0, seed + 41)
    leg = np.clip((12.0 - zz) / 3.0, 0, 1)
    warp = 0.7 * Noise3(5.0, seed + 42)(x, y, z)
    a = n1(x / 0.34, (y / 2.4 + warp), (zz + 0.35 * y) / 0.46)  # along the flank
    b = n2(x / 0.4, y / 0.42, zz / 2.2)  # down the legs
    on = np.clip((zz - 2.6) / 0.6, 0, 1)
    hd = (np.stack([x, y, z], 1) - info["poll"]) @ info["fwd"]
    on = on * (1 - 0.7 * np.clip(hd / 2.0, 0, 1))  # short hair on the face
    f.d[i] += (0.075 * on * ((1 - leg) * a + leg * b)).astype(np.float32)


def _curl(p, n, up, r, hand, h):
    """A flattened lock wound into a spiral, lying on the surface at p."""
    n = _n(n)
    v = _n(up - n * float(up @ n))
    u = np.cross(v, n) * hand

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        a, b, c = (dx * e[0] + dy * e[1] + dz * e[2] for e in (u, v, n))
        rho = np.sqrt(a * a + b * b)
        th = np.arctan2(b, a)
        s = rho / 0.74 - th / (2 * math.pi)
        groove = np.abs(s - np.round(s)) * 2  # 1 in the furrow
        top = h * np.sqrt(np.clip(1 - (rho / r) ** 2 * 0.8, 0, 1)) + 0.16 - 0.3 * np.clip((groove - 0.42) / 0.58, 0, 1)
        top = top + 0.2 * np.clip(1 - rho / 0.42, 0, 1)
        return smax(rho - r, np.maximum(c - top, -c - 0.7), 0.14) * 0.72
    m = r + h + 0.4
    return Func(fn, p - m, p + m)


def _curls(f, g, info, rng):
    """Rows of curls from the brow over the neck, hump and chest, thinning out behind the shoulder."""
    P, hR, poll = info["P"], info["hR"], info["poll"]
    m = f.to_manifold().to_mesh()
    V = np.asarray(m.vert_properties)[:, :3].astype(float)
    F = np.asarray(m.tri_verts)
    c = V[F].mean(1)
    N = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    ar = np.linalg.norm(N, axis=1) + 1e-12
    N /= ar[:, None]
    hl = (c - poll) @ hR  # head coordinates: side, back, up
    z = c[:, 2] - g
    t = -hl[:, 1] / (10.4 * HS)
    ja, jb = info["J"](0.1, 0, -2.3), info["J"](1.0, 0, -2.0)
    s_ = np.clip((c - ja) @ (jb - ja) / float((jb - ja) @ (jb - ja)), 0, 1)
    off_jaw = np.linalg.norm(c - ja - s_[:, None] * (jb - ja), axis=1)
    neck = (c[:, 1] < -1.2 - 0.2 * (24 - z)) & (z > 7.2) & ((t < 0.0) | (hl[:, 2] < -5.2)) & (off_jaw > 3.3) & (np.abs(c[:, 0] - _bend(c[:, 1])) < 8.0)
    # keep the forearms and elbows bare
    neck &= ~((z < 13.6) & (np.abs(c[:, 0] - _bend(c[:, 1])) > 3.6))
    brow = (t >= 0.0) & (t < 0.2) & (hl[:, 2] > 0.7) & (np.abs(hl[:, 0]) < 2.2)
    keep = np.nonzero(neck | brow)[0]
    kt = cKDTree(c)
    got, rad = np.zeros((0, 3)), np.zeros(0)
    for big, small, tries in ((1.16, 0.86, 14000), (0.95, 0.72, 9000), (0.72, 0.66, 9000)):  # large curls first, small ones in the gaps
        for i in rng.choice(keep, tries, p=ar[keep] / ar[keep].sum()):
            r = small if t[i] > -0.05 else big
            if len(got) and np.min(np.linalg.norm(got - c[i], axis=1) - (rad + r) * 0.9) < 0:
                continue
            got, rad = np.vstack([got, c[i]]), np.append(rad, r)
    for j, (p, r) in enumerate(zip(got, rad)):
        nb = kt.query_ball_point(p, 0.9)
        nn = _n((N[nb] * ar[nb][:, None]).sum(0))
        f.add(_curl(p, nn, np.array([0, 0.5, 1.0]), r, 1 if p[0] > _bend(p[1]) else -1, 0.34), k=0.05)


def _horns(f, info):
    P = info["P"]
    for sx in (-1, 1):
        a = P(0.06, sx * 1.9, 1.5)
        s, u, w = info["side"] * sx, np.array([0, 0, 1.0]), np.array([0.1, -0.99, 0.0])
        pts = [a, a + s * 3.4 - u * 0.2 + w * 0.3, a + s * 7.0 + u * 0.6 + w * 1.6, a + s * 9.4 + u * 3.6 + w * 3.4, a + s * 9.2 + u * 7.8 + w * 4.8]
        Q = np.array(spline(pts, 14))
        t = np.linspace(0, 1, len(Q))
        r = 1.7 * (1 - t ** 1.7) ** 0.9 + config.fdm_pick(0.34, 0.52) * t
        r = np.where(t < 0.55, r + 0.13 * np.sin(t * 2 * math.pi / 0.062) * np.clip((0.55 - t) / 0.12, 0, 1), r)
        f.add(Tube(Q, r, exact=True), k=0.12)
        f.add(_limb([a - s * 0.3, a + s * 0.9 + u * 0.15], [2.0, 1.95], 3), k=0.2)  # skin at the root


def _star(f, info):
    """The eight-pointed star of Ishtar on the forehead."""
    hR = info["hR"]
    P = info["P"]
    o0 = P(0.33, 0, 0)
    o = f.surface_point(o0, info["up"], t_max=6)
    n = _n(info["up"] + info["fwd"] * 0.12)
    v = _n(info["fwd"] - n * float(info["fwd"] @ n))
    u = np.cross(v, n)

    def fn(X, Y, Z):
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        a, b, c = (dx * e[0] + dy * e[1] + dz * e[2] for e in (u, v, n))
        rho, th = np.sqrt(a * a + b * b), np.arctan2(b, a)
        fold = (np.abs(((th / (math.pi / 4) + 0.5) % 1) - 0.5)) * math.pi / 4
        ray = rho * np.sin(fold) - 0.56 * (1 - rho * np.cos(fold) / 2.0)
        star = np.minimum(np.maximum(ray, c - 0.62), np.maximum(rho - 2.05, c - 0.2))  # rays in relief on a disc
        boss = np.sqrt(a * a + b * b + (c - 0.5) ** 2) - 0.5
        return np.maximum(np.minimum(star, boss), -c - 0.8) * 0.8
    f.add(Func(fn, o - 2.2, o + 2.2), k=0.04)


def _tail(f, info, rng):
    S = info["S"]
    pts = [S(0, 14.2, 21.0), S(0.0, 16.6, 22.4), S(-0.8, 18.4, 20.4), S(-1.8, 18.6, 16.6), S(-0.6, 18.0, 13.0), S(2.0, 18.0, 11.4), S(4.0, 18.0, 13.2)]
    f.add(_limb(pts, [1.5, 1.15, 0.95, 0.85, 0.8, 0.8, 0.85], 8), k=0.4)
    e, d = pts[-1], _n(np.array([0.35, -0.05, 1.0]))
    for j in range(16):
        a = 2.4 * j
        q = math.sqrt((j + 0.5) / 16)
        o = np.array([math.cos(a), math.sin(a) * 0.8, 0]) * q
        L = 5.4 * (1.05 - 0.35 * q) * rng.uniform(0.9, 1.1)
        Q = np.array(spline([e - d * 0.9 + o * 0.3, e + d * L * 0.35 + o * 1.35, e + d * L * 0.72 + o * 1.25 + (0.5, 0, 0), e + d * L + o * 0.6 + (1.7, -0.2, 0)], 6))
        t = np.linspace(0, 1, len(Q))
        f.add(Tube(Q, np.maximum(0.62 * (1 - t ** 3), config.fdm_pick(0.3, 0.5)), exact=True), k=0.12)
    f.add(_limb([e, e + d * 2.0, e + d * 3.6 + (0.5, 0, 0)], [0.9, 1.2, 0.7]), k=0.2)


def _breath(f, muzzle, seed):
    """Two blasts of steam from the nostrils, streaming down into the chasm and rolling up in scrolls from its floor."""
    rng = np.random.default_rng(seed + 60)
    for sx, a in zip((-1, 1), muzzle):
        b = np.array([a[0] + sx * 2.2 - 0.6, -16.4 + 0.4 * sx, FLOOR + 0.4])
        w = b - a

        def fn(X, Y, Z, a=a, b=b, w=w, sx=sx):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            t = np.clip((Z - a[2]) / w[2], 0, 1)
            bow = np.sin(math.pi * t)
            x, y = X - a[0] - w[0] * t ** 1.5 - 0.35 * np.sin(5.5 * t + sx), Y - a[1] - w[1] * t + 0.7 * bow
            r_, an = np.hypot(x, y), np.arctan2(y, x)
            rad = 0.78 + 1.25 * t ** 1.2 + 0.9 * np.clip((t - 0.72) / 0.28, 0, 1) ** 2
            ph = an + sx * 2.6 * t
            soft = 0.19 * np.cos(4 * ph + 1.2 * np.sin(3 * t * math.pi)) + 0.07 * np.cos(7 * ph - 5 * t)
            return smax(r_ - rad * (1 + soft * np.clip(t * 4, 0, 1)), np.maximum(b[2] - Z, Z - a[2] - 0.3), 0.3) * 0.75
        f.add(Func(fn, np.minimum(a, b) - (3.6, 3.6, 0), np.maximum(a, b) + (3.6, 3.6, 0.4)), k=0.15)
        scrolls = []
        for j in range(9):  # scrolls rolling up from the floor of the chasm, over its lip
            an = 2 * math.pi * j / 9 + 0.3 * sx
            scrolls.append((b + (0, 0, 1.3 + rng.uniform(0, 1.3)), np.array([math.cos(an), 0.85 * math.sin(an), 0.0]), 2.9, rng.uniform(1.2, 1.65)))
        for c, o, out, rad in scrolls:
            q = c + o * out
            f.add(Sphere(q, rad), k=0.35)
            nn = _n(o * 0.75 + (0, -0.55, 0.45))  # the scrolls face the viewer
            f.add(_curl(q + nn * (rad - 0.4), nn, np.array([0, 0, 1.0]), rad * 0.95, 1 if o[0] > 0 else -1, 0.34), k=0.1)


# ---------------------------------------------------------------- the men of Uruk
def _man(f, o, R, s, head, hands, feet, knees=None):
    """A small man. Points are local (x his left, y behind him, z up), pelvis at the origin."""
    fp = config.fdm_pick
    W = lambda q: o + R @ (np.asarray(q, float) * s)  # noqa: E731
    r = lambda v: max(v * s, fp(0.38, 0.55))  # noqa: E731
    f.add(_limb([W((0, 0, 0)), W((0, -0.05, 1.5)), W((0, 0, 2.7))], [r(0.72), r(0.66), r(0.85)]), k=0.1)
    f.add(_limb([W((-0.85, 0, 2.95)), W((0.85, 0, 2.95))], [r(0.48)] * 2, 2), k=0.2)
    h = W(head)
    f.add(_limb([W((0, 0, 3.1)), h], [r(0.36), r(0.36)], 2), k=0.12)
    f.add(Ellipsoid(h, np.array((0.62, 0.72, 0.82)) * s, R), k=0.08)
    f.add(Ellipsoid(h + R @ np.array([0, -0.45, -0.6]) * s, np.array((0.42, 0.36, 0.65)) * s, R), k=0.08)  # beard
    f.add(Ellipsoid(h + R @ np.array([0, 0.1, 0.32]) * s, np.array((0.8, 0.85, 0.42)) * s, R), k=0.04)  # cap
    for sx, hand in zip((-1, 1), hands):
        sh, ha = np.array([sx * 0.95, 0, 2.95]), np.asarray(hand, float)
        el = (sh + ha) / 2 + np.array([sx * 0.35, 0.15, -0.1])
        f.add(_limb([W(sh), W(el), W(ha)], [r(0.42), r(0.36), r(0.32)], 4), k=0.08)
        f.add(Sphere(W(ha), max(0.42 * s, fp(0.42, 0.58))), k=0.06)
    for i, (sx, ft) in enumerate(zip((-1, 1), feet)):
        hp, ft = np.array([sx * 0.42, 0, -0.2]), np.asarray(ft, float)
        kn = (hp + ft) / 2 + np.array([sx * 0.15, -0.55, 0.1]) if knees is None else np.asarray(knees[i], float)
        f.add(_limb([W(hp), W(kn), W(ft)], [r(0.55), r(0.45), r(0.36)], 4), k=0.08)
        f.add(_limb([W(ft), W(ft + np.array([0, -0.65, -0.05]))], [r(0.36), r(0.3)], 2), k=0.05)

    def kilt(X, Y, Z):  # fleece skirt in tiers
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        x, y, z = ((R[0, i] * dx + R[1, i] * dy + R[2, i] * dz) / s for i in range(3))
        q = -(z - 0.5) / 2.0
        k = q * 3
        rad = 0.78 + 0.35 * np.clip(q, 0, 1) + 0.16 * (k - np.floor(k)) + 0.05 * np.sin(9 * np.arctan2(y, x) + 3 * np.floor(k))
        return smax(np.sqrt(x * x + (y * 1.1) ** 2) - rad, np.maximum(-q, q - 1) * 2, 0.1) * s * 0.75
    f.add(Func(kilt, o - 2.6 * s, o + 2.6 * s), k=0.05)


def _hang(f, g, c, d, s, hands, feet, drop=3.5, head=(0.1, 0.05, 4.2)):
    """A man hanging from the bull's side of the chasm: from c, out over the drop, find the wall along d."""
    d = _n(np.array([d[0], d[1], 0.0]))
    ts = np.arange(0, 8, 0.1)
    in_ = f.sample(np.array([c[0], c[1], g - 1.6]) + ts[:, None] * d) < 0
    o = np.array([c[0], c[1], g - drop]) + d * (ts[int(np.argmax(in_))] - 0.75)
    _man(f, o, rot_matrix(0, 0, math.degrees(math.atan2(d[0], -d[1]))) @ rot_matrix(-6, 0, 0), s, head, hands, feet)


def _men(f, H):
    g = H + LEDGE
    _hang(f, g, (12.8, -5.0), (-1.0, 0.35), 1.15, [(-1.5, -2.3, 3.6), (1.4, -2.0, 3.8)], [(-0.8, -0.5, -2.0), (0.9, 0.5, -1.7)])
    _hang(f, g, (-7.6, -14.6), (0.3, 1.0), 1.15, [(-1.4, -2.1, 3.7), (2.3, 0.3, 4.6)], [(-0.7, 0.5, -1.9), (0.8, -0.4, -2.2)], head=(0.35, 0.25, 4.15))
    # falling headlong, legs in the air
    _man(f, np.array([9.8, -14.4, g - 0.1]), rot_matrix(152, 16, 40), 1.15, (0.1, -0.3, 4.1),
         [(-2.1, -0.8, 4.2), (2.0, -0.6, 4.6)], [(-1.5, 0.4, -3.3), (1.2, -1.6, -2.7)])


def build(seed=2626):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    g = H + LEDGE
    f = Field((-24.8, -24.8, 1.0), (24.8, 24.8, g + 36.0), config.vox(0.155))
    f.lo[1] -= BACK  # model the bull about its own origin, then move the field with it
    info = _bull(f, g)
    _hide(f, g, info, seed)
    _curls(f, g, info, rng)
    _star(f, info)
    _horns(f, info)
    _tail(f, info, rng)
    f.lo[1] += BACK
    muzzle = [info["P"](0.95, sx * 1.02, 0.1) + (0, BACK, 0) for sx in (-1, 1)]
    _ground(f, H, R_top, seed)
    _rubble(f, H, seed)
    _wall(f, H, seed)
    _breath(f, muzzle, seed)
    _men(f, H)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, 1.2 - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.15, R - 0.35)).astype(np.float32)
    np.clip(f.d, -0.9, 0.9, out=f.d)
    f.d = gaussian_filter(f.d, 0.6 if config.QUALITY == "print" else 0.3)  # takes the saw teeth off hard edges
    air, k = label(f.d > 0)  # fill hollows sealed inside the figure: they would trap resin
    if k > 1:
        f.d[(air > 0) & (air != air[0, 0, -1])] = -0.05
    HEAD_TOP = 28.0 + LEDGE
    m = f.to_manifold()
    # the field carries the ground from z = 1.2 up; the bevelled base keeps its rim and its underside
    base = bevel_base(D) - Manifold.cylinder(H, R_top - 0.8, R_top - 0.8, config.seg(256)).translate((0, 0, 1.5))
    m = base + m
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:6]])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the hump above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bull_of_heaven.py",
#  "items": [
#   {"id": "detail:bull_of_heaven", "name": "Bull of Heaven", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bull_of_heaven.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["urban"],
#     "features": ["breath", "chasm", "city wall", "cloven hooves", "curled coat", "horns", "hump", "tail tuft"],
#     "origin": ["mesopotamian"],
#     "pose": ["stamping, head lowered, snorting a chasm open"],
#     "race": ["bull of heaven"],
#     "role": ["brute"],
#     "weapons": ["breath", "gore", "hooves"]}}
#  ]}
# ///
