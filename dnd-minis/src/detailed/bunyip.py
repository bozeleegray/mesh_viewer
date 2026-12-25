"""Bunyip, Large, 50 mm base: the booming water-monster of Australian billabong folklore. It hauls its bulk out of
the pool at night, over the camp of a swagman who boiled his billy too close to the water.

Detail pass: a built animal in place of a lump with noise on it.
- Body: a bull seal's bulk on a spline, chest high on the bank and rump awash, with blubber rolls round the neck and
  flanks, a coat of wet locks that lie along the body, a shaggy mane and a crest of locks down the spine.
- Limbs: shoulders, bent elbows and forearms ending in broad webbed flippers that follow the ground (`_flipper`),
  ridged with five finger bones and clawed; hind flippers spread on the water and a ribbed paddle tail raised.
- Head: whisker pads, wrinkled snout, brow ridges, small folded ears, jaws wide with teeth and tongue, long tusks.

Base: a mud bank round a rippled pool, one height field (`_Land`); reedmace with strap leaves, lily pads with a
flower and a frog, a rolled swag, a billy can knocked on its side and a slouch hat, with
bootprints leading away.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise2, Sphere, rot_matrix, smax
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _basis, _n, _smoothstep, fur_pass
from detailed.folk import Torus
from detailed.nemean_lion import _limb, _lock
from detailed.undead import Tube

META = {"name": "Bunyip", "diam": 50.0, "size": "L", "height": 27.0, "color": (112, 98, 74)}
TAGS = {"category": "monster", "race": "bunyip", "creature_type": "monstrosity", "role": "lurker",
        "weapons": ["bite", "tusks", "claws"], "gear": [], "armor": "none",
        "features": ["tusks", "flippers", "shaggy", "mane", "paddle tail", "billabong", "reeds", "swagman's camp"],
        "pose": "heaving out of the water, bellowing"}
HEAD_TOP = None
WATER = 1.25  # pool level above the base top


class _Land:
    """The billabong as height fields above the base top: ground(x, y), water(x, y) and top, their maximum."""

    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2, self.n3 = Noise2(5.0, seed), Noise2(1.5, seed + 1), Noise2(0.6, seed + 2)

    def ground(self, x, y):
        r = np.sqrt(x * x + y * y)
        p = np.sqrt(((x - 0.5) / 17.0) ** 2 + ((y - 7.6) / 12.0) ** 2) + 0.09 * self.n1(x, y)
        front = _smoothstep(5.0, -11.0, y)
        h = 0.2 + 1.5 * _smoothstep(0.86, 1.08, p) + 1.9 * front * _smoothstep(1.0, 1.4, p)
        land = _smoothstep(0.9, 1.1, p)
        h = h + land * (0.3 * self.n1(x + 9, y) + 0.17 * self.n2(x, y) + 0.06 * self.n3(x, y))
        for px, py, a in ((8.6, -18.9, 0.5), (12.6, -17.8, 0.15), (4.6, -17.6, 0.1)):  # bootprints of a man leaving in a hurry
            u, v = math.cos(a) * (x - px) + math.sin(a) * (y - py), -math.sin(a) * (x - px) + math.cos(a) * (y - py)
            sole = np.maximum(np.sqrt(((u - 0.45) / 1.25) ** 2 + (v / 0.72) ** 2) - 1, -9.0)
            heel = np.sqrt(((u + 1.35) / 0.62) ** 2 + (v / 0.62) ** 2) - 1
            e = np.minimum(sole, heel)
            h = h - 0.5 * _smoothstep(0.12, -0.12, e) + 0.16 * np.exp(-((e - 0.3) / 0.16) ** 2)
        return h * _smoothstep(self.R + 0.3, self.R - 2.4, r) ** 0.6

    def water(self, x, y):
        q = np.sqrt((x / 7.6) ** 2 + ((y - 5.0) / 11.5) ** 2)  # rings spreading from the body
        w = 0.17 * np.cos(2 * np.pi * (q - 1.0) / 0.27) * np.exp(-np.clip(q - 1.0, 0, 9) / 0.8)
        for cx, cy, a in ((13.4, 12.0, 0.1), (-12.6, 13.0, 0.1)):
            s = np.sqrt((x - cx) ** 2 + (y - cy) ** 2)
            w = w + a * np.cos(2 * np.pi * s / 1.7) * np.exp(-s / 3.5)
        r = np.sqrt(x * x + y * y)
        return (WATER + w) * _smoothstep(self.R + 0.3, self.R - 1.6, r) ** 0.5

    def top(self, x, y):
        return np.maximum(self.ground(x, y), self.water(x, y))

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _flipper(c, ang, L, ref, H, spread=1.05, web=0.6, bone=0.8, heel=2.4, n=5):
    """A webbed flipper lying on the surface z = H + ref(x, y): heel at c (x, y), fingers fanned about the heading
    `ang` (radians). Returns (primitive, [(claw root, direction)])."""
    web, bone = config.fdm_pick(web, web + 0.35), config.fdm_pick(bone, bone + 0.1)
    th = np.linspace(-spread, spread, n)
    ln = L * (1.0 - 0.13 * np.abs(np.linspace(-1, 1, n)) ** 1.5)
    ca, sa = math.cos(ang), math.sin(ang)

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        u, v = ca * dx + sa * dy, -sa * dx + ca * dy
        r, t = np.sqrt(u * u + v * v) + 1e-6, np.arctan2(v, u)
        ridge, edge = 0.0, 0.76 * L
        for ti, li in zip(th, ln):
            off = r * np.abs(np.sin(np.clip(t - ti, -1.5, 1.5)))
            knuckle = 1 + 0.28 * np.exp(-((r / li - 0.5) / 0.09) ** 2) + 0.2 * np.exp(-((r / li - 0.82) / 0.07) ** 2)
            ridge = np.maximum(ridge, np.exp(-(off / 0.52) ** 2) * bone * knuckle)
            edge = np.maximum(edge, 0.76 * L + (li - 0.76 * L) * np.exp(-(off / 0.72) ** 2))
        thick = web + ridge + heel * np.exp(-(r / (0.36 * L)) ** 2)
        h = Z - H - ref(X, Y)
        side = np.where(np.abs(t) > spread, r * np.sin(np.clip(np.abs(t) - spread, 0, 1.57)) - 0.55, -0.55)
        side = np.where(np.abs(t) > spread + 1.57, r - 0.55, side)
        return np.maximum(smax(smax(h - thick, r - edge, 0.5), side, 0.4), -h - 0.6) * 0.72
    zc = H + float(ref(np.array([c[0]]), np.array([c[1]]))[0])
    lo, hi = np.array([c[0] - L - 1, c[1] - L - 1, zc - 2.6]), np.array([c[0] + L + 1, c[1] + L + 1, zc + 5.0])
    claws = []
    for ti, li in zip(th, ln):
        d = np.array([math.cos(ang + ti), math.sin(ang + ti)])
        p = np.asarray(c[:2], float) + d * (li - 0.5)
        claws.append((np.array([p[0], p[1], H + float(ref(p[:1], p[1:2])[0]) + web + 0.25]), np.array([d[0], d[1], 0.0])))
    return Func(fn, lo, hi), claws


def _paddle(c, along, normal, L, W):
    """Beaver-like paddle: blade from c along `along`, curling toward `normal`, thick in the middle, ribbed."""
    M = _basis(along, np.cross(along, normal))
    t = config.fdm_pick(0.42, 0.6)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.clip(w / L, 0, 1)
        a = a - 0.16 * L * q * q
        hw = W * np.sqrt(np.clip(1 - np.where(q > 0.55, (q - 0.55) / 0.45, (0.55 - q) / 0.62) ** 2, 0.004, 1))
        e = np.abs(b) / hw
        rib = 0.1 * np.cos(2 * np.pi * (w + 0.35 * np.abs(b)) / 1.35) * (e < 1.3) * _smoothstep(1.0, 0.7, e)
        half = t + 0.75 * np.exp(-(b / 0.95) ** 2) * (1 - 0.6 * q) + rib
        out = np.maximum(np.abs(b) - hw, np.maximum(-w - 0.5, w - L))
        return smax(np.abs(a) - half, out, 0.45) * 0.66
    e = L + W
    return Func(fn, c - e, c + e)


def _head(f, c, M, s):
    """Bellowing head. Local frame: -y forward, z up, unit about the skull's radius."""
    P = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r) * s, M if R is None else M @ R)  # noqa: E731
    rf = config.r_feature
    jaw = lambda x, y, z: P(x, *(np.array([[math.cos(0.62), -math.sin(0.62)], [math.sin(0.62), math.cos(0.62)]]) @ np.array([y + 0.1, z + 0.45]) + (-0.1, -0.45)))  # noqa: E731
    JR = M @ rot_matrix(math.degrees(0.62), 0, 0)
    ops = [("add", E((0, 0.2, 0.25), (1.5, 1.65, 1.25)), 0.8),
           ("add", E((0, -1.5, 0.2), (1.0, 1.75, 0.78), rot_matrix(6, 0, 0)), 0.9),
           ("add", E((0, -1.0, 0.8), (0.5, 1.2, 0.42), rot_matrix(14, 0, 0)), 0.6)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 1.05, -0.35, -0.2), (0.62, 0.95, 0.75)), 0.7),  # cheek
                ("add", E((sx * 0.55, -2.62, 0.0), (0.72, 0.8, 0.62), rot_matrix(0, sx * 12, sx * 10)), 0.45),  # whisker pad
                ("add", _limb([P(sx * 0.3, -1.75, 0.86), P(sx * 0.85, -1.38, 1.16), P(sx * 1.4, -0.7, 1.22)], [0.27 * s, 0.33 * s, 0.24 * s], 3), 0.4)]
    ops += [("add", _limb([jaw(0, 0.1, -0.45), jaw(0, -1.2, -0.72), jaw(0, -2.35, -0.72)], [0.95 * s, 0.82 * s, 0.7 * s], 4), 0.8),
            ("add", Ellipsoid(jaw(0, -2.5, -0.8), np.array([0.62, 0.5, 0.5]) * s, JR), 0.4)]
    f.apply_ops(ops)
    # mouth: the wedge between the jaws, hollowed back into the throat
    f.sub(Ellipsoid(P(0, -1.95, -0.92), np.array([0.8, 1.75, 0.62]) * s, M @ rot_matrix(18, 0, 0)), k=0.35)
    f.sub(Ellipsoid(jaw(0, -1.55, 0.02), np.array([0.6, 1.15, 0.36]) * s, JR), k=0.3)
    f.add(_limb([jaw(0, -0.3, -0.35), jaw(0, -1.3, -0.2), jaw(0, -2.1, -0.12), jaw(0.08, -2.5, -0.2)], [0.42 * s, 0.4 * s, 0.34 * s, 0.24 * s], 4), k=0.2)
    f.sub(_limb([jaw(0, -1.0, 0.2), jaw(0, -2.2, 0.22)], [0.09 * s] * 2, 2), k=0.2)
    # snout wrinkles
    for i, y in enumerate((-1.35, -1.75, -2.15)):
        pts = [f.surface_point(P(0, y, 0.2), M @ np.array([math.sin(a), 0.1 * abs(a), math.cos(a)]), t_max=1.6 * s) for a in np.linspace(-1.05, 1.05, 9)]
        pts = [p for p in pts if p is not None]
        if len(pts) > 3:
            f.sub(Tube(pts, [0.24] * len(pts)), k=0.35)
    face = [LockFur([(P(0, -0.3, 0.7), P(0, 0.6, 0.4), 1.25 * s), (P(-1.1, -0.2, -0.1), P(1.1, -0.2, -0.1), 0.9 * s), (jaw(0, -0.3, -0.9), jaw(0, -2.2, -1.2), 0.75 * s)],
                    M @ np.array([0, 1.0, -0.35]), 0.7, 2.0, 0.2, 77)]
    fur_pass(f, face, LockFur([], (0, 1, 0), 1.0, 2.0, 0.0, 78), band=0.6)
    # nose leather
    f.add(E((0, -3.18, 0.52), (0.5, 0.34, 0.34)), k=0.15)
    for sx in (-1, 1):
        f.sub(_limb([P(sx * 0.22, -3.6, 0.5), P(sx * 0.42, -3.25, 0.62)], [0.13 * s, 0.09 * s], 2), k=0.08)
        # eye: deep socket, ball, heavy lids
        eo = P(sx * 0.96, -1.24, 0.7)
        f.sub(Sphere(eo + M @ np.array([sx * 0.2, -0.22, 0.0]) * s, 0.36 * s), k=0.3)
        f.add(Sphere(eo, 0.36 * s), k=0.04)
        ax = _n(M @ np.array([sx * 0.8, -0.75, 0.1]))
        B = _basis(ax, M[:, 2])
        for a0, a1, r in ((25 - 14 * sx, 155 - 14 * sx, 0.15), (205, 335, 0.1)):
            pts = [eo + s * (0.13 * ax + 0.37 * (B[:, 0] * math.cos(q) + B[:, 1] * math.sin(q))) for q in np.radians(np.linspace(a0, a1, 8))]
            f.add(Tube(pts, [r * s] * 8, exact=True), k=0.12)
        f.sub(Sphere(eo + ax * 0.37 * s, 0.11 * s), k=0.05)
        # whisker follicles in rows
        for i in range(3):
            for j in range(4):
                o = P(sx * 0.4, -2.55, 0.0)
                d = M @ np.array([sx * (0.95 - 0.2 * j), -0.35 - 0.3 * j, 0.35 - 0.33 * i])
                p = f.surface_point(o, d, t_max=1.4 * s)
                if p is not None:
                    f.sub(Sphere(p, 0.2), k=0.08)
        if not config.FDM:
            for z, w in ((0.12, 0.0), (-0.12, 0.35), (-0.36, 0.7)):  # drooping bristles
                f.add(_limb([P(sx * 1.05, -2.6, z), P(sx * 1.6, -2.65 + 0.2 * w, z - 0.12), P(sx * 1.95, -2.45 + 0.3 * w, z - 0.75)], [0.36, 0.33, 0.3], 4), k=0.1)
        # tusk: a socket swelling, then a long curve down and forward
        f.add(E((sx * 0.66, -2.72, -0.38), (0.36, 0.36, 0.4)), k=0.25)
        f.add(_limb([P(sx * 0.66, -2.7, -0.3), P(sx * 0.84, -2.98, -1.2), P(sx * 0.9, -2.98, -2.0), P(sx * 0.84, -2.7, -2.75)], [0.27 * s, 0.26 * s, 0.21 * s, rf(0.32)], 5), k=0.06)
        # teeth: upper cheek teeth, lower row and canine
        for i, y in enumerate((-1.2, -1.55, -1.9, -2.25)):
            f.add(_limb([P(sx * 0.72, y, -0.36), P(sx * 0.7, y, -0.8)], [0.15 * s, rf(0.2)], 2), k=0.04)
        for i, y in enumerate((-1.1, -1.5, -1.9, -2.35)):
            b = 0.2 if i == 3 else 0.0
            f.add(_limb([jaw(sx * (0.66 - 0.1 * i / 3), y, -0.35), jaw(sx * 0.62, y, 0.12 + b)], [0.16 * s, rf(0.2)], 2), k=0.04)
        # ear: small, folded back
        b0, tip = P(sx * 1.2, 0.35, 0.95), P(sx * 1.95, 1.15, 1.5)
        op = M @ _n(np.array([sx * 0.55, -0.8, 0.35]))
        t = config.fdm_pick(0.95, 1.25)
        f.add(FlatCone(b0, tip, 0.52 * s, 0.24 * s, t, side=np.cross(op, tip - b0), rr=0.3), k=0.25)
        f.sub(Ellipsoid(b0 + (tip - b0) * 0.55 + op * (t * 0.5 + 0.12), np.array([0.28, 0.5, 0.17]) * s, np.stack([_n(np.cross(op, tip - b0)), _n(tip - b0), _n(np.cross(np.cross(op, tip - b0), tip - b0))], 1)), k=0.12)
    return P, jaw


def _camp(g, H, land):
    """A rolled swag, a billy can on its side and a slouch hat, left at the water's edge."""
    rf = config.r_feature
    # swag: blanket roll with a spiral end, two straps and a carrying cord
    a = 0.95
    ax, c = np.array([math.cos(a), math.sin(a), 0.0]), np.array([-17.2, -8.4, 0.0])
    c[2] = H + land.at(c[0], c[1]) + 1.55
    sd = np.array([-ax[1], ax[0], 0.0])
    Rr, Lh = 2.0, 3.9

    def swag(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        w, u, v = ax[0] * d[0] + ax[1] * d[1], sd[0] * d[0] + sd[1] * d[1], d[2]
        r, t = np.sqrt(u * u + v * v), np.arctan2(v, u)
        rr = Rr + 0.09 * np.sin(3 * t + 0.8 * w) + 0.07 * np.sin(2.6 * w + 2 * t)
        rr = rr - 0.38 * (np.exp(-((w - 2.0) / 0.5) ** 2) + np.exp(-((w + 2.0) / 0.5) ** 2))  # pinched by the straps
        coil = 0.32 * np.clip(np.cos(2 * np.pi * (r / 0.72 - t / (2 * np.pi))) - 0.1, 0, 1) * (r < Rr)
        lap = 0.28 * _smoothstep(0.35, 0.0, np.abs(t - 0.7))  # the free edge
        return smax(r - rr - lap, np.abs(w) - Lh + coil, 0.35) * 0.75
    g.add(Func(swag, c - 5.2, c + 5.2))
    for w in (-2.0, 2.0):
        g.add(Torus(c + ax * w, ax, Rr - 0.12, 0.36), k=0.05)
        g.add(Ellipsoid(c + ax * w + (0, 0, Rr + 0.1) + sd * 0.4, (0.55, 0.55, 0.4)), k=0.06)
    # billy can on its side, its wire handle thrown forward, tea running out
    b, c = 2.45, np.array([17.2, -8.0, 0.0])
    ax = np.array([math.cos(b), math.sin(b), 0.1]) * -1
    ax = _n(ax)
    c[2] = H + land.at(c[0], c[1]) + 1.75
    M = _basis(ax, (0, 0, 1))
    wall = config.fdm_pick(0.62, 1.0)

    def billy(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r = np.sqrt(u * u + v * v)
        rim = 0.26 * np.exp(-((w - 2.45) / 0.26) ** 2) + 0.16 * np.exp(-((w + 1.9) / 0.22) ** 2) + 0.12 * np.exp(-((w - 0.9) / 0.22) ** 2)
        dent = 0.35 * np.exp(-(((u - 1.6) / 0.9) ** 2 + (w / 0.9) ** 2))
        out = smax(r - 2.1 - rim + dent, np.abs(w) - 2.7, 0.2)
        return np.maximum(out, -np.maximum(r - (2.1 - wall), -1.7 - w)) * 0.85
    g.add(Func(billy, c - 3.8, c + 3.8), k=0.05)
    m, u = c + ax * 2.3, _n(np.cross(ax, (0, 0, 1.0)))
    pts = [m + u * 2.2 * math.cos(q) + ax * 2.6 * math.sin(q) - (0, 0, 1.5 * math.sin(q)) for q in np.linspace(0, math.pi, 13)]
    g.add(Tube(pts, [rf(0.34)] * 13), k=0.08)
    # slouch hat, crown creased, one side of the brim turned up
    hx, hy = -0.6, -19.4
    hz = H + land.at(hx, hy) - 0.1
    Mh = rot_matrix(-12, 6, 28)
    t = config.fdm_pick(0.36, 0.52)

    def hat(X, Y, Z):
        d = [X - hx, Y - hy, Z - hz]
        u, v, w = (Mh[0, i] * d[0] + Mh[1, i] * d[1] + Mh[2, i] * d[2] for i in range(3))
        r = np.sqrt((u / 1.15) ** 2 + v * v)
        brim = 0.35 + 0.5 * np.clip(u / 3.2, 0, 2) ** 2 * (u > 0) + 0.12 * np.sin(2 * np.arctan2(v, u))
        disc = smax(r - 3.05, np.abs(w - brim) - t, 0.25)
        crease = 0.75 * np.exp(-(v / 0.5) ** 2) * _smoothstep(2.0, 0.6, np.abs(u)) + 0.3 * _smoothstep(-0.4, -1.9, u)
        crown = smax(r - 1.75 + 0.1 * w - 0.16 * np.exp(-((w - 0.85) / 0.28) ** 2), w - 2.5 + crease, 0.45)
        return np.minimum(disc, np.maximum(crown, -w - 0.5)) * 0.7
    g.add(Func(hat, np.array([hx, hy, hz]) - 4.4, np.array([hx, hy, hz]) + 4.4), k=0.12)


def _scene(H, R_top, land, seed):
    """Bank, water, plants and the camp, in one field."""
    rng = np.random.default_rng(seed)
    rf, rh = config.r_feature, config.r_haft
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 16.5), config.vox(0.15))
    g.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.82, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 5.5)))
    P = lambda x, y, z=0.0: np.array([x, y, H + land.at(x, y) + z], float)  # noqa: E731
    for x, y, s in ((13.2, -14.2, 1.5), (15.2, -13.0, 0.9), (-13.8, -15.0, 1.3), (-19.8, 2.0, 1.5), (20.2, 1.4, 1.7), (18.6, -1.0, 1.0),
                    (5.4, -20.6, 1.0), (-7.6, -19.8, 0.9), (9.0, 19.4, 1.4), (-6.8, 20.4, 1.2), (-20.4, 0.0, 0.9)):  # stones
        for j in range(2):
            o = rng.uniform(-0.35, 0.35, 2) * s
            g.add(Ellipsoid(P(x, y, 0.1 * s) + (o[0], o[1], 0), s * rng.uniform((0.75, 0.6, 0.42), (1.0, 0.85, 0.65)), rot_matrix(*rng.uniform(-14, 14, 2), rng.uniform(0, 180))), k=0.25)
    # reedmace: strap leaves arching out of a tussock, stems with a brown head and spike
    lw = config.fdm_pick(0.62, 0.8)
    for x, y, n, top in ((16.8, 11.6, 3, 13.6), (-17.6, 8.6, 3, 14.6), (-13.6, 16.0, 2, 11.8), (20.0, 5.8, 2, 10.5)):
        c = P(x, y)
        g.add(Ellipsoid(c, (2.0, 1.9, 1.0)), k=0.6)
        out = _n(np.array([x, y, 0.0]))
        for j in range(n):
            q = 2 * math.pi * j / n + x
            b = c + np.array([math.cos(q), math.sin(q), 0]) * 0.95
            h = top * (1.0 - 0.17 * j)
            tip = b + np.array([math.cos(q), math.sin(q), 0]) * 0.8 - out * 0.7 + (0, 0, h)
            mid = (b + tip) / 2 - out * 0.35
            Q = _limb([b, mid, tip], [rh(0.5), rh(0.45), rf(0.36)], 6)
            g.add(Q, k=0.15)
            a, e = mid + (tip - mid) * 0.32, mid + (tip - mid) * 0.8
            g.add(_limb([a, a + (e - a) * 0.12, a + (e - a) * 0.88, e], [0.5, 0.88, 0.84, 0.46], 3), k=0.06)
        for j in range(7):
            q = 2 * math.pi * (j + 0.5) / 7 + y + rng.uniform(-0.2, 0.2)
            d = np.array([math.cos(q), math.sin(q), 0])
            if np.linalg.norm((c + d * 3)[:2]) > R_top - 1.2:
                d = _n(d - 1.1 * out * max(0.0, d @ out))
            h, rch = top * rng.uniform(0.5, 0.92), rng.uniform(1.4, 3.0)
            pts = [c + d * 0.7, c + d * (0.8 + 0.25 * rch) + (0, 0, h * 0.55), c + d * (0.8 + 0.6 * rch) + (0, 0, h * 0.92), c + d * (0.8 + rch) + (0, 0, h)]
            sd = np.cross(d, (0, 0, 1.0))
            for o in (-0.5, 0.0, 0.5):  # a strap: three strands side by side
                g.add(_limb([p + sd * o * lw * w for p, w in zip(pts, (1.0, 1.1, 0.8, 0.1))], [rf(0.38), rf(0.36), rf(0.32), rf(0.3)], 4), k=0.12)
    for x, y, s in ((-5.8, -21.0, 0.8), (-14.8, -16.6, 0.85), (14.4, -17.2, 0.85), (21.8, -2.6, 0.8), (-21.6, -1.6, 0.85), (2.6, 21.6, 0.8)):  # grass
        c = P(x, y, -0.25)
        for j in range(9):  # plain tapering blades: the inner ones stand, the outer ones lean
            q, w = 2.4 * j + x, math.sqrt((j + 0.3) / 9)
            d = np.array([math.cos(q), math.sin(q), 0]) * w * s
            h = s * rng.uniform(3.2, 4.4) * (1.1 - 0.45 * w)
            g.add(_limb([c + d * 0.9, c + d * 1.2 + (0, 0, h * 0.5), c + d * 1.9 + (0, 0, h)], [0.5, 0.42, rf(0.28)], 3), k=0.04)
    # lily pads: notched discs with veins, on the water
    for x, y, r, a in ((-14.2, 3.4, 2.6, 0.6), (-8.0, 16.6, 1.8, 2.4), (14.4, 3.2, 2.5, 3.0), (12.8, 15.4, 1.8, 1.4), (-10.8, 7.4, 1.6, 5.2), (8.4, 17.4, 1.5, 3.0)):
        z = H + WATER

        def pad(X, Y, Z, x=x, y=y, r=r, a=a, z=z):
            q, t = np.sqrt((X - x) ** 2 + (Y - y) ** 2), np.arctan2(Y - y, X - x) - a
            t = (t + np.pi) % (2 * np.pi) - np.pi
            vein = 0.13 * np.clip(np.cos(9 * t) * 4 - 3, 0, 1) * (q < 0.85 * r)
            rim = 0.24 * _smoothstep(0.78 * r, r, q)
            notch = 0.32 * q + 0.05 - q * np.abs(np.sin(np.clip(t, -1.5, 1.5)))
            return np.maximum(smax(np.maximum(q - r, notch * (np.abs(t) < 1.5) - 9 * (np.abs(t) >= 1.5)), Z - z - 0.42 - vein - rim, 0.15), z - 0.7 - Z) * 0.8
        g.add(Func(pad, (x - r - 0.3, y - r - 0.3, z - 0.8), (x + r + 0.3, y + r + 0.3, z + 1.2)))
    c = np.array([14.5, 3.2, H + WATER + 0.6])  # water-lily flower
    for ring, (n, el, ln) in enumerate(((8, 0.3, 2.1), (6, 0.9, 1.8))):
        for j in range(n):
            q = 2 * math.pi * (j + 0.5 * ring) / n
            d = np.array([math.cos(q) * math.cos(el), math.sin(q) * math.cos(el), math.sin(el)])
            g.add(_limb([c + d * 0.2, c + d * ln * 0.6, c + d * ln], [0.4, 0.52, rf(0.3)], 3), k=0.04)
    g.add(Sphere(c + (0, 0, 0.6), 0.55), k=0.1)
    # frog on a pad, watching
    F, M, e = np.array([-14.3, 3.5, H + WATER + 1.3]), rot_matrix(0, 0, -20), 1.3
    L = lambda x, y, z: F + e * (M @ np.array([x, y, z], float))  # noqa: E731
    g.add(Ellipsoid(L(0, 0.25, 0.1), np.array([0.72, 1.15, 0.62]) * e, M @ rot_matrix(-28, 0, 0)), k=0.1)
    g.add(Ellipsoid(L(0, -0.75, 0.5), np.array([0.72, 0.72, 0.4]) * e, M @ rot_matrix(-10, 0, 0)), k=0.25)
    for sx in (-1, 1):
        g.add(Sphere(L(sx * 0.42, -0.62, 0.86), 0.3 * e), k=0.06)
        g.add(_limb([L(sx * 0.5, 0.95, -0.2), L(sx * 1.15, 0.15, 0.05), L(sx * 0.98, 1.0, -0.6), L(sx * 1.4, 0.6, -0.7)], [0.52, 0.5, 0.38, 0.36], 3), k=0.05)
        g.add(_limb([L(sx * 0.55, -0.4, 0.1), L(sx * 0.85, -0.55, -0.65), L(sx * 0.95, -0.85, -0.7)], [0.42, 0.36, 0.36], 2), k=0.06)
    _camp(g, H, land)
    X, Y, Z = g.grid()
    lim = np.maximum((H - 0.5) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25))
    g.d = np.maximum(g.d, lim).astype(np.float32)
    return g.to_manifold()


def build(seed=2041):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    land = _Land(R_top, seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-16.0, -22.5, H + 0.2), (16.0, 23.0, H + 33.0), config.vox(config.fdm_pick(0.145, 0.155)))
    # ---- trunk: rump awash, chest up on the bank, neck rearing
    axis = [P(-1.6, 15.6, 1.8), P(-1.2, 11.0, 3.8), P(-0.6, 5.4, 6.4), P(0, 0.0, 9.6), P(0.3, -4.4, 13.8), P(0.9, -7.4, 18.6), P(1.4, -9.2, 22.2)]
    ops = [("add", _limb(axis, [2.6, 4.8, 6.5, 6.7, 5.7, 4.3, 3.4], 6), 0.0),
           ("add", Ellipsoid(P(-0.4, 3.0, 5.0), (7.6, 7.6, 5.2), rot_matrix(-22, 0, 0)), 2.0),  # belly spread by its weight
           ("add", Ellipsoid(P(0.2, -5.6, 10.4), (5.0, 4.0, 5.8), rot_matrix(-20, 0, 0)), 2.0),  # chest
           ("add", Ellipsoid(P(0.2, -3.6, 5.6), (6.0, 5.6, 4.4), rot_matrix(-12, 0, 0)), 2.0)]  # breast pressed into the mud
    # ---- fore limbs: the right reaches ahead, the left is braced
    arms = []
    for sx, sh, el, wr, ang, L in ((-1, P(-5.0, -3.6, 13.0), P(-9.8, -4.4, 8.8), P(-8.6, -10.2, 0), -1.78, 6.4),
                                   (1, P(5.2, -3.2, 12.8), P(10.6, -2.0, 8.6), P(10.4, -7.0, 0), -1.32, 6.2)):
        wr = P(wr[0], wr[1], land.at(wr[0], wr[1]) + 1.9)
        v = _n(wr - el)
        ops += [("add", Ellipsoid(sh + (sx * 0.4, 0.4, 0.4), (3.0, 3.5, 4.3), rot_matrix(-14, sx * -28, 0)), 1.6),  # shoulder
                ("add", _limb([sh, (sh + el) / 2 + (0, 0, 0.5), el], [3.3, 3.0, 2.3], 4), 1.2),
                ("add", Ellipsoid((sh + el) / 2 + (sx * 0.3, 1.5, -0.5), (2.0, 2.0, 3.0), rot_matrix(0, sx * -48, 0)), 1.0),  # triceps
                ("add", Sphere(el + (sx * 0.4, 0.8, 0.1), 1.75), 0.7),
                ("add", _limb([el, el + (wr - el) * 0.4, wr], [2.2, 2.3, 1.6], 4), 0.8),
                ("add", Ellipsoid(el + v * 2.4 + (sx * 0.7, -0.4, 0.5), (1.5, 1.4, 2.8), _basis(v, (0, 0, 1))), 0.7)]
        arms.append((sx, sh, el, wr, ang, L))
    f.apply_ops(ops)
    # ---- blubber rolls: creases round the neck and over the flanks
    axs = np.array(axis)
    for i, (q, a0, a1) in enumerate(((1.5, 20, 160), (2.05, 25, 155), (2.6, 30, 150), (4.35, 5, 175), (4.8, -5, 185))):
        j = int(q)
        c = axs[j] + (axs[j + 1] - axs[j]) * (q - j)
        t = _n(axs[j + 1] - axs[j])
        B = _basis(t, (0, 0, 1))
        for lo, hi in ((a0 - 62, a0 + 38), (a1 - 38, a1 + 62)):
            pts = [f.surface_point(c + t * 0.7 * math.sin(3 * math.radians(a)), B[:, 0] * math.cos(math.radians(a)) + B[:, 1] * math.sin(math.radians(a)), t_max=10.5) for a in np.linspace(lo, hi, 16)]
            pts = [p for p in pts if p is not None and p[2] > H + 1.2]
            keep = [p for k, p in enumerate(pts) if k == 0 or np.linalg.norm(p - pts[k - 1]) < 2.2]
            if len(keep) > 4:
                f.sub(Tube(keep, 0.55 * np.sin(np.linspace(0.25, math.pi - 0.25, len(keep)))), k=0.9)
    # ---- coat
    regs = [LockFur([(axs[i], axs[i + 1], 7.6)], _n(axs[i] - axs[i + 1]) + np.array([0, 0, -0.45]), 1.2, 3.3, 0.36, seed + i) for i in range(5)]
    for sx, sh, el, wr, *_ in arms:
        regs += [LockFur([(sh + (sx * 1.2, 0, 0), el, 3.3)], el - sh + np.array([0, 0.5, -1.0]), 1.0, 2.8, 0.3, seed + 11), LockFur([(el, wr, 2.7)], wr - el, 0.85, 2.3, 0.23, seed + 12)]
    fur_pass(f, regs, LockFur([], (0, 0.5, -1.0), 1.0, 2.8, 0.2, seed + 13), quiet=[(wr + (0, 0, -0.6), wr + (0, 0, -1.4), 1.5) for _, _, _, wr, *_ in arms], band=0.7)
    # ---- flippers and tail
    claw_t = config.fdm_pick(0.26, 0.5)
    for sx, sh, el, wr, ang, L in arms:
        prim, claws = _flipper((wr[0], wr[1]), ang, L, land.top, H)
        f.add(prim, k=0.7)
        for p, d in claws:
            f.add(_limb([p - d * 0.3, p + d * 0.75 + (0, 0, 0.12), p + d * 1.65 + (0, 0, -0.75)], [0.56, 0.5, claw_t], 4), k=0.06)
    for sx, x, y, ang in ((-1, -6.6, 11.6, 2.62), (1, 4.6, 12.6, 0.62)):  # hind flippers awash
        f.add(_limb([P(sx * 2.6 - 1.2, 11.0, 2.6), P(x, y, WATER + 0.7)], [2.0, 1.3], 3), k=1.0)
        prim, _c = _flipper((x, y), ang, 5.4, land.water, H, spread=0.72, web=0.45, bone=0.65, heel=1.5, n=4)
        f.add(prim, k=0.5)
    tl = [P(-1.6, 14.6, 2.6), P(-1.9, 17.2, 2.6), P(-2.0, 19.0, 4.0)]
    f.add(_limb(tl, [2.6, 1.8, 1.25], 5), k=1.0)
    f.add(_paddle(tl[-1] - (0, 0.1, 0.4), _n(np.array([-0.12, 0.22, 1.0])), np.array([0.12, 1.0, -0.2]), 8.8, 3.1), k=0.6)
    # ---- head
    s, hc, HM = 2.35, P(1.7, -9.8, 23.6), rot_matrix(-10, -5, 14)
    # ---- mane: rings of wet locks from the shoulders forward to the cheeks, the front ones on top
    f.add(Ellipsoid(hc + HM @ np.array([0, 0.5, -0.3]) * s, np.array([1.6, 1.6, 1.55]) * s, HM), k=1.5)
    A0, A1 = hc + HM @ np.array([0, 0.5, -0.2]) * s, P(0.1, -1.6, 12.6)
    locks = []
    for i in range(7, -1, -1):
        q = i / 7
        o, ax = A0 + (A1 - A0) * q, _n(A1 - A0 + np.array([0, 2.0 * (1 - q), 0]))
        uu = _n(np.cross((0, 0, 1.0), ax))
        vv = np.cross(ax, uu)
        n = 16 + 2 * (i % 2)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n + rng.uniform(-0.1, 0.1)
            rd = uu * math.cos(a) + vv * math.sin(a)
            if q > 0.55 and rd[1] < 0.15 and abs(rd[0]) > 0.4:
                continue  # leave the shoulders to the short coat
            p = f.surface_point(o, rd, t_max=9.0)
            if p is None:
                continue
            up = max(0.0, rd[2])
            d = ax * 0.8 + rd * rng.uniform(0.42, 0.62) + np.array([rng.uniform(-0.2, 0.2), 0, -0.45 - 0.2 * up])
            locks.append(_lock(p - rd * 0.5, d, np.array([rng.uniform(-0.7, 0.7), 0.2, -0.75 + 0.5 * up]), rng.uniform(3.6, 5.6) * (1 - 0.15 * q), 0.92 * rng.uniform(0.75, 1.15)))
    for i, q in enumerate(np.linspace(3.3, 0.6, 19)):  # crest of locks down the spine, thrown left and right by turns
        j = int(q)
        c, t = axs[j] + (axs[j + 1] - axs[j]) * (q - j), _n(axs[j] - axs[j + 1])
        nrm = _n(np.array([0, 0, 1.0]) - t * t[2])
        for o in ((-0.13, 0.05) if i % 2 else (-0.05, 0.13)):
            o += rng.uniform(-0.03, 0.03)
            rd = _n(nrm + np.array([o, 0, 0]))
            p = f.surface_point(c, rd, t_max=9.0)
            if p is not None:
                locks.append(_lock(p - rd * 0.35, t * 0.8 + rd * rng.uniform(0.6, 0.85) + np.array([o * 3.0, 0, 0]), t * 0.5 + np.array([o * 3.0, 0, -0.55]),
                                   (1.7 + 0.6 * q) * rng.uniform(0.85, 1.2), 0.5 + 0.1 * q))
    for lk in locks:
        f.add(lk, k=0.16)
    L, jaw = _head(f, hc, HM, s)
    for sx in (-1, 1):  # cheek locks, over the join
        for j in range(6):
            a = math.radians(-75 + 27 * j)
            f.add(_lock(L(sx * 1.3 * math.cos(a), 0.35, 0.1 + 1.0 * math.sin(a)), HM @ np.array([sx * 0.75 * math.cos(a), 0.85, 0.6 * math.sin(a) - 0.35]), (0, 0.4, -0.7), 3.2, 0.78), k=0.16)
    for j in range(5):  # forelock
        f.add(_lock(L(-0.5 + 0.25 * j, -0.35, 1.35), HM @ np.array([0.35 * (j - 2), 0.95, 0.3]), (0, 0.3, -0.5), 2.7, 0.66), k=0.16)
    for j in range(5):  # beard, dripping
        f.add(_lock(jaw(-0.5 + 0.25 * j, -1.9 + 0.4 * abs(j - 2), -1.25), (0.1 * (j - 2), 0.25, -1.0), (0, 0.5, -0.3), 3.0 - 0.45 * abs(j - 2), 0.62), k=0.18)
    if config.FDM:
        f.d -= 0.06
    HEAD_TOP = float(L(0, 0.2, 1.5)[2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + _scene(H, R_top, land, seed) + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bunyip.py",
#  "items": [
#   {"id": "detail:bunyip", "name": "Bunyip", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/bunyip.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["swamp", "water"],
#     "features": ["billabong", "flippers", "mane", "paddle tail", "reeds", "shaggy", "swagman's camp", "tusks"],
#     "origin": ["australian"],
#     "pose": ["heaving out of the water, bellowing"],
#     "race": ["bunyip"],
#     "role": ["lurker"],
#     "weapons": ["bite", "claws", "tusks"]}}
#  ]}
# ///
