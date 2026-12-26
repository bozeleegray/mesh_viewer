"""Bake-kani, Medium, 25 mm base: the monster crab of Japanese (Yamanashi) folklore. It haunts a ruined mountain temple in
the guise of a monk and puts a riddle to every priest who stays the night, killing those who cannot answer, until one
names it ("two big feet, eight small, walking sideways, eyes turned to the heavens") and strikes it with his tokko.

Second detail pass, sculpted from scratch:
- Pose: the moment it is found out. It has reared upright on eight splayed legs like a man standing, belly to the
  viewer, the great crusher claw thrown up wide open; the other claw has just snapped the priest's ringed staff.
- Shell: a broad carapace with domed regions, grooves, tubercles and a saw-toothed margin; below, a jointed belly flap,
  plated breast and mouthparts frothing with bubbles. The eyes stand on stalks and look to the heavens.
- Story: the bronze tokko stands in the shell where it struck, with cracks running out from it.
- Disguise: a monk's patchwork kesa still slung over the left shoulder and round the body, its torn end hanging behind.
- Base: the rotten boards of the temple veranda, smashed through to the ground at the front, with an earlier guest's
  skull and prayer beads, the butt of the snapped staff, a fallen candle stand and a broken shoji screen.
In FDM the spines, teeth, beads and staff are thicker and fewer, and the small tubercles, bubbles and grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Bake-kani", "diam": 25.0, "size": "M", "height": 25.7, "color": (150, 60, 40)}
TAGS = {"category": "monster", "race": "bake_kani", "creature_type": "monstrosity", "role": "riddling monster",
        "weapons": [], "gear": ["kesa", "tokko", "ringed staff", "prayer beads", "candle stand", "shoji frame"], "armor": "none",
        "features": ["giant crab", "carapace", "raised pincers", "serrated chelae", "eye stalks", "frothing mouth",
                     "patchwork monk's kesa", "cracked shell", "broken veranda", "fallen shoji", "skull"],
        "pose": "reared upright, crusher claw raised, snapping a priest's staff"}
HEAD_TOP = None
A = np.array
BODY = Local((0.0, 1.6, 11.2), rot_matrix(-60, 0, 8), 1.17)
SA, SB, ST, SV = 5.5, 4.3, 2.5, 1.75  # half width, half length, height above and below the rim
DECK = 1.5
VOX = 0.082
SLANT = math.radians(38)  # of the kesa across the body


def _to_local(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return tuple((L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3))


# ------------------------------------------------------------------ shell
def _shell_d(x, y, z, relief=1.0):
    """Distance to the body in its own frame: -y the front edge, +z the back of the shell, -z the belly."""
    xs = x / (1.0 - 0.055 * np.clip(y, -4.5, 4.5))
    c = np.where(z > 0, ST, SV)
    k0 = np.sqrt((xs / SA) ** 2 + (y / SB) ** 2 + (z / c) ** 2)
    k1 = np.sqrt((xs / SA ** 2) ** 2 + (y / SB ** 2) ** 2 + (z / c ** 2) ** 2) + 1e-6
    d = k0 * (k0 - 1.0) / k1
    if relief:
        g = lambda cx, cy, rx, ry: np.exp(-((np.abs(x) - cx) / rx) ** 2 - ((y - cy) / ry) ** 2)  # noqa: E731
        top = np.clip(z / 0.9, 0, 1)
        h = 0.42 * g(0, -1.5, 1.5, 1.2) + 0.45 * g(2.9, 0.5, 1.4, 1.8) + 0.35 * g(0, 1.9, 1.1, 1.0) + 0.25 * g(2.6, -2.4, 1.0, 0.7)
        q = np.sqrt((x / 2.0) ** 2 + ((y + 1.3) / 1.75) ** 2)
        h = h - 0.26 * np.exp(-((q - 1.0) / 0.1) ** 2) * (y > -2.4)
        h = h - 0.2 * np.exp(-((np.abs(x) - 1.35 - 0.12 * (y - 1.9) ** 2) / 0.17) ** 2) * np.clip((y - 0.3) / 0.4, 0, 1)
        # belly: breast plates parted by slanting grooves, and the narrow jointed flap folded up over them
        bot = np.clip(-z / 0.6, 0, 1)
        w = np.clip(0.42 * (y + 1.5), 0, 1.75)
        flap = np.clip((w - np.abs(x)) / 0.16 + 0.5, 0, 1) * (y > -1.5)
        seg = np.exp(-((((y + 0.9) / 0.86) % 1 - 0.5) / 0.13) ** 2)
        rays = np.exp(-((((y - 0.42 * np.abs(x)) / 1.2 + 0.2) % 1 - 0.5) / 0.1) ** 2)
        b = flap * (0.42 - 0.2 * seg) + (1 - flap) * (-0.24 * rays) * (np.abs(x) < 4.2) * (y > -2.0)
        mid = np.exp(-(x / 0.13) ** 2) * (y <= -1.3) * 0.2
        d = d - relief * (top * h + bot * (b - mid))
    return d * 0.8


def _shell():
    nz, fine = Noise3(1.1, 31), Noise3(0.45, 32)

    def fn(X, Y, Z):
        x, y, z = _to_local(BODY, X, Y, Z)
        return _shell_d(x, y, z) * BODY.s + 0.05 * nz(X, Y, Z) + 0.025 * fine(X, Y, Z)
    r = 7.2 * BODY.s
    return Func(fn, BODY.c - r, BODY.c + r)


def _on_shell(f, x, y, side=1):
    """Point of the surface at (x, y) of the body frame, on the back (side 1) or the belly (-1), and its normal."""
    o = BODY.p((x * 0.8, y * 0.8, 0))
    d = _n(BODY.p((x, y, side * (ST if side > 0 else SV) * math.sqrt(max(1 - (x / SA) ** 2 - (y / SB) ** 2, 0.02)))) - o)
    p = f.surface_point(o, d, 8.0)
    n = BODY.R @ _n(A([x / SA ** 2, y / SB ** 2, side * math.sqrt(max(1 - (x / SA) ** 2 - (y / SB) ** 2, 0.02)) / (ST if side > 0 else SV)]))
    return p, n


def _body(f, rng):
    pick = config.fdm_pick
    f.add(_shell())
    # saw-toothed margin, the points swept forward
    for s in (-1, 1):
        for i, y in enumerate(np.linspace(-3.1, 1.6, pick(8, 6))):
            w = (1 - 0.055 * y) * SA * math.sqrt(1 - (y / SB) ** 2)
            o = _n(A([s * w / SA ** 2 * 3, y / SB ** 2 - 0.075, 0.05]))
            p = A([s * w, y, 0.05])
            ln = (1.0, 0.95, 1.0, 1.05, 1.2, 1.0, 0.8, 0.6)[i]
            f.add(_limb([BODY.p(p - o * 0.5), BODY.p(p + o * ln * 0.5), BODY.p(p + o * ln + A([0, -0.28, 0.12]))], [0.62, 0.46, pick(0.32, 0.55)], 4), k=0.12)
    for x, ln in ((-0.55, 0.75), (0.55, 0.75), (0, 1.05)):  # brow between the eyes
        f.add(_limb([BODY.p((x, -3.7, 0.35)), BODY.p((x * 1.1, -4.2 - ln * 0.4, 0.4)), BODY.p((x * 1.25, -4.2 - ln, 0.55))], [0.55, 0.42, pick(0.32, 0.55)], 4), k=0.12)


def _face(f, rng):
    pick = config.fdm_pick
    # mouth frame, outer mouthparts closed like shutters, palps folded over them
    f.sub(BODY.ell((0, -3.0, -1.55), (1.95, 1.05, 0.7)), k=0.15)
    for s in (-1, 1):
        f.add(BODY.box((s * 0.72, -2.75, -1.42), (0.6, 1.0, 0.42), 0.25, rot_matrix(-22, 0, s * 7)), k=0.05)
        f.add(BODY.box((s * 0.68, -3.72, -0.98), (0.52, 0.42, 0.4), 0.25, rot_matrix(-40, 0, s * 12)), k=0.05)
        f.add(_limb([BODY.p(q) for q in ((s * 1.45, -3.45, -1.0), (s * 1.35, -3.9, -1.35), (s * 0.85, -3.75, -1.75), (s * 0.5, -3.1, -2.0))], [0.46, 0.4, 0.34, pick(0.32, 0.55)], 5), k=0.05)
        if not config.FDM:
            f.sub(_limb([BODY.p((s * 0.95, -3.4, -1.75)), BODY.p((s * 0.8, -1.95, -2.05))], [0.1, 0.1]), k=0.06)
        # eyes on stalks, rolled up to the heavens
        up = _n(A([s * 0.28, -0.12, 1.0]))
        b = BODY.p((s * 1.75, -3.55, 0.3))
        f.sub(BODY.ell((s * 1.75, -4.05, 0.3), (0.8, 0.5, 0.55)), k=0.15)
        e = b + up * 3.0
        f.add(_limb([b, b + up * 0.9 + A([s * 0.18, 0, 0]), e], [0.72, 0.5, 0.56], 5), k=0.12)
        f.add(Torus(b + up * 1.15 + A([s * 0.1, 0, 0]), up, 0.48, pick(0.2, 0.3)), k=0.05)
        f.add(Ellipsoid(e + up * 0.35, (0.92, 0.92, 1.05)), k=0.05)
        look = _n(A([s * 0.15, -0.62, 0.78]))
        c = e + up * 0.35
        f.sub(Sphere(c + look * 1.27, 0.56), k=0.05)
        # feelers
        f.add(_limb([BODY.p((s * 0.75, -3.95, -0.1)), BODY.p((s * 0.95, -4.7, -0.75)), BODY.p((s * 1.5, -5.7, -1.1)), BODY.p((s * 1.75, -6.8, -0.8)), BODY.p((s * 2.5, -7.6, -0.5))], [0.42, pick(0.36, 0.55), pick(0.33, 0.55), pick(0.32, 0.55), pick(0.32, 0.55)], 6), k=0.06)
    # froth
    n = pick(46, 7)
    for i in range(n):
        q = i / n
        r = rng.uniform(0.24, 0.5) if not config.FDM else rng.uniform(0.6, 0.75)
        a = rng.uniform(-1, 1)
        x, y = -0.55 * q + a * (1.9 - 1.3 * q ** 0.7), -2.0 + 2.6 * q ** 1.6 + 0.5 * abs(a) * (1 - q) * -1
        p, nn = _on_shell(f, x, y, -1)
        if p is not None:
            f.add(Sphere(p + nn * r * 0.25, r), k=0.03)


def _cracks(f, rng):
    """The tokko, driven into the shell beside the brow, and the cracks running out from it."""
    pick = config.fdm_pick
    x0, y0 = -1.9, -1.9
    p, n = _on_shell(f, x0, y0)
    seen = [p]
    for a, ln in ((20, 4.0), (72, 5.6), (118, 5.2), (165, 3.4), (240, 1.9), (310, 2.2)):
        t = math.radians(a)
        q, P = A([x0, y0]), []
        for i in range(8):
            r, nn = _on_shell(f, *q)
            if r is None or (q[0] / SA) ** 2 + (q[1] / SB) ** 2 > 0.92:
                break
            P.append(r + nn * 0.02)
            t2 = t + (-1) ** i * rng.uniform(0.3, 0.7)
            q = q + A([math.cos(t2), math.sin(t2)]) * ln / 7
        if len(P) > 1:
            w = np.linspace(0.38, 0.16, len(P))
            seen += P
            for i in range(len(P) - 1):
                f.sub(Cone(P[i], P[i + 1], w[i], w[i + 1]), k=0.03)
    f.sub(Sphere(p + n * 0.25, 0.95), k=0.1)
    for i in range(pick(5, 4)):  # shards of shell stove up round the hole
        a = 2 * math.pi * i / pick(5, 4) + 0.75
        q, nn = _on_shell(f, x0 + 0.95 * math.cos(a), y0 + 0.95 * math.sin(a))
        if q is not None:
            o = _n(q - p)
            f.add(Box(q + nn * 0.2, (0.62, 0.5, pick(0.32, 0.55)), 0.05, np.stack([_n(o + nn * 0.9), np.cross(_n(nn - o * 0.9), _n(o + nn * 0.9)), _n(nn - o * 0.9)], 1) @ rot_matrix(0, 0, 40 * i)), k=0.04)
    d = _n(n * 0.75 + A([-0.12, 0.0, 0.75]))
    T = Local(p + d * 0.2, np.stack([_n(np.cross((0, 1.0, 0), d)), np.cross(d, _n(np.cross((0, 1.0, 0), d))), d], 1), 1.1)
    f.add(T.cone((0, 0, -0.9), (0, 0, 0.9), pick(0.4, 0.55), 0.62), k=0.04)
    f.add(T.ell((0, 0, 0.95), (0.8, 0.8, 0.34)), k=0.04)
    f.add(T.cone((0, 0, 0.9), (0, 0, 2.9), 0.48, 0.48), k=0.04)
    f.add(T.ell((0, 0, 1.9), (0.72, 0.72, 0.5)), k=0.06)
    for z in (1.35, 2.45):
        f.add(Torus(T.p((0, 0, z)), d, 0.52, pick(0.17, 0.25)), k=0.03)
    f.add(T.ell((0, 0, 2.85), (0.8, 0.8, 0.34)), k=0.04)
    f.add(_limb([T.p((0, 0, 2.8)), T.p((0, 0, 3.6)), T.p((0, 0, 4.7))], [0.52, 0.6, pick(0.32, 0.55)], 5), k=0.04)
    return A(seen)


def _tubercles(f, rng, cracks):
    pick = config.fdm_pick
    # tubercles over the back of the shell
    for _ in range(pick(130, 0)):
        x, y = rng.uniform(-4.6, 4.6), rng.uniform(-3.7, 3.6)
        if (x / SA) ** 2 + (y / SB) ** 2 > 0.8 or abs(math.hypot(x / 2.0, (y + 1.3) / 1.75) - 1) < 0.16:
            continue
        p, n = _on_shell(f, x, y)
        if p is not None and np.linalg.norm(cracks - p, axis=1).min() > 0.75:
            r = rng.uniform(0.18, 0.38)
            f.add(Sphere(p - n * r * 0.35, r), k=0.07)


# ------------------------------------------------------------------ limbs
def _blade(a, b, prof, flat, up, keel=0.0):
    """Limb joint from a to b: half depth prof along it, half thickness flat times that, `up` across the depth."""
    a, b = A(a, float), A(b, float)
    d = _n(b - a)
    L = float(np.linalg.norm(b - a))
    v = _n(A(up, float) - d * float(np.dot(up, d)))
    s = np.cross(d, v)
    tt = np.linspace(0, 1, len(prof))

    def fn(X, Y, Z):
        q = (X - a[0], Y - a[1], Z - a[2])
        t = d[0] * q[0] + d[1] * q[1] + d[2] * q[2]
        y = v[0] * q[0] + v[1] * q[1] + v[2] * q[2]
        x = s[0] * q[0] + s[1] * q[1] + s[2] * q[2]
        u = np.clip(t, 0, L)
        r = np.interp(u / L, tt, prof)
        k = np.sqrt(y * y + (x / flat) ** 2 + (t - u) ** 2) - r
        return (k + keel * np.exp(-((y - 0.25 * r) / 0.13) ** 2)) * (0.5 + 0.5 * flat)
    m = max(prof) + 0.1
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def _leg(f, root, knee, foot, r0, rng):
    """Walking leg: long keeled merus up to a high knee, carpus, propodus, and a hooked dactyl standing on its point."""
    pick = config.fdm_pick
    root, knee, foot = A(root, float), A(knee, float), A(foot, float)
    o = _n((foot - knee) * A([1, 1, 0]))
    carp = knee + o * 1.35 + A([0, 0, -0.75])
    ank = carp + (foot - carp) * 0.52 + o * 0.35
    fl = pick(0.62, 0.8)
    up = A([0, 0, 1.0])
    kl = pick(0.09, 0.0)
    f.add(_blade(root, knee, [r0 * 0.8, r0 * 1.12, r0 * 1.12, r0 * 1.0, r0 * 0.78], fl, up, kl), k=0.12)
    f.add(Sphere(knee, r0 * 0.72), k=0.08)
    f.add(_blade(knee, carp, [r0 * 0.66, r0 * 0.9, r0 * 0.85], pick(0.75, 0.88), up + o * 0.5), k=0.06)
    f.add(_blade(carp, ank, [r0 * 0.62, r0 * 0.86, r0 * 0.8, r0 * 0.62], fl, o, kl), k=0.06)
    f.add(Sphere(ank, r0 * 0.62), k=0.05)
    m = ank * 0.45 + foot * 0.55 + o * 0.4
    f.add(_limb([ank, m, foot + A([0, 0, 0.15]), foot + A([0, 0, -0.3])], [r0 * 0.6, max(r0 * 0.5, pick(0.45, 0.55)), pick(0.36, 0.55), pick(0.34, 0.55)], 6), k=0.05)
    d = _n(knee - root)
    v = _n(up - d * d[2])
    for t in (0.42, 0.66, 0.88):  # thorns along the upper edge
        p = root + (knee - root) * t + v * r0 * 0.85
        f.add(Cone(p - v * 0.2, p + v * 0.42 + d * 0.5, 0.38, pick(0.32, 0.55)), k=0.06)
    p = knee + o * 0.6 + A([0, 0, 0.35])
    f.add(Cone(p, p + o * 0.35 + A([0, 0, 0.75]), 0.4, pick(0.32, 0.55)), k=0.06)


def _claw(f, wr, d, u, S, opened, rng):
    """Chela from the wrist along d, its movable finger on the side of u; frame: x across the hand, y = u, z = d."""
    pick = config.fdm_pick
    d = _n(d)
    u = _n(A(u, float) - d * float(np.dot(u, d)))
    C = Local(wr, np.stack([np.cross(u, d), u, d], 1), S)
    f.add(C.ell((0, 0, 0.25), (1.0, 1.15, 0.85)), k=0.1)
    f.add(Torus(C.p((0, 0, 0.55)), d, 1.0 * S, pick(0.22, 0.3)), k=0.08)
    f.add(C.ell((0, -0.1, 2.45), (1.42, 2.1, 2.15)), k=0.2)
    f.add(C.ell((0, 0.75, 2.7), (1.3, 1.45, 1.6)), k=0.4)
    lo = [A(q, float) for q in ((0, -0.95, 3.2), (0, -1.6, 4.8), (0, -1.75, 6.1), (0, -1.35, 7.2), (0, -0.7, 7.9))]
    a = math.radians(opened)
    turn = lambda q: A([q[0], 1.0 + q[1] * math.cos(a) + q[2] * math.sin(a), 3.9 - q[1] * math.sin(a) + q[2] * math.cos(a)])  # noqa: E731
    hi = [turn(q) for q in ((0, 0.0, 0.0), (0, 0.65, 1.2), (0, 0.8, 2.4), (0, 0.4, 3.5), (0, -0.35, 4.3))]
    for P, r, s in ((lo, (1.35, 1.12, 0.88, 0.6, pick(0.32, 0.55)), 1), (hi, (1.05, 1.0, 0.8, 0.55, pick(0.32, 0.55)), -1)):
        f.add(_limb([C.p(q) for q in P], [x * S for x in r], 8), k=0.25 if s > 0 else 0.08)
        Q = _curve(P, 10)
        rr = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, 5), r)
        m = pick(8, 5)
        for i in range(m):  # crushing teeth, large and blunt behind, sharper toward the tip
            t = 0.24 + 0.62 * i / (m - 1)
            j = int(t * (len(Q) - 1))
            tg = _n(Q[min(j + 1, len(Q) - 1)] - Q[j - 1])
            e = _n(np.cross((1.0, 0, 0), tg)) * -s
            e = e if e[1] * s > 0 else -e
            b = Q[j] + e * rr[j] * 0.8
            h = (0.62, 0.42)[i % 2] * (1.1 - 0.5 * t)
            f.add(C.cone(b, b + e * h + tg * 0.08, 0.42 * (1.15 - 0.5 * t) if not config.FDM else 0.52, pick(0.32, 0.55)), k=0.04)
        if not config.FDM:  # lengthwise grooves on both faces of the finger
            for q in (-1, 1):
                for e in (-0.32, 0.3):
                    G = [C.p(Q[j] + A([q * rr[j] * 0.95, e * rr[j], 0])) for j in range(9, len(Q) - 6, 4)]
                    f.sub(_limb(G, [0.07] + [0.13] * (len(G) - 2) + [0.06], 3), k=0.08)
    for q in (-1, 1):  # hinge
        f.add(C.sphere((q * 0.72, 1.0, 3.9), 0.62), k=0.05)
    for i in range(pick(5, 3)):  # crest of spines on the upper edge
        t = math.radians(-52 + 82 * i / (pick(5, 3) - 1))
        p = A([0, 0.25 + 1.95 * math.cos(t), 2.35 + 1.95 * math.sin(t)])
        o = A([0, math.cos(t), math.sin(t)])
        f.add(C.cone(p - o * 0.3, p + o * 0.72 + A([0, 0, 0.15]), 0.46, pick(0.32, 0.55)), k=0.08)
    for i in range(pick(70, 0)):  # tubercles over the palm, thick on its outer edge
        z, t = -0.7 + 1.45 * (i + 0.5) / 70, i * 2.39996 + rng.uniform(-0.3, 0.3)
        q = math.sqrt(1 - z * z)
        o = A([1.42 * q * math.cos(t), 2.1 * q * math.sin(t), 2.15 * z])
        p = f.surface_point(C.p(A([0, -0.1, 2.45]) + o * 0.4), C.R @ _n(o), 4.0)
        r = rng.uniform(0.17, 0.33)
        if p is not None:
            f.add(Sphere(p - C.R @ _n(o) * r * 0.35, r), k=0.06)
    return C


def _arm(f, sh, el, wr, S, rng):
    pick = config.fdm_pick
    sh, el, wr = (A(q, float) for q in (sh, el, wr))
    f.add(_blade(sh, el, [0.95 * S, 1.25 * S, 1.42 * S, 1.2 * S], 0.72, (0, 0, 1.0), pick(0.1, 0.0)), k=0.2)
    c = el * 0.45 + wr * 0.55
    f.add(Ellipsoid(c, A([1.35, 1.35, 1.35]) * S), k=0.1)
    f.add(_limb([el, c, wr], [0.95 * S, 1.2 * S, 0.9 * S], 4), k=0.08)
    d = _n(el - sh)
    for i in range(pick(44, 0)):  # tubercles
        a, t = i * 2.39996, 0.25 + 0.75 * i / 44
        o = _n(A([0, math.cos(a), math.sin(a)]) + d * 0.2)
        q = sh + (el - sh) * t if i % 2 else c
        v = o if i % 2 else _n(A([math.cos(a) * 1.2, math.sin(a), 1.2 - 2 * t]))
        p = f.surface_point(q, v, 2.2 * S)
        if p is not None:
            f.add(Sphere(p - v * 0.08, rng.uniform(0.18, 0.3)), k=0.06)
    for t in (0.45, 0.75):
        p = sh + (el - sh) * t + A([0, 0, 1.05 * S])
        f.add(Cone(p - A([0, 0, 0.3]), p + d * 0.4 + A([0, 0, 0.75]), 0.45, pick(0.32, 0.55)), k=0.08)
    o = _n(c - sh * 0.5 - wr * 0.5)
    for q in (A([0, 0, 0]), A([0, 0.75, 0.3]), A([0, -0.75, 0.25])):
        v = _n(o + q)
        f.add(Cone(c + v * 1.1 * S, c + v * (1.3 * S + 0.75), 0.48, pick(0.32, 0.55)), k=0.08)


# ------------------------------------------------------------------ the monk's things
class Sheet(Prim):
    """Cloth: the surface fn(u, v) -> (x, y, z), u and v in 0..1, given the half thickness `half`."""

    def __init__(self, fn, half, size=8.0):
        n = int(size / 0.07)
        u, v = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, n), indexing="ij")
        P = np.stack(np.broadcast_arrays(*fn(u, v)), -1).reshape(-1, 3)
        ok = np.isfinite(P).all(1)
        uv = np.stack([u.ravel(), v.ravel()], 1)[ok]
        self.P, self.uv, self.half = P[ok], uv, half
        self.tree = cKDTree(self.P)

    def relief(self, u, v):
        return 0.0

    def bbox(self):
        return self.P.min(0) - self.half - 0.1, self.P.max(0) + self.half + 0.1

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        lim = self.half + 1.2
        d, i = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=lim, workers=-1)
        far = i >= len(self.P)
        i = np.where(far, 0, i)
        r = np.where(far, 0.0, self.relief(self.uv[i, 0], self.uv[i, 1]))
        return (np.minimum(d, lim) - self.half + r).reshape(X.shape)


def _patches(s, t, w, h):
    """Relief of patchwork: strips of width w across s, each cut into panels of length h, seams sunk, some panels proud."""
    col = np.floor(s / w)
    tt = t + h * 0.45 * (col % 2)
    tt = tt + 0.24 * h * np.sin(math.pi * tt / h)  # long and short by turns
    row = np.floor(tt / h)
    e = np.minimum(w / 2 - np.abs(s - (col + 0.5) * w), h / 2 - np.abs(tt - (row + 0.5) * h))
    return 0.13 * np.exp(-(e / config.fdm_pick(0.1, 0.14)) ** 2) - 0.05 * ((2 * col + row) % 3 == 0)


def _kesa(f):
    """Patchwork stole over the left shoulder and slantwise round the body, its torn end hanging behind."""
    pick = config.fdm_pick
    ca, sa = math.cos(SLANT), math.sin(SLANT)
    nz = Noise3(1.3, 77)
    th = pick(0.66, 0.9)

    def fn(X, Y, Z):
        x, y, z = _to_local(BODY, X, Y, Z)
        d = _shell_d(x, y, z, 0.35) * BODY.s
        a = x * ca + y * sa + 0.2 * nz(X, Y, Z)      # across the stole
        t = -x * sa + y * ca + 0.35 * z              # along it
        back = np.clip(z / 1.0 + 0.5, 0, 1)
        lo, hi = 0.35 - 0.35 * back, 2.9 + 1.2 * back
        m = 0.5 * (lo + hi)
        edge = np.abs(a - m) - 0.5 * (hi - lo)
        folds = pick(0.2, 0.14) * (1 - 2 * np.sqrt(np.sin(2.6 * a + 0.5 * np.sin(0.9 * t)) ** 2 + 0.06)) * (1 - back) + 0.16 * back * np.sin(1.5 * t + 1.3 * np.sin(0.9 * a))
        hem = -0.1 * np.exp(-((edge + 0.28) / 0.16) ** 2)
        g = d - th + folds + hem + _patches(a + 9, t + 20, 1.32, 2.9) * np.clip(-(edge + 0.45) / 0.15, 0, 1) * back
        return smax(g, edge * 0.8, 0.15)
    r = 7.6 * BODY.s
    f.add(Func(fn, BODY.c - r, BODY.c + r), k=0.08)

    # the free end, falling from the lower rim of the shell behind the legs and blown aside
    def hang(u, v):
        x = 0.1 + 4.1 * u
        y = SB * np.sqrt(np.clip(1 - (x / SA) ** 2, 0, 1)) * 0.86
        z0 = 0.95
        P = [BODY.c[k] + BODY.s * (BODY.R[k, 0] * x + BODY.R[k, 1] * y + BODY.R[k, 2] * z0) for k in range(3)]
        ln = 5.6 + 0.7 * np.sin(7 * u + 1) + pick(0.4, 0.2) * np.sin(19 * u)
        fold = np.sin(9.0 * u + 0.8 * v + 0.6)
        out = 0.4 + 1.9 * v ** 1.3 + 0.36 * fold * v ** 0.6
        return P[0] + 0.9 * v ** 1.5 + 0.8 * (u - 0.4) * v, P[1] + out, P[2] - ln * v + 0.25 * np.sin(5 * v + 4 * u) * v
    S = Sheet(hang, pick(0.43, 0.66), 7.5)
    S.relief = lambda u, v: _patches(4.7 * u, 5.8 * v, 1.57, 2.9)
    f.add(S, k=0.25)
    # cord and ring on the breast
    p, n = _on_shell(f, 2.0, -0.55, -1)
    if p is not None:
        f.add(Torus(p + n * 0.15, n, 0.78, pick(0.32, 0.55)), k=0.04)
        for q in ((-0.35, 1.0), (0.5, 0.95)):
            e, ne = _on_shell(f, 2.0 + q[0], -0.55 + q[1] * 1.5, -1)
            if e is not None:
                f.add(_limb([p + n * 0.3 + (e - p) * 0.3, p * 0.4 + e * 0.6 + n * 0.35, e + ne * 0.12], [pick(0.32, 0.55)] * 3, 4), k=0.05)


def _staff_top(f, c, d):
    """Upper half of the priest's shakujo in the claw: splintered below, with its loop and rings above."""
    pick = config.fdm_pick
    d = _n(d)
    r = config.r_haft(0.47)
    b = c + d * 3.4
    f.add(Cone(c - d * 2.1, b, r), k=0.03)
    x = _n(np.cross((0.3, -1.0, 0.0), d))
    y = np.cross(d, x)
    for i, (q, w, ln) in enumerate(((0, 0, 1.5), (0.27, 0.1, 0.9), (-0.25, 0.15, 1.15), (0.02, -0.28, 0.6))[: pick(4, 3)]):  # splinters
        s = c - d * 2.0 + x * q + y * w
        f.add(Cone(s, s - d * ln + (x * q + y * w) * 0.5, 0.34, pick(0.32, 0.55)), k=0.03)
    for q in (0.0, 0.7):
        f.add(Cone(b - d * (0.5 + q), b - d * (0.2 + q), r + 0.19), k=0.05)
    P = [b + x * u + d * v for u, v in ((0, 0), (0.95, 0.4), (1.35, 1.35), (0.95, 2.35), (0, 3.1), (-0.95, 2.35), (-1.35, 1.35), (-0.95, 0.4), (0, 0))]
    f.add(_limb(P, [pick(0.37, 0.6)] * 9, 6), k=0.05)
    f.add(_limb([b, b + d * 0.8, b + d * 1.7], [0.5, 0.42, pick(0.32, 0.55)], 4), k=0.05)
    f.add(_limb([b + d * 2.9, b + d * 3.5, b + d * 4.1], [0.42, 0.52, pick(0.32, 0.55)], 4), k=0.05)
    for s in (-1, 1):
        for i in range(pick(2, 1)):
            cc = b + x * s * (1.75 - 0.05 * i) + d * (0.55 + 0.95 * i)
            f.add(Torus(cc - d * 0.2, _n(d * 0.35 + y * (0.9 - 0.4 * i) + x * s * 0.3), pick(0.66, 0.85), pick(0.33, 0.56)), k=0.02)


# ------------------------------------------------------------------ temple veranda
def _deck(R, seed):
    """Height of the ground and of the boards over it at (x, y); boards run along x after a turn."""
    rng = np.random.default_rng(seed)
    n1, n2, n3 = Noise2(1.6, seed), Noise2(0.5, seed + 1), Noise2(0.33, seed + 2)
    t = math.radians(14)
    W = 2.35
    lift = rng.uniform(-0.12, 0.12, 20)
    tilt = rng.uniform(-0.018, 0.018, 20)
    joint = rng.uniform(-6, 6, 20)
    # ends of the broken boards: the boards are gone between lo and hi
    gap = {0: (-20, 20), 1: (-20, 20), 2: (-5.6, 3.2), 3: (-3.2, 1.2)}

    def h(X, Y):
        X, Y = np.broadcast_arrays(X, Y)
        a, b = X * math.cos(t) + Y * math.sin(t), -X * math.sin(t) + Y * math.cos(t)
        g = 0.2 + 0.22 * n1(X, Y) + 0.07 * n2(X, Y)
        k = np.clip(np.floor((b + 11.75) / W).astype(int), 0, 19)
        e = W / 2 - np.abs(b + 11.75 - (k + 0.5) * W)
        grain = config.fdm_pick(0.075, 0.0) * n3(a * 0.13 + 7 * k, b * 1.5) + config.fdm_pick(0.05, 0.03) * n1(a * 0.5 + 5 * k, b * 3)
        z = DECK + lift[k] + tilt[k] * a + grain
        e = np.minimum(e, np.abs(a - joint[k]))
        z = z - 0.5 * np.clip(1 - (e - 0.05) / 0.27, 0, 1)
        for s in (-1, 1):  # nail heads by the joints
            for q in (-0.6, 0.6):
                r = np.sqrt((a - joint[k] - s * 0.5) ** 2 + (b + 11.75 - (k + 0.5) * W - q) ** 2)
                z = z + 0.1 * np.clip((0.3 - r) / 0.08, 0, 1)
        gone = np.full(z.shape, -9.0)
        for i, (lo, hi) in gap.items():
            jag = config.fdm_pick(1.0, 0.5) * n2(b * 0.6, i * 3.0 + 0 * b)
            row = np.minimum(b + 11.75 - i * W + (0.3 if i else 9.0), (i + 1) * W - b - 11.75 + (0.3 if i < 3 else 0.0))
            gone = np.maximum(gone, np.minimum(row, np.minimum(a - lo - jag, hi + 1.3 * jag - a)))
        for q in (-6.4, -0.4, 5.6):  # joists under the gone boards
            g = g + np.clip((0.95 - np.abs(a - q)) / 0.3, 0, 1) * (0.85 + grain - g)
        z = z + np.clip(gone / 0.3, 0, 1) * (g - z)
        return z
    return h


def _veranda(R, seed):
    h = _deck(R, seed)

    def fn(X, Y, Z):
        q = np.clip((R - 0.25 - np.sqrt(X * X + Y * Y)) / 0.5, 0, 1)
        return (Z - 0.03 - h(X, Y) * q) * 0.45
    return Func(fn, (-R, -R, -0.7), (R, R, 2.2)), h


def _skull(f, c, yaw, S=1.0):
    pick = config.fdm_pick
    K = Local(c, rot_matrix(-12, 10, yaw), S)
    f.add(K.ell((0, 0.35, 0.35), (1.3, 1.6, 1.3)), k=0.03)
    f.add(K.ell((0, -0.85, -0.45), (0.95, 0.7, 0.85)), k=0.25)
    f.add(K.box((0, -1.1, -1.05), (0.68, 0.45, 0.42), 0.2), k=0.12)
    for s in (-1, 1):
        f.add(_limb([K.p((s * 0.5, -1.25, -0.35)), K.p((s * 1.05, -0.95, -0.45)), K.p((s * 1.25, -0.1, -0.35))], [0.33, 0.33, 0.3], 4), k=0.12)
        f.sub(K.ell((s * 0.52, -1.3, 0.12), (0.4, 0.5, 0.38)), k=0.08)
    f.sub(K.ell((0, -1.6, -0.42), (0.2, 0.4, 0.3)), k=0.06)
    for i in range(pick(5, 3)):
        x = (i - pick(2, 1)) * pick(0.32, 0.55)
        f.sub(K.cone((x + 0.13, -1.62, -1.0), (x + 0.13, -1.55, -1.6), 0.1), k=0.06)


def _props(g, h, rng):
    pick = config.fdm_pick
    H = lambda x, y: float(h(A([x]), A([y]))[0])  # noqa: E731
    # an earlier guest
    _skull(g, A([-3.6, -8.6, H(-3.6, -8.6) + 1.2]), 24, 1.12)
    B = _curve([(-5.6, -7.6), (-6.7, -7.0), (-7.6, -5.4), (-6.3, -4.6), (-4.6, -5.0), (-3.2, -5.6)], 30)
    q, last = [], None
    for p in B:
        if last is None or np.linalg.norm(p - last) > pick(0.74, 1.1):
            q.append(p)
            last = p
    for i, p in enumerate(q):
        r = pick(0.46, 0.66) if i % 6 else pick(0.6, 0.8)
        g.add(Sphere(A([p[0], p[1], H(*p) + r * 0.6]), r), k=0.04)
    # butt of the staff
    a, b = A([0.2, -10.2, 0.0]), A([5.6, -8.6, 0.0])
    a[2], b[2] = H(0.2, -10.2) + 0.45, H(5.6, -8.6) + 0.5
    d = _n(b - a)
    g.add(Cone(a, b, config.r_haft(0.47)), k=0.05)
    g.add(Cone(a, a + d * 0.9, 0.66, 0.6), k=0.04)
    for i, (y, z, ln) in enumerate(((0, 0.1, 1.2), (0.25, 0.0, 0.7), (-0.25, 0.1, 0.9))):
        s = b - d * 0.1 + A([-d[1], d[0], 0]) * y + A([0, 0, z])
        g.add(Cone(s, s + d * ln + A([0, 0, 0.12 * i]), 0.34, pick(0.32, 0.55)), k=0.03)
    # fallen candle stand
    e = _n(A([-0.96, 0.02, 0]))
    base = A([6.9, -3.0, H(6.9, -3.0) + 0.72])
    g.add(Func(lambda X, Y, Z: smax(np.sqrt(np.maximum((X - base[0]) ** 2 + (Y - base[1]) ** 2 + (Z - base[2]) ** 2 - ((X - base[0]) * e[0] + (Y - base[1]) * e[1]) ** 2, 0)) - 1.0,
                                    np.abs((X - base[0]) * e[0] + (Y - base[1]) * e[1]) - pick(0.32, 0.55), 0.1), base - 1.2, base + 1.2), k=0.04)
    g.add(_limb([base, base + e * 1.6 + A([0, 0, -0.1]), base + e * 3.4 + A([0, 0, -0.2])], [0.5, pick(0.4, 0.55), 0.42], 5), k=0.05)
    g.add(Sphere(base + e * 1.6 + A([0, 0, -0.1]), 0.6), k=0.05)
    c = base + e * 3.5 + A([0, 0, -0.1])
    g.add(Cone(c, c + e * 0.3, 0.8, 0.8), k=0.04)
    g.add(Cone(c + e * 0.3, c + e * 2.0, 0.48, 0.44), k=0.04)
    # broken shoji leaning over the rubble at the back
    F = Local((-5.5, 6.5, DECK + 0.95), rot_matrix(13, 7, 38))
    g.add(F.box((0, 0, -0.05), (2.7, 2.1, pick(0.32, 0.55)), 0.05), k=0.0)
    w = pick(0.33, 0.55)
    for s in (-1, 1):
        g.add(F.box((s * 2.5, 0, 0.1), (0.42, 2.5, 0.5), 0.08), k=0.02)
        g.add(F.box((0, s * 2.1, 0.1), (2.9, 0.42, 0.5), 0.08), k=0.02)
    for x in pick((-1.25, 0.0, 1.25), (-0.8, 0.8)):
        g.add(F.box((x, 0, 0.2), (w * 0.75, 2.1, 0.34), 0.05), k=0.02)
    for y in pick((-0.7, 0.7), (0.0,)):
        g.add(F.box((0, y, 0.2), (2.6, w * 0.75, 0.34), 0.05), k=0.02)
    for x, y, a, ln in ((-0.2, 1.3, 6, 3.6), (0.4, -0.2, -14, 3.2), (0.0, 0.5, 80, 2.6)):  # fallen rafters that carry it
        c = A([*F.p((x, y, 0))[:2], DECK + 0.2])
        g.add(Box(c, (ln, 0.72, 0.75), 0.12, rot_matrix(0, 0, 38 + a)), k=0.04)
    g.sub(F.ell((0.65, 1.3, 0.15), (0.52, 0.5, 0.55)), k=0.03)
    g.sub(F.ell((-0.6, -0.05, 0.2), (0.45, 0.55, 0.5)), k=0.03)


# ------------------------------------------------------------------
LEGS = {  # side: (root in the body frame, knee, foot (x, y))
    1: (((3.5, -1.0, -0.9), (8.6, -2.8, 10.2), (8.4, -7.2)), ((3.7, 0.5, -0.9), (9.7, 0.9, 9.8), (11.0, -1.0)),
        ((3.4, 1.9, -0.8), (8.7, 4.8, 8.8), (9.7, 5.2)), ((2.4, 3.1, -0.6), (5.2, 7.2, 7.2), (5.2, 10.0))),
    -1: (((-3.5, -1.0, -0.9), (-8.6, -3.0, 10.0), (-9.0, -6.0)), ((-3.7, 0.5, -0.9), (-9.7, 0.6, 9.8), (-11.0, 0.4)),
         ((-3.4, 1.9, -0.8), (-8.6, 4.4, 9.0), (-9.8, 4.9)), ((-2.4, 3.1, -0.6), (-4.2, 7.2, 7.2), (-1.9, 10.6)))}


def build(seed=7777):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    f = Field((-R, -R, -0.7), (R, R, 28.5), config.vox(VOX))
    g = Field((-R, -R, -0.7), (R, R, 6.0), f.h)
    prim, h = _veranda(R_top, seed)
    g.add(prim)
    _props(g, h, rng)
    # ---- the crab
    _body(f, rng)
    for s in (1, -1):
        for i, (root, knee, (x, y)) in enumerate(LEGS[s]):
            p = g.surface_point(A([x, y, -0.4]), (0, 0, 1.0), 6.0)
            _leg(f, BODY.p(root), knee, A([x, y, p[2] if p is not None else DECK]), 1.02 - 0.06 * i, rng)
    _tubercles(f, rng, _cracks(f, rng))
    _kesa(f)
    _face(f, rng)
    # crusher, thrown up and open
    wr = A([7.9, -2.4, 16.8])
    _arm(f, BODY.p((3.9, -2.3, -0.7)), A([8.8, -0.4, 14.6]), wr, 1.05, rng)
    _claw(f, wr, (-0.05, -0.12, 1.0), (-0.92, -0.35, 0.0), 1.08, 34, rng)
    # cutter, closed on the staff
    wr = A([-8.9, -2.3, 14.4])
    _arm(f, BODY.p((-3.9, -2.3, -0.7)), A([-9.2, 0.4, 13.8]), wr, 1.0, rng)
    C = _claw(f, wr, (0.36, -0.92, 0.18), (-1.0, -0.3, 0.0), 0.94, 3, rng)
    _staff_top(f, C.p((0, -0.25, 5.7)), C.R[:, 0] * (1 if C.R[2, 0] > 0 else -1) + A([-0.12, 0.0, 0]))
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.06)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(m.bounding_box()[5] - H)
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Tip of the raised claw above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_kani.py",
#  "items": [
#   {"id": "detail:bake_kani", "name": "Bake-kani", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.7, "preview": "dnd-minis/previews/detail/bake_kani.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "ruins", "temple"],
#     "features": ["broken veranda", "carapace", "cracked shell", "eye stalks", "fallen shoji", "frothing mouth", "giant crab", "patchwork monk's kesa", "raised pincers", "serrated chelae", "skull"],
#     "gear": ["candle stand", "kesa", "prayer beads", "ringed staff", "shoji frame", "tokko"],
#     "origin": ["japanese"],
#     "pose": ["reared upright, crusher claw raised, snapping a priest's staff"],
#     "race": ["bake_kani"],
#     "role": ["riddling monster"]}}
#  ]}
# ///
