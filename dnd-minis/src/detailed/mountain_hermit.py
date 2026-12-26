"""Mountain Hermit (#1781), Medium NPC, 25 mm base: a hermit who has meditated so long that the snow has settled on him.

- Pose: cross-legged on a shrine step, back straight, eyes shut, open palms on his knees.
- Body: emaciated, with ribs, collarbones, hollow cheeks and knobbly joints; hair and beard have grown to his lap.
- Dress: a loincloth and one thin blanket over the shoulders.
- Snow: a pile on his head with a finch settled in it, more on the shoulders, knees, step and in one palm.
- Base: the worn step, two cairns of prayer stones, a carved prayer slab, a string of beads, an alms bowl full of snow.

No Mountain Hermit in the SRD: hit points of the Commoner, whose description names hermits.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.beacon_keeper import _hand
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import Loft, cord, no_specks
from detailed.undead import Tube

META = {"name": "Mountain Hermit", "diam": 25.0, "size": "M", "height": 19.5, "color": (168, 164, 158)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hermit",
        "weapons": [], "gear": ["prayer beads", "alms bowl", "blanket"], "armor": "none",
        "features": ["emaciated", "long beard", "long hair", "snow-covered", "finch on the head", "prayer stones", "shrine step"],
        "pose": "meditating cross-legged under a pile of snow, palms up"}
INFO = {}
# invented signs on the prayer slab: strokes as pairs of (x, z)
SIGNS = ((((-0.3, 0.32), (0.3, 0.32)), ((-0.3, -0.05), (0.3, -0.05)), ((0, -0.05), (0, -0.35))), (((-0.3, -0.3), (0, 0.32)), ((0, 0.32), (0.3, -0.3))),
         (((-0.3, 0.3), (-0.3, -0.3)), ((-0.3, -0.3), (0.3, -0.3)), ((0.3, -0.3), (0.3, 0.3)), ((0, 0.3), (0, 0.05))), (((-0.3, 0), (0.3, 0)), ((0, 0.35), (0, -0.35))),
         (((-0.3, 0.3), (0.3, 0.3)), ((0.3, 0.3), (-0.3, -0.3)), ((-0.3, -0.3), (0.3, -0.3))), (((-0.3, 0.1), (0, -0.3)), ((0, -0.3), (0.3, 0.1)), ((0, 0.35), (0, 0.1))),
         (((-0.3, 0.32), (0.3, 0.32)), ((-0.3, 0), (0.3, 0)), ((-0.3, -0.32), (0.3, -0.32))), (((0, 0.35), (-0.3, 0)), ((-0.3, 0), (0, -0.35)), ((0, -0.35), (0.3, 0)), ((0.3, 0), (0, 0.35))))
O = np.array([0, 0.9, 2.6])  # the seat: top of the step under him


def V(*p):
    return np.array(p, float)


def P(x, y, z):
    return O + (x, y, z)


# ---- the blanket: radius by height above the seat, elliptical, round (0, CY)
BZ, BR, CY = (-0.2, 3.0, 6.0, 8.2, 9.5, 10.4, 11.2), (6.0, 5.8, 5.4, 5.1, 4.5, 3.2, 2.0), 1.5


def _blanket_r(a, z):
    fold = np.cos(9 * a + 1.2 * np.sin(2 * a)) * np.clip((9.5 - z) / 7, 0, 1)
    return np.interp(z, BZ, BR) + 0.34 * fold


def _on_blanket(deg, z, out=0.0):
    """Point on the blanket; deg from straight behind him, positive toward his left."""
    a = math.radians(90 - deg)
    r = float(_blanket_r(a, z)) + out
    return P(r * math.cos(a), CY + 0.86 * r * math.sin(a), z)


def _blanket(f):
    def half(z):  # half angle of the opening in front
        return np.interp(z, (0, 4, 7.5, 9.5, 10.6), (1.72, 1.62, 1.2, 0.85, 0.5))

    def shell(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - O[0], Y - O[1], Z - O[2])
        y = (Y - CY) / 0.86
        q, a = np.hypot(X, y), np.arctan2(y, X)
        r = _blanket_r(a, Z)
        d = smax((q - r) * 0.8, (r - 2.4 - q) * 0.8, 0.5)
        da = np.abs((a + math.pi / 2 + math.pi) % (2 * math.pi) - math.pi)
        d = smax(d, (half(Z) - da) * np.maximum(q, 0.5) * 0.9, 0.6)
        return smax(smax(d, -0.3 - Z, 0.2), (Z - 10.9) * 0.8, 0.4)
    f.add(Func(shell, P(-7, -5, -0.5), P(7, 8, 11.4)), k=0.2)


def _strand(f, pts, w, side, k=0.1, t=0.42):
    """Long flat lock of hair through pts, w its half width, drawn out to a point."""
    fp = config.fdm_pick
    t, tip = fp(t, max(t, 0.52)), fp(0.28, 0.5)
    n = len(pts)
    rows = [(*p, max(tip, t * (1 - 0.3 * u)), max(tip, w * h), max(tip, w * h))
            for p, u, h in zip(pts, np.linspace(0, 1, n), np.interp(np.linspace(0, 1, n), (0, 0.25, 0.7, 1), (0.8, 1.0, 0.85, 0.3)))]
    f.add(Loft(rows, side, n=5 * n, blade=True, strand=fp(0.2, 0.0)), k=k)


def _head(f, K):
    """Gaunt old face with closed eyes."""
    E, C = K.ell, K.cone
    c = lambda pts, r: cord([K.p(p) for p in pts], V(*r) * K.s)  # noqa: E731
    f.add(E((0, 0.25, 0.55), (1.95, 2.25, 2.3)), k=0.4)
    f.add(E((0, -0.7, -1.35), (1.3, 1.3, 1.45)), k=0.45)
    for x in (-1, 1):
        f.add(E((x * 1.3, -1.3, -0.2), (0.6, 0.6, 0.38)), k=0.2)  # cheekbones over hollows
        f.sub(E((x * 1.55, -1.35, -1.15), (0.5, 0.6, 0.6)), k=0.3)
        f.sub(E((x * 0.86, -2.1, 0.42), (0.62, 0.45, 0.45)), k=0.15)
        f.add(K.sphere((x * 0.84, -1.62, 0.4), 0.55), k=0.03)
        f.sub(c([(x * 0.38, -2.1, 0.3), (x * 0.84, -2.22, 0.12), (x * 1.3, -1.95, 0.27)], (0.1, 0.16, 0.1)), k=0.05)  # shut lids
        f.add(c([(x * 0.25, -2.25, 0.85), (x * 0.9, -2.3, 1.12), (x * 1.75, -1.75, 0.72)], (0.3, 0.4, 0.28)), k=0.08)
        f.add(E((x * 1.98, 0.25, 0.0), (0.35, 0.55, 0.9)), k=0.1)
    f.add(C((0, -2.0, 0.7), (0, -2.8, -0.4), 0.28, 0.42), k=0.12)
    f.add(E((0, -2.4, -0.5), (0.62, 0.42, 0.28)), k=0.1)


def _finch(f, p, yaw):
    """A fluffed-up snow finch sitting in the snow."""
    fp = config.fdm_pick
    B = Local(p, rot_matrix(0, 0, yaw), 1.12)
    f.add(B.ell((0, 0, 0.75), (1.05, 1.35, 1.05), rot_matrix(-14, 0, 0)), k=0.1)
    f.add(B.sphere((0, -0.85, 1.85), 0.82), k=0.2)
    f.add(B.cone((0, -1.5, 1.85), (0, -2.05, 1.72), 0.36, fp(0.26, 0.42)), k=0.04)
    for x in (-1, 1):
        f.sub(B.sphere((x * 0.66, -1.32, 2.05), 0.16), k=0.03)
        f.add(B.sphere((x * 0.6, -1.26, 2.05), fp(0.17, 0.05)), k=0.0)
        f.add(B.ell((x * 0.88, 0.35, 0.95), (0.35, 1.2, 0.68), rot_matrix(-20, 0, -x * 8)), k=0.03)  # folded wing
        for z in (0.68, 0.98):
            f.sub(Cone(B.p((x * 1.28, 0.2, z)), B.p((x * 1.12, 1.4, z + 0.25)), 0.1), k=0.05)
    f.add(B.box((0, 1.85, 1.1), (0.48, 1.0, fp(0.28, 0.45)), 0.2, rot_matrix(18, 0, 0)), k=0.1)


def _cairn(f, x, y, sizes, rng):
    z = 0.15
    for i, r in enumerate(sizes):
        h = r * rng.uniform(0.4, 0.5)
        c = V(x + rng.uniform(-0.18, 0.18), y + rng.uniform(-0.18, 0.18), z + h)
        R = rot_matrix(*rng.uniform(-5, 5, 2), rng.uniform(0, 180))
        f.add(Ellipsoid(c, (r, r * 0.86, h * 1.1), R), k=0.04)
        z += 1.72 * h
    r = sizes[-1]
    f.add(Ellipsoid(V(x, y, z + 0.1), (r * 1.05, r, 0.55)), k=0.2)
    return z


def _snow(f, n3, items):
    """Lumpy caps of snow: (centre, radii)."""
    for c, r in items:
        f.add(Displace(Ellipsoid(c, r), lambda X, Y, Z: 0.13 * n3(X, Y, Z), 0.14), k=0.35)


def _ground(f, R_top, seed):
    n1, n2 = Noise2(3.8, seed), Noise2(1.2, seed + 1)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        h = 0.55 + 0.3 * n1(X, Y) + 0.07 * n2(X, Y)
        e = np.maximum(np.abs(X) - 7.2, np.abs(Y - 0.9) - 6.2)  # drifted up against the step
        h = h + 0.8 * np.exp(-np.maximum(e, 0) / 0.9) * (0.7 + 0.5 * n1(Y, X))
        return (Z - (h * np.clip((R_top - 0.2 - np.hypot(X, Y)) / 1.1, 0, 1) - 0.12)) * 0.75
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, 2.4)))


def build(seed=1781):
    INFO.clear()
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    R_b, H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 24.5), config.vox(0.09))
    n3, nr = Noise3(1.3, seed), Noise3(2.2, seed + 1)

    # ---- body
    f.add(Ellipsoid(P(0, 1.4, 1.6), (3.0, 2.4, 1.9)), k=0.2)
    f.add(Loft([(*P(0, 1.4, 1.2), 2.8, 2.2, 2.0), (*P(0, 1.4, 3.6), 2.2, 1.45, 1.8), (*P(0, 1.1, 6.2), 2.95, 2.0, 2.1), (*P(0, 0.9, 8.4), 3.3, 1.9, 2.1),
                (*P(0, 0.8, 9.7), 2.7, 1.4, 1.7), (*P(0, 0.6, 10.6), 1.4, 1.2, 1.3)], V(0, -1, 0), n=22), k=0.3)
    sf = lambda x, z: f.surface_point(P(0.35 * x, 1.2, z), _n(V(0.65 * x, -1.9, 0)), t_max=6)  # noqa: E731
    lines = []
    for z in (8.2, 7.2, 6.2, 5.2):
        for s in (-1, 1):
            lines.append([sf(s * x, z - 0.12 * x * x) for x in (0.5, 1.4, 2.3, 3.1)])
    for ps in lines:
        if all(p is not None for p in ps):
            f.add(cord(ps, [0.26, 0.32, 0.32, 0.26]), k=0.15)
    for s in (-1, 1):  # collarbones
        f.add(cord([P(s * 0.4, -0.7, 9.5), P(s * 1.6, -0.6, 9.75), P(s * 3.0, 0.2, 9.8)], [0.36, 0.34, 0.4]), k=0.15)
    f.add(Cone(P(0, 0.6, 10.0), P(0, -0.1, 12.4), 1.2, 1.15), k=0.3)
    # ---- crossed legs: the left shin lies over the right
    for s, an, toe in ((-1, P(2.5, -3.9, 1.0), V(1.0, -0.35, -0.1)), (1, P(-2.2, -3.1, 2.25), V(-1.0, -0.4, -0.15))):
        hip, kn = P(s * 1.7, 1.2, 1.7), P(s * 6.1, -1.7, 1.65)
        f.add(Cone(hip, kn, 1.75, 1.15), k=0.4)
        f.add(Sphere(kn, 1.32), k=0.25)
        f.add(Ellipsoid(kn + (s * 0.5, -0.5, 0.45), (0.75, 0.75, 0.75)), k=0.2)  # bony kneecap
        f.add(Cone(kn, an, 1.12, 0.78), k=0.2)
        f.add(cord([kn + (0, -0.75, 0.45), (kn + an) / 2 + (0, -0.6, 0.62), an + (0, -0.35, 0.4)], [0.4, 0.42, 0.36]), k=0.2)  # shin bone
        t, q = _n(toe), an + _n(toe) * 1.1
        F = Local(q, np.stack([_n(np.cross(t, (0, 0, 1))), -t, np.cross(_n(np.cross(t, (0, 0, 1))), -t)], 1))
        f.add(F.ell((0, 0, 0), (0.85, 1.8, 0.7)), k=0.25)
        for i in range(5):
            x = (i - 2) * 0.42
            f.add(F.cone((x, -1.35, 0), (x * 1.08, -2.15 + 0.12 * i, 0.03), 0.34, 0.33), k=0.06)
    # loincloth
    f.add(Ellipsoid(P(0, -0.3, 1.5), (2.3, 2.2, 1.5)), k=0.2)
    for x in (-1.1, -0.35, 0.4, 1.15):
        f.sub(cord([P(x * 0.8, -1.5, 2.6), P(x, -2.3, 1.6), P(x * 1.2, -2.5, 0.7)], [0.1, 0.18, 0.12]), k=0.15)
    _blanket(f)
    # ---- arms, thin, with the backs of the hands on the knees
    for s in (-1, 1):
        sh, el, wr = P(s * 3.3, 0.6, 9.0), P(s * 5.5, 0.9, 4.9), P(s * 5.7, -2.3, 4.1)
        f.add(Sphere(sh, 1.35), k=0.4)
        f.add(Cone(sh, el, 1.15, 0.9), k=0.3)
        f.add(Sphere(el, 1.05), k=0.2)
        f.add(Cone(el, (el + wr) / 2, 0.95, 0.95), k=0.15)
        f.add(Cone((el + wr) / 2, wr, 0.95, 0.68), k=0.15)
        f.add(Sphere(wr + (s * 0.45, 0.3, 0.2), 0.42), k=0.2)
        c = P(s * 5.95, -4.0, 3.85)
        _hand(f, wr, c, V(s * 0.12, -1, 0.03), V(0, 0.05, 1), 0.7, (12, 28, 25), 0.06, s, (28, 25))
        f.add(Cone(c - (0, 0, 0.5), P(s * 6.1, -2.3, 2.3), 0.85, 0.9), k=0.25)  # rests on the knee
    # ---- head, hair, beard
    K = Local(P(0, -0.5, 13.6), rot_matrix(7, 0, 0), 1.02)
    _head(f, K)
    f.add(K.ell((0, 0.45, 0.95), (2.2, 2.35, 2.2)), k=0.1)
    f.sub(K.ell((0, -2.95, 0.7), (1.55, 1.5, 1.15)), k=0.2)  # the forehead stays clear
    _head(f, K)
    for row, (w, zend) in enumerate(((0.95, 2.2), (0.85, 4.6))):
        n = (13, 12)[row]
        for i, deg in enumerate(np.linspace(-104, 104, n) if row == 0 else np.linspace(-95, 95, n)):
            j, ze = rng.uniform(-4, 4, 5), zend + rng.uniform(-0.7, 0.9) + (2.6 if abs(deg) > 80 else 0)
            a = math.radians(deg)
            pts = [K.p((1.75 * math.sin(a), 0.45 + 1.9 * math.cos(a), 2.0 - 0.3 * row)), K.p((2.3 * math.sin(a), 0.45 + 2.45 * math.cos(a), 0.6)),
                   K.p((2.35 * math.sin(a), 0.5 + 2.6 * math.cos(a), -1.6))]
            for q, z in zip(j, np.linspace(10.0, ze, 5)):
                pts.append(_on_blanket(deg * 0.93 + q * (10.5 - z) / 8, z, 0.12 + 0.12 * row))
            _strand(f, pts, w, _n(V(math.cos(a), -math.sin(a), 0)), k=0.09)
    for row, n in enumerate((8, 7, 5)):  # beard to the lap, spread over the shins
        for u in np.linspace(-1, 1, n):
            j = rng.uniform(-0.2, 0.2, 4)
            top = K.p((1.55 * u, -1.0 - 0.95 * (1 - u * u) - 0.1 * row, -1.35 - 0.35 * row * (1 - u * u) + 0.5 * u * u))
            y = 0.35 * (1 - u * u) + 0.24 * row
            pts = [top, P(1.8 * u, -1.9 - y, 9.9), P(1.95 * u + j[0], -2.0 - y, 7.8), P(2.0 * u + j[1], -2.35 - y, 5.8), P(2.1 * u + j[2], -3.2 - y, 4.3 - 0.1 * row)]
            if row < 2:
                pts.append(P(2.5 * u + j[3], -4.7 - y - 0.4 * rng.random(), 3.1 - 0.5 * u * u))
            _strand(f, pts, 0.62, V(1, 0, 0), k=0.09)
    f.add(Ellipsoid(P(0, -1.5, 7.2), (1.9, 1.4, 3.6)), k=0.1)  # core of the beard
    f.add(Ellipsoid(P(0, -2.9, 3.7), (1.9, 1.6, 1.2)), k=0.2)
    for x in (-1, 1):  # moustache
        _strand(f, [K.p(p) for p in ((x * 0.15, -2.4, -0.85), (x * 0.9, -2.35, -1.2), (x * 1.5, -2.15, -2.2), (x * 1.6, -2.2, -3.4))], 0.42, K.R @ V(0.5 * x, 0, 0.85), k=0.08)

    # ---- snow on him, and the finch
    top = K.p((0, 0.3, 3.1))
    INFO["top"] = float(K.p((0, 0.3, 3.2))[2] + 0.0)
    _snow(f, n3, [(K.p((0, 0.4, 2.7)), (2.45, 2.5, 1.0)), (K.p((-0.5, 0.7, 3.5)), (1.8, 1.8, 0.95)), (K.p((1.5, 0.0, 2.55)), (1.2, 1.4, 0.75)), (K.p((-1.6, -0.4, 2.45)), (1.0, 1.3, 0.75))])
    for s in (-1, 1):
        _snow(f, n3, [(P(s * 3.7, 1.0, 10.25), (1.55, 1.9, 0.95)), (P(s * 3.0, 1.9, 10.55), (1.3, 1.5, 0.9)), (P(s * 5.6, -0.6, 2.9), (1.3, 1.1, 0.65)),
                      (P(s * 5.75, -0.8, 5.35), (0.85, 1.35, 0.5))])
    _snow(f, n3, [(P(5.95, -4.1, 4.75), (0.95, 1.05, 0.65))])
    _finch(f, top + (0.0, -0.1, 1.15), 32)

    # ---- the step: a worn slab on a rubble footing
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    _ground(g, R_top, seed)
    S = Local(V(0, 0.9, 1.7), np.eye(3))

    def worn(X, Y, Z):
        return 0.1 * nr(X, Y, Z) + 0.22 * np.exp(-(X / 3.2) ** 2 - ((Y + 5.3) / 1.6) ** 2)
    g.add(Displace(S.box((0, 0, 0), (7.5, 6.5, 0.95), 0.3), worn, 0.35), k=0.05)
    g.add(Displace(S.box((0, 0, -1.1), (7.0, 6.0, 0.9), 0.2), worn, 0.35), k=0.03)
    for x in (-3.9, 0.4, 3.3):
        g.sub(Cone(V(x, -5.4, 0.2), V(x, -5.4, 0.75), 0.2), k=0.05)
    g.sub(cord([V(4.0, -5.9, 2.8), V(4.4, -4.6, 2.75), V(5.6, -3.7, 2.72), V(7.8, -3.2, 2.7)], [0.24, 0.2, 0.18, 0.2]), k=0.08)
    _snow(g, n3, [(V(x, y, z), (a, b, c)) for x, y, z, a, b, c in ((-6.0, 5.6, 2.6, 2.0, 2.2, 0.8), (5.9, 5.8, 2.6, 2.1, 1.9, 0.75), (0.0, 7.0, 2.6, 4.2, 1.0, 0.6),
                                                                  (-6.9, 1.5, 2.6, 0.9, 2.6, 0.55), (6.9, 2.0, 2.6, 0.9, 2.6, 0.55), (-6.6, -4.9, 2.55, 1.2, 0.9, 0.4))])
    # ---- cairns, prayer slab, bowl
    _cairn(g, -9.1, 0.3, (1.75, 1.5, 1.3, 1.05, 0.8), rng)
    _cairn(g, 8.9, 4.4, (1.6, 1.3, 1.0), rng)
    T = Local(V(-3.4, -7.4, 1.5), rot_matrix(0, 0, 14) @ rot_matrix(-28, 0, 0))
    g.add(Displace(T.box((0, 0, 0), (2.6, 0.6, 1.55), 0.4), lambda X, Y, Z: 0.12 * nr(X, Y, Z), 0.13), k=0.1)
    w, n = fp(0.17, 0.24), 0  # carved signs in two rows
    for z in (0.55, -0.5):
        for x in (-1.7, -0.6, 0.5, 1.6):
            q = V(x, -0.66, z)
            ss = SIGNS[n]
            n += 1
            for a, b in ss:
                g.sub(Cone(T.p(q + (a[0], 0, a[1])), T.p(q + (b[0], 0, b[1])), w), k=0.03)
    _snow(g, n3, [(T.p((0.4, 0.2, 1.6)), (1.9, 0.75, 0.45))])
    b = V(3.7, -8.1, 0.55)
    g.add(Ellipsoid(b + (0, 0, 1.15), (1.9, 1.9, 1.35)), k=0.1)
    g.sub(Ellipsoid(b + (0, 0, 3.2), (2.6, 2.6, 1.6)), k=0.1)
    g.add(Torus(b + (0, 0, 1.6), (0, 0, 1), 1.72, fp(0.32, 0.5)), k=0.08)
    _snow(g, n3, [(b + (0, 0, 1.65), (1.5, 1.5, 0.85))])
    # ---- prayer beads slipped off the right knee onto the step and over its edge
    ps = [V(-5.9, -3.3, 6.25), V(-7.1, -3.4, 5.6), V(-7.35, -3.6, 4.0), V(-7.0, -4.2, 3.0), V(-6.0, -4.9, 2.95), V(-5.0, -5.2, 2.95), V(-4.2, -4.7, 2.95)]
    path = Loft([(*p, 1, 1, 1) for p in ps], None, n=60)
    c = path.c
    g.add(Tube(c, [fp(0.34, 0.5)] * len(c)), k=0.03)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]
    for t in np.arange(0.2, L[-1], fp(1.05, 1.3)):
        g.add(Sphere(V(*[np.interp(t, L, c[:, i]) for i in range(3)]), fp(0.55, 0.66)), k=0.02)
    g.add(Cone(c[-1], c[-1] + (0.9, 0.5, 0.05), 0.5, 0.62), k=0.05)  # tassel
    f.d = np.minimum(f.d, g.d)

    # ---- keep to the base
    X, Y, Z = f.grid()
    f.d -= fp(0.02, 0.08)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - Z)
    f.d = np.maximum(f.d, np.where(Z < 0.4, rad - (R_top - 0.15), rad - (R_b - 0.15))).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids"] = f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    INFO["dropped"] = [(round(q.volume(), 3), [round(c, 1) for c in q.bounding_box()]) for q in parts[1:]]
    print(INFO)
    if parts[1:] and parts[1].volume() > 0.1 and config.QUALITY == "print":
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Crown of the head above the base top (snow and finch excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mountain_hermit.py",
#  "items": [
#   {"id": "detail:mountain_hermit", "name": "Mountain Hermit", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.5, "preview": "dnd-minis/previews/detail/mountain_hermit.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain", "temple"],
#     "features": ["emaciated", "finch on the head", "long beard", "long hair", "prayer stones", "shrine step", "snow-covered"],
#     "gear": ["alms bowl", "blanket", "prayer beads"],
#     "pose": ["meditating cross-legged under a pile of snow, palms up"],
#     "race": ["human"],
#     "role": ["hermit"]}}
#  ]}
# ///
