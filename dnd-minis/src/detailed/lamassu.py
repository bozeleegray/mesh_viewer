"""Lamassu, Large, 50 mm base: the winged, human-headed bull that guards the gates of Assyria, standing on its
inscribed plinth.

Detail pass: a figure of its own after the gate statues of Khorsabad, no longer the Horse kit with a bare neck, a
small head and the Gynosphinx's wings.
- Body: a heavy bull with shoulder, forearm and thigh muscles, engraved ribs, cloven hooves with dewclaws, and
  the statues' five legs: two forelegs side by side from the front, a third behind them, so that it strides
  when seen from its left.
- Fleece: rows of spiral curls on the breast, along the belly, the spine and the haunches; a plaited, tufted tail.
- Wings: upright and swept back, three tiers of separate feathers with quills and barbs, scales over the shoulder.
- Head: joined brows, lidded almond eyes, a curved nose, a moustache and a faint smile; a squared beard of plaits
  and curl rows; hair falling to a roll of curls on each shoulder; bull's ears with pendants; a tall crown with
  three pairs of horns, a band of rosettes and a row of feathers on top.

Base (flagstone): a plinth with a line of cuneiform round it and one broken corner, a clay tablet, an offering
bowl and a fallen block carved with a rosette.

Mythological guardian (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Lamassu", "diam": 50.0, "size": "L", "height": 44.0, "color": (196, 176, 136)}
TAGS = {"category": "monster", "race": "lamassu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["hooves"], "gear": ["horned crown"], "armor": "none",
        "features": ["feathered wings", "human head", "curled beard", "horned crown", "five legs", "cuneiform plinth"],
        "pose": "standing guard"}
HEAD_TOP = None
PT = 2.4  # plinth height


def _limb(pts, rs, n=5):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class Curl(Func):
    """A flattened boss with a spiral cut into it: one curl of hair or fleece. n: outward direction."""

    def __init__(self, c, n, r, turn=1, phase=0.0, flat=0.62):
        c, M = np.asarray(c, float), _basis(n, (0.05, 0.1, 1.0))
        core = Ellipsoid(c, (r, r, r * flat), M)
        amp, pitch = config.fdm_pick(0.17, 0.1) * min(1.0, r / 0.7), r * 0.72

        def fn(X, Y, Z):
            d = [X - c[0], Y - c[1], Z - c[2]]
            a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
            rho = np.sqrt(a * a + b * b)
            s = np.cos(2 * np.pi * rho / pitch + turn * np.arctan2(b, a) + phase)
            return (core(X, Y, Z) + amp * (0.5 - 0.5 * s) * np.clip(rho / (0.25 * r), 0, 1) * (w > -0.1 * r)) * 0.8
        lo, hi = core.bbox()
        super().__init__(fn, lo, hi)


class Feather(Func):
    """A flat feather along a curve in the plane (e1, e2) through o, with a quill and slanted barbs."""

    def __init__(self, o, M, pts, w, t, off=0.0):
        o = np.asarray(o, float)
        Q = np.array(spline([np.array([p[0], p[1], 0.0]) for p in pts], 4))[:, :2]
        seg = np.diff(Q, axis=0)
        sl = np.linalg.norm(seg, axis=1)
        acc = np.concatenate([[0], np.cumsum(sl)])
        L = acc[-1]
        barb = config.fdm_pick(0.075, 0.04)

        def fn(X, Y, Z):
            d = [X - o[0], Y - o[1], Z - o[2]]
            u, v, n = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
            best, l = None, None
            for i in range(len(seg)):
                pu, pv = u - Q[i, 0], v - Q[i, 1]
                q = np.clip((pu * seg[i, 0] + pv * seg[i, 1]) / sl[i] ** 2, 0, 1)
                e = np.sqrt((pu - q * seg[i, 0]) ** 2 + (pv - q * seg[i, 1]) ** 2)
                if best is None:
                    best, l = e, acc[i] + q * sl[i]
                else:
                    c = e < best
                    best, l = np.where(c, e, best), np.where(c, acc[i] + q * sl[i], l)
            tipl = 1.5 * w
            hw = w * (0.72 + 0.28 * np.clip(l / (0.5 * L), 0, 1)) * np.sqrt(np.clip(1 - (np.clip(l - (L - tipl), 0, None) / tipl) ** 2, 0.0, 1))
            saw = ((l - 0.9 * best) / 0.62) % 1.0
            th = t * (1 - 0.22 * (best / w) ** 2) + 0.15 * np.exp(-(best / 0.17) ** 2) - barb * saw * np.clip((best - 0.12) / 0.15, 0, 1) * np.clip((hw - best) / 0.25, 0, 1)
            return smax(best - hw, np.abs(n - off) - th, 0.22) * 0.85
        C = np.concatenate([o + Q[:, :1] * M[:, 0] + Q[:, 1:] * M[:, 1] + M[:, 2] * (off + s) for s in (-t - 0.2, t + 0.2)])
        super().__init__(fn, C.min(0) - w, C.max(0) + w)


def _hoof(c, r=1.5, ht=2.1):
    """Cloven hoof standing at c (sole centre), toes toward -Y."""
    c = np.asarray(c, float)

    def fn(X, Y, Z):
        x, z = X - c[0], Z - c[2]
        q = np.clip(z / ht, 0, 1)
        y = Y - c[1] - 0.55 * q
        k = np.sqrt((x / (r * (1 - 0.2 * q))) ** 2 + (y / (r * (1.18 - 0.36 * q))) ** 2)
        d = smax((k - 1) * r * 0.85, np.maximum(z - ht, -z - 0.3), 0.35)
        ring = 0.03 * np.cos(2 * np.pi * z / 0.62)
        slit = np.maximum(np.abs(x) - (0.13 + 0.12 * (1 - q)), y + 0.1)
        return smax(d + ring, -slit, 0.15) * 0.85
    e = np.array([r * 1.1, r * 1.5, 0])
    return Func(fn, c - e - (0, 0, 0.3), c + e + (0, 0.6, ht))


def _rosette(c, n, r, up=(0, 0, 1), petals=8, h=0.34):
    """Raised daisy rosette of the Assyrian palaces."""
    c, M = np.asarray(c, float), _basis(n, up)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        rho, th = np.sqrt(a * a + b * b), np.arctan2(b, a)
        p = np.abs(np.cos(petals * th / 2))
        top = h * np.where(rho < 0.27 * r, 1.15, (0.35 + 0.65 * np.sqrt(p)) * np.clip((rho - 0.27 * r) / 0.12, 0.2, 1))
        return smax(rho - r * (0.88 + 0.12 * p), np.maximum(w - top, -w - 0.5), 0.1) * 0.7
    e = np.abs(M) @ np.array([r, r, h * 1.2 + 0.5])
    return Func(fn, c - e, c + e)


def _cuneiform(g, o, ux, uz, n, width, rows, rng, s=1.0):
    """Rows of wedges pressed into the plane through o (centre) with axes ux, uz and normal n."""
    o, ux, uz, n = (np.asarray(q, float) for q in (o, ux, uz, n))
    gap, depth = config.fdm_pick(1.0, 1.75), config.fdm_pick(0.6, 0.36)  # FDM: wider lands, shallower cuts
    for z in rows:
        x = -width / 2 + 0.4 * s
        while x < width / 2 - 0.5 * s * gap ** 2:
            kind = rng.integers(0, 4)
            for dx, dz, ang in ([(0, 0.0, -90)], [(0, 0.05, -90), (0.62, 0.05, -90)], [(0.1, 0.25, 0), (0.1, -0.3, 0)],
                                [(0, 0.3, -45), (0.5, 0.05, -90)])[kind]:
                a = math.radians(ang)
                d = ux * math.cos(a) + uz * math.sin(a)
                p = o + ux * (x + dx * s * gap) + uz * (z + dz * s) - d * 0.42 * s
                g.sub(FlatCone(p, p + d * 0.85 * s, 0.24 * s, 0.09 * s, depth, side=np.cross(n, d), rr=0.02), k=0.03)
            x += (0.95, 1.5, 1.35, 1.4)[kind] * s * gap


def _base_props(H, R_top, seed):
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 6.0), config.vox(0.125))
    n1 = Noise3(1.6, seed)
    hx, hy = 7.7, 17.6
    g.add(Box(P(0, 0.4, PT / 2 - 0.4), (hx, hy, PT / 2 + 0.4), 0.16))
    # broken corner, front right: a fractured face and the piece that came off
    cn = _n(np.array([-0.8, -0.72, 0.3]))
    g.sub(Func(lambda X, Y, Z: -(cn[0] * (X + 6.3) + cn[1] * (Y + 15.8) + cn[2] * (Z - H - 1.5) + 0.35 * n1(X, Y, Z)) * 0.8,
               P(-9, -19, 0.1), P(-3.4, -13, 3.2)), k=0.05)
    for c, e, r in (((-9.4, -18.6, 0.6), (1.4, 1.0, 0.75), (14, -10, 33)), ((-11.8, -17.2, 0.4), (0.8, 0.65, 0.5), (-10, 12, 70)),
                    ((-7.4, -20.6, 0.35), (0.6, 0.8, 0.45), (8, 14, 15))):
        g.add(Box(P(*c), e, 0.12, rot_matrix(*r)), k=0.05)
    rows, cs = (0.0,), 1.3
    for sx in (-1, 1):
        y0 = 1.6 if sx < 0 else 0.4
        _cuneiform(g, P(sx * hx, y0, PT / 2), (0, sx, 0), (0, 0, 1), (sx, 0, 0), 32.0 - (2.4 if sx < 0 else 0), rows, rng, cs)
    _cuneiform(g, P(1.4, 0.4 - hy, PT / 2), (1, 0, 0), (0, 0, 1), (0, -1, 0), 11.4, rows, rng, cs)
    _cuneiform(g, P(0, 0.4 + hy, PT / 2), (-1, 0, 0), (0, 0, 1), (0, 1, 0), 14.0, rows, rng, cs)
    for z in config.fdm_pick((PT / 2 - 0.86, PT / 2 + 0.86), ()):  # rules above and below the line (too close for FDM)
        q = [P(-hx, 0.4 - hy, z), P(hx, 0.4 - hy, z), P(hx, 0.4 + hy, z), P(-hx, 0.4 + hy, z)]
        for i in range(4):
            g.sub(_limb([q[i], q[(i + 1) % 4]], [0.13, 0.13], 1), k=0.05)
    bd = config.fdm_pick(0.9, 1.7)
    q = [P(x, y, PT) for x, y in ((bd - hx, 0.4 + bd - hy), (hx - bd, 0.4 + bd - hy), (hx - bd, 0.4 + hy - bd), (bd - hx, 0.4 + hy - bd))]
    for i in range(4):  # incised border on top
        g.sub(_limb([q[i], q[(i + 1) % 4]], [config.fdm_pick(0.2, 0.16)] * 2, 1), k=0.06)
    for x, y, z, e in ((hx, 7.4, PT, 0.55), (-hx, -3.0, PT, 0.6), (hx, 17.9, PT, 0.9), (-hx, 11.0, PT, 0.45), (2.6, 0.4 - hy, PT, 0.5)):  # chips
        g.sub(Ellipsoid(P(x, y, z), (e, e * 1.5, e * 0.7), rot_matrix(0, 20, 30 * x)), k=0.08)
    # fallen block with a rosette, on its left
    M = rot_matrix(0, 14, 24)
    bc = P(14.6, -9.6, 1.5)
    g.add(Box(bc, (3.5, 3.5, 1.5), 0.2, M))
    g.sub(Box(bc + M @ np.array([0, 0, 1.6]), (config.fdm_pick(2.95, 2.5), config.fdm_pick(2.95, 2.5), 0.42), 0.1, M), k=0.05)
    g.add(_rosette(bc + M @ np.array([0, 0, 1.1]), M[:, 2], config.fdm_pick(2.6, 2.3), up=M[:, 1], petals=10, h=0.5), k=0.03)
    fn = M @ _n(np.array([0.8, 0.7, 0.35]))
    fp = bc + M @ np.array([2.6, 2.6, 0.8])
    g.sub(Func(lambda X, Y, Z: -((X - fp[0]) * fn[0] + (Y - fp[1]) * fn[1] + (Z - fp[2]) * fn[2] + 0.4 * n1(X, Y, Z)) * 0.8, fp - 3.2, fp + 3.2), k=0.05)
    for c, e, r in (((18.4, -4.6, 0.5), (1.1, 0.8, 0.6), (12, 9, 50)), ((15.6, -3.8, 0.35), (0.6, 0.7, 0.45), (-9, 12, 10)), ((19.4, -7.4, 0.3), (0.5, 0.6, 0.4), (9, 2, 80))):
        g.add(Box(P(*c), e, 0.12, rot_matrix(*r)), k=0.05)
    # clay tablet leaning on the plinth, on its right
    T = rot_matrix(0, -58, 0) @ rot_matrix(0, 0, 90)
    tc = P(-9.6, -5.4, 2.05)
    g.add(Box(tc, (2.1, 2.9, 0.62), 0.45, T), k=0.05)
    _cuneiform(g, tc + T[:, 2] * 0.62, T[:, 0], T[:, 1], T[:, 2], 3.7, config.fdm_pick((1.9, 0.65, -0.6, -1.85), (1.1, -1.0)), rng, config.fdm_pick(0.85, 1.2))
    # offering bowl with dates
    bw = P(-13.6, 5.6, 0.0)
    g.add(_limb([bw + (0, 0, 0.2), bw + (0, 0, 0.9)], [1.4, 1.0], 2), k=0.2)
    g.add(Ellipsoid(bw + (0, 0, 2.3), (2.7, 2.7, 1.8)), k=0.3)
    g.sub(Box(bw + (0, 0, 4.0), (3.4, 3.4, 1.5)))
    g.add(Torus(bw + (0, 0, 2.45), (0, 0, 1.0), 2.45, config.r_feature(0.34)), k=0.08)
    g.sub(Ellipsoid(bw + (0, 0, 2.9), (2.1, 2.1, 0.9)), k=0.08)
    for j in range(9):
        a, r = 2.4 * j, 0.55 * math.sqrt(j)
        g.add(Ellipsoid(bw + (r * math.cos(a), r * math.sin(a), 2.55 - 0.1 * r), (0.72, 0.48, 0.45), rot_matrix(0, 12, 50 * j)), k=0.04)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, np.maximum((H - 0.5) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3))).astype(np.float32)
    return g.to_manifold()


def _fleece(f, rows, r, k=0.1):
    """Curls on the surface: rows of (origin inside, outward direction). Points are found before any curl is added."""
    pts = []
    for i, row in enumerate(rows):
        for j, (o, d) in enumerate(row):
            p = f.surface_point(o, d, t_max=9.0)
            if p is not None:
                e = 0.25
                gr = np.array([f.sample([p + v * e])[0] - f.sample([p - v * e])[0] for v in np.eye(3)])
                pts.append((p, _n(gr), 1 if (i + j) % 2 else -1, 1.7 * j + i))
    for p, n, t, ph in pts:
        f.add(Curl(p + n * 0.08, n, r, t, ph), k=k)


def _body(H):
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-8.0, -17.0, H + PT - 0.4), (8.0, 19.0, H + 31.0), config.vox(0.15))
    ops = [("add", Ellipsoid(P(0, -2.2, 17.4), (4.9, 7.4, 5.7)), 0.0),  # rib cage
           ("add", Ellipsoid(P(0, 4.4, 17.2), (4.6, 7.0, 5.0)), 2.0),  # belly
           ("add", Ellipsoid(P(0, 10.2, 18.2), (4.4, 4.4, 4.7)), 1.8),  # rump
           ("add", Ellipsoid(P(0, -8.4, 17.4), (4.3, 3.7, 5.5)), 1.8),  # breast
           ("add", Ellipsoid(P(0, -6.6, 22.4), (3.8, 4.6, 4.0), rot_matrix(24, 0, 0)), 2.0),  # crest
           ("add", _limb([P(0, -7.0, 22.0), P(0, -8.8, 28.0)], [3.6, 2.8], 2), 1.6)]
    hooves = []

    def fore(sx, x, y, sy):
        kn, fl, hf = P(x, y + 0.55, 9.6), P(x, y + 0.7, PT + 2.6), P(x, y, PT)
        el = P(sx * 3.4, sy + 0.9, 14.0)
        ops.extend([("add", Ellipsoid(P(sx * 3.3, sy + 0.8, 18.6), (1.9, 3.0, 4.5), rot_matrix(-12, 0, 0)), 0.9),  # shoulder
                    ("add", Ellipsoid(P(sx * 3.7, sy + 0.4, 15.2), (1.6, 2.1, 2.9)), 0.7),
                    ("add", _limb([el, (el + kn) / 2 + (sx * 0.15, -0.15, 0.3), kn], [2.0, 1.65, 1.2], 4), 0.7),
                    ("add", Ellipsoid((el * 0.6 + kn * 0.4) + (sx * 0.55, -0.5, 0.2), (0.95, 1.0, 2.1)), 0.35),  # extensor
                    ("add", Ellipsoid(kn + (0, -0.25, 0), (1.3, 1.25, 1.2)), 0.35),
                    ("add", _limb([kn, fl], [1.12, 0.98], 2), 0.4),
                    ("add", _limb([kn + (0, 0.65, -0.4), fl + (0, 0.55, 0.3)], [0.6, 0.62], 2), 0.25)])  # tendon
        hooves.append((hf, fl))

    def hind(sx, x, y):
        hp, st, hk = P(sx * 2.6, 10.6, 18.6), P(sx * 3.7, y - 0.6 + 0.35 * (10.4 - y), 13.6), P(x, y + 2.2, 9.0)
        fl, hf = P(x, y + 0.9, PT + 2.6), P(x, y, PT)
        ops.extend([("add", Ellipsoid((hp + st) / 2 + (sx * 0.35, 0.8, 0.2), (2.1, 3.6, 4.6), rot_matrix(16, 0, 0)), 1.0),  # thigh
                    ("add", Ellipsoid(st + (0, -0.2, 0.2), (1.5, 1.6, 1.8)), 0.8),  # stifle
                    ("add", _limb([st + (0, 0.7, 0.4), (st + hk) / 2 + (0, 0.3, 0.2), hk], [2.1, 1.7, 1.05], 4), 0.7),
                    ("add", _limb([st + (0, 2.8, 0.2), hk + (0, 0.75, 0.5)], [0.95, 0.6], 2), 0.4),  # Achilles tendon
                    ("add", Ellipsoid(hk + (0, 0.35, 0.05), (1.12, 1.3, 1.2)), 0.35),
                    ("add", _limb([hk, fl], [1.12, 1.0], 2), 0.4),
                    ("add", _limb([hk + (0, 0.75, -0.3), fl + (0, 0.6, 0.3)], [0.58, 0.6], 2), 0.25)])
        hooves.append((hf, fl))
    fore(-1, -2.75, -11.2, -8.0)
    fore(1, 2.75, -11.2, -8.0)
    fore(1, 3.35, -3.4, -5.2)  # the fifth leg
    hind(1, 3.2, 6.6)
    hind(-1, -3.2, 12.6)
    for hf, fl in hooves:
        ops += [("add", Ellipsoid(fl + (0, -0.1, 0), (1.25, 1.3, 1.0)), 0.3), ("add", _limb([fl, hf + (0, 0.35, 1.5)], [1.1, 1.1], 2), 0.3)]
    f.apply_ops(ops)
    for hf, fl in hooves:
        f.sub(Torus(hf + (0, 0.45, 2.15), (0, 0, 1.0), 1.5, 0.13), k=0.12)
        f.add(_hoof(hf), k=0.08)
        for q in (-1, 1):
            f.add(Ellipsoid(fl + (q * 0.55, 1.15, -0.1), (0.42, 0.45, 0.6)), k=0.12)  # dewclaws
    for sx in (-1, 1):  # engraved ribs and the flank fold
        for j in range(5):
            y = 0.6 + 1.35 * j
            pts = [f.surface_point(P(0, y + 1.3 * q * q, 17.6), (sx, 0, 0.55 - 1.2 * q), t_max=8) for q in np.linspace(0, 1, 7)]
            pts = [p for p in pts if p is not None]
            if len(pts) > 3:
                f.sub(Tube(pts, np.interp(np.linspace(0, 1, len(pts)), [0, 0.5, 1], [0.1, 0.27, 0.1])), k=0.35)
    # ---- fleece
    r = config.fdm_pick(0.74, 0.95)
    st = r * 1.72
    rows = []
    for i in range(int(10.5 / st)):  # breast, between the shoulders
        z = 12.6 + i * st
        w = 2.9 if z > 15 else 1.9
        n = int(2 * w / st) + 1 + (i % 2)
        rows.append([(P(x * 0.8, -7.4, z), (0.13 * x, -1.0, 0)) for x in (np.arange(n) - (n - 1) / 2) * st])
    for sx in (-1, 1):  # along the belly
        for i in range(2):
            rows.append([(P(0, y, 16.4), (sx * (0.55 + 0.42 * i), 0, -1.0)) for y in np.arange(-0.6 + 0.5 * st * i, 5.0, st)])
        rows.append([(P(0, 10.0, z), (sx * 0.62, 1.0, 0)) for z in np.arange(13.0, 21.5, st)])  # back of the haunch
    for i in range(3):  # spine
        rows.append([(P(0, y, 18.6), (0.27 * (i - 1), 0, 1.0)) for y in np.arange(0.6 + 0.5 * st * (i % 2), 13.5, st)])
    cr = np.array(spline([P(0, -8.6, 28.6), P(0, -7.0, 25.8), P(0, -5.0, 22.8), P(0, -1.6, 19.6)], 8))
    al = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(cr, axis=0), axis=1))])
    for i, a in enumerate(np.arange(0.0, al[-1], st * 0.8)):  # crest, from the hair to the withers
        o = np.array([np.interp(a, al, cr[:, k]) for k in range(3)])
        q = a / al[-1]
        n = 5 - i % 2
        rows.append([(o - (0, 0.4, 0.8), (math.sin(t), 0.95 * (1 - q) * math.cos(t) + 0.1, (0.35 + 0.65 * q) * math.cos(t))) for t in (np.arange(n) - (n - 1) / 2) * 0.4])
    _fleece(f, rows, r)
    # ---- tail: a plait down the back of the right leg, ending in a tuft of curls
    tl = np.array(spline([P(0, 13.6, 20.6), P(-0.3, 15.9, 19.6), P(-1.2, 16.6, 16.0), P(-2.2, 16.3, 12.0), P(-2.8, 15.9, 9.4)], 8))
    f.add(Tube(tl, np.linspace(1.0, 0.72, len(tl)), exact=True), k=0.6)
    for i in range(3, len(tl) - 1, 2):
        t = _n(tl[i + 1] - tl[i - 1])
        s_ = _n(np.cross(t, (0, 1.0, 0.1)))
        for q in (-1, 1):
            f.add(Ellipsoid(tl[i] + s_ * q * 0.36 + (0, 0.1, 0), (0.62, 0.78, 0.92), _basis(_n(t - s_ * q * 0.7), (0, 1.0, 0))), k=0.05)
    e = tl[-1]
    f.add(Ellipsoid(e + (-0.1, -0.2, -1.6), (1.15, 1.15, 2.3)), k=0.3)
    for i in range(4):
        for j in range(6):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / 6
            rr = 1.05 * math.sqrt(max(0.1, 1 - ((i - 1.4) / 2.6) ** 2))
            o = np.array([math.cos(a), math.sin(a), -0.1])
            f.add(Curl(e + (-0.1, -0.2, -0.3 - 0.95 * i) + o * rr, o, r * 0.82, 1 if j % 2 else -1, j), k=0.06)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H + PT - 0.3) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    return f


def _wing(H, sx):
    """Upright wing: primaries, secondaries, coverts and shoulder scales on both faces."""
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field(P(*((-15.0 if sx < 0 else 1.5), -9.5, 12.0)), P(*((-1.5 if sx < 0 else 15.0), 19.5, 45.0)), config.vox(0.135))
    o = P(sx * 4.5, -4.4, 18.0)
    e1 = _n(np.array([sx * 0.13, 1.0, 0.0]))  # back
    e2 = np.array([sx * 0.25, 0, 1.0])
    e2 = _n(e2 - e1 * (e2 @ e1))  # up and out
    n = np.cross(e1, e2) * sx  # outward
    if n[0] * sx < 0:
        n = -n
    M = np.stack([e1, e2, n], 1)
    t = config.fdm_pick(0.46, 0.62)

    def tier(N, a0, a1, L0, L1, w, off, root, curve):
        for side in ((0,) if off == 0 else (-1, 1)):
            for i in range(N):
                q = i / (N - 1)
                a = math.radians(a0 + (a1 - a0) * q)
                L = L0 + (L1 - L0) * q ** 1.3
                d = np.array([math.cos(a), math.sin(a)])
                up = np.array([-d[1], d[0]])
                r0 = np.array([root[0] + (root[2] - root[0]) * q, root[1] + (root[3] - root[1]) * q])
                pts = [r0, r0 + d * L * 0.35 - up * curve * 0.8, r0 + d * L * 0.7 - up * curve * 0.75, r0 + d * L]
                f.add(Feather(o, M, pts, w, t, side * off + 0.16 * (1 if i % 2 else -1)), k=0.03)
    tier(12, 66, 7, 19.0, 12.5, 1.15, 0.0, (1.2, 6.2, 3.4, -0.8), 1.2)
    tier(10, 70, 6, 11.5, 8.2, 1.05, 0.5, (0.9, 5.2, 2.4, -1.0), 0.8)
    tier(8, 74, 4, 6.6, 5.2, 0.98, 0.95, (0.5, 3.8, 1.4, -1.0), 0.4)
    # leading edge and the shoulder pad under the scales
    W = lambda u, v, w=0.0: o + M @ np.array([u, v, w])  # noqa: E731
    f.add(_limb([W(0.2, -2.6), W(-0.5, 1.2), W(0.4, 5.2), W(2.2, 9.4), W(4.6, 14.2)], [1.7, 1.75, 1.35, 0.95, 0.6]), k=0.3)
    f.add(Ellipsoid(W(0.8, 0.4), (3.3, 4.0, 1.7), M), k=0.6)
    sc = []
    for i in range(7):
        for j in range(6):
            u, v = 3.7 - 1.0 * i, -3.1 + 1.36 * j + 0.68 * (i % 2)
            for side in (-1, 1):
                p = f.surface_point(W(u, v), n * side, t_max=3.0)
                if p is not None and math.hypot(u - 0.8, 0.86 * (v - 0.4)) < 3.5:
                    sc.append((p, side))
    for p, side in sc:  # overlapping scales, tips to the back
        nn = _n(n * side * 1.0 - e1 * 0.3)
        f.add(Ellipsoid(p, (1.42, 0.86, 0.36), np.stack([_n(np.cross(e2, nn)), e2, nn], 1)), k=0.03)
    if config.FDM:
        f.d -= 0.05
    return f.to_manifold()


def CW():
    """Width of a plait or curl in the beard and hair."""
    return config.fdm_pick(1.08, 1.3)


def _relief(u, v, plait, s=1.0):
    """Hair relief height over (u across, v down): wavy plaits, or rows of spiral curls. plait: 0..1 mask."""
    cw = CW() * s
    q = (u / cw) % 1.0 - 0.5
    twist = np.abs(((v / (0.8 * s) + np.abs(q) * 1.1) % 1.0) - 0.5) * 2
    pl = 0.3 * np.sqrt(np.clip(1 - (q / 0.5) ** 2, 0, 1)) - 0.13 * (1 - twist)
    rv = (v / cw) % 1.0 - 0.5
    rho = np.sqrt(q * q + rv * rv) * cw
    sg = np.where((np.floor(u / cw) % 2) == 0, 1.0, -1.0)
    cu = 0.42 * np.sqrt(np.clip(1 - (rho / (0.52 * cw)) ** 2, 0, 1)) - 0.13 * (0.5 - 0.5 * np.cos(2 * np.pi * rho / (0.46 * cw) + sg * np.arctan2(rv, q)))
    return np.where(plait > 0.5, pl, cu)


def _head(H, hc):
    rf = config.r_feature
    L = lambda x, y, z: hc + np.array([x, y, z], float)  # noqa: E731
    f = Field(hc + (-7.0, -6.4, -12.6), hc + (7.0, 6.2, 11.6), config.vox(0.105))
    E = lambda c, r, R=None: Ellipsoid(L(*c), r, R)  # noqa: E731
    f.apply_ops([("add", E((0, 0.4, 0.4), (3.0, 3.1, 3.5)), 0.0), ("add", E((0, -1.2, -1.0), (2.55, 2.35, 3.0)), 0.6),
                 ("add", E((0, 1.0, -4.4), (3.0, 3.0, 4.6)), 0.8)])
    ops = []
    for sx in (-1, 1):
        ops += [("add", E((sx * 1.4, -2.55, -1.05), (0.95, 0.85, 0.85)), 0.45),  # cheeks
                ("sub", E((sx * 1.2, -3.55, 0.12), (0.86, 0.5, 0.5)), 0.25)]
    ops += [("add", _limb([L(0, -3.2, 0.75), L(0, -3.85, -0.2), L(0, -4.05, -0.95)], [0.42, 0.46, 0.55]), 0.18),
            ("add", E((0, -3.45, -2.1), (1.1, 0.5, 0.75)), 0.35)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.45, -3.62, -1.08), (0.36, 0.42, 0.32)), 0.1),  # nostril wings
                ("add", E((sx * 1.2, -2.98, 0.1), (0.74, 0.52, 0.44), rot_matrix(0, sx * -5, 0)), 0.03),  # eyeball
                ("add", _limb([L(sx * 0.42, -3.3, 0.0), L(sx * 1.15, -3.56, 0.5), L(sx * 2.05, -2.9, 0.14)], [config.fdm_pick(0.3, 0.27)] * 3), 0.06),  # lids
                ("add", _limb([L(sx * 0.42, -3.3, 0.0), L(sx * 1.2, -3.46, -0.36), L(sx * 2.05, -2.9, 0.14)], [config.fdm_pick(0.3, 0.23)] * 3), 0.06),
                ("add", _limb([L(0, -3.55, 0.95), L(sx * 0.95, -3.5, 1.32), L(sx * 1.85, -3.0, 1.12), L(sx * 2.45, -2.3, 0.6)], [0.3, 0.36, 0.32, 0.25]), 0.08),  # joined brows
                ("add", _limb([L(0, -4.0, -1.62), L(sx * 0.8, -3.95, -1.78), L(sx * 1.6, -3.5, -2.1), L(sx * 1.95, -3.3, -1.75)], [0.36, 0.4, 0.34, 0.24]), 0.08)]  # moustache
    ops += [("add", _limb([L(-0.8, -3.75, -2.2), L(0, -4.0, -2.3), L(0.8, -3.75, -2.2)], [0.18, 0.32, 0.18]), 0.05)]  # lower lip
    f.apply_ops(ops)
    for sx in (-1, 1):
        f.sub(Sphere(L(sx * 1.17, -3.62, 0.12), 0.2), k=0.04)  # pupil

    # squared beard: plaits, two rows of curls, plaits, three rows of curls
    cw = CW()
    nb = config.fdm_pick(7, 6)  # rows in the beard

    def beard(X, Y, Z):
        x, y, z = X - hc[0], Y - hc[1], Z - hc[2]
        v = -z - 2.75
        hwid = 2.75 - 0.05 * v
        yf = -3.55 - 0.1 * v + 0.07 * x * x
        core = smax(np.abs(x) - hwid, np.maximum(yf - y, y + 0.6), 0.5)
        vb = v / cw
        mask = ((vb < 1) | ((vb > 2) & (vb < 4))) * 1.0
        side = np.abs(x) > hwid - 0.1
        rel = _relief(np.where(side, y, x), v, mask)
        step = 0.16 * (mask < 0.5)
        return smax(core - rel - step + 0.15, np.maximum(-v, v - nb * cw), 0.3) * 0.75
    f.add(Func(beard, hc + (-3.6, -5.6, -2.75 - nb * cw - 0.5), hc + (3.6, -0.2, -2.3)), k=0.08)
    for sx in (-1, 1):  # curls up the cheeks to the ears
        for j, (x, y, z) in enumerate(((1.75, -3.05, -2.95), (2.35, -2.35, -2.35), (2.6, -1.75, -1.45), (2.75, -1.35, -0.5), (0.75, -3.8, -3.0))):
            f.add(Curl(L(sx * x, y, z), (sx * x, -2.6 if j in (0, 4) else -1.2, 0), config.fdm_pick(0.6, 0.72), sx, j), k=0.05)

    # hair: waves off the brow and down behind the ears to a roll of curls on each shoulder
    def hair(X, Y, Z):
        x, y, z = X - hc[0], Y - hc[1], Z - hc[2]
        q = np.clip(-z / 8.0, 0, 1)
        ax, ay = 3.05 + 1.75 * q ** 1.2, 2.7 + 0.9 * q
        yy = y - 1.0 - 0.4 * q
        k = np.sqrt((x / ax) ** 2 + (yy / ay) ** 2)
        th = np.arctan2(x, yy)
        core = (k - 1) * np.minimum(ax, ay)
        d = core - _relief(th * 3.9, -z - 8.2, (z > -8.2 + 3 * cw) * 1.0) + 0.1
        return np.maximum(smax(d, np.maximum(z - 1.8, -z - 8.2), 0.3), -y - 1.05) * 0.72
    f.add(Func(hair, hc + (-5.6, -1.2, -8.8), hc + (5.6, 5.6, 2.2)), k=0.06)
    for sx in (-1, 1):  # bull's ears with pendants
        b0, tip = L(sx * 2.9, -0.7, 0.35), L(sx * 6.0, -1.25, -0.35)
        t = config.fdm_pick(0.95, 1.2)
        nn = _n(np.array([sx * -0.15, -1.0, 0.25]))
        sd = np.cross(nn, tip - b0)
        f.add(FlatCone(b0, tip, 0.95, 0.42, t, side=sd, rr=0.3), k=0.2)
        f.sub(FlatCone(b0 + (tip - b0) * 0.22 + nn * t * 0.62, b0 + (tip - b0) * 0.86 + nn * t * 0.62, 0.52, 0.16, 0.7, side=sd, rr=0.2), k=0.1)
        f.add(_limb([L(sx * 3.7, -1.2, -0.5), L(sx * 3.75, -1.35, -1.6)], [rf(0.32), rf(0.36)], 2), k=0.08)
        f.add(Ellipsoid(L(sx * 3.75, -1.3, -2.2), (0.55, 0.55, 0.8)), k=0.06)

    # crown
    f.add(Func(lambda X, Y, Z: smax((np.sqrt((X - hc[0]) ** 2 + (Y - hc[1] - 0.2) ** 2) - (3.2 + 0.05 * (Z - hc[2] - 1.5))) * 0.95,
                                    np.maximum(Z - hc[2] - 8.4, hc[2] + 1.35 - Z), 0.25), hc + (-3.7, -3.6, 1.3), hc + (3.7, 4.0, 8.5)), k=0.05)
    cc = L(0, 0.2, 0)
    ring = lambda a, r, z: cc + np.array([math.sin(a) * r, -math.cos(a) * r, z])  # noqa: E731  a = 0 at the front
    f.add(Torus(cc + (0, 0, 1.65), (0, 0, 1.0), 3.2, 0.36), k=0.05)
    for z in (6.05, 7.75):
        f.add(Torus(cc + (0, 0, z), (0, 0, 1.0), 3.42, rf(0.27)), k=0.05)
    nr = config.fdm_pick(14, 10)
    for j in range(nr):
        a = 2 * math.pi * j / nr
        f.add(_rosette(ring(a, 3.4, 6.9), (math.sin(a), -math.cos(a), 0), config.fdm_pick(0.66, 0.85), petals=6, h=config.fdm_pick(0.3, 0.36)), k=0.03)
    nf = config.fdm_pick(18, 13)
    for j in range(nf):  # feathers standing round the top
        a = 2 * math.pi * (j + 0.5) / nf
        rd = np.array([math.sin(a), -math.cos(a), 0])
        f.add(FlatCone(ring(a, 3.0, 8.0), ring(a, 3.25, 9.5), config.fdm_pick(0.5, 0.66), config.fdm_pick(0.48, 0.6), config.fdm_pick(0.75, 1.1), side=np.cross(rd, (0, 0, 1.0)), rr=0.2), k=0.04)
        f.sub(_limb([ring(a, 3.62, 8.2), ring(a, 3.78, 9.6)], [0.13, 0.13], 2), k=0.05)
    f.add(E((0, 0.2, 8.2), (3.0, 3.0, 1.2)), k=0.1)
    for i in range(3):  # three pairs of horns, sweeping from the back to points at the front
        z = 2.35 + 1.05 * i
        for sx in (-1, 1):
            aa = np.radians(np.array([165, 120, 80, 48, 27, 15]))
            zz = z + np.array([0.0, -0.05, -0.1, 0.0, 0.42, 1.05])
            f.add(_limb([ring(sx * a, 3.42 + 0.1 * (j > 3), q) for j, (a, q) in enumerate(zip(aa, zz))], [0.5, 0.52, 0.5, 0.45, 0.36, rf(0.22)], 5), k=0.04)
    if config.FDM:
        f.d -= 0.04
    return f


def build(seed=705):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    hc = np.array([0, -10.4, H + 29.6])
    HEAD_TOP = float(hc[2] + 3.9 - H)
    m = _body(H).to_manifold() + _wing(H, -1) + _wing(H, 1) + _head(H, hc).to_manifold()
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + _base_props(H, R_top, seed) + m
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the head above the base top (crown and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamassu.py",
#  "items": [
#   {"id": "detail:lamassu", "name": "Lamassu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/lamassu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "urban"],
#     "features": ["cuneiform plinth", "curled beard", "feathered wings", "five legs", "horned crown", "human head"],
#     "gear": ["horned crown"],
#     "origin": ["mesopotamian"],
#     "pose": ["standing guard"],
#     "race": ["lamassu"],
#     "role": ["guardian"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
