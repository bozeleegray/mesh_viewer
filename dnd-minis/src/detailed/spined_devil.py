"""Spined Devil (spinagon), Small, 25 mm base: a gargoyle-like scout of the Hells perched on a crag, about to loose
the spines of its tail.

It squats on a ledge of broken rock, wings half open, its infernal fork grounded in the right hand and the left claw
reaching out. The tail arches up behind the back and over the head like a scorpion's; the tip is a club of long
spines aimed at whoever is in front. Below the crag lies a shield that has already caught two of them, still burning.

Head: broad and low, with a gaping underslung jaw, fangs, deep eyes under a spiked brow, a flat snout, ragged ears and
a crest of quills instead of horns.
Body: pot-bellied, with a ribbed chest, digitigrade legs and three-clawed feet hooked over the ledge. Quills stand
in rows down the back and tail, on the shoulders, elbows, knees and jaw.
Wings: `imp` panels between a bowed arm and three fingers with claws.
Fork: three curved tines on a collar, a bound haft and a butt spike.

Base (rocky): three tilted, broken slabs of rock, a split lava crust, the shield with boss, rim and planks, and rubble.

No SRD stat block, so the base is engraved with the name only. Size (Small), the fork, the fiery tail spines, flight
and the home plane (Nine Hells) are from the summary at https://www.aidedd.org/monster/spined-devil; the pose and scene
are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import Panel
from detailed.membrane import polyline
from detailed.undead import Tube, ik, spline

META = {"name": "Spined Devil", "diam": 25.0, "size": "S", "height": 21.0, "color": (150, 84, 62)}
TAGS = {"category": "monster", "race": "spined devil", "creature_type": "fiend", "role": "scout",
        "weapons": ["infernal fork", "tail spines", "claws"], "gear": ["shield"], "armor": "none",
        "features": ["wings", "spines", "tail", "fangs", "claws", "pointed ears", "digitigrade", "flames"],
        "pose": "perched on a crag, tail arched over the head"}
HEAD_TOP = None
GROW = 0.12  # the FDM field grows by this much (mm)


def _tip(r):
    """Radius at a point; the FDM build adds GROW to it."""
    return config.fdm_pick(r, 0.52 - GROW)


def _taper(r0, r1, n, p=1.8):
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** p


def _horn(f, pts, r0, r1, k=0.12, p=1.8, n=6):
    q = spline(pts, n)
    f.add(Tube(q, _taper(r0, _tip(r1), len(q), p)), k)
    return q


def _quill(f, base, d, ln, r=0.5, bend=(0, 0, 0)):
    """Spine rooted under the skin at base, ln long along d, its point bent toward `bend`."""
    d, b = _n(d), np.asarray(bend, float)
    r = config.fdm_pick(r * 1.18, r * 1.4)
    f.add(Sphere(base, r * 1.35), 0.25)
    _horn(f, [base - d * 0.4, base + d * ln * 0.5 + b * 0.25 * ln, base + d * ln + b * ln * 0.75], r, 0.3, 0.12, 2.3)


def _limb(f, a, b, prof, k=0.35):
    """Round limb from a to b; prof rows are (t, radius)."""
    t = np.linspace(0, 1, 12)
    T, R = zip(*prof)
    f.add(Tube([a + (b - a) * x for x in t], np.interp(t, T, R)), k)


def _grip(f, p, axis, wrist, r):
    """Hand closed round a haft (radius r) at p: a palm on the wrist's side, three fingers and an opposed thumb."""
    a = _n(axis)
    w = np.asarray(wrist, float) - p
    w = _n(w - a * (w @ a))
    s = np.cross(a, w)
    fr = config.fdm_pick(0.4, 0.52)
    R = r + fr * 0.75
    f.add(Ellipsoid(p + w * (r + 0.55), (0.8, 0.7, 1.25), np.stack([s, w, a], 1)), 0.3)
    for dz, sg, a1 in ((0.92, 1, 235), (0.0, 1, 245), (-0.92, 1, 235), (0.45, -1, 120)):
        q = [p + a * dz + (w * math.cos(t) + s * sg * math.sin(t)) * R for t in np.radians(np.linspace(20, a1, 14))]
        f.add(Tube(q, _taper(fr * 1.12, fr * 0.8, len(q))), 0.06)
        t = math.radians(80)
        f.add(Sphere(p + a * dz + (w * math.cos(t) + s * sg * math.sin(t)) * (R + 0.08), fr * 1.25), 0.08)


def _claw(f, wr, d, palm, ln):
    """Open hand: three spread, hooked fingers along d and a thumb, curling toward `palm`."""
    d = _n(d)
    n = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    s = np.cross(d, n)
    f.add(Ellipsoid(wr + d * 0.85, (1.15, 0.7, 1.2), np.stack([s, n, d], 1)), 0.35)
    for sp, off, l in ((-0.55, -0.75, 0.92), (0.0, 0.0, 1.05), (0.55, 0.75, 0.92)):
        b = wr + d * 1.5 + s * off
        e = _n(d + s * sp)
        k1 = b + e * ln * 0.42 - n * 0.2
        k2 = k1 + _n(e + n * 0.45) * ln * 0.3 * l
        f.add(Cone(b, k1, 0.55, 0.5), 0.15)
        f.add(Sphere(k1 - n * 0.05, 0.56), 0.08)
        _horn(f, [k1, k2, k2 + _n(e * 0.6 + n) * ln * 0.36 * l], 0.52, 0.26, 0.06)
    # the thumb points to the figure's middle
    b = wr + d * 0.6 - s * 0.95
    k1 = b + _n(-s + n * 0.6 + d * 0.2) * ln * 0.34
    f.add(Cone(b, k1, 0.55, 0.5), 0.15)
    f.add(Sphere(k1, 0.53), 0.08)
    _horn(f, [k1, k1 + _n(-s * 0.3 + n + d * 0.5) * ln * 0.25, k1 + _n(n + d) * ln * 0.5], 0.5, 0.26, 0.06)


def _fork(f, a, b):
    """Infernal fork from butt a to collar b, its three tines spread along x."""
    d = _n(b - a)
    s = _n(np.array([1.0, 0.1, 0]) - d * (np.array([1.0, 0.1, 0]) @ d))
    r = config.fdm_pick(0.5, 0.6)
    f.add(Cone(a - d * 0.6, b, r), 0.0)
    for z in (0.0, 0.7, 1.4):
        f.add(Torus(b - d * (1.7 - z), d, r + 0.1, 0.3), 0.05)
    f.add(Ellipsoid(b + d * 0.1, (1.0, 0.72, 0.85), np.stack([s, np.cross(d, s), d], 1)), 0.2)
    _horn(f, [b, b + d * 2.6, b + d * 5.6], 0.62, 0.22, 0.12, 2.6)
    for g in (-1, 1):
        _horn(f, [b, b + s * g * 1.3 + d * 0.2, b + s * g * 2.0 + d * 1.5, b + s * g * 1.75 + d * 3.2, b + s * g * 1.95 + d * 4.7],
              0.62, 0.27, 0.12, 2.6)
        if not config.FDM:  # no room for a printable barb
            m = b + s * g * 1.8 + d * 3.1
            _horn(f, [m, m + s * g * 0.45 - d * 0.3, m + s * g * 0.85 - d * 0.95], 0.45, 0.25, 0.1, n=4)


def _flame(f, c, h, r, seed):
    """Lick of fire at c: a teardrop drawn out into a swaying point, with two smaller tongues wrapped round it."""
    up = np.array([0, 0, 1.0])
    a = np.array([math.cos(seed), math.sin(seed), 0])
    q = spline([c - up * r * 0.5, c + up * h * 0.22, c + up * h * 0.5 + a * r * 0.35, c + up * h * 0.78 - a * r * 0.25, c + up * h + a * r * 0.3], 6)
    f.add(Tube(q, np.interp(np.linspace(0, 1, len(q)), [0, 0.28, 0.55, 0.8, 1], [r * 0.6, r, r * 0.72, r * 0.45, _tip(0.24)])), 0.1)
    for g, l in ((1, 0.62), (-1, 0.5)):
        b = np.array([-a[1], a[0], 0]) * g
        _horn(f, [c + b * r * 0.4, c + b * r * 1.05 + up * h * 0.25, c + b * r * 1.0 + a * 0.2 + up * h * l], r * 0.6, 0.27, 0.15, 1.8)


def _slab(c, r, z0, z1, tilt, seed, stone):
    """Broken slab of rock: an irregular polygon in plan, undercut slightly, with a tilted top."""
    rng = np.random.default_rng(seed)
    m = 9
    an = 2 * math.pi * (np.arange(m) + rng.uniform(-0.28, 0.28, m)) / m
    rr = r * rng.uniform(0.86, 1.04, m)
    sl = rng.uniform(-0.08, 0.2, m)

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        d = np.maximum.reduce([dx * math.cos(a) + dy * math.sin(a) - q + k * (Z - z0) for a, q, k in zip(an, rr, sl)])
        t = Z - z1 - tilt[0] * dx - tilt[1] * dy
        return np.maximum(np.maximum(d * 0.97, t), z0 - Z) + stone(X, Y, Z)
    return Func(fn, (c[0] - r * 1.2, c[1] - r * 1.2, z0 - 0.3), (c[0] + r * 1.2, c[1] + r * 1.2, z1 + 1.0))


def _wing(f, sx, P):
    """Bat wing: arm, thumb claw, three fingers and four scalloped panels."""
    tm = config.fdm_pick(0.7, 0.95)
    q = lambda x, y, z: P(sx * x, y, z)  # noqa: E731
    sh, el, wr = q(1.5, 2.0, 17.4), q(5.6, 5.2, 19.6), q(7.6, 5.0, 25.2)
    fing = [[wr, q(8.7, 4.7, 27.8), q(9.6, 3.9, 30.6)], [wr, q(9.7, 5.4, 25.6), q(11.2, 4.6, 23.6)],
            [wr, q(9.1, 6.6, 22.2), q(9.8, 7.0, 17.6)]]
    low = [sh, q(1.9, 3.4, 14.6), q(1.7, 3.6, 11.6)]
    hint = (0, 1, 0)
    r = config.fdm_pick(0.0, 0.06)
    panels = [Panel(polyline(fing[0]), polyline(fing[1]), tm, 9, 5, 0.26, 0.35, hint),
              Panel(polyline(fing[1]), polyline(fing[2]), tm, 9, 5, 0.24, 0.4, hint),
              Panel(polyline([el, wr] + fing[2][1:]), polyline([el, q(6.3, 7.0, 15.4)]), tm, 12, 6, 0.1, 0.35, hint),
              Panel(polyline([sh, el, q(6.3, 7.0, 15.4)]), polyline(low), tm, 12, 6, 0.2, 0.5, hint)]
    for p in panels:
        for _op, s, k in p.ops():
            f.add(s, k)
    f.add(Tube([sh, (sh + el) / 2, el], [1.25, 1.0, 0.72]), 0.4)
    f.add(Tube(spline([el, (el + wr) / 2 + [sx * 0.5, 0, 0], wr], 6), np.linspace(0.72, 0.62, 13)), 0.15)
    f.add(Sphere(el, 0.85), 0.15)
    f.add(Sphere(wr, 0.85), 0.15)
    for g in fing + [[el, q(6.3, 7.0, 15.4)]]:  # fingers, each running on into a claw
        e = _n(g[-1] - g[-2])
        Q = spline(g + [g[-1] + e * 0.7], 6)
        f.add(Tube(Q, _taper(0.56 + r, 0.4, len(Q), 1.5)), 0.12)
        if len(g) == 3:
            f.add(Sphere(g[1], 0.62 + r), 0.1)
    _horn(f, [wr, wr + [-sx * 0.4, -1.3, 0.8], wr + [-sx * 0.5, -2.3, 0.3]], 0.62, 0.22, 0.12)  # thumb
    _quill(f, el, (sx * 0.5, 0.6, 0.1), 2.0, 0.48, (0, 0, 0.3))


def build(seed=1161):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 34.0), config.vox(config.fdm_pick(0.128, 0.138)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    up = np.array([0, 0, 1.0])
    n3, n1 = Noise3(2.6, seed + 1), Noise3(0.8, seed + 2)
    stone = lambda X, Y, Z: 0.2 * n3(X, Y, Z) + 0.1 * n1(X, Y, Z)  # noqa: E731

    # ---- trunk, hunched forward
    pelvis, chest = P(0, 2.2, 10.9), P(0, 0.4, 15.6)
    Mc = rot_matrix(24, 0, 0)
    C = Local(chest, Mc)
    f.add(Ellipsoid(pelvis, (2.4, 2.1, 2.0)), 0.0)
    f.add(Ellipsoid(P(0, 0.7, 12.4), (2.55, 2.5, 2.6)), 0.8)  # pot belly
    f.add(C.ell((0, 0, 0.2), (2.9, 2.2, 2.7)), 0.8)
    for sx in (-1, 1):
        f.add(C.ell((sx * 1.2, -1.75, 0.8), (1.35, 0.75, 1.0), rot_matrix(0, sx * 15, 0)), 0.2)
        f.add(C.ell((sx * 1.7, 1.5, 1.0), (1.3, 0.9, 1.7), rot_matrix(0, sx * -14, 0)), 0.3)
        for j in range(3):  # ribs
            z = -0.7 - 0.75 * j
            f.add(Tube(spline([C.p((sx * 2.85, 0.4, z + 0.5)), C.p((sx * 2.4, -1.35, z)), C.p((sx * 1.2, -2.1, z + 0.35))], 5), np.full(11, 0.3)), 0.15)
    # ---- legs, feet hooked over the front of the ledge
    for sx, foot, yaw in ((-1, P(-3.5, -2.1, 7.75), -14), (1, P(3.6, -2.0, 7.6), 16)):
        hip, knee, hock = P(sx * 1.8, 1.9, 10.8), P(sx * 4.7, -1.9, 12.2), P(sx * 4.3, 1.6, 9.2)
        _limb(f, hip, knee, ((0, 1.7), (0.4, 1.6), (0.85, 1.0), (1, 1.0)), 0.6)
        _limb(f, knee, hock, ((0, 0.95), (0.35, 1.1), (0.8, 0.65), (1, 0.7)), 0.2)
        _limb(f, hock, foot, ((0, 0.7), (0.5, 0.62), (1, 0.8)), 0.2)
        f.add(Sphere(knee + [0, -0.2, 0.1], 1.02), 0.15)
        _quill(f, knee + [sx * 0.2, -0.3, 0.6], (sx * 0.35, -0.5, 1), 1.9, 0.5, (0, 0.3, 0))
        _quill(f, hock, (sx * 0.1, 1, 0.25), 1.6, 0.48)
        F = Local(foot, rot_matrix(0, 0, yaw))
        f.add(F.ell((0, -0.1, -0.2), (1.25, 1.2, 0.75)), 0.3)
        for t in (-1, 0, 1):
            _horn(f, [F.p((t * 0.6, -0.5, 0)), F.p((t * 1.15, -1.6, 0.5)), F.p((t * 1.35, -2.6, 0.1)), F.p((t * 1.35, -3.1, -1.0))],
                  0.66, 0.3, 0.12, 2.3)
        _horn(f, [F.p((0, 0.6, -0.1)), F.p((0, 1.6, 0.1)), F.p((0, 2.3, -0.7))], 0.55, 0.26, 0.15)
    # ---- fork and arms
    ta, tb = P(-7.4, -6.2, 0.3), P(-8.0, -4.5, 20.6)
    td = _n(tb - ta)
    hr = config.fdm_pick(0.5, 0.6)
    g1 = ta + td * 14.4
    if not config.FDM:
        for z0, z1 in ((9.6, 12.4),):  # binding below the hand
            a = np.linspace(0, 2 * math.pi * 5, 80)
            f.add(Tube([ta + td * (z0 + (z1 - z0) * i / 79) + np.array([math.cos(t), math.sin(t), 0]) * hr for i, t in enumerate(a)],
                       np.full(80, 0.18)), 0.05)
    for sx, wr, pole in ((-1, g1 + _n([0.6, 1.0, 0.0]) * 1.7, (-1.0, 0.9, -0.6)), (1, P(7.0, -4.8, 15.6), (0.9, 0.9, -1.0))):
        sh = C.p((sx * 3.0, -0.2, 1.6))
        el = ik(sh, wr, 4.3, 4.2, pole)
        f.add(Sphere(sh, 1.4), 0.4)
        _limb(f, sh, el, ((0, 1.15), (0.45, 1.05), (0.9, 0.68), (1, 0.75)), 0.3)
        _limb(f, el, wr, ((0, 0.75), (0.3, 0.98), (0.85, 0.58), (1, 0.62)), 0.2)
        o = _n(el - (sh + wr) / 2)
        _quill(f, el, o, 2.0, 0.5, up * 0.3)
        for t in (0.3, 0.6):
            m = el * (1 - t) + wr * t
            _quill(f, m + o * 0.5, o + _n(el - wr) * 0.5, 1.5, 0.45)
        for a, l in ((-0.45, 2.2), (0.15, 2.8), (0.75, 2.3)):  # shoulder spines
            _quill(f, sh + [sx * 0.5, a, 0.8], (sx * 0.8, a * 0.8 + 0.2, 1.0), l, 0.52, (0, 0.25, 0))
    _grip(f, g1, td, g1 + [0.6, 1.0, 0], hr)
    _claw(f, P(7.0, -4.8, 15.6), (0.1, -0.75, 0.75), (-0.5, -0.5, -0.8), 2.9)
    # ---- wings
    for sx in (-1, 1):
        _wing(f, sx, P)
    # ---- tail: arched over the head, ending in a club of spines
    tail = spline([pelvis + [0, 0.8, -0.2], P(0, 5.4, 9.8), P(0.2, 7.8, 11.8), P(0.5, 8.7, 16.0), P(0.4, 8.1, 21.4), P(0.2, 5.8, 25.8), P(0, 2.4, 27.8),
                   P(0, -0.4, 27.4)], 8)
    m = len(tail)
    rad = np.interp(np.linspace(0, 1, m), [0, 0.12, 0.5, 0.82, 1], [1.7, 1.35, 0.95, 0.8, 1.15])
    f.add(Tube(tail, rad), 0.5)
    for i in range(9, m - 5, 5):
        t = _n(tail[i + 1] - tail[i - 1])
        o = _n(np.cross(t, [1.0, 0, 0]))
        o = o if o @ (tail[i] - P(0, 2, 18)) > 0 else -o
        s = np.cross(t, o)
        g = 0.75 + 0.35 * i / m
        for a in (-0.75, 0.0, 0.75) if i % 2 else (-0.4, 0.4):
            e = o * math.cos(a) + s * math.sin(a)
            _quill(f, tail[i] + e * rad[i] * 0.75, e + t * 0.55, 2.3 * g, 0.48)
    tip, td2 = tail[-1], _n(tail[-1] - tail[-4])
    f.add(Ellipsoid(tip, (1.35, 1.6, 1.25)), 0.3)
    u = np.array([1.0, 0, 0])
    v = np.cross(td2, u)
    _quill(f, tip + td2 * 0.9, td2, 4.2, 0.6)
    for ring, cnt, l in ((0.62, 6, 3.9), (1.25, 8, 3.2)):
        for j in range(cnt):
            a = 2 * math.pi * (j + 0.5 * (ring > 1)) / cnt
            e = td2 * math.cos(ring) + (u * math.cos(a) + v * math.sin(a)) * math.sin(ring)
            _quill(f, tip + e * 0.85, e, l, 0.55, td2 * 0.2)
    # ---- back: three rows of quills
    for i, (y, z) in enumerate(((1.7, 2.6), (2.2, 1.2), (2.3, -0.3), (2.1, -1.9), (1.7, -3.4))):
        _quill(f, C.p((0, y, z)), Mc @ np.array([0, 1.0, 0.55]), 3.0 - 0.25 * i, 0.55, -up * 0.12)
    # ---- head
    hc = P(0.2, -3.3, 19.3)
    Mh = rot_matrix(4, 0, 8)
    K = Local(hc, Mh)
    f.add(Cone(C.p((0, -0.2, 2.2)), K.p((0, 0.9, -0.2)), 1.75, 1.6), 0.5)
    f.add(K.ell((0, 0.1, 0.5), (2.35, 2.3, 1.85)), 0.35)
    f.add(K.ell((0, -1.5, -0.15), (1.7, 1.45, 0.95)), 0.35)  # upper jaw
    jaw = rot_matrix(24, 0, 0)
    f.add(K.ell((0, -1.15, -1.95), (1.75, 1.95, 0.72), jaw), 0.25)  # dropped lower jaw
    for sx in (-1, 1):
        f.add(K.cone((sx * 1.75, 0.3, -0.3), (sx * 1.45, -0.7, -1.7), 0.7, 0.6), 0.25)  # jaw hinge
    f.sub(K.ell((0, -2.1, -1.12), (1.3, 1.9, 0.5), rot_matrix(12, 0, 0)), 0.12)  # mouth
    f.add(K.ell((0, -1.6, -1.5), (0.6, 1.3, 0.3), jaw), 0.1)  # tongue
    for sx in (-1, 1):
        f.add(K.ell((sx * 0.42, -2.75, 0.3), (0.42, 0.4, 0.36)), 0.12)  # nostrils
        f.sub(K.sphere((sx * 0.45, -3.12, 0.22), 0.18), 0.05)
        f.sub(K.ell((sx * 1.12, -1.95, 0.95), (0.72, 0.62, 0.48), rot_matrix(0, sx * -18, 0)), 0.1)
        f.add(K.ell((sx * 1.1, -1.72, 0.9), (0.52, 0.45, 0.42)), 0.03)
        f.add(K.cone((sx * 0.35, -2.3, 1.05), (sx * 1.95, -1.55, 1.8), 0.42, 0.45), 0.12)  # scowling brow
        f.add(K.ell((sx * 1.6, -1.35, 0.1), (0.6, 0.8, 0.45)), 0.2)  # cheek
        for x, l in ((0.95, 1.0), (0.4, 0.6)):
            f.add(K.cone((sx * x, -2.55 + 0.35 * x, -0.6), (sx * x, -2.7 + 0.35 * x, -0.65 - l), 0.33, _tip(0.24)), 0.05)
        for x, l in ((1.2, 1.15), (0.6, 0.65)):
            f.add(K.cone((sx * x, -2.75 + 0.4 * x, -2.2), (sx * x * 1.05, -2.95 + 0.4 * x, -2.15 + l), 0.36, _tip(0.24)), 0.05)
        for a, l in ((0.0, 2.7), (0.9, 2.3)):  # brow and temple spines
            _quill(f, K.p((sx * (1.55 + 0.35 * a), -1.1 + 1.1 * a, 1.6 - 0.3 * a)), Mh @ np.array([sx * (0.6 + 0.4 * a), 0.45, 1.0 - 0.3 * a]), l, 0.55, (0, 0.35, 0))
        for y, l in ((-0.6, 1.4), (0.35, 1.7)):  # jaw spines
            _quill(f, K.p((sx * 1.6, y - 0.3, -1.6 + 0.4 * y)), Mh @ np.array([sx, 0.5, -0.5]), l, 0.46)
        # ragged ear: a blade with a hollow
        e0, e1 = np.array([sx * 2.1, 0.1, 0.4]), np.array([sx * 4.7, 1.5, 1.5])
        ax = _n(e1 - e0)
        nn = _n(np.array([sx * 0.3, -1.0, 0.1]) - ax * (np.array([sx * 0.3, -1.0, 0.1]) @ ax))
        E = np.stack([ax, nn, np.cross(ax, nn)], 1)
        f.add(K.ell((e0 + e1) / 2 - ax * 0.2, (1.7, 0.42, 0.95), E), 0.15)
        f.add(K.cone(e0 + ax * 1.2, e1, 0.52, _tip(0.24)), 0.2)
        f.sub(K.ell((e0 + e1) / 2 - ax * 0.35 + nn * 0.52, (1.1, 0.3, 0.5), E), 0.08)
    for y, z, l in ((-0.9, 2.1, 2.4), (0.3, 2.25, 3.0), (1.4, 1.75, 2.8)):  # crest
        _quill(f, K.p((0, y, z)), Mh @ np.array([0, 0.25 + 0.4 * (y + 0.9), 1.0]), l, 0.55, (0, 0.3, 0))
    # ---- hide
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    f.d[band] += (0.05 * Noise3(1.0, seed + 3)(Xb, Yb, Zb) + 0.04 * Noise3(0.42, seed + 4)(Xb, Yb, Zb)).astype(np.float32)
    _fork(f, ta, tb)
    # ---- crag: three broken slabs
    lo = H - 0.6
    f.add(_slab((0.3, 1.8), 7.9, lo, H + 2.6, (0.05, 0.03), seed + 5, stone), 0.05)
    f.add(_slab((-0.3, 0.7), 6.8, H + 2.1, H + 4.9, (-0.05, 0.02), seed + 6, stone), 0.05)
    f.add(_slab((0.0, -0.2), 6.3, H + 4.4, H + 7.1, (-0.01, 0.0), seed + 7, stone), 0.05)
    # ---- rubble and lava crust
    for x, y, r in ((-9.9, 1.2, 1.0), (9.8, 1.6, 0.9), (-9.6, -3.2, 0.75), (9.9, -2.6, 0.8), (-6.8, 7.8, 1.0), (6.6, 8.4, 0.9)):
        f.add(Displace(Ellipsoid(P(x, y, 0.15), (r * 1.2, r, r * 0.8), rot_matrix(8, 11, 53 * x)), stone, 0.3), 0.2)
    lava = spline([P(-0.4, -6.2, 0.3), P(-0.9, -7.4, 0.3), P(-2.4, -8.3, 0.3), P(-4.4, -8.3, 0.2)], 7)
    for i, p in enumerate(lava):
        w = 1.5 + 0.2 * math.sin(i * 1.9)
        f.add(Displace(Ellipsoid(p - up * 0.2, (w, w, 1.0)), stone, 0.3), 0.3)
    zig = [p + np.array([0.12 * (-1) ** i, 0, 0.95]) for i, p in enumerate(lava)]
    f.sub(Tube(zig, [0.55 + 0.1 * math.sin(i * 1.3) for i in range(len(zig))]), 0.05)
    for i in range(3, len(lava) - 1, 5):
        f.add(Sphere(zig[i] - up * 0.3, 0.45), 0.08)
    # ---- shield leaning on the crag, with two burning spines in it
    S = Local(P(4.0, -7.0, 2.2), rot_matrix(38, 0, 24))
    amp = config.fdm_pick(0.16, 0.0)

    def disc(X, Y, Z):
        d = X - S.c[0], Y - S.c[1], Z - S.c[2]
        x, y, z = (S.R[0, i] * d[0] + S.R[1, i] * d[1] + S.R[2, i] * d[2] for i in range(3))
        q = np.sqrt(x * x + y * y)
        pl = amp * np.clip(1 - np.abs(x / 1.15 - np.round(x / 1.15)) / 0.12, 0, 1) * (q < 2.75)
        return np.maximum(q - 3.05, np.abs(z + 0.03 * q * q) - 0.5 + pl * (z > 0))
    f.add(Func(disc, S.c - 3.4, S.c + 3.4), 0.03)
    f.add(Tube([S.p((3.0 * math.cos(a), 3.0 * math.sin(a), -0.2)) for a in np.linspace(0, 2 * math.pi, 49)], np.full(49, config.fdm_pick(0.52, 0.6))), 0.05)
    f.add(S.ell((0, 0, 0.35), (1.0, 1.0, 0.75)), 0.05)
    for x, y, dx, dy, l, fl in ((-1.6, 1.0, -0.25, 0.2, 3.0, 3.9), (1.7, -0.2, 0.3, 0.1, 2.5, 3.2)):
        b, d = S.p((x, y, 0.2)), _n(S.R @ np.array([dx, dy, 1.0]) + up * 0.4)
        f.add(Cone(b - d * 0.2, b + d * l, config.fdm_pick(0.42, 0.52), config.fdm_pick(0.36, 0.5)), 0.08)
        _flame(f, b + d * (l * 0.85), fl, 0.8, x)
    if config.FDM:
        f.d -= GROW
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    HEAD_TOP = float(K.p((0, 0, 2.35))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the quills, wings or tail, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spined_devil.py",
#  "items": [
#   {"id": "detail:spined_devil", "name": "Spined Devil", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/spined_devil.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "digitigrade", "fangs", "flames", "pointed ears", "spines", "tail", "wings"],
#     "gear": ["shield"],
#     "pose": ["perched on a crag, tail arched over the head"],
#     "race": ["spined devil"],
#     "role": ["scout"],
#     "weapons": ["claws", "infernal fork", "tail spines"]}}
#  ]}
# ///
