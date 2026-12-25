"""Beholder Zombie, Large, 50 mm base: an eye tyrant that died and was not allowed to stay down. It drags itself through
a graveyard a hand's breadth off the ground, listing to one side, belly split, its guts trailing over the graves.

Body: the Beholder's plated sphere (`ChitinBody`, 88 plates), rolled and sagging. Rot has opened it: the flank is torn to
the ribs (`_wound`, `_ribs`), the crown is broken open over the folds of the brain, and the plates round the wounds have
curled up into ragged lips. The central eye is clouded, with no pupil, under a drooping lid; pus runs from it.
The jaw hangs unhinged on one side: strings of sinew cross the torn cheek, the gums are gapped and the teeth broken, and
the tongue hangs to the ground.
Eyestalks: four are still alive, for the four eye rays of the stat block; three droop, dead; three are rotted stumps
with the bone showing.

It rests on the coils of its own gut, heaped over a fallen gravestone. Base (earth): two leaning gravestones, a hand clawing
out of a grave, a skull, bones, fungus and slime.

No SRD stat block, so the base is engraved with the name only. Size, the slow hover and the number of eye rays are from
https://www.aidedd.org/monster/beholder-zombie. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.beholder import RAD, ChitinBody, _dir, _eye, _stalk, _surf
from detailed.canine import _n
from detailed.galeb_duhr import Facet
from detailed.parts import bone_ops
from detailed.treant import _fill_voids
from detailed.undead import Tube, skull_ops, spline

META = {"name": "Beholder Zombie", "diam": 50.0, "size": "L", "height": 27.0, "color": (138, 146, 112)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "undead", "role": "rotting eye tyrant",
        "weapons": ["bite", "eye rays"], "gear": [], "armor": "none",
        "features": ["clouded central eye", "exposed ribs", "exposed brain", "trailing entrails", "hanging jaw", "dead eyestalks"],
        "pose": "dragging itself over the graves"}
HEAD_TOP = None
UP = np.array([0.0, 0.0, 1.0])
rad = math.radians


def _rope(pts, r0, r1=None, bulge=0.0, pitch=1.6, n=7):
    """A tube through pts; bulge > 0 swells it into the segments of a gut."""
    Q = spline(pts, n)
    r1 = r0 if r1 is None else r1
    s = np.r_[0, np.cumsum([np.linalg.norm(b - a) for a, b in zip(Q[:-1], Q[1:])])]
    rs = [(r0 + (r1 - r0) * x / s[-1]) * (1 + bulge * abs(math.sin(math.pi * x / pitch)) - 0.5 * bulge) for x in s]
    return Tube(Q, rs)


def build(seed=1105):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.15, 0.155))
    rng = np.random.default_rng(seed)
    rf = lambda r: max(r, config.fdm_pick(0.32, 0.55))  # noqa: E731
    C = np.array([0.4, 1.6, H + 14.6])
    Rb = rot_matrix(5.0, 11.0, -8.0)  # pitched forward, listing to its left
    P = lambda q: C + Rb @ np.asarray(q, float)  # noqa: E731
    V = lambda q: Rb @ np.asarray(q, float)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.8), (R_b, R_b, H + 42.0), h)
    eye_d, mouth_d = _dir(0.0, rad(23)), _dir(0.0, rad(-25))
    flank, crown = _dir(rad(78), rad(4)), _dir(rad(-125), rad(56))
    # ---- body
    f.add(ChitinBody(C, Rb, RAD, 88, seed, bare=[(eye_d, rad(30), rad(38)), (mouth_d, rad(40), rad(50)), (flank, rad(27), rad(36)), (crown, rad(24), rad(32))]))
    nz, nf = Noise3(2.0, seed + 1), Noise3(0.8, seed + 2)
    rag = lambda X, Y, Z: 0.75 * nz(X, Y, Z) + 0.3 * nf(X, Y, Z)  # noqa: E731

    def wound(u, a, b, depth):
        """Open the body round direction u: a ragged pit with half widths a, b, its rim curled up. Returns a frame."""
        p, n = _surf(u)
        t = _n(np.cross(UP, n))
        M = np.stack([t, np.cross(n, t), n], 1)
        f.sub(Displace(Ellipsoid(P(p + n * 0.4), (a, b, depth), Rb @ M), rag, 0.9), k=0.25)
        for i in range(15):  # torn plates curling off the rim
            w = 2 * math.pi * i / 15 + rng.uniform(-0.12, 0.12)
            o = M[:, 0] * math.cos(w) * a + M[:, 1] * math.sin(w) * b
            q, m = _surf(p + o * 1.04)
            od = _n(o - m * (o @ m))
            s = rng.uniform(0.8, 1.35)
            f.add(Ellipsoid(P(q + m * 0.15), (s, 0.85, config.fdm_pick(0.42, 0.6)), Rb @ np.stack([np.cross(od + m * 0.0, m), _n(od - m * 0.55), _n(m + od * 0.55)], 1)), k=0.2)
        return p, n, M

    # ---- the flank torn to the ribs
    p, n, M = wound(flank, 5.1, 4.7, 2.7)
    for i in range(5):  # curved ribs crossing the hole, one snapped
        x = -3.6 + 1.8 * i
        Q = []
        for y in np.linspace(-5.4, 5.4, 13):
            q, m = _surf(p + M[:, 0] * (x + 0.05 * y * (i - 2)) + M[:, 1] * y)
            Q.append(P(q - m * 0.75))
        if i == 3:  # snapped, both ends jagged
            f.add(Tube(Q[:6], [0.66] * 5 + [rf(0.35)]), k=0.15)
            f.add(Tube(Q[8:], [rf(0.35)] + [0.66] * 4), k=0.15)
        else:
            f.add(Tube(Q, [0.68] * 13), k=0.15)
    for i in range(6):  # sinew between them
        x, y = -2.8 + 1.1 * i, rng.uniform(-2.6, 2.6)
        a, m = _surf(p + M[:, 0] * x + M[:, 1] * y)
        b, m2 = _surf(p + M[:, 0] * (x + 1.7) + M[:, 1] * (y + rng.uniform(-1.4, 1.4)))
        f.add(Cone(P(a - m * 1.0), P(b - m2 * 1.0), rf(0.33)), k=0.25)
    # ---- the crown broken open over the brain
    p, n, M = wound(crown, 4.3, 3.9, 2.0)
    f.add(Ellipsoid(P(p - n * 1.3), (3.5, 3.1, 1.9), Rb @ M), k=0.1)
    for s in (-1, 1):  # two lobes of folds, winding back and forth
        for j in range(4):
            Q = []
            y = -2.3 + 1.45 * j
            for x in np.linspace(0.3, 3.0 - 0.18 * (j - 1.5) ** 2, 8):
                yy = y + 0.42 * math.sin(3.6 * x + j + s)
                zz = 1.75 * math.sqrt(max(0.05, 1 - (x / 3.7) ** 2 - (yy / 3.3) ** 2))
                Q.append(P(p - n * 1.25 + M[:, 0] * x * s + M[:, 1] * yy + n * zz))
            f.add(_rope(Q, 0.58, n=3), k=0.06)
    # ---- the clouded eye under a drooping lid
    S, ne = _surf(eye_d)
    ec, Re = S - ne * 2.0, 4.6
    f.sub(Sphere(P(ec + ne * 0.9), Re * 1.16), k=0.6)
    upl = _n(UP - ne * ne[2])
    sdl = np.cross(upl, ne)
    lidu = _n(upl + sdl * 0.16)  # the lids sit crooked
    _eye(f, P(ec), Re, V(ne), V(lidu), rng, lid_up=0.3, lid_lo=0.66, rim=0.6, pupil=False, gaze=V(_n(ne - upl * 0.3 - sdl * 0.22)))
    gz = _n(ne - upl * 0.3 - sdl * 0.22)
    gu = _n(np.cross(sdl, gz))
    f.add(Ellipsoid(P(ec + gz * Re * 0.97), (Re * 0.48, Re * 0.48, 0.5), Rb @ np.stack([np.cross(gu, gz), gu, gz], 1)), k=0.05)  # the cataract
    ls = np.cross(lidu, ne)
    for y0, y1, r in ((0.52, 0.30, 0.2), (0.70, 0.52, 0.22), (0.86, 0.72, 0.18), (-0.82, -0.72, 0.18)):  # creases of the sagging lids
        W = []
        for x in np.linspace(-0.88, 0.88, 13):
            y = (y0 + (y1 - y0) * x * x) * math.sqrt(1 - x * x)
            W.append(P(ec + (Re + 0.68) * (ls * x + lidu * y + ne * math.sqrt(max(0.0, 1 - x * x - y * y)))))
        for a, b in zip(W[:-1], W[1:]):
            f.sub(Cone(a, b, r), k=0.18)
    for j in range(7):  # swollen veins creeping over the white
        a = 0.5 + 0.9 * j
        o = sdl * math.cos(a) + gu * math.sin(a)
        W = [P(ec + Re * 0.985 * _n(gz * math.cos(t) + (o + np.cross(gz, o) * 0.25 * math.sin(9 * t + j)) * math.sin(t))) for t in np.linspace(0.56, 1.05, 6)]
        f.add(_rope(W, rf(0.2), rf(0.3), n=2), k=0.1)
    brow = [P((lambda q: q[0] + q[1] * 0.3)(_surf(_n(ne + sdl * 1.0 * s + upl * (0.86 - 0.42 * s * s - 0.12 * s))))) for s in np.linspace(-1, 1, 9)]
    f.add(_rope(brow, 1.0, n=3), k=0.6)
    for a, ln in ((-0.5, 3.4), (-0.12, 5.0), (0.32, 4.0)):  # pus running from the lower lid
        q = ec + Re * 1.05 * (sdl * a - upl * 0.66 * (1 - a * a) + ne * 0.72)
        T = [q]
        for t in (0.35, 0.7, 1.0):
            b, m = _surf(q - upl * ln * t)
            T.append(b + m * 0.3)
        f.add(_rope([P(x) for x in T], rf(0.36), rf(0.42), n=4), k=0.12)
        f.add(Sphere(P(T[-1]), rf(0.6)), k=0.15)
    # ---- the maw: hanging open, dropped on its left where the hinge has gone
    A = rad(62)

    def lip(a, sgn):
        x = a / A
        w = (1 - min(1.0, x * x)) ** 0.5
        return rad(-14) - rad(5) * x + (rad(5.5) * w if sgn > 0 else -rad(23 + 7 * x) * w)
    for a in np.linspace(-A, A, 31):
        eu, el = lip(a, 1), lip(a, -1)
        p, n = _surf(_dir(a, (eu + el) / 2))
        tg = _n(_dir(a + 0.01, (eu + el) / 2) - _dir(a, (eu + el) / 2))
        dp = 2.6 + 3.4 * (1 - (a / A) ** 2)
        f.sub(Ellipsoid(P(p - n * (dp * 0.5 - 0.6)), (0.95, max(0.4, (eu - el) * 5.3), dp * 0.5 + 0.7), Rb @ np.stack([tg, np.cross(n, tg), n], 1)), k=0.25)
    for sgn in (1, -1):
        L = []
        for a in np.linspace(-A * 1.03, A * 1.03, 21):
            p, n = _surf(_dir(a, lip(max(-A, min(A, a)), sgn)))
            L.append(P(p + n * (0.12 + 0.18 * math.sin(9 * a + sgn))))
        f.add(_rope(L, 0.66, bulge=0.2, pitch=2.7, n=2), k=0.35)
        for a in np.linspace(-A * 0.84, A * 0.84, 15):  # gapped, broken teeth
            if rng.uniform() < 0.2:
                continue
            a += rng.uniform(-0.03, 0.03)
            e = lip(a, sgn) - sgn * rad(1.5)
            p, n = _surf(_dir(a, e))
            vt = _n(_dir(a, e - sgn * 0.05) - _dir(a, e))
            side = _n(np.cross(vt, n)) * rng.uniform(-0.3, 0.3)
            kind = rng.uniform()
            ln = rng.uniform(2.4, 3.3) if kind < 0.35 else rng.uniform(1.0, 1.9)
            r = 0.62 if kind < 0.35 else 0.55
            q = p - n * 0.45
            f.add(Cone(P(q), P(q + (vt + side) * ln * 0.55 + n * 0.25), r, r * 0.75), k=0.1)
            f.add(Cone(P(q + (vt + side) * ln * 0.55 + n * 0.25), P(q + (vt + side) * ln), r * 0.75, rf(0.22) if config.FDM else 0.2 if kind < 0.7 else 0.42), k=0.03)
    for i, a in enumerate((0.62, 0.72, 0.82, 0.92)):  # sinew across the torn cheek
        a *= A
        (p, n), (q, m) = _surf(_dir(a, lip(a, 1))), _surf(_dir(a - 0.05 * (i % 2), lip(a, -1)))
        f.add(_rope([P(p), P((p + q) / 2 - n * 0.35), P(q)], rf(0.4), rf(0.36), n=4), k=0.25)
    # tongue: out over the lip and down to the ground
    p, n = _surf(_dir(-0.18, lip(-0.18, -1)))
    r0, _ = _surf(_dir(-0.05, rad(-22)))
    tipx = P(p + n * 1.6)
    T = [P(r0 * 0.6), P(p + n * 0.1 + UP * 0.9), tipx + (0, -0.6, -1.0), np.array([tipx[0] - 0.8, tipx[1] - 1.1, H + 1.5]), np.array([tipx[0] - 2.6, tipx[1] - 3.4, H + 0.6])]
    f.add(_rope(T, 1.5, 0.85, n=8), k=0.2)
    Q = spline(T, 8)
    for i in range(10, len(Q) - 4):  # midline groove
        d = _n(Q[i + 1] - Q[i])
        o = _n(np.array([0, -1.0, 0.25]) - d * (np.array([0, -1.0, 0.25]) @ d))
        f.sub(Cone(Q[i] + o * 1.45, Q[i + 1] + o * 1.4, 0.35), k=0.12)
    # ---- eyestalks: (root az, el, length, out az, el), then the state
    for az, el, L, oa, oe in ((-32, 56, 13.0, -42, 38), (30, 62, 14.0, 26, 48), (165, 60, 13.0, 175, 45), (78, 58, 12.0, 92, 30)):  # alive
        p, n = _surf(_dir(rad(az), rad(el)))
        tip, tan = _stalk(f, P(p), V(n), V(_dir(rad(oa), rad(oe))), L, rng, r0=1.35, r1=0.8)
        re = rng.uniform(1.5, 1.75)
        c = tip + tan * re * 0.7
        f.add(Cone(tip - tan * 0.7, c, 0.85, re * 0.8), k=0.35)
        lk = _n(tan * 0.5 + np.array([0.15 * np.sign(tip[0]), -1.0, -0.25]) * (0.9 if az < 120 else -0.5))
        _eye(f, c, re, lk, UP, rng, lid_up=0.5, lid_lo=0.5)
    for az, el, ln in ((-84, 34, 10.5), (118, 24, 9.5), (-150, 22, 10.0)):  # dead: hanging down the side
        p, n = _surf(_dir(rad(az), rad(el)))
        T = [P(p - n * 0.8), P(p + n * 1.7)]
        for t in (0.25, 0.5, 0.75, 1.0):
            q, m = _surf(_dir(rad(az) + 0.12 * math.sin(5 * t), rad(el - 62 * t * ln / 10)))
            T.append(P(q + m * (1.35 - 0.35 * t)))
        f.add(_rope(T, 1.25, 0.8, bulge=0.16, pitch=0.9, n=9), k=0.25)
        c = T[-1] - UP * 0.9 + V(m) * 0.15
        f.add(Sphere(c, 1.5), k=0.3)
        _eye(f, c, 1.45, _n(V(m) - UP * 0.5), UP, rng, lid_up=0.2, lid_lo=0.25, pupil=False)
    for az, el, L in ((-62, 78, 3.4), (128, 70, 2.8), (52, 34, 2.6)):  # stumps: a ragged collar round a splinter of bone
        p, n = _surf(_dir(rad(az), rad(el)))
        f.add(_rope([P(p - n), P(p + n * L * 0.5), P(p + n * L + V((0.3, 0.2, 0)))], 1.45, 1.05, bulge=0.12, pitch=0.9), k=0.5)
        u, v, w = frame(V(n))
        e = P(p + n * L)
        f.sub(Sphere(e + w * 0.75, 0.85), k=0.1)
        for i in range(5):
            o = u * math.cos(1.257 * i) + v * math.sin(1.257 * i)
            f.add(Cone(e + o * 0.8 - w * 0.4, e + o * (1.1 + 0.2 * (i % 2)) + w * rng.uniform(0.3, 0.9), 0.45, rf(0.28)), k=0.12)
        f.add(Cone(e - w, e + w * 1.3, 0.5, rf(0.3)), k=0.08)
    # ---- rot: holes eaten into the plates, blisters
    for _ in range(34):
        u = _n(rng.normal(0, 1, 3))
        if min(np.arccos(np.clip(u @ d, -1, 1)) for d in (eye_d, mouth_d, flank, crown)) < rad(33):
            continue
        p, n = _surf(u)
        r = rng.uniform(0.45, 1.0)
        if rng.uniform() < 0.65:
            f.sub(Displace(Sphere(P(p + n * r * 0.35), r), rag, 0.5), k=0.12)
        else:
            f.add(Sphere(P(p - n * r * 0.2), r * 0.8), k=0.2)
    HEAD_TOP = float(P((0, 0, RAD[2]))[2] - H)
    # ---- the split belly and the gut heaped over a fallen gravestone
    sl = np.array([1.5, 4.5, H + 0.9])
    f.add(Box(sl, (3.6, 5.4, 0.85), 0.35, rot_matrix(5, -4, 24)), k=0.1)
    B = P((0.0, 0.5, -RAD[2]))
    for i in range(9):  # torn edge of the belly
        w = 2 * math.pi * i / 9
        p, n = _surf(np.array([0.33 * math.cos(w), 0.05 + 0.42 * math.sin(w), -1.0]))
        f.add(Cone(P(p), P(p + n * rng.uniform(1.0, 2.0)), 0.95, rf(0.4)), k=0.4)
    g = H + 1.0
    guts = ([B + (0, 0, 2.5), B + (1.0, -0.8, -1.0), (3.6, -0.6, g + 1.6), (5.4, 2.2, g + 0.8), (3.0, 5.6, g + 1.8), (-0.8, 5.8, g + 1.9), (-3.6, 3.4, g + 0.6), (-3.2, 0.0, g + 0.4), (0.2, -1.6, g + 0.5), (3.4, -3.4, g + 0.2), (7.4, -2.6, g - 0.1), (10.6, -5.2, g - 0.2), (9.0, -8.6, g - 0.2), (5.4, -9.4, g - 0.3)],
            [B + (-0.8, 1.2, 2.0), B + (-0.9, 1.6, -1.4), (-1.8, 4.2, g + 2.6), (1.4, 4.4, g + 2.4), (2.6, 1.4, g + 2.2), (0.0, 0.6, g + 1.8), (-1.8, 2.4, g + 1.2), (-4.8, 6.0, g - 0.1), (-6.6, 9.8, g - 0.2), (-3.2, 12.4, g - 0.2), (0.4, 13.8, g - 0.2)],
            [B + (0.6, 1.8, 2.0), B + (0.9, 1.9, -1.6), (1.6, 3.0, g + 1.4), (1.2, 3.0, g)])
    for i, G in enumerate(guts):
        f.add(_rope(G, 1.25 if i < 2 else 1.9, 1.0 if i < 2 else 2.2, bulge=0.22, pitch=1.9), k=0.12)
    for x, y in ((-1.4, -4.6), (2.6, -6.2)):  # slime dripped under the jaw
        f.add(Displace(Ellipsoid((x - 2, y - 6, H + 0.15), (2.6, 1.8, 0.5)), lambda X, Y, Z: 0.2 * nf(X, Y, Z), 0.2), k=0.4)
    # ---- graveyard
    for x, y, a, tl, w, t in ((-14.5, 9.0, 28, -10, 3.1, 7.6), (13.6, 12.0, -34, 9, 2.7, 6.4)):
        R = rot_matrix(tl, 6, a)
        o = np.array([x, y, H - 0.3])
        L = lambda q: o + R @ np.asarray(q, float)  # noqa: E731,B023
        f.add(Box(L((0, 0, t / 2)), (w, 0.8, t / 2 + 0.3), 0.2, R), k=0.05)
        f.add(Ellipsoid(L((0, 0, t)), (w, 0.8, w * 0.75), R), k=0.05)
        f.add(Box(L((0, 0, 0.4)), (w + 0.7, 1.4, 0.7), 0.25, R), k=0.1)
        for s, e in (((0, -0.95, t * 0.55), (0, -0.95, t + 1.0)), ((-1.1, -0.95, t * 0.9), (1.1, -0.95, t * 0.9))):  # a cut cross
            f.sub(Cone(L(s), L(e), 0.42), k=0.05)
        for z in (0.24, 0.38):
            f.sub(Cone(L((-w * 0.6, -0.95, t * z)), L((w * 0.6, -0.95, t * z)), 0.3), k=0.05)
        f.sub(Facet(L((w, 0, t + 1.2)), (1.7, 2.0, 1.6), R, seed + 9), k=0.05)  # chipped corner
        f.add(Displace(Ellipsoid((x, y, H), (w + 2.0, 2.6, 0.7), rot_matrix(0, 0, a)), rag, 0.4), k=0.4)
    c = np.array([-14.5, -7.5, H])  # a grave opening: a mound and a clawing hand of bone
    f.add(Displace(Ellipsoid(c, (4.6, 3.6, 1.2), rot_matrix(0, 0, 30)), rag, 0.6), k=0.4)
    W = c + (0.3, -0.2, 4.4)
    f.add(Cone(c + (-0.5, 0.4, 0), W + (-0.35, 0, 0), 0.62, 0.55), k=0.2)
    f.add(Cone(c + (0.6, 0.6, 0), W + (0.35, 0, 0), 0.58, 0.52), k=0.2)
    f.add(Ellipsoid(W + (0, 0, 0.5), (1.05, 0.65, 0.85)), k=0.25)
    for i in range(5):
        a = (i - 2) * 0.36 + (0.35 if i == 4 else 0)
        d = np.array([math.sin(a), -0.15, math.cos(a)])
        k0 = W + (0, 0, 0.7) + d * 1.5
        k1 = k0 + _n(d + (0, -0.6, 0)) * (1.25 if i < 4 else 0.9)
        k2 = k1 + _n(d * 0.2 + (0, -1, -0.45)) * 1.05
        for a_, b_, r in ((W + (0, 0, 0.6), k0, 0.42), (k0, k1, 0.42), (k1, k2, 0.38)):
            f.add(Cone(a_, b_, rf(r), rf(r * 0.85)), k=0.06)
        f.add(Sphere(k0, 0.55), k=0.06)
        f.add(Sphere(k1, rf(0.48)), k=0.06)
    s2, _ = skull_ops(np.array([14.8, -11.0, H + 1.9]), rot_matrix(-10, 14, 35), 1.0, 6.0)
    f.apply_ops(s2)
    bones = bone_ops((8.0, -15.5, H + 0.7), (2.8, -18.6, H + 0.7), r=0.5, knob=0.9) + bone_ops((18.6, -2.6, H + 0.7), (17.0, 3.4, H + 0.7), r=0.5, knob=0.9)
    f.apply_ops(bones + bone_ops((-7.0, 17.0, H + 0.7), (-2.0, 19.6, H + 0.7), r=0.5, knob=0.85))
    for i in range(20):  # clods and stones
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(12.5, 21.5)
        s = rng.uniform(0.6, 1.3)
        f.add(Facet((r * math.cos(a), r * math.sin(a), H + 0.25 * s), (s, 0.8 * s, 0.7 * s), rot_matrix(0, 0, 57 * i), seed + 20 + i, n=12, k=0.15), k=0.12)
    for x, y, L, r in ((-18.6, 1.0, 2.6, 1.3), (-17.0, 2.4, 1.8, 1.0), (-19.0, 3.2, 1.5, 0.9), (8.0, 18.0, 2.4, 1.2), (9.6, 17.2, 1.6, 0.9)):  # grave fungus
        f.add(Cone((x, y, H - 0.2), (x + 0.2, y, H + L), config.fdm_pick(0.48, 0.6)), k=0.2)
        f.add(Ellipsoid((x + 0.2, y, H + L), (r, r, 0.6 * r)), k=0.1)
    X, Y, Zg = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Zg < H + 2.0, np.maximum((H - 0.6) - Zg, rr - (R_top - 0.2)), rr - (R_b - 0.1))).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + _fill_voids(f).to_manifold()


def measure_height(m):
    """Top of the body, without the eyestalks, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beholder_zombie.py",
#  "items": [
#   {"id": "detail:beholder_zombie", "name": "Beholder Zombie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/beholder_zombie.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["shadowfell", "tomb", "underdark", "urban"],
#     "features": ["clouded central eye", "dead eyestalks", "exposed brain", "exposed ribs", "hanging jaw", "trailing entrails"],
#     "pose": ["dragging itself over the graves"],
#     "race": ["beholder"],
#     "role": ["rotting eye tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
