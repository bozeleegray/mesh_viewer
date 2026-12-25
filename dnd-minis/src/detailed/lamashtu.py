"""Lamashtu, Medium, 25 mm base: the demoness of Mesopotamian myth who preys on mothers and infants. The bronze
and stone plaques hung against her show her with a lion's head and a donkey's ears and teeth, a serpent in each
hand and the feet of a bird of prey, kneeling on a donkey in a boat that carries her back down the river of the
underworld, with a piglet and a puppy beside her. This figure is that plaque in the round.

Body: lofted sections (`loft.Loft`) with separate muscles, a shaggy mane down to the breast and a long fringed
skirt of hair locks. Head: a lion's muzzle with open jaws and square donkey incisors between the fangs, under two
long donkey ears. Each fist holds a two-headed serpent wound round the forearm.

Base: the river in ripples; a reed boat with bound bundles and curled ends; the donkey couched in it with its legs
folded and its head turned out; the piglet in the bow and the puppy on the donkey's rump, both looking up at her.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.loft import Loft, cord, lock, muscle, no_specks

META = {"name": "Lamashtu", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 120, 90)}
TAGS = {"category": "monster", "race": "lamashtu", "creature_type": "fiend", "role": "demoness",
        "weapons": ["claws", "bite"], "gear": ["serpents"], "armor": "none",
        "features": ["lion head", "donkey ears", "hairy body", "talons", "donkey", "reed boat", "piglet", "puppy"],
        "pose": "kneeling on a donkey in a boat, a serpent raised in each hand"}
HEAD_TOP = None

rf = config.r_feature


def _ears(f, base, tip, opening, w):
    """A long donkey ear, hollow toward `opening`."""
    opening = _n(opening)
    side = np.cross(opening, tip - base)
    t = config.fdm_pick(0.72, 1.05)
    mid = base + (tip - base) * 0.45
    f.add(FlatCone(base, mid, w * 0.6, w, t, side=side, rr=0.3 * t), k=0.2)
    f.add(FlatCone(mid, tip, w, rf(0.2), t, side=side, rr=0.3 * t), k=0.1)
    cut = opening * (t * 0.5 + 0.08)
    f.sub(FlatCone(base + (tip - base) * 0.3 + cut, base + (tip - base) * 0.82 + cut, w * 0.55, 0.1, 0.45, side=side), k=0.08)


def _boat(f, V):
    rows = [(-10.3, 0, 6.2, .5, .45, .45), (-9.7, 0, 4.4, 1.0, .7, .8), (-8.0, 0, 2.4, 2.2, .8, 1.3), (-4.0, 0, 1.5, 3.7, .9, 1.7),
            (0, 0, 1.4, 4.0, .9, 1.7), (4.0, 0, 1.5, 3.7, .9, 1.7), (8.0, 0, 2.4, 2.2, .8, 1.3), (9.7, 0, 4.4, 1.0, .7, .8), (10.3, 0, 6.2, .5, .45, .45)]
    hull = Loft([(*V(x, y, z), w, a, b) for x, y, z, w, a, b in rows], (0, 0, 1.0), n=44)
    f.add(hull, k=0.1)
    for sx in (-1, 1):
        for ang in (38, 72, 108, 140):  # reed bundles along the sides
            pts = [hull.surf(t, ang, sx, -0.08) for t in np.linspace(0.03, 0.97, 17)]
            f.add(cord(pts, [0.28] + [0.42] * 15 + [0.28]), k=0.05)
    for t in (0.14, 0.3, 0.7, 0.86):  # lashings round the bundles
        for sx in (-1, 1):
            f.add(cord([hull.surf(t, a, sx, 0.32) for a in range(0, 181, 20)], [rf(0.24)] * 10), k=0.04)
    for sx in (-1, 1):  # the curled ends, bound with a knot
        e = V(sx * 10.25, 0, 6.1)
        f.add(cord([e, e + (sx * 0.35, 0, 0.9), e + (-sx * 0.2, 0, 1.55), e + (-sx * 0.95, 0, 1.25), e + (-sx * 0.8, 0, 0.65)],
                   [0.55, 0.5, 0.46, 0.42, 0.38]), k=0.15)
        f.add(Ellipsoid(V(sx * 10.0, 0, 5.2), (0.95, 0.95, 0.45)), k=0.05)
    return hull


def _donkey(f, V, rng):
    body = Loft([(*V(-5.6, 0.2, 4.1), 1.6, 1.5, 1.6), (*V(-3.6, 0.2, 4.4), 2.5, 2.1, 2.1), (*V(-0.4, 0.2, 4.2), 2.3, 1.85, 1.9),
                 (*V(2.6, 0.1, 4.5), 2.4, 2.2, 2.2), (*V(4.4, -0.2, 4.8), 1.7, 1.8, 2.0)], (0, 0, 1.0), n=26)
    f.add(body, k=0.35)
    poll = V(6.9, -1.0, 9.6)
    f.add(Loft([(*V(3.9, -0.1, 4.9), 1.55, 1.7, 1.7), (*V(5.6, -0.5, 6.9), 1.15, 1.35, 1.35), (*poll, 1.0, 1.05, 1.05)],
               (-0.8, 0, 0.6), n=16), k=0.6)
    d = _n(np.array([0.35, -0.85, -0.4]))  # nose: forward and out to the front
    up = _n(np.array([0, 0, 1.0]) - d * d[2])
    s = np.cross(d, up)
    P = lambda a, b, c: poll + s * a + d * b + up * c  # noqa: E731
    f.add(Loft([(*P(0, -0.2, 0), 1.1, 1.0, 1.1), (*P(0, 1.2, -0.1), 1.05, 0.9, 1.15), (*P(0, 2.5, -0.25), 0.72, 0.65, 0.75),
                (*P(0, 3.5, -0.3), 0.9, 0.75, 0.75)], up, n=16), k=0.3)
    for a in (-1, 1):
        f.add(Sphere(P(a * 0.88, 0.75, 0.35), 0.45), k=0.1)  # brow and eye
        f.add(Sphere(P(a * 1.14, 0.95, 0.3), rf(0.24)), k=0.02)
        f.sub(Sphere(P(a * 0.42, 4.3, 0.0), 0.3), k=0.05)  # nostril
        _ears(f, P(a * 0.65, -0.1, 0.6), P(a * 2.0, -0.7, 3.8), d * 0.6 + s * a * 0.5, 0.65)
    f.sub(cord([P(-0.95, 3.1, -0.6), P(0, 4.15, -0.55), P(0.95, 3.1, -0.6)], [0.12] * 3), k=0.05)  # mouth
    for i in range(9):  # upright mane
        t = i / 8
        o = V(3.2 + 3.5 * t, -0.1 - 0.9 * t, 6.4 + 3.9 * t)
        f.add(lock(o - (-0.3, 0, 0.2), (-0.75, 0, 0.65), 1.5, 0.45, (0.6, 0, 0.75), (-1.0, 0, -0.2), t=0.5, n=7, wob=0.0), k=0.1)
    for sx in (-1, 1):  # folded legs
        y = sx * 2.0
        f.add(muscle(V(3.6, y * 0.7, 5.2), V(5.6, y * 1.1, 3.5), 0.9, 1.1, 0.65), k=0.4)
        f.add(cord([V(5.6, y * 1.1, 3.4), V(5.0, y * 1.25, 2.8), V(3.4, y * 1.35, 2.75)], [0.7, 0.55, 0.45]), k=0.2)
        f.add(Cone(V(3.5, y * 1.35, 2.75), V(2.6, y * 1.35, 2.7), 0.5, 0.65), k=0.05)  # hoof
        f.sub(Cone(V(3.25, y * 1.35, 3.6), V(3.25, y * 1.35 + sx * 0.8, 2.6), 0.14), k=0.05)
        f.add(muscle(V(-4.6, y * 0.85, 4.9), V(-2.8, y * 1.15, 3.3), 1.1, 1.7, 0.65), k=0.4)
        f.add(cord([V(-2.9, y * 1.2, 3.2), V(-4.6, y * 1.45, 2.8), V(-2.8, y * 1.5, 2.75)], [0.7, 0.55, 0.45]), k=0.2)
        f.add(Cone(V(-2.8, y * 1.5, 2.75), V(-1.9, y * 1.5, 2.7), 0.5, 0.65), k=0.05)
    f.add(cord([V(-6.4, 0.2, 5.0), V(-7.4, -0.6, 4.6), V(-7.7, -1.7, 3.3)], [0.55, 0.42, 0.4]), k=0.2)
    for a in (-0.4, 0.0, 0.4):
        f.add(lock(V(-7.7, -1.7, 3.5), (a * 0.5, -0.4, -0.8), 1.6, 0.4, (1, 0, 0), (a, -0.6, -0.3), t=0.45, n=7), k=0.08)
    return body


def _piglet(f, V):
    L = Local(V(-7.3, -0.5, 4.3), rot_matrix(0, 0, 28) @ rot_matrix(0, 18, 0), 1.0)
    f.add(L.ell((0, 0, 0), (1.45, 1.05, 1.05)), k=0.15)
    f.add(L.sphere((1.25, -0.3, 0.8), 0.85), k=0.35)  # head, raised
    f.add(L.cone((1.6, -0.45, 1.0), (2.25, -0.65, 1.55), 0.48, 0.45), k=0.1)  # snout
    for a in (-1, 1):
        f.sub(L.sphere((2.5, -0.65 + a * 0.18, 1.75), 0.14), k=0.02)
        f.add(L.cone((1.0, -0.3 + a * 0.55, 1.35), (0.6, -0.3 + a * 0.9, 2.05), 0.34, rf(0.16)), k=0.08)
        f.add(L.sphere((1.75, -0.35 + a * 0.6, 1.25), rf(0.15)), k=0.02)
        for x in (-0.8, 0.7):
            f.add(L.cone((x, a * 0.55, -0.4), (x + 0.2, a * 0.75, -1.5), 0.42, 0.34), k=0.15)
    f.add(cord([L.p(q) for q in ((-1.3, 0, 0.2), (-1.9, -0.2, 0.55), (-1.75, -0.35, 1.05), (-1.4, -0.3, 0.85))], [rf(0.24)] * 4), k=0.05)


def _puppy(f, V):
    P = V
    f.add(Ellipsoid(P(-6.0, -1.0, 6.5), (0.95, 0.95, 1.35), rot_matrix(0, 25, 0)), k=0.2)  # sitting body
    f.add(Ellipsoid(P(-6.4, -0.9, 5.7), (1.15, 1.15, 0.85)), k=0.3)  # haunches
    f.add(Sphere(P(-5.45, -1.35, 8.1), 0.82), k=0.2)
    f.add(Cone(P(-5.05, -1.5, 8.25), P(-4.3, -1.8, 8.65), 0.45, 0.34), k=0.12)  # muzzle
    f.add(Sphere(P(-4.2, -1.85, 8.75), rf(0.22)), k=0.02)
    for a in (-1, 1):
        f.add(Cone(P(-5.8, -1.35 + a * 0.55, 8.6), P(-6.1, -1.35 + a * 0.8, 9.6), 0.36, rf(0.16)), k=0.08)
        f.add(Sphere(P(-4.9, -1.55 + a * 0.45, 8.45), rf(0.14)), k=0.02)
        f.add(cord([P(-5.6, -1.2 + a * 0.55, 6.9), P(-5.0, -1.3 + a * 0.6, 5.9), P(-4.7, -1.35 + a * 0.6, 5.7)], [0.36, 0.32, 0.36]), k=0.1)
    f.add(cord([P(-7.2, -0.8, 5.8), P(-8.0, -0.7, 6.3), P(-8.0, -0.8, 7.2)], [0.42, 0.34, rf(0.24)]), k=0.1)


def _talons(f, ankle, fwd, ground):
    """A bird's foot clamped on the donkey: three toes forward and one back, hooked."""
    fwd = _n(fwd)
    sd = np.cross((0, 0, 1.0), fwd)
    c = ankle + np.array([0, 0, -0.55]) + fwd * 0.3
    f.add(Cone(ankle, c, 0.55, 0.62), k=0.2)
    for d, ln in [(fwd + sd * a * 0.75, 1.0) for a in (-1, 0, 1)] + [(-fwd, 0.75)]:
        d = _n(d)
        k1 = c + d * 1.1 * ln + np.array([0, 0, 0.05])
        tip = k1 + d * 0.7 * ln + np.array([0, 0, -1.0])
        f.add(cord([c, k1, k1 + d * 0.6 * ln - (0, 0, 0.3), tip], [0.45, 0.4, 0.34, rf(0.14)]), k=0.08)
    for t in (0.2, 0.45, 0.7):  # scales up the shank
        f.add(Sphere(ankle + np.array([0, 0, t]) + fwd * 0.45, rf(0.3)), k=0.05)


def _serpent(f, sx, el, h):
    """Two-headed serpent: one end wound up the forearm and rearing over the fist, the other hanging below it."""
    ax = _n(h - el)
    u = _n(np.cross(ax, (0, 1.0, 0)))
    v = np.cross(ax, u)
    coil = [el + (h - el) * t + (u * math.cos(a) + v * math.sin(a)) * 0.95
            for t, a in zip(np.linspace(0.12, 0.82, 15), np.linspace(0, 3.6 * math.pi, 15))]
    low = [h + np.array(q) for q in ((sx * 1.9, -0.5, -3.4), (sx * 0.8, -0.2, -3.9), (sx * 0.3, 0.1, -2.6))]
    head = h + np.array([sx * 1.55, -0.9, 3.3])
    up = [h + np.array(q) for q in ((0, -0.6, 0.5), (-sx * 0.2, -0.5, 1.9), (sx * 0.4, -0.6, 3.0))]
    pts = low + [el + (h - el) * 0.05 + u * 0.95] + coil + up + [head]
    f.add(cord(pts, [rf(0.34), 0.45, 0.52] + [0.55] * (len(pts) - 6) + [0.55, 0.5, 0.45]), k=0.06)
    for p, d in ((head, _n(np.array([sx * 0.85, -0.5, -0.1]))), (low[0], _n(np.array([sx * 0.8, -0.3, 0.5])))):
        s = _n(np.cross(d, (0, 0, 1.0)))
        t = np.cross(s, d)
        R = np.stack([s, d, t], 1)
        f.add(Ellipsoid(p + d * 0.55, (0.68, 0.95, 0.46), R), k=0.15)
        f.sub(Cone(p + d * 0.7 - t * 0.08, p + d * 1.8 - t * 0.2, 0.08, 0.24), k=0.04)  # gape
        for e in (-1, 1):
            f.add(Sphere(p + d * 0.65 + s * e * 0.52 + t * 0.27, rf(0.25)), k=0.02)


def _head(f, L):
    """Lion's head in the frame L (x her left, -y toward the nose) with a donkey's teeth and ears."""
    P = L.p
    f.add(L.ell((0, 0.2, 0.1), (1.75, 1.8, 1.55)), k=0.3)  # cranium
    f.add(L.cone((0, -0.8, 0.1), (0, -2.15, -0.25), 0.9, 0.72), k=0.35)  # muzzle
    f.add(L.cone((0, -0.9, 0.75), (0, -2.45, 0.2), 0.45, 0.4), k=0.2)  # nose bridge
    f.add(L.ell((0, -2.65, 0.15), (0.6, 0.35, 0.34)), k=0.08)  # nose leather
    jaw = Local(P((0, -0.3, -0.85)), L.R @ rot_matrix(30, 0, 0), L.s)
    f.sub(L.ell((0, -2.0, -1.0), (0.95, 1.35, 0.55)), k=0.12)
    f.add(jaw.cone((0, 0, -0.25), (0, -1.9, -0.45), 0.8, 0.55), k=0.15)
    f.add(jaw.cone((0, -0.4, 0.05), (0, -1.75, -0.05), 0.35, 0.28), k=0.05)  # tongue
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.55, -2.15, -0.15), (0.65, 0.62, 0.52)), k=0.15)  # whisker pads
        f.add(L.ell((sx * 1.15, -0.55, -0.35), (0.75, 0.9, 0.72)), k=0.35)  # cheeks
        f.sub(L.sphere((sx * 0.25, -3.0, 0.1), 0.15), k=0.04)
        f.sub(L.ell((sx * 0.75, -1.55, 0.6), (0.52, 0.4, 0.34), rot_matrix(0, -sx * 18, 0)), k=0.1)  # eye socket
        f.add(L.sphere((sx * 0.74, -1.33, 0.58), 0.36), k=0.02)
        f.add(L.cone((sx * 1.2, -1.2, 1.15), (sx * 0.42, -1.7, 0.86), 0.28, 0.34), k=0.12)  # scowling brow
        f.add(L.cone((sx * 0.72, -2.25, -0.5), (sx * 0.74, -2.3, -1.45), rf(0.28), config.fdm_pick(0.1, 0.45)), k=0.04)  # fangs
        f.add(jaw.cone((sx * 0.55, -1.8, -0.1), (sx * 0.6, -1.95, 0.7), rf(0.24), config.fdm_pick(0.1, 0.45)), k=0.04)
        f.add(L.ell((sx * 0.24, -2.42, -0.68), (0.21, 0.2, 0.4)), k=0.02)  # donkey's square incisors
        f.add(jaw.ell((sx * 0.2, -1.9, 0.08), (0.18, 0.18, 0.3)), k=0.02)
        _ears(f, P((sx * 1.05, 0.1, 1.1)), P((sx * 2.9, 0.6, 5.0)), L.R @ np.array([sx * 0.15, -1.0, 0.3]), 0.85 * L.s)


def _lamashtu(f, V, rng):
    q = lambda *a: V(*a)  # noqa: E731
    torso = Loft([(*q(-0.5, 0.3, 9.0), 1.85, 1.35, 1.35), (*q(-0.4, 0.2, 10.6), 1.6, 1.2, 1.2), (*q(-0.3, 0.0, 12.0), 1.35, 1.0, 1.0),
                  (*q(-0.25, -0.1, 13.8), 2.05, 1.4, 1.4), (*q(-0.2, -0.1, 15.1), 2.2, 1.25, 1.25), (*q(-0.2, -0.1, 16.1), 1.1, 0.8, 0.8)],
                 (0, -1.0, 0), n=24)
    f.add(torso, k=0.25)
    f.add(Cone(q(-0.2, -0.1, 15.6), q(-0.2, -0.5, 17.6), 1.15, 1.1), k=0.4)  # neck
    # legs: right knee down on the donkey's back, left talon braced on its shoulder
    hipR, kneeR, anR = q(-1.5, 0.3, 9.3), q(-2.7, -2.0, 6.9), q(-4.6, -0.2, 7.3)
    hipL, kneeL, anL = q(0.6, 0.2, 9.4), q(3.5, -2.5, 9.7), q(3.6, -2.0, 7.2)
    for hip, kn, an in ((hipR, kneeR, anR), (hipL, kneeL, anL)):
        f.add(muscle(hip, kn, 1.15, 1.15, 0.62), k=0.5)
        f.add(Sphere(kn, 0.82), k=0.3)
        f.add(cord([kn, kn + (an - kn) * 0.35, an], [0.8, 0.82, 0.5]), k=0.3)
    _talons(f, anR, (-1.0, -0.25, 0), 0)
    _talons(f, anL, (0.3, -1.0, 0), 0)
    arms = {}
    for sx in (-1, 1):
        sh, el, h = q(-0.2 + sx * 2.3, -0.1, 14.9), q(-0.2 + sx * 4.5, -0.3, 13.4), q(-0.2 + sx * 5.8, -1.5, 16.2)
        arms[sx] = (el, h)
        f.add(Sphere(sh, 1.05), k=0.5)
        f.add(muscle(sh, el, 0.82, 0.82, 0.65), k=0.3)
        f.add(Cone(sh, el, 0.72, 0.55), k=0.25)
        f.add(Sphere(el, 0.62), k=0.15)
        f.add(cord([el, el + (h - el) * 0.3, h], [0.66, 0.68, 0.46]), k=0.2)
        f.add(Ellipsoid(h, (0.82, 0.72, 0.88)), k=0.2)
        for i in range(4):  # long fingers curled round the serpent, each ending in a hooked nail
            z = -0.6 + 0.42 * i
            a = h + np.array([sx * 0.55, -0.35, z])
            b = h + np.array([0, -0.85, z])
            f.add(cord([a, b, h + np.array([-sx * 0.8, -0.55, z - 0.05]), h + np.array([-sx * 1.05, -0.05, z - 0.2])],
                       [0.3, 0.3, 0.28, rf(0.14)]), k=0.04)

    HL = Local(V(-0.2, -0.75, 18.6), rot_matrix(8, 0, 0), 1.08)
    _head(f, HL)

    def on(lf, t, ang, sx):
        a = lf.surf(t, ang, sx)
        return a, _n(lf.surf(t, ang, sx, 0.4) - a)

    def tuft(o, nrm, d, L, w, lift=0.25, k=0.1):
        nrm, d = _n(nrm), _n(d)
        a = _n(d + nrm * lift + rng.uniform(-0.1, 0.1, 3))
        f.add(lock(o - nrm * 0.15, a, L * rng.uniform(0.85, 1.15), w, np.cross(a, nrm), d + nrm * 0.05, t=0.44, n=8,
                   wob=rng.uniform(0.02, 0.06) * rng.choice((-1, 1))), k=k)

    down = np.array([0, 0, -1.0])
    # mane: three rings about the face, then falling over breast, shoulders and back
    for ring, (r, y, L) in enumerate(((1.55, -0.2, 1.9), (1.7, 0.6, 2.4), (1.35, 1.35, 2.4))):
        n = 13 - ring
        for j in range(n):
            a = -math.pi * 0.5 + 2 * math.pi * (j + 0.5) / n  # from under the chin round
            out = HL.R @ np.array([math.cos(a), 0, math.sin(a)])
            o = HL.p((math.cos(a) * r, y, math.sin(a) * r * 0.92))
            d = out * 0.6 + HL.R @ np.array([0, 0.7, 0]) + down * (0.75 if math.sin(a) < 0.4 else 0.15)
            tuft(o, out, d, L, 0.78, 0.3, 0.18)
    for t, angs in ((0.82, (0, 30, 60, 90, 120, 150, 178)), (0.66, (105, 135, 165)), (0.5, (140, 170))):
        for sx in (-1, 1):
            for ang in angs:
                o, nr = on(torso, t, ang, sx)
                # up = -y: angle 0 is the breast, 180 the spine
                tuft(o, nr, down + nr * 0.05, 3.0 if ang < 100 else 2.7, 0.82, 0.25, 0.14)
    # belt and the long fringed skirt
    for sx in (-1, 1):
        f.add(cord([torso.surf(0.17, a, sx, 0.2) for a in range(0, 181, 20)], [0.34] * 10), k=0.08)
        for row, t in enumerate((0.17, 0.08)):
            for ang in np.arange(8 + 11 * row, 181, 24):
                if sx > 0 and 30 < ang < 90:  # parted over the raised leg
                    continue
                o, nr = on(torso, t, ang, sx)
                tuft(o + nr * 0.2, nr, down + nr * 0.3, 3.4 - 0.4 * row, 0.85, 0.3, 0.12)
    # shaggy thighs, shins and upper arms
    for hip, kn, an in ((hipR, kneeR, anR), (hipL, kneeL, anL)):
        for a, b, r in ((hip, kn, 0.95), (kn, an, 0.6)):
            ax = _n(b - a)
            u = _n(np.cross(ax, (0, 0, 1.0)))
            v = np.cross(ax, u)
            for i, t in enumerate((0.25, 0.6)):
                for j in range(5):
                    th = 2 * math.pi * (j + 0.5 * i) / 5
                    nr = u * math.cos(th) + v * math.sin(th)
                    tuft(a + (b - a) * t + nr * r * 0.7, nr, ax, 1.4, 0.55, 0.05, 0.15)
    for sx, (el, h) in arms.items():  # hair hanging under the upper arms
        sh = q(-0.2 + sx * 2.3, -0.1, 14.9)
        for t in (0.3, 0.6, 0.9):
            tuft(sh + (el - sh) * t + np.array([0, 0.35, -0.45]), (0, 0.5, -0.8), (sx * 0.2, 0.35, -1.0), 1.7, 0.6, 0.05, 0.15)
    for x, z in ((0.0, 0.5), (-0.55, -0.1), (0.55, -0.1)):  # the crown of the mane, behind
        tuft(HL.p((x, 1.75, z)), HL.R @ np.array([x, 1.0, z]), HL.R @ np.array([x * 0.4, 0.45, -1.0]), 2.3, 0.75, 0.15, 0.2)
    for sx, (el, h) in arms.items():
        _serpent(f, sx, el, h)
    return HL


def build(seed=5252):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.106, 0.112))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top - 0.3, -R_top - 0.3, H - 0.6), (R_top + 0.3, R_top + 0.3, H + 27.0), h)

    def river(X, Y, Z):  # ripples running down the river, breaking against the hull
        hull = np.hypot(X / 1.15, Y * 2.2)
        w = 0.22 * np.sin(2.6 * Y + 1.1 * np.sin(0.55 * X)) + 0.26 * np.sin(2.4 * hull) * np.exp(-((hull - 9.5) / 3.0) ** 2)
        fade = np.clip((R_top - 0.5 - np.hypot(X, Y)) / 1.5, 0.0, 1.0)
        return (Z - H - 0.05 - (0.35 + w) * fade) * 0.8

    f.add(Func(river, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 1.6)), k=0.0)
    _boat(f, V)
    _donkey(f, V, rng)
    _piglet(f, lambda x, y, z: V(-x, y - 1.2, z - 0.5))  # in the bow, beyond the donkey's forelegs
    _puppy(f, V)
    HL = _lamashtu(f, V, rng)

    X, Y, Zg = f.grid()  # fine streaked hair on every surface above the deck
    band = (np.abs(f.d) < 0.3) & (np.broadcast_to(Zg, f.d.shape) > H + 3.0)
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    f.d[band] += (config.fdm_pick(0.05, 0.03) * Noise3(0.5, seed)(Q[0] * 1.5, Q[1] * 1.5, Q[2] * 0.4)).astype(np.float32)
    f.d -= config.fdm_pick(0.035, 0.08)  # carry lock tips, nails and ear rims over the minimum wall
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.hypot(X, Y) - (R_top - 0.2))).astype(np.float32)
    # fill sealed pockets left where locks and limbs overlap
    air, _ = label(np.pad(f.d >= 0, 1, constant_values=True))
    f.d[(air[1:-1, 1:-1, 1:-1] != air[0, 0, 0]) & (f.d >= 0)] = -0.5 * f.h
    HEAD_TOP = float(HL.p((0, 0.2, 1.65))[2] - H)
    m = no_specks(f.to_manifold())
    parts = m.decompose()
    if len(parts) > 1:
        print("lamashtu: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamashtu.py",
#  "items": [
#   {"id": "detail:lamashtu", "name": "Lamashtu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/lamashtu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["urban"],
#     "features": ["donkey", "donkey ears", "hairy body", "lion head", "piglet", "puppy", "reed boat", "talons"],
#     "gear": ["serpents"],
#     "origin": ["mesopotamian"],
#     "pose": ["kneeling on a donkey in a boat, a serpent raised in each hand"],
#     "race": ["lamashtu"],
#     "role": ["demoness"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
