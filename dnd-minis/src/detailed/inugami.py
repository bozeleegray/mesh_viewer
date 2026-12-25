"""Inugami, Medium, 25 mm base: the dog god of Japanese folklore (Shikoku and Kyushu). A dog was buried to the neck with food set just out
of its reach; when it was mad with hunger its head was struck off, and the skull, shut up in a jar and prayed to, bound
the dog's spirit to the family that did it. Here the jar has burst, and the first thing the spirit does is bring its paw
down on the food it was starved in front of.

Body: one loft (`loft.Loft`) that starts as a hound's chest and thins into smoke on its way back into the jar, with ribs,
spine, shoulder blades and hip bones showing; hind legs that fade out below the hock; ridges of smoke wound round the
column and tongues of it rising behind. Ruff, hackles and leg feathering are flat locks (`wisp`). The head is meshed on a finer
grid than the rest and set into it.

Base: the floorboards of the household shrine; smoke boiling over the lip of a hollow glazed jar broken open at the front, with the skull still inside
on its bed of ash; the straw rope with paper streamers that sealed it; a talisman lettered with the name; the splintered
offering tray with a grilled fish, a rice bowl and rice balls; potsherds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.ndimage import distance_transform_edt, label, map_coordinates

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, curve, muscle, no_specks

META = {"name": "Inugami", "diam": 25.0, "size": "M", "height": 21.0, "color": (190, 180, 160)}
TAGS = {"category": "monster", "race": "inugami", "creature_type": "undead", "role": "familiar spirit",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["spectral hound", "starved", "raised hackles", "spirit smoke", "broken jar", "dog skull", "ofuda talisman",
                     "straw rope", "offering tray"],
        "pose": "bursting out of a jar, one paw smashing the offering tray"}
HEAD_TOP = None
FLOOR = 0.5            # top of the floorboards above the base top
JAR = (1.2, 5.0)       # centre of the jar
HOLE = 24.0            # degrees the burst side is turned toward its left


def wisp(p0, d0, L, w, side, bend, t=0.34, n=11, wob=0.1, tip=0.25):
    """Lock of hair or tongue of smoke like `loft.lock`, but drawn out to a sharp point on resin."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t = max(t, config.fdm_pick(0.3, 0.48))
    tip = config.fdm_pick(tip, 0.48)
    rows = []
    for u in np.linspace(0, 1, 9):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(2 * math.pi * u * 0.95)
        hw = max(tip, w * ((0.75 + 0.75 * u) if u < 0.35 else 1.02 * (1 - ((u - 0.35) / 0.65) ** 1.25)))
        rows.append((*p, max(tip, t * (1 - 0.35 * u ** 3)), hw, hw))
    return Loft(rows, side, n=n, blade=True, strand=config.fdm_pick(0.17, 0.0))


def _thicken(f, r, grow):
    """Grow the field by up to `grow` mm only where the solid is too thin to hold a ball of radius r."""
    solid = f.d < 0
    core = distance_transform_edt(solid, sampling=f.h) >= r
    thin = solid & (distance_transform_edt(~core, sampling=f.h) > r + 0.1)
    if thin.any():
        near = distance_transform_edt(~thin, sampling=f.h)
        f.d -= (grow * _smoothstep(0.7, 0.3, near)).astype(np.float32)


def _paw(f, wr, c, F, U, s):
    """Splayed, long-clawed paw. c is the middle of the sole, F points along the toes, U away from the ground."""
    F, U = _n(F), _n(np.asarray(U, float) - _n(F) * (_n(F) @ U))
    S = np.cross(F, U)
    f.add(Cone(wr, c + U * 0.95 * s - F * 0.5 * s, 0.82 * s, 1.05 * s), k=0.35)
    f.add(Ellipsoid(c + U * 0.75 * s, (1.35 * s, 1.4 * s, 0.8 * s), np.stack([S, F, U], 1)), k=0.35)
    for k, spread, L in ((-1.5, -0.42, 1.35), (-0.5, -0.13, 1.8), (0.5, 0.13, 1.8), (1.5, 0.42, 1.35)):
        d = _n(F + S * spread)
        r = c + S * k * 0.8 * s + F * 0.3 * s
        kn, tip = r + d * L * 0.5 * s + U * 1.3 * s, r + d * L * s + U * 0.55 * s
        f.add(Cone(r + U * 0.9 * s, kn, 0.6 * s, 0.62 * s), k=0.14)
        f.add(Cone(kn, tip, 0.6 * s, 0.52 * s), k=0.08)
        rt = config.fdm_pick(0.14, 0.46)
        f.add(cord([tip + U * 0.15 * s, tip + d * 0.8 * s + U * 0.15 * s, tip + d * 1.5 * s - U * 0.45 * s], [config.fdm_pick(0.36, 0.48), config.fdm_pick(0.31, 0.47), rt]), k=0.05)


def _head(f, L):
    """Head in the frame L (x its left, -y toward the nose), about eleven units long."""
    P, up, mm = L.p, L.R[:, 2], 1.0 / L.s
    fp = lambda a, b: config.fdm_pick(a, b) * mm  # noqa: E731  radii in mm for resin and FDM
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(2.0, -0.2, 1.7, 1.5, 1.9), row(0, 0.25, 2.2, 1.75, 2.0), row(-1.9, 0.25, 1.95, 1.4, 1.7), row(-3.4, -0.2, 1.4, 1.2, 1.15),
                row(-5.4, -0.45, 1.2, 1.05, 1.0), row(-7.2, -0.5, 1.2, 1.05, 1.0), row(-8.2, -0.55, 0.9, 0.85, 0.8)], up, n=18), k=0.4)
    J = Local(P((0, -0.6, -1.3)), L.R @ rot_matrix(36, 0, 0), L.s)  # lower jaw, swung about the corner of the mouth
    jp = lambda y, z, w, a, b: (*J.p((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([jp(0.7, 0.0, 1.7, 0.8, 1.1), jp(-1.6, -0.3, 1.45, 0.55, 1.05), jp(-4.0, -0.4, 1.12, 0.5, 0.85), jp(-6.0, -0.35, 1.02, 0.5, 0.8), jp(-7.0, -0.25, 0.75, 0.45, 0.65)], up, n=16), k=0.3)
    f.sub(J.ell((0, -4.0, 0.58), (0.62, 2.9, 0.45)), k=0.1)
    f.sub(L.ell((0, -4.8, -1.75), (0.68, 2.8, 0.4)), k=0.1)
    f.sub(L.cone((0, -1.6, -1.5), (0, -4.0, -2.1), 0.7, 0.75), k=0.2)
    tr = fp(0.12, 0.44)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.4, -0.7, -0.8), (0.75, 1.5, 1.2)), k=0.35)  # jaw muscle
        f.add(L.cone((sx * 1.95, -0.7, 0.0), (sx * 1.25, -3.4, -0.35), 0.5, 0.34), k=0.2)  # cheekbone, sharp on a starved face
        f.sub(L.ell((sx * 1.75, -3.2, -1.05), (0.5, 1.1, 0.42)), k=0.3)  # hollow below it
        # lips drawn back off the teeth
        f.add(cord([P(q) for q in ((sx * 1.28, -2.0, -2.0), (sx * 1.42, -3.3, -1.3), (sx * 1.32, -5.0, -1.1), (sx * 1.25, -7.0, -1.25), (sx * 0.7, -8.2, -1.05))], [0.32, 0.33, 0.32, 0.38, 0.32]), k=0.2)
        f.add(cord([P((sx * 1.28, -2.0, -2.0))] + [J.p(q) for q in ((sx * 1.26, -3.0, 0.1), (sx * 1.06, -4.8, 0.08), (sx * 0.9, -6.3, 0.08))], [0.32, 0.27, 0.25, 0.24]), k=0.16)
        for j in range(4):  # snarl: folds up the side of the muzzle
            y = -4.2 - 0.85 * j
            f.sub(cord([P((sx * x, y + dy, z)) for x, dy, z in ((0.15, 0.3, 0.75), (0.8, 0.0, 0.5), (1.25, 0.15, -0.15), (1.32, 0.5, -0.7))], [0.12, 0.2, 0.2, 0.1]), k=0.12)
        for y, l, r in ((-7.35, 2.0, 0.52), (-6.2, 0.75, 0.36), (-5.2, 0.95, 0.4), (-4.2, 0.95, 0.42), (-3.3, 0.7, 0.36)):
            x = 0.98 if y > -7.0 else 0.85
            f.add(L.cone((sx * x, y, -1.1), (sx * (x + 0.05), y + 0.12 * l, -1.4 - 1.1 * l), max(r, fp(0.22, 0.48)), tr), k=0.03)
        for y, l, r in ((-6.4, 1.8, 0.55), (-5.2, 0.75, 0.36), (-4.2, 0.85, 0.38), (-3.3, 0.7, 0.36)):
            x = 0.88 if y > -6.0 else 0.7
            f.add(J.cone((sx * x, y, 0.0), (sx * (x + 0.05), y + 0.1, 0.2 + l), max(r, fp(0.22, 0.48)), tr), k=0.03)
        f.add(L.cone((sx * 0.32, -8.0, -1.0), (sx * 0.32, -8.05, -1.7), 0.3, max(tr, 0.2)), k=0.03)
        f.add(J.cone((sx * 0.28, -6.95, 0.0), (sx * 0.28, -6.95, 0.6), 0.28, max(tr, 0.2)), k=0.03)
        # eye: a slanted almond under a scowling brow, with a pinprick pupil
        e = np.array([sx * 1.12, -2.55, 0.72])
        a = _n(np.array([sx * 0.75, -1.0, 0.25]))
        o = _n(np.array([sx * 0.62, 0.62, 0.62]))
        o = _n(o - a * (o @ a))
        M = np.stack([o, np.cross(a, o), a], 1)
        f.sub(L.ell(e + a * 0.55, (1.15, 0.72, 0.8), M), k=0.14)
        f.add(L.ell(e + a * 0.05, (1.05, 0.62, 0.66), M), k=0.0)
        f.sub(L.sphere(e + a * 0.82, 0.2), k=0.04)
        v = np.cross(a, o)
        v = v if v[2] > 0 else -v
        f.add(cord([P(q) for q in (e - o * 1.35 + v * 0.05 + a * 0.3, e - o * 0.4 + v * 0.66 + a * 0.52, e + o * 0.6 + v * 0.66 + a * 0.35, e + o * 1.45 + v * 0.3)], [0.4, 0.38, 0.33, 0.2]), k=0.18)
        f.add(cord([P(q) for q in (e - o * 1.25 - v * 0.1 + a * 0.2, e - v * 0.72 + a * 0.32, e + o * 1.3 + a * 0.05)], [0.18, 0.22, 0.18]), k=0.12)
        f.sub(L.ell((sx * 1.7, -0.2, 1.35), (0.55, 1.1, 0.6)), k=0.4)  # sunken temple
        f.add(L.ell((sx * 0.36, -8.3, 0.05), (0.52, 0.55, 0.5)), k=0.14)
        f.sub(L.ell((sx * 0.5, -8.8, 0.02), (0.22, 0.34, 0.2), rot_matrix(0, sx * 25, 0)), k=0.04)
        # tall ears, hollow in front
        b, tip = np.array([sx * 1.35, 0.75, 1.1]), np.array([sx * 2.6, 2.3, 4.7])
        ax, op = _n(tip - b), _n(np.array([sx * 0.7, -1.0, 0.3]))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = fp(0.32, 0.48)
        q = lambda t, dz=0.0: b + ax * ln * t + op * (dz - 0.35 * math.sin(math.pi * t))  # noqa: B023,E731
        f.add(Loft([(*P(q(t)), max(th * (1 - 0.45 * t ** 3), fp(0.17, 0.42)) * L.s, k * L.s, k * L.s) for t, k in zip(np.linspace(0, 1, 5), (1.2, 1.4, 1.15, 0.7, fp(0.17, 0.45)))], L.R @ wd, n=16, blade=True), k=0.18)
        f.sub(Loft([(*P(q(t, th + 0.28)), 0.36 * L.s, k * L.s, k * L.s) for t, k in zip(np.linspace(0.1, 0.7, 4), (0.75, 0.9, 0.65, 0.35))], L.R @ wd, n=12, blade=True), k=0.12)
    f.sub(L.cone((0, -0.8, 2.0), (0, -3.4, 1.05), 0.2, 0.22), k=0.25)  # furrow between the brows
    f.add(Loft([(*J.p(q), t * L.s, w * L.s, w * L.s) for q, t, w in (((0, -1.6, 0.2), 0.5, 0.6), ((0.05, -3.6, 0.55), 0.48, 0.7), ((0.2, -5.7, 1.0), 0.48, 0.78), ((0.45, -7.5, 0.75), 0.48, 0.85),
                                                                     ((0.7, -8.3, -0.5), 0.48, 0.85), ((0.85, -8.2, -1.7), 0.48, 0.6))], L.R[:, 0], n=26, blade=True), k=0.05)


class _Jar:
    """Hollow, glazed earthenware jar, broken open on one side."""
    PROF = ((0.0, 2.5), (0.6, 2.75), (2.0, 3.85), (3.7, 4.4), (5.2, 4.0), (6.3, 2.9), (6.9, 2.45), (7.4, 2.6), (8.2, 3.0))

    def __init__(self, V, seed):
        self.c = V(*JAR, FLOOR - 0.05)
        self.p = curve(self.PROF, 80)
        slope = np.gradient(self.p[:, 1], self.p[:, 0])
        self.w = config.fdm_pick(0.74, 1.12) * np.minimum(np.sqrt(1 + slope ** 2), 1.9)  # measured level, so that the wall is even on the slopes
        self.n1, self.n2 = Noise2(1.5, seed), Noise3(0.7, seed + 1)
        rng = np.random.default_rng(seed)
        m = 11  # corners of the break: polar angle round its middle, and how far out
        self.ang = np.sort((np.arange(m) + rng.uniform(-0.3, 0.3, m)) * 2 * math.pi / m)
        self.out = np.where(np.arange(m) % 2, 1.22, 0.86) * rng.uniform(0.92, 1.08, m)

    def R(self, z):
        return np.interp(z, self.p[:, 0], self.p[:, 1])

    def on(self, deg, z, out=0.0):
        """Point on the outside at `deg` from straight ahead (toward its left) and height z, and the normal there."""
        a = math.radians(deg)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        s = (self.R(z + 0.1) - self.R(z - 0.1)) / 0.2
        n = _n(d - np.array([0, 0, s]))
        return self.c + d * self.R(z) + (0, 0, z) + n * out, n

    def fn(self, X, Y, Z):
        x, y, z = X - self.c[0], Y - self.c[1], Z - self.c[2]
        r, th = np.hypot(x, y), np.arctan2(x, -y)
        R = self.R(z)
        glaze = 4.3 + 0.9 * self.n1(th * 4.4, 0 * z) - 1.3 * np.exp(-((np.mod(th * 4.4 / 2.3 + 0.35, 1.0) - 0.5) / 0.13) ** 2)  # runs
        outer = r - R - 0.17 * _smoothstep(-0.12, 0.12, z - glaze) - 0.035 * np.sin(z * 9.0) * (z < glaze) - 0.05 * self.n2(X, Y, Z)
        d = np.maximum(outer * 0.8, np.maximum(z - 8.2, -z))
        d = smax(d, -np.maximum((r - R + np.interp(z, self.p[:, 0], self.w)) * 0.8, 0.9 - z), 0.12)
        dt = np.mod(th - math.radians(HOLE) + math.pi, 2 * math.pi) - math.pi
        u, w = dt * 4.3 / 3.15, (z - 4.25) / 2.0
        a = np.mod(np.arctan2(w, u), 2 * math.pi)
        k = np.interp(a, np.r_[self.ang[-1] - 2 * math.pi, self.ang, self.ang[0] + 2 * math.pi], np.r_[self.out[-1], self.out, self.out[0]])
        rho = np.hypot(u, w)
        hole = (rho - k) * 1.9
        g = config.fdm_pick(0.13, 0.2)
        for i in range(1, len(self.ang), 2):  # cracks running on from the corners
            da = np.mod(a - self.ang[i] - 0.16 * np.sin((rho - k) * 7 + i) + math.pi, 2 * math.pi) - math.pi
            cr = np.maximum(np.abs(da) * rho * 2.5 - g * _smoothstep(1.4, 0.0, rho - k), rho - k - 1.1)
            d = np.maximum(d, np.minimum(-cr, r - R + 0.24))
        return np.maximum(d, np.where(r > 1.2, -hole, -9.0))

    def prim(self):
        return Func(self.fn, self.c - (5.2, 5.2, 0.1), self.c + (5.2, 5.2, 8.5))


def _skull(f, L):
    """The dog's skull, two and a half units wide."""
    f.add(L.ell((0, 0.4, 0.1), (1.15, 1.5, 1.05)), k=0.1)
    f.add(L.cone((0, -0.9, -0.1), (0, -3.5, -0.4), 0.82, 0.55), k=0.25)
    f.add(L.cone((0, 1.4, 0.9), (0, -0.6, 1.0), 0.3, 0.25), k=0.2)
    for sx in (-1, 1):
        f.add(cord([L.p(q) for q in ((sx * 1.0, 0.9, -0.45), (sx * 1.65, -0.1, -0.4), (sx * 1.35, -1.3, -0.4), (sx * 0.7, -1.8, -0.4))], [0.34 * L.s] * 4), k=0.1)
        f.sub(L.ell((sx * 0.85, -0.85, 0.25), (0.5, 0.55, 0.5)), k=0.05)
        f.sub(L.ell((sx * 0.22, -4.0, -0.2), (0.17, 0.4, 0.28)), k=0.03)
        for y, l in ((-3.4, 0.7), (-2.7, 0.4), (-2.1, 0.45), (-1.5, 0.45)):
            f.add(L.cone((sx * 0.48, y, -0.7), (sx * 0.5, y, -0.85 - l), 0.36, config.fdm_pick(0.28, 0.46)), k=0.05)


# strokes of the two characters of the name, 犬 and 神, in a unit square (x right, y up)
INU = [[(-0.42, 0.16), (0.42, 0.16)], [(0.0, 0.46), (-0.02, 0.12), (-0.16, -0.22), (-0.42, -0.46)], [(0.02, 0.12), (0.18, -0.2), (0.44, -0.46)], [(0.2, 0.42), (0.32, 0.3)]]
KAMI = [[(-0.3, 0.48), (-0.22, 0.36)], [(-0.46, 0.22), (-0.14, 0.22), (-0.46, -0.12)], [(-0.28, 0.06), (-0.28, -0.48)], [(-0.22, -0.02), (-0.1, -0.12)],
        [(0.04, 0.28), (0.04, -0.2)], [(0.04, 0.28), (0.44, 0.28), (0.44, -0.2)], [(0.04, 0.04), (0.44, 0.04)], [(0.04, -0.2), (0.44, -0.2)], [(0.24, 0.48), (0.24, -0.48)]]


def _paper(f, rows, side, w, glyphs=(), size=1.0):
    """Strip of paper along the points `rows`, w its half width. glyphs: (position along it 0..1, strokes)."""
    t = config.fdm_pick(0.3, 0.48)
    lf = Loft([(*p, t, w, w) for p in rows], side, n=22, blade=True)
    f.add(lf, k=0.03)
    if config.FDM:
        return
    for s, strokes in glyphs:
        c, T, U, S, _r = lf.at(s)
        S = S if S[2] > 0 or abs(S[2]) < 0.3 and S @ np.array([0, -1.0, 0]) > 0 else -S
        for st in strokes:
            pts = []
            for x, y in st:
                q = c + U * x * size - T * y * size
                pts.append(q + S * (t * 1.4 + 0.04))
            for a, b in zip(pts[:-1], pts[1:]):
                f.sub(Cone(a, b, 0.17), k=0.0)


def build(seed=3939):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R, -R, H - 0.6), (R, R, H + 26.0), config.vox(0.1247))
    down = np.array([0, 0, -1.0])

    # ---- body: chest and loins of a starved hound, then smoke going down into the jar. Back = 'up' of the loft
    col = [(0.0, -4.1, 14.2, 1.7, 2.0, 2.2), (0.0, -2.4, 13.9, 2.35, 2.4, 3.2), (0.0, -0.2, 14.3, 2.5, 2.0, 3.2), (0.0, 2.2, 15.1, 2.0, 1.6, 2.1), (0.0, 4.3, 15.3, 1.55, 1.5, 1.4),
           (0.0, 6.4, 14.4, 1.6, 1.6, 1.6), (0.2, 7.7, 12.4, 1.35, 1.35, 1.35), (0.8, 7.2, 10.2, 1.2, 1.2, 1.2), (1.4, 5.6, 8.6, 1.5, 1.5, 1.5), (1.2, 5.0, 6.6, 1.75, 1.75, 1.75)]
    body = Loft([(*V(*r[:3]), *r[3:]) for r in col], None, n=54)
    if body.U[10][2] < 0:
        body.U, body.S = -body.U, -body.S
    # the carried frame starts from an arbitrary roll: turn it so that 'up' is the back
    for i in range(len(body.c)):
        w = np.array([0, 0.25, 1.0]) if i < 30 else body.U[i - 1]
        u = _n(w - body.T[i] * (w @ body.T[i]))
        body.U[i], body.S[i] = u, np.cross(body.T[i], u)
    f.add(body, k=0.0)
    neck = Loft([(*V(0, -2.2, 14.8), 1.9, 2.0, 2.5), (*V(0.0, -4.4, 16.0), 1.75, 1.7, 2.1), (*V(0.0, -5.9, 17.2), 1.55, 1.4, 1.7), (*V(-0.1, -7.0, 18.0), 1.35, 1.2, 1.4)], (0, 0.5, 1.0), n=24)
    f.add(neck, k=0.9)

    # ---- forelegs: its right one down on the tray, its left one raised to strike
    pawR, pawL = V(-3.3, -7.6, 2.75), V(3.7, -7.7, 9.8)
    fore = {-1: (V(-1.9, -3.0, 12.6), V(-3.1, -0.9, 9.6), V(-3.3, -5.9, 5.4)), 1: (V(1.9, -3.4, 13.0), V(3.6, -2.6, 9.9), V(3.8, -5.7, 11.0))}
    for sx in (-1, 1):
        sh, el, wr = fore[sx]
        f.add(muscle(V(sx * 1.2, -0.9, 16.0), sh + (sx * 0.25, 0, -0.3), 0.75, 1.35, 0.6), k=0.35)  # shoulder blade
        f.add(muscle(sh + (0, -0.6, 0.5), el, 0.95, 1.25, 0.72), k=0.4)
        f.add(muscle(V(sx * 2.0, 0.0, 13.4), el + (0, 0.4, 0.2), 0.75, 1.0, 0.6), k=0.4)  # triceps
        f.add(Sphere(V(sx * 1.95, -0.3, 12.3), 1.0), k=0.4)  # fills the armpit
        f.add(Sphere(el + (0, 0.35, 0.05), 0.72), k=0.2)
        f.add(Cone(el, wr, 0.82, 0.62), k=0.3)
        f.add(muscle(el, el + (wr - el) * 0.7, 0.9, 1.02, 0.55), k=0.25)
        f.add(Sphere(wr, 0.74), k=0.15)
    _paw(f, fore[-1][2], pawR, (-0.12, -1.0, -0.18), (0, 0, 1.0), 0.86)
    _paw(f, fore[1][2], pawL, (0.12, -1.0, -0.45), (0, -0.25, 1.0), 0.86)

    # ---- hind legs that fade below the hock
    hind = {}
    for sx in (-1, 1):
        hp, st, ho = V(sx * 1.2, 4.9, 15.0), V(sx * 2.9, 3.0, 11.9), V(sx * 3.2, 6.6, 10.3)
        hind[sx] = hp, st, ho
        f.add(muscle(hp, st + (0, 0.3, 0.2), 1.15, 1.8, 0.66), k=0.5)
        f.add(muscle(hp + (0, 1.0, -0.4), (st + ho) / 2 + (0, 0.5, 0.3), 0.9, 1.0, 0.6), k=0.4)
        f.add(Sphere(st, 0.9), k=0.3)
        f.add(Cone(st, ho, 0.9, 0.62), k=0.3)
        f.add(muscle(st, st + (ho - st) * 0.7, 0.8, 0.95, 0.6), k=0.25)
        f.add(Cone(st + (ho - st) * 0.5 + (0, 0.5, 0.7), ho + (0, 0.45, 0.4), 0.34, 0.36), k=0.15)
        f.add(Sphere(ho, 0.68), k=0.15)
        f.add(muscle(body.surf(0.36, 38, sx, -0.1), body.surf(0.47, 38, sx, -0.1), 0.5, 0.55), k=0.3)  # hip bone
        for j in range(6):  # ribs
            t0 = 0.125 + 0.036 * j
            pts = [body.surf(t0 + 0.018 * math.cos(math.radians(a)), a, sx, 0.16) for a in range(40, 158, 13)]
            f.sub(cord(pts, [0.08 + 0.23 * math.sin(math.pi * (i + 1) / (len(pts) + 1)) for i in range(len(pts))]), k=0.26)
        f.sub(Ellipsoid(body.surf(0.355, 100, sx, 0.4), (0.7, 1.3, 1.3)), k=0.7)  # hollow flank
    for i in range(13):  # knobs of the spine
        f.add(Sphere(body.surf(0.13 + 0.035 * i, 0, 1, -0.02), 0.42), k=0.14)

    X, Y, Zg = f.grid()  # short coat: fine streaks running back and down
    band = np.abs(f.d) < 0.3
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    al, ac = 0.8 * Q[1] - 0.6 * Q[2], 0.6 * Q[1] + 0.8 * Q[2]
    f.d[band] += (fp(0.07, 0.05) * Noise3(0.42, seed)(Q[0], 0.22 * al, ac)).astype(np.float32)

    # ---- the coat
    def tuft(o, nrm, flow, L, w, lift=0.45, k=0.12, t=0.37, droop=0.35):
        nrm = _n(nrm)
        for _ in range(3):  # root it on the surface
            o = o - nrm * float(np.clip(f.sample([o])[0], -0.2, 0.7))
        flow = _n(flow - nrm * (flow @ nrm))
        d = _n(flow + nrm * lift + rng.uniform(-0.1, 0.1, 3))
        b = _n(flow - nrm * 0.12 + (0, 0, -droop) + rng.uniform(-0.12, 0.12, 3))
        f.add(wisp(o - nrm * 0.18, d, L * rng.uniform(0.85, 1.15), w * rng.uniform(0.85, 1.15), np.cross(d, nrm), b, t=t, n=9,
                   wob=rng.uniform(0.04, 0.1) * rng.choice((-1, 1))), k=k)

    def on(lf, t, ang, sx):
        a = lf.surf(t, ang, sx)
        return a, _n(lf.surf(t, ang, sx, 0.4) - a), lf.at(t)[1]
    for i, t in enumerate(np.linspace(0.2, 0.95, 6)):  # ruff
        for sx in (-1, 1):
            for j in range(6):
                ang = 14 + (j + 0.5 * (i % 2)) * 158 / 6
                o, nr, T = on(neck, t, ang, sx)
                tuft(o, nr, -T + down * (0.3 + 0.6 * math.sin(math.radians(ang))), 2.2 + 0.8 * (ang > 120), 0.62, 0.5)
    for t, a0, n in ((0.05, 60, 4), (0.11, 110, 3)):  # brisket
        for sx in (-1, 1):
            for ang in np.linspace(a0, 175, n):
                o, nr, T = on(body, t, ang, sx)
                tuft(o, nr, T + down * 0.8, 2.0, 0.6, 0.4)
    for off, n in ((0, 13), (16, 12), (-16, 12)):  # hackles
        for t in np.linspace(0.08, 0.52, n) + 0.015 * (off != 0):
            o, nr, T = on(body, t, abs(off), 1 if off >= 0 else -1)
            tuft(o, nr, T, (2.7 - 2.0 * t) * (1.0 if off == 0 else 0.8), 0.5, 1.1, droop=-0.1)
    for sx in (-1, 1):
        hp, st, ho = hind[sx]
        for i in range(4):  # breeches
            for j in range(2):
                o = hp + (ho - hp) * (0.2 + 0.18 * i) + (sx * (1.1 - 0.7 * j), 1.1, 0.2)
                tuft(o, np.array([sx * (0.8 - 0.5 * j), 0.9, 0.0]), np.array([0, 0.6, -1.0]), 2.2, 0.55, 0.45)
        for i in range(3):  # thigh
            for j in range(3):
                o = hp + (st - hp) * (0.05 + 0.3 * i) + (sx * 1.2, 1.0 - 0.85 * j, 0.6 - 0.2 * j)
                tuft(o, np.array([sx * 1.0, -0.1 * j, 0.15]), np.array([0, 0.8, -0.8]), 1.6, 0.5, 0.25)
        sh, el, wr = fore[sx]
        for i in range(4):  # feathering of the forearm
            o = el + (wr - el) * (0.2 * i - 0.05) + (sx * 0.12 * (i % 2), 0.7, -0.1)
            tuft(o, np.array([sx * 0.15, 0.8, -0.5]), np.array([0, 0.6, -1.0]), 1.9 - 0.2 * i, 0.5, 0.45)
        for i in range(2):
            for j in range(2):
                o = sh + (el - sh) * (0.15 + 0.35 * i) + (sx * 1.0, 0.7 - 1.0 * j, 0.2)
                tuft(o, np.array([sx * 1.0, 0.0, 0.1]), np.array([0, 0.6, -1.0]), 1.8, 0.55, 0.25)

    # ---- smoke: ridges wound round the column, tongues rising off it, billows boiling over the lip
    up = np.array([0, 0, 1.0])
    for k in range(5):
        pts = []
        for i in range(16):
            t = 0.99 - 0.4 * i / 15
            c, T, U, S, r = body.at(t)
            a = k * 0.4 * math.pi + 4.2 * i / 15
            pts.append(c + (U * math.cos(a) + S * math.sin(a)) * r[0] * 0.86)
        f.add(cord(pts, 0.25 + 0.4 * np.sin(np.linspace(0.6, math.pi - 0.1, 16))), k=0.13)

    def lick(o, d, bend, L, w, wob):
        """Tongue of smoke, broad side toward the nearest side of the figure; it is steered up before it leaves the base."""
        out = _n(o * (1, 1, 0) + (0, 1e-3, 0))
        end = o + L * (0.55 * _n(d) + 0.6 * _n(bend))
        over = math.hypot(end[0], end[1]) - (R - 0.9)
        if over > 0:
            d, bend = _n(d) - out * over / L * 0.8, _n(bend) - out * over / L * 1.1
        f.add(wisp(o, d, L, w, _n(np.cross(d, out)), bend, t=0.42, n=14, wob=wob, tip=0.12), k=0.2)
    for i in range(15):  # up the back of the column
        t = 0.93 - 0.40 * i / 14
        c, T, U, S, r = body.at(t)
        a = (-1.25, 0.0, 1.25, -0.6, 0.65)[i % 5]
        e = U * math.cos(a) + S * math.sin(a)
        lick(c + e * r[0] * 0.75, _n(-T + e * 0.55 + up * 0.4), up + e * 0.25, (4.4, 5.2, 4.0, 3.6, 4.8)[i % 5], 0.95, 0.12 * (-1) ** i)
    for sx in (-1, 1):  # the hind legs blow away below the hock
        hp, st, ho = hind[sx]
        for j, (dx, dy, dz, L) in enumerate(((0.25, 0.7, -0.7, 4.6), (0.0, 0.9, -0.25, 4.6), (0.5, 0.5, -1.0, 3.6), (0.2, 0.9, 0.3, 3.8))):
            d = _n(np.array([sx * dx, dy, dz]))
            lick(ho - d * 0.35, d, np.array([sx * 0.25, 0.35, 0.9 - 0.25 * j]), L, 0.8, 0.12 * (-1) ** j)
    jar = _Jar(V, seed)
    lip = jar.c + (0, 0, 8.2)
    for i in range(16):
        deg = 24 + 22.5 * i
        front = math.cos(math.radians(deg - HOLE))
        a = math.radians(deg)
        o = np.array([math.sin(a), -math.cos(a), 0])
        q = 0.62 + 0.28 * (i % 2) + 0.16 * rng.uniform(-1, 1)
        if front > 0.6:  # over the skull: only filling the mouth
            f.add(Sphere(lip + o * 1.7 + up * 0.1, 0.8 * q + 0.25), k=0.12)
            continue
        f.add(Sphere(lip + o * 2.1 + up * 0.4, q + 0.3), k=0.12)
        f.add(Sphere(lip + o * (3.1 + 0.25 * (i % 2)) + up * (0.1 - 0.35 * (i % 2)), q + 0.15), k=0.12)
        c = lip + o * 3.55 + up * (-0.85 - 0.5 * (i % 3))
        f.add(Sphere(c, q), k=0.12)
        if i % 3 == 1:  # one runs on down the shoulder of the jar
            for z, w in ((5.9, 0.62), (5.1, 0.52), (4.45, 0.4)):
                f.add(Sphere(jar.on(deg + 5 * (z - 5), z, 0.15)[0], w), k=0.15)

    # ---- the jar, the ash and the skull in it
    f.add(jar.prim(), k=0.0)
    ash = Noise2(0.9, seed + 4)
    f.add(Func(lambda X, Y, Z: np.maximum((Z - jar.c[2] - 2.0 - 0.22 * ash(X, Y)) * 0.8, np.hypot(X - jar.c[0], Y - jar.c[1]) - jar.R(Z - jar.c[2]) + 0.15), jar.c - (4, 4, 0), jar.c + (4, 4, 2.3)), k=0.0)
    ha = math.radians(HOLE)
    _skull(f, Local(jar.c + np.array([math.sin(ha), -math.cos(ha), 0]) * 1.35 + (0, 0, 3.05), rot_matrix(0, 0, HOLE - 12) @ rot_matrix(4, 7, 0), 1.0))

    # ---- straw rope round the neck of the jar, snapped at the front, with zigzag paper streamers
    ring = []
    for i in range(49):
        g = HOLE + 14 + (360 - 34) * i / 48
        ring.append(jar.on(g, 6.65, 0.38)[0])
    end0 = [jar.on(HOLE + 10, 6.2, 0.6)[0]]
    end1 = [jar.on(HOLE - 24, 6.0, 0.55)[0], jar.on(HOLE - 30, 5.2, 0.6)[0]]
    path = curve(np.array(end0[::-1] + ring + end1), 190)
    T = np.gradient(path, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    A = _n(np.array([0.1, 0.1, 1.0])) - T * (T @ _n(np.array([0.1, 0.1, 1.0])))[:, None]
    A /= np.linalg.norm(A, axis=1)[:, None]
    B = np.cross(T, A)
    sl = np.r_[0, np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))]
    for k in range(2):
        ph = sl * 2 * math.pi / 2.3 + k * math.pi
        q = path + 0.32 * (A * np.cos(ph)[:, None] + B * np.sin(ph)[:, None])
        f.add(cord(q[::2], np.full(len(q[::2]), fp(0.4, 0.5))), k=0.03)
    for g in (-48, 76, 124, 178, 232):  # shide
        th = fp(0.36, 0.48)
        s = np.array([math.cos(math.radians(g)), math.sin(math.radians(g)), 0])
        z = 6.2
        for i in range(3):
            p0, n0 = jar.on(g, z, 0.32)
            p1, n1 = jar.on(g, z - 1.2, 0.32)
            u = _n(p0 - p1)
            o = s * (0.42 if i % 2 else -0.42)
            nn = _n(np.cross(s, u))
            f.add(Box((p0 + p1) / 2 + o, (0.62, th, 0.72), 0.08, np.stack([s, nn, np.cross(s, nn)], 1)), k=0.02)
            z -= 1.15

    # ---- floorboards
    grain, gn = Noise2(0.45, seed + 7), Noise2(3.0, seed + 8)
    pw, gp = 3.1, fp(0.14, 0.2)

    def boards(X, Y, Z):
        i = np.floor((X + 1.1) / pw)
        u = X + 1.1 - i * pw
        gap = np.minimum(u, pw - u)
        joint = np.abs(np.mod(Y + 5.3 * i + 40, 13.0) - 6.5)
        top = FLOOR + 0.06 * grain(X * 2.0 + 0.5 * gn(X, Y * 0.5), Y * 0.16 + 3 * i) + 0.05 * np.sin(5.1 * i)
        top = top - 0.34 * np.exp(-(gap / gp) ** 2) - 0.34 * np.exp(-(joint / gp) ** 2)
        nail = np.hypot(np.minimum(np.abs(u - 0.7), np.abs(u - pw + 0.7)), joint - 0.75)
        top = top + 0.16 * _smoothstep(0.34, 0.2, nail)
        w = _smoothstep(R_top - 0.05, R_top - 0.75, np.hypot(X, Y))
        return (Z - H - (top * w - 0.2 * (1 - w))) * 0.8
    f.add(Func(boards, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 1.0)), k=0.03)

    # ---- the offering tray under the paw, split across, one half kicked up
    TC = V(-4.2, -6.9, FLOOR)
    for yaw, tilt, y0, y1, dx in ((18, 0, -1.95, 0.35, 0.0), (26, 13, 0.55, 2.3, -0.25)):
        L = Local(TC + (dx, 0, 0), rot_matrix(0, 0, yaw) @ rot_matrix(tilt, 0, 0), 1.0)
        ym, yh = (y0 + y1) / 2, (y1 - y0) / 2
        f.add(L.box((0, ym, 1.55), (2.3, yh, fp(0.32, 0.5)), 0.06), k=0.02)
        f.add(L.box((0, ym, 0.7), (1.55, yh * 0.78, 0.75), 0.06), k=0.02)
        f.sub(L.ell((0, y0 if y0 < 0 else y1, 0.75), (0.62, 0.5, 0.42)), k=0.03)  # the round hole in the stand
        for sx in (-1, 1):
            f.add(L.box((sx * 2.15, ym, 2.0), (fp(0.3, 0.48), yh, 0.42), 0.06), k=0.02)
        f.add(L.box((0, y0 + 0.2 if y0 < 0 else y1 - 0.2, 2.0), (2.3, fp(0.3, 0.48), 0.42), 0.06), k=0.02)
        for i in range(6):  # splintered edge
            x = -1.9 + 0.76 * i
            y = y1 if y0 < 0 else y0
            s = 1 if y0 < 0 else -1
            f.add(L.cone((x, y - 0.3 * s, 1.55), (x + 0.1, y + s * (0.35 + 0.35 * (i * 7 % 3)), 1.6), fp(0.32, 0.5), fp(0.27, 0.48)), k=0.04)
    # grilled fish thrown off it
    L = Local(V(1.3, -9.1, FLOOR + 0.55), rot_matrix(0, 0, 64) @ rot_matrix(0, 0, 0), 1.0)
    f.add(Loft([(*L.p(q), a, b, b) for q, a, b in (((0, -2.1, 0), 0.4, 0.42), ((0.1, -1.2, 0), 0.55, 0.85), ((0.15, 0, 0), 0.55, 0.95), ((0.05, 1.2, 0), 0.5, 0.6), ((-0.1, 1.9, 0), 0.4, 0.42))], L.R[:, 0], n=20), k=0.05)
    for s in (-1, 1):
        f.add(L.cone((-0.1, 1.8, 0), (s * 0.8 - 0.1, 2.75, 0.05), 0.36, fp(0.32, 0.48)), k=0.08)
    f.add(L.cone((0.7, -0.4, 0), (1.15, 0.6, 0), 0.34, fp(0.32, 0.48)), k=0.1)
    f.sub(cord([L.p(q) for q in ((0.65, -1.0, 0.55), (0.05, -0.75, 0.62), (-0.6, -1.0, 0.5))], [0.13] * 3), k=0.03)  # gill
    f.add(L.sphere((0.25, -1.55, 0.42), 0.21), k=0.02)
    for y in (0.0, 0.55, 1.05):  # scored skin
        f.sub(L.cone((0.65, y, 0.5), (-0.4, y - 0.35, 0.58), 0.12), k=0.03)
    # rice bowl on its side, rice spilling out
    L = Local(V(5.7, -6.5, FLOOR + 1.35), rot_matrix(0, 0, 25) @ rot_matrix(78, 0, 0), 1.0)  # local z = axis of the bowl
    wl = fp(0.6, 1.05)

    def bowl(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (sum(L.R[i, j] * d[i] for i in range(3)) for j in range(3))
        r = np.hypot(x, y)
        s = np.sqrt(r ** 2 + (z - 0.9) ** 2)
        sh = np.maximum(np.maximum(s - 1.95, 1.95 - wl - s), z - 0.75)
        foot = np.maximum(np.abs(r - 0.7) - 0.3, np.abs(z + 1.15) - 0.32)
        return np.minimum(sh, foot)
    f.add(Func(bowl, L.c - 2.6, L.c + 2.6), k=0.03)
    rn = Noise3(0.42, seed + 11)
    c = L.p((0, 0, 0.8))
    for q, r in ((c + (0, 0, -0.35), 1.1), (c + (0.2, -0.85, -0.85), 0.95), (c + (-0.5, -1.2, -1.0), 0.75)):
        f.add(Func(lambda X, Y, Z, q=q, r=r: (np.sqrt((X - q[0]) ** 2 + (Y - q[1]) ** 2 + ((Z - q[2]) * 1.25) ** 2) - r - 0.16 * rn(X, Y, Z)) * 0.75, q - r - 0.3, q + r + 0.3), k=0.08)
    # rice balls with their strip of seaweed
    for x, y, yaw in ((8.6, -3.3, 40), (-0.9, -5.4, -35)):
        M = rot_matrix(0, 0, yaw)
        c = V(x, y, FLOOR + 0.5)

        def oni(X, Y, Z, c=c, M=M):
            a, b = M[0, 0] * (X - c[0]) + M[1, 0] * (Y - c[1]), M[0, 1] * (X - c[0]) + M[1, 1] * (Y - c[1])
            tri = np.maximum(np.maximum(b, 0.866 * np.abs(a) - 0.5 * b) - 0.42, 0) - 0.35
            tri = np.maximum(tri, np.abs(Z - c[2]) - 0.55)
            nori = np.maximum(np.maximum(np.abs(a) - 0.42, np.abs(b - 0.45) - 0.5), np.abs(Z - c[2]) - 0.68)
            return np.minimum(tri + 0.08 * rn(X, Y, Z), nori) * 0.85
        f.add(Func(oni, c - 1.6, c + 1.6), k=0.04)

    # ---- talisman torn off the jar, lettered with the name
    p = [V(6.6, -0.9, FLOOR + 0.25), V(7.9, 0.5, FLOOR + 0.25), V(9.0, 1.9, FLOOR + 0.3), V(9.7, 3.1, FLOOR + 0.8), V(9.8, 3.8, FLOOR + 1.5)]
    _paper(f, p[::-1], _n(np.array([1.4, -1.25, 0.0])), 1.15, ((0.47, INU), (0.8, KAMI)), 1.55)

    # ---- potsherds, curved like the wall they came from
    for x, y, r, tilt, yaw, up_ in ((3.6, -2.7, 1.45, (14, 8), 20, 0.35), (6.0, -3.4, 1.0, (-12, 16), 75, 0.35), (1.0, -2.6, 0.95, (10, -14), 130, 0.3), (-4.6, 0.2, 1.2, (-10, 14), 200, 0.3),
                                    (-7.6, 1.6, 1.0, (16, 6), 280, 0.3), (-6.8, 5.6, 1.25, (8, -12), 330, 0.3), (-9.2, -1.6, 0.9, (-8, -14), 50, 0.3), (-3.2, 9.6, 1.0, (12, 8), 100, 0.3), (7.4, 7.6, 0.9, (8, 8), 10, 0.3)):
        M = rot_matrix(0, 0, yaw) @ rot_matrix(tilt[0], tilt[1], 0)
        c = V(x, y, FLOOR + up_)
        an = np.sort(rng.uniform(-0.3, 0.3, 5) + np.arange(5) * 2 * math.pi / 5)
        ds = rng.uniform(0.62, 1.0, 5) * r
        th = fp(0.4, 0.52)

        def sherd(X, Y, Z, c=c, M=M, an=an, ds=ds, th=th):
            d = [X - c[0], Y - c[1], Z - c[2]]
            a, b, w = (sum(M[i, j] * d[i] for i in range(3)) for j in range(3))
            sh = np.abs(np.sqrt(a ** 2 + b ** 2 + (w + 4.0) ** 2) - 4.1) - th
            for q, s in zip(an, ds):
                sh = np.maximum(sh, a * math.cos(q) + b * math.sin(q) - s)
            return sh
        f.add(Func(sherd, c - r * 1.7 - 0.4, c + r * 1.7 + 0.4), k=0.02)

    # ---- the head, on this grid and once more on a finer one
    HL = Local(V(-0.15, -6.9, 18.6), rot_matrix(0, 0, -13) @ rot_matrix(17, 0, 0) @ rot_matrix(0, -7, 0), 0.63)

    def face(g):
        st = np.random.default_rng(seed + 9)
        _head(g, HL)
        for sx in (-1, 1):  # cheek tufts
            for j in range(6):
                o = HL.p((sx * (1.95 - 0.08 * j), 0.6 - 0.35 * (j % 2), 0.7 - 0.55 * j))
                d = HL.R @ np.array([sx * 0.7, 0.9, -0.2 - 0.1 * j])
                g.add(wisp(o, d, 2.1 * st.uniform(0.8, 1.2), 0.5, HL.R @ np.array([0, 0.3, 1.0]), HL.R @ np.array([sx * 0.2, 1.0, -0.5]), n=9, t=0.31, tip=0.23), k=0.09)
        for x in (-0.7, 0.0, 0.7):
            g.add(wisp(HL.p((x, -0.2, 1.7)), HL.R @ np.array([0.1 * x, 0.8, 0.7]), 2.2, 0.5, HL.R @ np.array([1.0, 0, 0]), HL.R @ np.array([0.1 * x, 1.0, -0.05]), n=9, t=0.31, tip=0.23), k=0.09)
    lo, hi = np.array([-2.6, -10.2, -8.0]), np.array([2.6, -0.5, 2.6])  # the box (head frame) taken from the fine grid
    cor = np.array([HL.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    g = Field(cor.min(0) - 0.4, cor.max(0) + 0.4, config.vox(0.075))
    ax = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
    g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*ax, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
    face(f)
    face(g)

    for q in (f, g):
        if config.FDM:
            q.d -= 0.04
        _thicken(q, fp(0.3, 0.49), fp(0.1 if q is f else 0.055, 0.13))
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.2, np.hypot(Xg, Yg) - (R_top - 0.1), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.15)).astype(np.float32)
    for q in (f, g):  # fill the air pockets left where locks and muscles overlap: air not joined to the outside
        air, _ = label(np.pad(q.d >= 0, 1, constant_values=q is f))
        rim = np.unique(np.r_[air[1].ravel(), air[-2].ravel(), air[:, 1].ravel(), air[:, -2].ravel(), air[:, :, 1].ravel(), air[:, :, -2].ravel(), air[0, 0, 0]])
        q.d[~np.isin(air[1:-1, 1:-1, 1:-1], rim) & (q.d >= 0)] = -0.5 * q.h
        q.d[np.abs(q.d) < 1e-4] = 1e-4  # a corner exactly on the surface can make the mesh non-manifold
    HEAD_TOP = float(HL.p((0, -0.2, 2.0))[2] - H)
    box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * HL.s + 2 * e], True).transform(np.column_stack([HL.R, HL.p((lo + hi) / 2)]))  # noqa: E731
    m = no_specks((f.to_manifold() - box(-0.03)) + (g.to_manifold() ^ box(0.0)))
    parts = m.decompose()
    if len(parts) > 1:
        print("inugami: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/inugami.py",
#  "items": [
#   {"id": "detail:inugami", "name": "Inugami", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/inugami.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["broken jar", "dog skull", "offering tray", "ofuda talisman", "raised hackles", "spectral hound", "spirit smoke", "starved", "straw rope"],
#     "origin": ["japanese"],
#     "pose": ["bursting out of a jar, one paw smashing the offering tray"],
#     "race": ["inugami"],
#     "role": ["familiar spirit"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
