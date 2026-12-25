"""Okubi, Medium, 25 mm base: the great head of Japanese folklore, an enormous woman's face that looms out of the
rain clouds at night, grinning with blackened teeth (ohaguro), her hair wild. She leans down over a shrine gate no
higher than her chin, and the one traveller on the path has dropped his lantern and thrown up an arm.

Detail pass (modelled from scratch; it was a smooth egg with slits for eyes in a heap of round blobs):
- Face: one sculpted form with cheekbones pushed up by the grin, a bridged nose with wings and nostrils, bulging
  eyes with lids, cut irises and pupils, painted court brows high on the forehead, creases round eyes and mouth.
- Mouth: a wide open crescent with lips, two full rows of separate teeth and the tongue behind them.
- Hair: parted in the middle, every lock following the skull before it breaks loose and curls away in the wind; a
  long curtain down the back carries the head. A comb and two pins are still hanging in it.
- Clouds: scrolled volutes as in woodblock prints, with trailing tails, banked round the hair and under the chin.
- Shrine: a torii with a twisted straw rope and paper streamers, a stone lantern, a wind-bent pine and the traveller
  in a straw cape and hat. They are tiny on purpose, to give the head its size.

Base (flagstone): a shrine path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import copy
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, frame, rot_matrix, smax, smin
from detailed.canine import _n, _smoothstep
from detailed.folk import Torus
from detailed.loft import Loft, cord as _cord, curve, no_specks

META = {"name": "Okubi", "diam": 25.0, "size": "M", "height": 30.0, "color": (210, 200, 190)}
TAGS = {"category": "monster", "race": "okubi", "creature_type": "fey", "role": "omen",
        "weapons": ["bite"], "gear": ["comb", "hair pins"], "armor": "none",
        "features": ["giant face", "blackened teeth", "wild hair", "staring eyes", "scrolled clouds", "shrine gate", "stone lantern",
                     "pine", "traveller"],
        "pose": "leaning out of the clouds over a shrine gate, grinning"}
HEAD_TOP = None
SKULL, SKULL_R = np.array([0, 1.6, 2.2]), np.array([7.1, 7.0, 7.5])  # in the head frame


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord([np.asarray(p, float) for p in pts], [config.fdm_pick(r, max(r, 0.55)) for r in rs])


# ------------------------------------------------------------------ head
def mouth_z(x):
    """(upper edge, lower edge) of the open mouth at x: a crescent with its corners pulled up."""
    q = np.clip(np.abs(x) / 4.3, 0, 1)
    return -4.55 + 1.55 * q ** 2, -7.15 + 4.15 * q ** 2.2


def face_y(x, z):
    """Front of the jaws (the arch the teeth stand in) at x."""
    return -5.5 + 0.13 * x * x


def face_ops(L):
    """Masses of the face."""
    o = OpList()
    o.add(L.ell(SKULL, SKULL_R), 0)
    o.add(L.ell((0, -0.4, -2.6), (5.7, 5.7, 6.0)), 2.4)
    o.add(L.ell((0, -2.6, -7.6), (2.9, 2.7, 2.2)), 1.6)
    o.add(L.ell((0, -4.6, -8.5), (1.5, 1.2, 1.05)), 0.9)  # chin
    o.add(L.ell((0, -4.4, 5.0), (3.8, 1.5, 2.6)), 1.6)  # forehead
    for s in (-1, 1):
        o.add(L.ell((s * 3.75, -4.0, -1.9), (1.75, 1.45, 1.35), rot_matrix(0, s * 22, 0)), 1.1)  # cheek pushed up by the grin
        o.add(L.ell((s * 4.6, -2.0, -5.0), (1.2, 2.0, 2.2)), 1.2)  # jowl
        o.add(L.ell((s * 2.6, -5.1, 3.1), (2.1, 0.9, 0.65), rot_matrix(0, s * -14, s * 10)), 0.8)  # brow ridge
    return o.ops


def mouth_cut(L):
    def f(X, Y, Z):
        dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
        x, y, z = [L.R[0, i] * dx + L.R[1, i] * dy + L.R[2, i] * dz for i in range(3)]
        hi, lo = mouth_z(x)
        d = np.maximum((z - hi), (lo - z)) * 0.85
        d = smax(d, np.abs(x) - 4.25, 0.3)
        return smax(d, y + 2.6, 0.5)  # back wall of the mouth
    c = L.p((0, -5.0, -5.2))
    return Func(f, c - 5.6, c + 5.6)


class Lid(Func):
    """Eyelid: a shell round the ball, on the far side of a plane through its centre."""

    def __init__(self, c, r, t, n, off):
        n = _n(n)

        def f(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            q = np.sqrt(dx * dx + dy * dy + dz * dz)
            return smax(q - (r + t), off - (dx * n[0] + dy * n[1] + dz * n[2]), 0.18)
        super().__init__(f, c - r - t - 0.2, c + r + t + 0.2)


def features(L):
    o = OpList()
    fp = config.fdm_pick
    P = L.p
    # mouth: cut, tongue, teeth, lips
    o.sub(mouth_cut(L), 0.25)
    o.add(L.ell((0, -3.6, -6.9), (2.3, 1.8, 0.85), rot_matrix(-12, 0, 0)), 0.2)
    o.sub(L.cone((0, -5.6, -6.2), (0, -3.0, -6.0), 0.16), 0.15)
    n = fp(8, 6)
    for row in (0, 1):
        m = n if row == 0 else n - 1
        for i in range(m):
            x = (i - (m - 1) / 2) * (7.3 / n) * (1.0 if row == 0 else 0.92)
            z = mouth_z(x)[row]
            a = math.degrees(math.atan(0.26 * x))
            gap = mouth_z(x)[0] - mouth_z(x)[1]
            h = min(0.86 if row == 0 else 0.62, 0.42 * gap)
            y = float(face_y(x, z)) + (0.3 if row == 0 else 0.5)
            w = 7.3 / n / 2 * (0.99 if row == 0 else 0.92)
            k = -1 if row == 0 else 1
            o.add(L.box((x, y + 0.25, z + k * (h - 0.45)), (w, 0.62, h + 0.25), 0.26, rot_matrix(0, 0, a)), 0.0)
    xs = np.linspace(-4.35, 4.35, 13)
    for row, r in ((0, 0.44), (1, 0.56)):
        pts, rs = [], []
        for x in xs:
            z = mouth_z(x)[row]
            q = 1 - (abs(x) / 4.35) ** 2
            bow = 0.22 * math.exp(-((abs(x) - 0.75) / 0.5) ** 2) - 0.12 * math.exp(-(x / 0.35) ** 2) if row == 0 else 0
            pts.append(P((x, float(face_y(x, z)) - 0.2 * q - 0.05, z + (0.34 + bow if row == 0 else -0.34))))
            rs.append(0.3 + (r - 0.3) * q ** 0.6)
        o.add(cord(pts, rs), 0.22)
    for s in (-1, 1):  # dimpled corner and the crease from the nose round it
        c = curve([P((s * 1.75, -6.1, -1.9)), P((s * 3.3, -5.6, -2.55)), P((s * 4.75, -4.3, -3.1)), P((s * 5.35, -3.3, -4.6)), P((s * 4.7, -3.5, -6.4))], 9)
        o.sub(_cord(c, [0.2, 0.28, 0.32, 0.34, 0.34, 0.32, 0.28, 0.22, 0.12]), 0.4)
    c = [P((-1.5, -5.75, -8.05)), P((0, -6.0, -7.95)), P((1.5, -5.75, -8.05))]
    o.sub(_cord(c, [0.1, 0.24, 0.1]), 0.35)  # under the lower lip
    # nose
    o.add(Loft([(*P(q), a, h, d) for q, a, h, d in (((0, -5.2, 2.9), 0.75, 0.6, 0.8), ((0, -5.9, 1.4), 0.62, 0.7, 0.9), ((0, -6.6, -0.2), 0.72, 0.75, 1.0), ((0, -7.2, -1.35), 0.95, 0.75, 0.8))],
               L.R @ np.array([0, -1.0, 0.25])), 0.7)
    o.add(L.ell((0, -7.3, -1.5), (0.85, 0.8, 0.72)), 0.35)
    for s in (-1, 1):
        o.add(L.ell((s * 1.05, -6.55, -1.72), (0.66, 0.85, 0.58), rot_matrix(0, 0, s * 18)), 0.25)
        o.sub(L.ell((s * 0.55, -7.0, -2.2), (0.3, 0.5, 0.34), rot_matrix(0, 0, s * 15)), 0.12)
        o.sub(_cord([P((s * 1.5, -7.0, -1.2)), P((s * 1.85, -6.3, -1.25)), P((s * 1.8, -5.9, -2.0))], [0.1, 0.16, 0.12]), 0.15)
    o.sub(L.cone((0, -6.75, -2.6), (0, -6.35, -3.6), 0.2), 0.25)  # philtrum
    # eyes: she stares down at the gate
    for s in (-1, 1):
        e = np.array([s * 2.75, -4.55, 1.1])
        o.sub(L.ell(e + (0, -1.1, 0), (2.05, 1.3, 1.45), rot_matrix(0, s * -10, s * 12)), 0.7)
        c = P(e)
        o.add(Sphere(c, 1.6), 0.0)
        look = _n(L.R @ np.array([-s * 0.10, -1.0, -0.36]))
        o.add(Torus(c + look * 1.43, look, 0.76, 0.16), 0.08) if not config.FDM else None
        o.sub(Sphere(c + look * 1.72, fp(0.42, 0.5)), 0.05)
        up = L.R @ np.array([s * 0.2, 0.36, 1.0])  # tilted up at the outer corner
        o.add(Lid(c, 1.6, fp(0.38, 0.6), up, 0.52), 0.12)
        o.add(Lid(c, 1.6, fp(0.32, 0.6), L.R @ np.array([-s * 0.1, 0.42, -1.0]), 0.72), 0.2)
        # crease over the lid, bag under it, crow's feet
        o.sub(_cord([P((s * 1.05, -5.6, 1.9)), P((s * 1.9, -6.0, 2.85)), P((s * 3.1, -5.75, 3.05)), P((s * 4.5, -4.5, 2.5))], [0.1, 0.17, 0.18, 0.1]), 0.2)
        o.sub(_cord([P((s * 1.3, -5.95, -0.35)), P((s * 2.5, -5.95, -0.85)), P((s * 3.9, -5.2, -0.55))], [0.1, 0.2, 0.1]), 0.25)
        for z0, z1 in ((1.6, 2.3), (1.15, 1.2), (0.7, 0.1)):
            o.sub(L.cone((s * 4.75, -4.25, z0), (s * 5.75, -3.1, z1), 0.15, 0.08), 0.2)
        # smudged court brow, high on the forehead
        o.add(L.ell((s * 2.35, -5.35, 5.25), (1.25, 0.62, 0.66), rot_matrix(-18, s * -16, s * 16)), 0.15)
    for x in (-0.45, 0.45):  # frown
        o.sub(L.cone((x, -5.95, 2.7), (x * 1.5, -6.0, 3.9), 0.15, 0.08), 0.2)
    return o.ops


def scalp_ops(L):
    """Combed cap of hair with the face left open."""
    c, r = SKULL, SKULL_R + 0.75

    def f(X, Y, Z):
        dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
        x, y, z = [L.R[0, i] * dx + L.R[1, i] * dy + L.R[2, i] * dz for i in range(3)]
        q = [x - c[0], y - c[1], z - c[2]]
        k0 = np.sqrt(sum((a / b) ** 2 for a, b in zip(q, r)))
        k1 = np.sqrt(sum((a / b ** 2) ** 2 for a, b in zip(q, r))) + 1e-6
        d = k0 * (k0 - 1) / k1
        az = np.arctan2(q[1], np.abs(q[0]) + 0.3)
        d = d - 0.13 * np.cos(az * 24) * np.clip(np.hypot(q[0], q[1]) / 3.5, 0, 1)
        d = d + 0.5 * np.exp(-(x / 0.35) ** 2) * (y < 5)  # the parting
        top = 7.5 - 0.055 * x * x
        win = smax(np.sqrt((x / 6.0) ** 2 + (np.minimum(z + 1.0, 0) / 11.0) ** 2) * 6.0 - 6.0, z - top, 1.5)  # window on the face
        return smax(d, -smax(win, y - 0.4, 0.8), 0.35)
    p = L.p(c)
    return [("add", Func(f, p - 8.8, p + 8.8), 0.0)]


def pieces(loft, m=4):
    """A long loft as short runs of m segments, so that each window holds only the points near it."""
    out = []
    for i in range(0, len(loft.c) - 1, m):
        q = copy.copy(loft)
        for a in "crTUS":
            setattr(q, a, getattr(loft, a)[i:i + m + 1])
        out.append(("add", q, 0.0))
    return out


def strand(L, az, y0, pts, w, t, s, tip=None):
    """A lock from the parting over the skull at azimuth az (0 = out to the side, 90 = back), then on through pts
    (radius from the axis, drop below the skull's centre, swing along the tangent)."""
    a = math.radians(az)
    out = np.array([s * math.cos(a), math.sin(a), 0])
    tan = np.array([-s * math.sin(a), math.cos(a), 0])
    rad = 1 / math.sqrt((math.cos(a) / SKULL_R[0]) ** 2 + (math.sin(a) / SKULL_R[1]) ** 2) + 0.75
    st = np.array([0, y0, 0])
    rows = []
    for q in (12, 38, 64, 90):
        b = math.radians(q)
        rows.append(SKULL + st * math.cos(b) + out * rad * math.sin(b) + np.array([0, 0, (SKULL_R[2] + 0.55) * math.cos(b)]))
    rows += [SKULL + out * r + tan * v + np.array([0, 0, -z]) for r, z, v in pts]
    n = len(rows)
    tip = config.fdm_pick(0.3, 0.55) if tip is None else tip
    out_rows = []
    for i, q in enumerate(rows):
        u = i / (n - 1)
        prof = min(1.0, 0.45 + 2.2 * u) if u < 0.6 else 1 - ((u - 0.6) / 0.4) ** 1.6
        hw = max(tip, w * prof)
        p = L.p(q)
        p[:2] *= min(1.0, 11.55 / math.hypot(p[0], p[1]))  # stay over the base
        out_rows.append((*p, max(tip, t * (1 - 0.35 * u)), hw, hw))
    return pieces(Loft(out_rows, L.R @ tan, n=n * 3, blade=True, strand=config.fdm_pick(0.2, 0.0)))


def hair_ops(L, rng):
    ops = []
    # side locks: down past the cheeks, then blown outward and curled up at the ends
    N = config.fdm_pick(9, 7)
    for s in (-1, 1):
        for i, az in enumerate(np.linspace(-24, 62, N)):
            y0 = -4.6 + 5.0 * i / (N - 1)
            j = rng.uniform(-1, 1, 6)
            drop = (9.5 if i % 2 else 12.5) + j[0]
            flare = 1.6 + 0.6 * j[1] + (0.9 if s > 0 else 0)
            pts = [(7.4 + 0.2 * j[2], 4.0, 0.4), (7.0 + 0.3 * j[3], 8.0, 0.9 + 0.3 * j[4]), (7.5, drop, 1.3), (7.7 + 0.6 * flare, drop + 2.0, 0.9 + 0.5 * j[5]), (8.0 + flare, drop + 2.9, 0.1), (8.9 + flare, drop + 2.5, -0.5)]
            ops += strand(L, az, y0, pts, 1.15, 0.62, s)
        for i, (az, z, r, v) in enumerate(((-4, 2.0, 10.6, -0.6), (20, -0.6, 11.0, 0.6), (44, 3.4, 10.6, 0.5))):  # loose flyaways
            z = z + (1.4 if s > 0 else 0)
            pts = [(8.0, z + 1.2, v * 0.3), (8.7, z + 3.0, v * 1.2), (r - 1.1, z + 4.4, v * 1.0), (r - 0.4, z + 5.2, v * 0.2), (r + 0.3, z + 5.0, -v * 0.6)]
            ops += strand(L, az, -2.5 + 2 * i, pts, 0.85, 0.52, s)
    # curtain down the back
    N = config.fdm_pick(11, 8)
    for lay, (dr, dz) in enumerate(((0.0, 0.0), (0.0, -4.0))):
        for i, az in enumerate(np.linspace(58, 122, N - lay)):
            j = rng.uniform(-1, 1, 4)
            dr = 0.75 * lay + 0.35 * (i % 2)
            pts = [(7.2 + dr, 4.5, 0.5 * j[0]), (6.0 + dr, 9.0, 1.0 * j[0]), (5.0 + dr, 13.0 + dz, 0.9 * j[1]), (4.9 + dr, 16.2 + dz + j[2], 0.6 * j[1]), (5.3 + dr, 18.2 + dz + j[2], 0.9 * j[1])]
            ops += strand(L, az, 0.8, pts, 1.35, 0.7, 1)
    return ops


def comb_ops(L):
    """Half-moon comb slipping out over her right temple, two pins on the left."""
    fp = config.fdm_pick
    o = OpList()
    n = _n((-0.55, -0.35, 0.75))
    c = SKULL + n * 8.6
    u, v, _w = frame(n, (0, 1, 0))
    b = _n(n * 1.0 + v * 0.25)
    M = np.stack([_n(np.cross(v, b)), _n(v - b * (v @ b)), b], 1)
    H = Local(L.p(c), L.R @ np.stack([M[:, 1], np.cross(b, M[:, 1]), b], 1))

    def f(X, Y, Z):
        dx, dy, dz = X - H.c[0], Y - H.c[1], Z - H.c[2]
        x, y, z = [H.R[0, i] * dx + H.R[1, i] * dy + H.R[2, i] * dz for i in range(3)]
        rad = np.sqrt((x / 2.7) ** 2 + (z / 2.0) ** 2)
        d = smax((rad - 1) * 2.0, np.abs(y) - fp(0.42, 0.65), 0.2)
        d = smax(d, -z - 1.2, 0.1)
        teeth = 0.16 * (np.cos(x * 2 * math.pi / 0.75) > 0.1) * (z < 0.35)
        return d + teeth + 0.14 * np.exp(-((rad - 0.72) / 0.07) ** 2) * (z > 0.35)
    o.add(Func(f, H.c - 3.2, H.c + 3.2), 0.05)
    for a, (dz, dy) in enumerate(((0.62, -0.42), (0.36, -0.1))):
        d = _n((0.86, dy, dz))
        p, q = L.p(SKULL + d * 6.6), L.p(SKULL + d * 10.9 + (0, 0, 0.5))
        o.add(cord([p, (p + q) / 2, q], [fp(0.42, 0.62)] * 3), 0.05)
        o.add(Sphere(q, 0.85), 0.08)
        for i in range(5):
            u, v, w = frame(q - p)
            t = 2 * math.pi * i / 5
            o.add(Sphere(q + (u * math.cos(t) + v * math.sin(t)) * 0.8 + w * 0.2, fp(0.42, 0.55)), 0.06)
    return o.ops


# ------------------------------------------------------------------ clouds
def volute(c, r, n, hand=1, turn=0.0, flat=0.62):
    """Scrolled cloud lobe, its spiral facing n."""
    c = np.asarray(c, float)
    u, v, w = frame(_n(n))
    E = Ellipsoid(c, (r, r, r * flat), np.stack([u, v, w], 1))
    pitch = r / 2.35
    amp = config.fdm_pick(0.2, 0.24) * min(1.25, 0.55 + r / 5)

    def f(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a, b = u[0] * dx + u[1] * dy + u[2] * dz, v[0] * dx + v[1] * dy + v[2] * dz
        rho = np.hypot(a, b)
        ph = rho / pitch - hand * (np.arctan2(b, a) + turn) / (2 * math.pi)
        s = np.abs(np.sin(math.pi * ph))  # sharp valleys between round rolls
        return amp * (1.0 - 1.5 * np.sqrt(s)) * _smoothstep(0.12 * r, 0.3 * r, rho)
    return ("add", Displace(E, f, amp), 0.18)


def cloud_ops(H):
    ops = [("add", Ellipsoid((0, 3.4, H + 4.6), (7.4, 5.0, 6.4)), 0.0), ("add", Ellipsoid((0, 0.6, H + 5.2), (4.8, 3.6, 4.6)), 1.2)]
    V = [  # x, y, z, r, normal, hand
        (-7.6, -0.2, 2.6, 3.3, (-0.5, -1.0, 0.15), 1), (7.7, -0.4, 2.4, 3.2, (0.5, -1.0, 0.15), -1), (-3.2, -1.7, 3.0, 2.9, (-0.1, -1.0, 0.25), -1),
        (2.9, -1.9, 3.4, 3.1, (0.1, -1.0, 0.25), 1), (0.2, -2.4, 6.6, 2.6, (0.0, -1.0, 0.1), 1), (-4.6, -1.6, 7.0, 2.7, (-0.3, -1.0, 0.1), 1),
        (5.0, -1.4, 7.2, 2.6, (0.35, -1.0, 0.1), -1),
        (-9.2, 3.2, 3.0, 2.9, (-1.0, 0.0, 0.2), -1), (9.2, 3.0, 3.2, 2.9, (1.0, 0.0, 0.2), 1), (-8.2, 6.4, 2.2, 2.7, (-0.9, 0.8, 0.2), 1), (8.0, 6.6, 2.4, 2.7, (0.9, 0.8, 0.2), -1),
        (-4.4, 8.4, 2.6, 3.0, (-0.3, 1.0, 0.2), -1), (1.0, 9.0, 2.2, 2.7, (0.0, 1.0, 0.2), 1), (5.0, 8.4, 3.2, 2.7, (0.4, 1.0, 0.2), 1), (-5.6, 0.6, 10.6, 2.5, (-0.5, -1.0, 0.1), -1), (5.8, 0.8, 10.4, 2.4, (0.5, -1.0, 0.1), 1), (-1.6, 0.2, 9.6, 2.4, (-0.1, -1.0, 0.2), 1), (2.4, 0.2, 9.8, 2.3, (0.1, -1.0, 0.2), -1),
        (-6.0, 6.6, 6.4, 2.5, (-0.6, 1.0, 0.2), 1), (-1.6, 7.6, 6.2, 2.5, (-0.1, 1.0, 0.2), -1), (2.8, 7.4, 6.8, 2.4, (0.2, 1.0, 0.2), 1), (6.6, 5.8, 6.4, 2.3, (0.7, 0.8, 0.2), -1),
        (-8.6, 2.4, 6.6, 2.2, (-1.0, -0.25, 0.2), 1), (8.6, 2.2, 6.8, 2.2, (1.0, -0.25, 0.2), -1)]
    ops += [volute((x, y, H + z), r, n, h, turn=x) for x, y, z, r, n, h in V]
    # tails trailing off the bank
    rt = config.fdm_pick(0.34, 0.6)
    for q in (((-6.5, -3.2, 0.9), (-9.0, -4.0, 1.0), (-10.4, -2.6, 1.3), (-11.2, -0.4, 1.7)), ((6.5, -3.6, 0.8), (8.8, -4.2, 0.9), (10.3, -3.0, 1.2), (11.2, -0.6, 1.5))):
        ops.append(("add", _cord([np.array([a, b, H + c]) for a, b, c in q], [0.95, 0.85, 0.62, rt]), 0.2))
    return ops


# ------------------------------------------------------------------ shrine
def torii_ops(G, c, yaw):
    fp = config.fdm_pick
    L = Local((c[0], c[1], G), rot_matrix(0, 0, yaw))
    o = OpList()
    for s in (-1, 1):
        o.add(L.cone((s * 2.75, 0, 0.0), (s * 2.75, 0, 0.55), 0.8, 0.72), 0.05)
        o.add(L.cone((s * 2.75, 0, 0.3), (s * 2.5, 0, 6.6), fp(0.5, 0.64), fp(0.45, 0.6)), 0.08)
        o.add(L.box((s * 2.52, 0, 6.35), (0.7, 0.7, fp(0.16, 0.3)), 0.06), 0.05)
    t = fp(0.34, 0.62)
    o.add(L.box((0, 0, 5.0), (3.5, t, fp(0.36, 0.62)), 0.06), 0.04)
    o.add(L.box((0, 0, 5.75), (fp(0.42, 0.65), t + 0.12, 0.7), 0.06), 0.04)  # plaque
    lin = [(-4.6, 0, 7.45), (-2.6, 0, 6.95), (0, 0, 6.8), (2.6, 0, 6.95), (4.6, 0, 7.45)]
    o.add(Loft([(*L.p(q), 0.55, 0.42, 0.42) for q in lin], (0, 0, 1), blade=False, cap=0.8), 0.04)
    o.add(Loft([(*L.p(np.array(q) + (0, 0, 0.42)), 0.78, 0.36, 0.3) for q in lin], (0, 0, 1), cap=0.6), 0.04)  # roofed upper lintel
    # straw rope with paper streamers
    xs = np.linspace(-2.5, 2.5, 19)
    ln = [np.array([x, -0.35, 4.35 - 0.75 * (1 - (x / 2.5) ** 2)]) for x in xs]
    if config.FDM:
        o.add(cord([L.p(q) for q in ln[::3]], [0.68] * 7), 0.05)
    else:
        for ph in (0.0, math.pi):
            o.add(_cord([L.p(q + 0.2 * np.array([0, math.cos(ph + i), math.sin(ph + i)])) for i, q in enumerate(ln)], [0.27] * 19), 0.04)
    for i in ((5, 9, 13) if not config.FDM else (9,)):
        q = ln[i]
        if config.FDM:
            o.add(L.box(q + (0, 0, -0.9), (0.65, 0.62, 0.6), 0.05), 0.05)
            continue
        for j in range(3):
            o.add(L.box(q + (0.2 * (-1) ** j, 0, -0.45 - 0.45 * j), (0.34, 0.31, 0.3), 0.04), 0.0)
    return o.ops


def lantern_ops(G, c, yaw):
    """Stone lantern: foot, post, fire box with windows, hipped roof, jewel."""
    L = Local((c[0], c[1], G), rot_matrix(0, 0, yaw))
    o = OpList()

    def drum(z0, z1, r0, r1, n=6):
        ap = [(math.cos(2 * math.pi * i / n), math.sin(2 * math.pi * i / n)) for i in range(n)]

        def f(X, Y, Z):
            x, y, z = X - c[0], Y - c[1], Z - G
            rr = np.max(np.stack(np.broadcast_arrays(*[x * a + y * b for a, b in ap])), 0)
            t = np.clip((z - z0) / (z1 - z0), 0, 1)
            return smax(rr - (r0 + (r1 - r0) * t), np.abs(z - (z0 + z1) / 2) - (z1 - z0) / 2, 0.08) * 0.9
        R = max(r0, r1) * 1.2
        return Func(f, (c[0] - R, c[1] - R, G + z0 - 0.1), (c[0] + R, c[1] + R, G + z1 + 0.1))
    for a in ((-0.2, 0.5, 1.15, 1.05), (0.4, 0.75, 0.95, 0.6), (0.6, 2.2, 0.52, 0.48), (2.05, 2.5, 0.6, 1.0), (2.4, 3.45, 0.74, 0.74), (config.fdm_pick(3.2, 2.95), 3.65, config.fdm_pick(1.3, 0.8), 1.25), (3.6, 4.3, 1.2, 0.4)):
        o.add(drum(*a), 0.03)
    if not config.FDM:
        for i in range(6):
            t = math.pi * i / 3
            d = np.array([math.cos(t), math.sin(t), 0])
            o.sub(Box((c[0] + d[0] * 0.75, c[1] + d[1] * 0.75, G + 2.95), (0.17, 0.2, 0.28), 0.03, rot_matrix(0, 0, math.degrees(t))), 0.0)
    o.add(L.ell((0, 0, 4.55), (0.42, 0.42, 0.5)), 0.08)
    return o.ops


def pine_ops(G, c):
    """Old pine bent over by her breath, needles in flat pads."""
    c = np.array([*c, G], float)
    n1 = Noise3(0.55, 77)
    trunk = curve([c + q for q in ((0, 0, -0.3), (0.35, 0.1, 1.5), (-0.1, -0.2, 3.0), (0.7, -0.4, 4.4), (0.5, -0.1, 5.8))], 14)
    ops = [("add", _cord(trunk, np.linspace(0.75, 0.42, 14)), 0.1)]
    for q in ((0.8, 0.3, 0.2), (-0.7, 0.5, 0.15), (0.0, -0.9, 0.15)):
        ops.append(("add", cord([c + (0, 0, 0.6), c + np.array(q) * 1.1], [0.42, 0.32]), 0.2))
    for (x, y, z), r, a in (((-1.2, -0.4, 3.2), 1.25, 0.32), ((1.5, -0.6, 4.4), 1.35, 0.5), ((0.4, -0.1, 6.0), 1.45, 0.7), ((0.0, 0.8, 4.9), 1.1, 0.6)):
        p = c + (x, y, z)
        ops.append(("add", cord([trunk[min(13, int(a * 13))], (trunk[min(13, int(a * 13))] + p) / 2 + (0, 0, -0.1), p], [0.38, 0.36, 0.34]), 0.1))
        def tuft(X, Y, Z, p=p):
            th = np.arctan2(Y - p[1], X - p[0])
            return 0.1 * np.cos(th * 11) * np.clip(np.hypot(X - p[0], Y - p[1]) / 0.8, 0, 1) + 0.1 * n1(X, Y, Z)
        ops.append(("add", Displace(Ellipsoid(p, (r, r * 0.9, config.fdm_pick(0.62, 0.75))), tuft, 0.25), 0.06))
        ops.append(("add", Displace(Ellipsoid(p + (0.15, 0, 0.4), (r * 0.62, r * 0.55, 0.5)), tuft, 0.25), 0.06))
    return ops


def traveller_ops(G, c, yaw):
    """A man in a straw cape and hat, dropped to one knee with an arm thrown up; his lantern rolls away."""
    L = Local((c[0], c[1], G), rot_matrix(0, 0, yaw))
    o = OpList()
    fp = config.fdm_pick

    def cape(X, Y, Z):
        dx, dy, z = X - L.c[0], Y - L.c[1], Z - G
        x, y = L.R[0, 0] * dx + L.R[1, 0] * dy, L.R[0, 1] * dx + L.R[1, 1] * dy
        y = y - 0.28 * (z - 1.0) * 0.6
        t = np.clip(z / 2.6, 0, 1)
        th = np.arctan2(y, x)
        d = np.hypot(x, y) - (1.3 - 0.72 * t ** 1.4) - 0.07 * np.cos(th * 13) * (1 - 0.5 * t)
        return smax(d, np.abs(z - 1.35) - 1.4, 0.35) * 0.85
    q = np.array([1.8, 1.8, 0])
    o.add(Func(cape, L.c - q + (0, 0, -0.2), L.c + q + (0, 0, 2.9)), 0.0)
    o.add(L.cone((0.5, -0.8, 1.0), (0.55, -1.35, 0.85), 0.42), 0.1)  # raised knee, shin, foot
    o.add(L.cone((0.55, -1.35, 0.85), (0.55, -1.3, 0.05), 0.36), 0.05)
    o.add(L.ell((0.0, 0.25, 3.0), (0.58, 0.58, 0.62)), 0.1)
    o.add(L.cone((-0.45, 0.2, 2.2), (-1.2, -0.45, 2.75), fp(0.36, 0.55), fp(0.34, 0.55)), 0.1)  # arm up
    o.add(L.cone((-1.2, -0.45, 2.75), (-0.75, -1.0, 3.45), fp(0.34, 0.55), fp(0.32, 0.52)), 0.08)
    o.add(L.cone((0.5, 0.45, 2.0), (1.1, 1.05, 0.9), fp(0.36, 0.55), fp(0.33, 0.55)), 0.1)  # the other hand behind him
    ax = L.R @ _n((0.1, 0.45, 1.0))  # hat tipped back
    p = L.p((0.0, 0.35, 3.15))
    u, v, w = frame(ax)

    def hat(X, Y, Z, u=u, v=v, w=w):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        a, b, h = [k[0] * dx + k[1] * dy + k[2] * dz for k in (u, v, w)]
        r = np.hypot(a, b)
        return smax((r - 1.45 * (1 - np.maximum(h, 0) / 1.15)) * 0.62 - 0.03 * np.cos(np.arctan2(b, a) * 12), -h - fp(0.22, 0.5), 0.12)
    o.add(Func(hat, p - 1.7, p + 1.7), 0.03)
    # dropped paper lantern
    q, a = L.p((1.0, -2.75, 0.62)), L.R @ _n((1.0, 0.35, 0.05))
    u, v, w = frame(a)
    o.add(Displace(Ellipsoid(q, (0.72, 0.72, 0.9), np.stack([u, v, w], 1)), lambda X, Y, Z: 0.05 * np.cos(((X - q[0]) * a[0] + (Y - q[1]) * a[1]) * 2 * math.pi / 0.42), 0.06), 0.0)
    for s in (-1, 1):
        o.add(Cone(q + a * s * 0.75, q + a * s * 0.92, 0.42), 0.03)
    return o.ops


def build(seed=7272):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    G = H + 0.1
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, H - 0.7), (R, R, H + 33.0), config.vox(0.1))
    L = Local((0.0, 0.6, H + 19.6), rot_matrix(13, 4, -5))
    f.apply_ops(cloud_ops(H) + hair_ops(L, rng) + scalp_ops(L))
    w = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)  # the face on its own, so that the hair does not melt into it
    w.apply_ops(face_ops(L) + features(L))
    # the open mouth must stay clear of hair and cloud
    X, Y, Z = f.grid()
    mc = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    mc.apply(mouth_cut(L))
    f.d = np.maximum(f.d, -mc.d)
    del mc
    f.d = smin(f.d, w.d, 0.12)
    del w
    f.apply_ops(comb_ops(L))
    f.apply_ops(torii_ops(G, (-2.6, -7.4), -8) + lantern_ops(G, (-8.6, -6.2), 10) + pine_ops(G, (7.5, -6.0)) + traveller_ops(G, (3.3, -8.6), 160))
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(L.p(SKULL + (0, 0, SKULL_R[2] + 0.75))[2] - H)
    m = f.to_manifold()
    if config.QUALITY == "print":
        m = m.simplify(0.013)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = no_specks(base + m, n=400)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/okubi.py",
#  "items": [
#   {"id": "detail:okubi", "name": "Okubi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/okubi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["blackened teeth", "giant face", "pine", "scrolled clouds", "shrine gate", "staring eyes", "stone lantern", "traveller", "wild hair"],
#     "gear": ["comb", "hair pins"],
#     "origin": ["japanese"],
#     "pose": ["leaning out of the clouds over a shrine gate, grinning"],
#     "race": ["okubi"],
#     "role": ["omen"],
#     "weapons": ["bite"]}}
#  ]}
# ///
