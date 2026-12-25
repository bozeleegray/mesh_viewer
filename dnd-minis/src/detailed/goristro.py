"""Goristro, Huge, on the 50 mm Large base like the other Huge figures (#1134): the living siege engine of the Abyss
coming through the breach it has just made in a castle wall, knuckles on the broken rampart, right fist up for the next blow.

Built here:
- Body: hunched, the head slung low in front of a great hump; own anatomy from muscle masses, arms far heavier than the
  legs, clenched fists (`fist`), goat-jointed legs on cloven hooves (`balor_demon.leg`, `cloven`).
- Head: a bull skull with a bellowing mouth, bared teeth and tusks, sunken eyes under a heavy brow, ringed ears and thick
  horns that sweep out and forward (`head`).
- Coat: long locks over hump, neck, forearms and shins (`bodyfur.LockFur` and free locks); bare, scarred hide elsewhere.
- Jewelry: bands on the horns, a nose ring, earrings, studded armbands, a belt with a horned boss over a hide loincloth.
- War damage: three ballista bolts lodged in hump and shoulder, claw scars on chest, flank and arm.
- Base: coursed masonry either side of the breach (`rampart`), fallen blocks, a crushed helmet and shield.

FDM: thicker bolts, vanes, rings and lock tips; shallower fur.

Sources: size Huge and the outline (a hunched, scarred primeval minotaur made by Baphomet, wearing jewelry, a living siege
engine) from published descriptions listed in the pull request; there is no goristro in the SRD, so no hit points are
engraved. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.arms import Plate
from detailed.balor_demon import _muscle, _path, leg
from detailed.biped import grad
from detailed.bodyfur import LockFur
from detailed.canine import _basis, _n, fur_pass
from detailed.folk import Torus
from detailed.ghoul import _flap
from detailed.purple_worm import spike
from detailed.undead import Tube, spline

META = {"name": "Goristro", "diam": 50.0, "size": "L", "height": 36.0, "color": (126, 78, 58)}
TAGS = {"category": "monster", "race": "goristro", "creature_type": "fiend", "role": "siege demon",
        "weapons": ["fists", "horns"], "gear": ["horn bands", "nose ring", "earrings", "armbands", "belt", "loincloth"], "armor": "none",
        "features": ["bull head", "horns", "hump", "shaggy mane", "hooves", "tail", "ballista bolts", "scars", "broken wall"],
        "pose": "breaking through a wall, left knuckles on the masonry, right fist raised"}
HEAD_TOP = None
A3 = lambda *q: np.array(q, float)  # noqa: E731
UP = A3(0, 0, 1)


class _Bare:
    """Fur-free default region for fur_pass."""

    def value(self, P):
        return np.zeros(len(P))


def arm(ops, sh, el, wr):
    """Massive arm: deltoid, biceps, triceps and a forearm thicker than the upper arm."""
    ops.append(("add", Cone(sh, el, 3.5, 2.7), 0.7))
    ops.append(("add", Cone(el, wr, 2.9, 2.2), 0.6))
    ax, fa = _n(el - sh), _n(wr - el)
    bend = _n(fa - ax * (fa @ ax))
    side = np.cross(ax, bend)
    L, F = el - sh, wr - el
    _muscle(ops, sh - ax * 2.6, sh + L * 0.55, 4.3, 4.2, 0.7)
    for s2 in (-1, 1):  # two heads each of biceps and triceps
        _muscle(ops, sh + L * 0.28 + bend * 1.6 + side * s2 * 0.95, sh + L * 0.95 + bend * 1.1 + side * s2 * 0.6, 1.6, 1.9, 0.35)
        _muscle(ops, sh + L * 0.12 - bend * 1.5 + side * s2 * 1.2, sh + L * 0.86 - bend * 1.4 + side * s2 * 0.8, 1.9, 1.9, 0.4)
        _muscle(ops, el - fa * 0.6 + side * s2 * 1.4, el + F * 0.72 + side * s2 * 0.9, 2.2, 2.5, 0.45)
    ops.append(("add", Sphere(el - bend * 1.4 + ax * 0.4, 1.7), 0.5))


def fist(ops, c, fwd, back, s, thumb):
    """Clenched fist centred at c: fwd along the forearm, back = back of the hand, thumb = +1 or -1 side."""
    M = _basis(fwd, back)  # columns: side, back, fwd
    P = lambda x, y, z: c + s * (M @ A3(x, y, z))  # noqa: E731
    ops.append(("add", Box(P(0, 0.05, -0.05), A3(1.38, 0.78, 1.0) * s, 0.55 * s, M), 0.5))
    ops.append(("add", Ellipsoid(P(0, 0.2, -0.7), A3(1.15, 0.8, 1.0) * s, M), 0.5))
    ops.append(("add", Box(P(0, -0.2, 0.75), A3(1.3, 0.6, 0.6) * s, 0.3 * s, M), 0.1))  # closes the hollow of the curled fingers
    for i in range(4):
        x, r = (i - 1.5) * 0.74, 0.43 - 0.03 * abs(i - 1.6)
        ops.append(("add", Sphere(P(x, 0.62, 0.72), 0.5 * s), 0.12))
        _path(ops, [P(x, 0.62, 0.72), P(x, 0.42, 1.34), P(x, -0.38, 1.42), P(x, -0.92, 0.92), P(x, -0.82, 0.3)],
              [r * s, r * s * 1.05, r * s, r * s * 0.95, r * s * 0.8], 0.06, 4)
    _path(ops, [P(thumb * 1.35, 0.1, -0.5), P(thumb * 1.6, -0.6, 0.25), P(thumb * 1.0, -1.2, 0.85), P(thumb * 0.2, -1.3, 0.95)],
          [0.5 * s, 0.5 * s, 0.44 * s, 0.36 * s], 0.15, 5)


def body(ops, J):
    """Torso leaning forward, with a hump over the shoulders and a sagging, ridged belly."""
    ch, pv, hp, nk, hd = J["chest"], J["pelvis"], J["hump"], J["neck"], J["head"]
    Rt = rot_matrix(34, 0, 0)
    add = lambda c, r, k=0.8, R=Rt: ops.append(("add", Ellipsoid(c, r, R), k))  # noqa: E731
    add(ch, (8.4, 6.6, 7.6), 0.0)
    ops.append(("add", Cone(ch + A3(0, 1.6, -3), pv, 6.0, 5.0), 1.8))
    add(pv, (6.2, 4.7, 4.4), 1.4)
    add(hp, (7.6, 5.6, 4.6), 2.2, rot_matrix(20, 0, 0))
    ops.append(("add", Cone(hp + A3(0, -2.5, -1.5), hd, 4.7, 3.4), 1.6))
    ops.append(("add", Cone(nk, hd + A3(0, 1.2, -1.2), 4.4, 2.9), 1.4))
    for sg in (-1, 1):
        add(ch + A3(sg * 3.7, -5.4, -0.2), (4.3, 2.3, 3.4), 0.4, rot_matrix(30, sg * 8, sg * 20))  # pectorals
        add(ch + A3(sg * 6.6, 2.0, -2.0), (2.6, 4.2, 6.6), 1.4, rot_matrix(28, sg * 10, 0))  # lats
        ops.append(("add", Cone(hp + A3(sg * 2.5, -1.2, 0.6), J["sh"][sg] + A3(-sg * 0.6, 0, 1.4), 3.6, 3.2), 1.6))  # trapezius
        add(ch + A3(sg * 3.4, 6.0, 0.2), (3.0, 2.0, 4.6), 0.9)  # shoulder blades
        for i in range(3):  # belly blocks
            add(pv + A3(sg * 1.7, -4.7 - 0.75 * i, 1.0 + 2.4 * i), (1.8, 1.2, 1.35), 0.25, rot_matrix(24, 0, sg * 12))
        for i in range(4):  # ribs showing between chest and hip
            add(ch + A3(sg * (6.7 - 0.25 * i), -2.3 + 0.9 * i, -3.0 - 1.15 * i), (1.3, 2.4, 0.62), 0.3, rot_matrix(-24, sg * 24, sg * 26))


def head(ops, det, C, a, s):
    """Bellowing bull head at C facing a. Shape goes into ops, crisp parts into det. Returns the local frame function."""
    U = _n(UP - a * (UP @ a))
    S = np.cross(U, -a)  # its left
    R = np.column_stack([S, a, U])
    Q = lambda x, y, z: C + s * (S * x + a * y + U * z)  # noqa: E731
    E = lambda c, r, M=R: Ellipsoid(c, A3(*r) * s, M)  # noqa: E731
    add = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    sub = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    pick = config.fdm_pick
    add(E(Q(0, 0, 0.3), (2.25, 2.4, 2.2)), 0.8)
    add(E(Q(0, 0.3, 1.75), (2.0, 1.3, 0.95)), 0.5)  # poll
    add(Cone(Q(0, 1.0, 0.45), Q(0, 4.0, -0.25), 1.75 * s, 1.18 * s), 0.6)  # broad nasal bridge
    add(E(Q(0, 4.65, -0.4), (1.62, 0.95, 1.05)), 0.4)  # nose pad
    Jr = R @ rot_matrix(-27, 0, 0)
    K = lambda x, y, z: Q(0, 0.4, -1.35) + s * (Jr @ A3(x, y, z))  # noqa: E731
    add(E(K(0, 1.9, -0.6), (1.5, 2.6, 0.85), Jr), 0.5)
    add(E(K(0, 4.0, -0.65), (1.12, 0.8, 0.72), Jr), 0.35)
    sub(E(Q(0, 3.2, -1.75), (1.12, 2.5, 0.72), R @ rot_matrix(-15, 0, 0)), 0.25)  # mouth
    _path(det, [K(0, 0.6, 0.0), K(0, 2.0, 0.3), K(0.1, 3.3, 0.42), K(0.15, 4.2, 0.55)], [0.75 * s, 0.75 * s, 0.68 * s, 0.45 * s], 0.2, 5)
    for sg in (-1, 1):
        add(E(Q(sg * 1.55, 0.9, -0.9), (0.95, 1.6, 1.25)), 0.5)  # jowl
        add(Cone(Q(sg * 0.55, 2.35, 1.25), Q(sg * 2.05, 0.75, 1.5), 0.62 * s, 0.72 * s), 0.25)  # brow
        add(Cone(Q(sg * 1.85, 0.7, -0.05), Q(sg * 1.35, 2.9, -0.35), 0.5 * s, 0.38 * s), 0.3)  # cheekbone
        Me = R @ rot_matrix(0, -sg * 18, -sg * 40)
        sub(E(Q(sg * 1.62, 1.75, 0.68), (0.8, 0.62, 0.46), Me), 0.12)
        add(E(Q(sg * 1.42, 1.5, 0.66), (0.62, 0.5, 0.4), Me), 0.0)
        sub(E(Q(sg * 0.78, 5.35, -0.2), (0.48, 0.55, 0.4), R @ rot_matrix(0, sg * 25, 0)), 0.15)  # nostril
        add(Tube([Q(sg * 0.35, 5.35, 0.12), Q(sg * 0.85, 5.3, 0.38), Q(sg * 1.35, 4.95, 0.1)], [0.22 * s, 0.27 * s, 0.24 * s]), 0.12)
        for i in range(3):  # wrinkles up the snarling muzzle
            sub(Tube([Q(sg * 0.35, 3.6 - 0.62 * i, 1.2), Q(sg * 0.95, 3.4 - 0.62 * i, 0.75), Q(sg * 1.4, 3.0 - 0.62 * i, 0.0)], [0.13 * s] * 3), 0.12)
        for y, x, ln in ((4.55, 0.42, 0.75), (4.2, 1.0, 1.0), (3.4, 1.12, 0.75), (2.6, 1.15, 0.7)):  # upper teeth
            det.append(("add", Cone(Q(sg * x, y, -1.0), Q(sg * x, y, -1.15 - ln), 0.34 * s, pick(0.24, 0.36) * s), 0.06))
        for y, x, ln in ((4.35, 0.38, 0.65), (2.7, 1.1, 0.7), (1.9, 1.15, 0.65)):  # lower teeth
            det.append(("add", Cone(K(sg * x, y, -0.2), K(sg * x, y, 0.1 + ln), 0.34 * s, pick(0.24, 0.36) * s), 0.06))
        for c in spike(K(sg * 1.02, 3.75, -0.3), Jr @ A3(sg * 0.42, 0.1, 1), 2.5 * s, 0.46 * s, pick(0.32, 0.54), bend=-a * 0.12):
            det.append(("add", c, 0.1))
        # ear, slung under the horn, with a ring
        ed = _n(S * sg * 1.0 - a * 0.35 - U * 0.42)
        en = _n(a + ed * -(a @ ed))
        ec = Q(sg * 2.0, -0.35, 0.75)
        Me = np.column_stack([np.cross(en, ed), en, ed])
        det.append(("add", Ellipsoid(ec + ed * 1.9 * s, A3(0.85, pick(0.42, 0.5), 1.75) * s, Me), 0.2))
        det.append(("sub", Ellipsoid(ec + ed * 2.0 * s + en * 0.5 * s, A3(0.48, 0.34, 1.2) * s, Me), 0.1))
        det.append(("add", Torus(ec + ed * 3.35 * s - U * 0.5 * s, _n(np.cross(ed, U)), pick(0.95, 1.15), pick(0.33, 0.52)), 0.04))
        # horn
        H = spline([Q(sg * 1.5, -0.1, 1.65), Q(sg * 3.4, -0.5, 2.2), Q(sg * 5.4, 0.2, 2.2), Q(sg * 6.6, 2.1, 2.3), Q(sg * 6.3, 4.4, 3.3), Q(sg * 5.4, 5.9, 4.7)], 9)
        t = np.linspace(0, 1, len(H))
        r = np.interp(t, (0, 0.35, 0.75, 1), (1.36 * s, 1.18 * s, 0.68 * s, pick(0.36, 0.55)))
        det.append(("add", Tube(H, list(r + 0.12 * np.cos(t * 2 * math.pi * 17) * (t < 0.62)), exact=True), 0.25))
        for u in (0.3, 0.5):  # gold bands
            i = int(u * (len(H) - 1))
            d = _n(H[i + 1] - H[i - 1])
            det.append(("add", Cone(H[i] - d * 0.55, H[i] + d * 0.55, r[i] + 0.22), 0.0))
            for e in (-1, 1):
                det.append(("add", Torus(H[i] + d * e * (0.55 + r[i] * 0.55), d, r[i] + 0.12, pick(0.33, 0.45)), 0.05))
    det.append(("add", Torus(Q(0, 5.3, -1.0), S, 0.82 * s, pick(0.24, 0.34) * s), 0.06))  # nose ring
    return Q, R


def cloven(ops, ft, sg):
    """Cloven hoof with its sole at ft: two smooth wedge-shaped toes, steep in front, with a coronet."""
    for s2 in (-1, 1):
        Ry = rot_matrix(0, 0, s2 * 8 + sg * 12)
        c = ft + Ry @ A3(s2 * 1.5, -0.6, 0)

        def toe(X, Y, Z, c=c, Ry=Ry, s2=s2):
            dx, dy, z = X - c[0], Y - c[1], Z - c[2]
            x, y = dx * Ry[0, 0] + dy * Ry[1, 0], dx * Ry[0, 1] + dy * Ry[1, 1]
            t = np.clip(z / 3.8, 0, 1)
            x = x + s2 * 0.25 * np.clip(-y / 3.0, 0, 1)  # toes converge at the tip
            w = (1.55 - 0.22 * t) * np.clip(1.0 + 0.16 * (y + 0.4), 0.55, 1.1)  # pointed in front
            e = np.sqrt((x / w) ** 2 + ((y - 1.15 * t) / (3.1 - 1.2 * t)) ** 2)
            coronet = -0.16 * np.exp(-((z - 3.5) / 0.35) ** 2)
            return smax((e - 1) * 1.2 + coronet, np.maximum(z - 3.9, -1.0 - z), 0.35) * 0.8

        ops.append(("add", Func(toe, c - A3(3.6, 3.6, 1.2), c + A3(3.6, 3.6, 4.2)), 0.1))


def bolt(ops, tip, d, L):
    """Ballista bolt sunk at tip, its shaft running out along d for L, with three vanes."""
    d = _n(d)
    pick = config.fdm_pick
    ops.append(("add", Cone(tip - d * 2.0, tip + d * L, pick(0.55, 0.72)), 0.12))
    u, v, _ = frame(d)
    for i in range(3):
        a = 2 * math.pi * i / 3 + 0.4
        w = u * math.cos(a) + v * math.sin(a)
        ops.append(("add", Plate(tip + d * (L - 4.2), d, w, [(0, 0), (0.9, 1.7), (3.6, 1.9), (3.2, 0)], pick(0.7, 1.15), rr=0.1), 0.06))
    ops.append(("add", Torus(tip + d * (L - 4.6), d, pick(0.58, 0.75), pick(0.25, 0.36)), 0.05))


def rampart(ops, blocks, core, x0, x1, y, yaw, height, H, rng):
    """Coursed masonry wall from x0 to x1; height(x) in mm decides where the courses have broken away."""
    R0 = rot_matrix(0, 0, yaw)
    o = A3((x0 + x1) / 2, y, H)
    ch, half = 2.3, (x1 - x0) / 2
    for c in range(7):
        z = ch * (c + 0.5)
        for face in (-1, 1):
            x = -half - (2.3 if (c + (face > 0)) % 2 else 0)
            while x < half - 0.5:
                L = rng.uniform(4.2, 5.4)
                a, b = max(x, -half), min(x + L, half)
                x += L
                if b - a < 1.4 or z > height(o[0] + (a + b) / 2):
                    continue
                Rb = R0 @ rot_matrix(*rng.uniform(-1.6, 1.6, 3))
                p = o + R0 @ A3((a + b) / 2, face * 1.45 + rng.uniform(-0.12, 0.12), z)
                e = A3((b - a) / 2 - 0.12, 1.55, ch / 2 - 0.08)
                ops.append(("add", Box(p, e, 0.3, Rb), 0.0))
                blocks.append((p, e, Rb))
        for x in np.arange(-half + 1.2, half - 0.6, 1.0):  # rubble core and mortar, set back from the faces
            if z <= height(o[0] + x):
                ops.append(("add", Box(o + R0 @ A3(x, 0, z), (1.1, 2.55, ch / 2 + 0.1), 0.2, R0), 0.0))
                core.append(("add", Box(o + R0 @ A3(x, 0, z), (0.95, 2.3, ch / 2 - 0.25), 0.2, R0), 0.0))


def build(seed=1134):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    V = lambda x, y, z: A3(x, y, H + z)  # noqa: E731
    J = {"pelvis": V(0, 7.4, 17.4), "chest": V(0, 1.6, 25.0), "hump": V(0, 2.2, 31.4), "neck": V(0.2, -3.0, 26.0),
         "head": V(0.4, -8.2, 27.6), "sh": {-1: V(-9.8, 0.4, 31.2), 1: V(9.8, -0.4, 28.6)}}
    el = {-1: V(-17.0, 3.4, 34.0), 1: V(16.0, 1.6, 20.6)}
    wr = {-1: V(-16.2, -1.4, 42.4), 1: V(13.8, -7.4, 14.6)}
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 53.0), config.vox(0.18))
    # ---- body
    ops = []
    body(ops, J)
    for sg in (-1, 1):
        arm(ops, J["sh"][sg], el[sg], wr[sg])
    hock = {-1: V(-8.4, 9.8, 7.6), 1: V(7.6, 14.0, 8.0)}
    feet = {-1: V(-8.6, 5.6, 0.9), 1: V(8.0, 11.2, 0.9)}
    knee = {-1: V(-8.8, 0.8, 12.4), 1: V(8.4, 5.4, 11.8)}
    for sg in (-1, 1):
        leg(ops, V(sg * 4.0, 7.0, 16.8), knee[sg], hock[sg], feet[sg], sg)
        _muscle(ops, V(sg * 4.6, 6.6, 18.0), knee[sg] + A3(0, 0.6, 0.8), 3.3, 3.6, 0.7)  # heavier thighs and shins
        ops.append(("add", Cone(hock[sg], feet[sg] + A3(0, 0.4, 2.4), 2.0, 2.0), 0.4))
    f_r, f_l = 2.35, 2.35
    fd = {-1: _n(A3(0.1, -0.35, 1.0)), 1: _n(A3(-0.05, -0.42, -1.0))}
    fc = {sg: wr[sg] + fd[sg] * 3.2 for sg in (-1, 1)}
    fist(ops, fc[-1], fd[-1], A3(-0.25, 1.0, 0.25), f_r, 1)
    fist(ops, fc[1], fd[1], A3(0.35, -1.0, 0.35), f_l, -1)
    tail = _path(ops, [V(0, 11.4, 18.6), V(-0.4, 15.4, 16.6), V(-1.8, 18.2, 11.4), V(-4.4, 19.0, 6.4), V(-8.2, 18.0, 3.6), V(-11.6, 15.6, 2.9)],
                 [1.9, 1.4, 1.1, 1.0, 0.95, 0.95], 0.6, 8)
    aim = _n(A3(-0.12, -0.97, -0.2))
    det = []
    Q, Rh = head(ops, det, J["head"], aim, 1.5)
    f.apply_ops(ops)
    # ---- hide, scars, then the coat
    nA, nB = Noise3(4.0, seed), Noise3(0.9, seed + 1)
    idx = np.nonzero(np.abs(f.d) < 0.9)
    P = f.lo + f.h * np.stack(idx, 1)
    f.d[idx] += (0.16 * nA(*P.T) + pick(0.06, 0.03) * nB(*P.T)).astype(np.float32)

    def scar(o, d, side, ln, n, r=0.27):
        """n parallel claw scars on the surface met from o along d."""
        d = _n(d)
        side = _n(side - d * (side @ d))
        across = np.cross(d, side)
        for i in range(n):
            pts = []
            for t in np.linspace(-0.5, 0.5, 9):
                q = f.surface_point(o + side * t * ln + across * ((i - (n - 1) / 2) * 1.5 + 0.8 * t * t), d, t_max=14.0)
                if q is not None:
                    pts.append(q)
            if len(pts) > 3 and max(np.linalg.norm(np.diff(pts, axis=0), axis=1)) < 2.5:
                w = r * (0.45 + 0.55 * np.sin(np.linspace(0.3, math.pi - 0.3, len(pts))))
                f.sub(Tube(pts, list(w)), k=0.18)

    scar(J["chest"] + A3(4.2, -2, -1.0), A3(0.25, -1, -0.1), A3(1, 0, 0.8), 6.0, 3)
    scar(J["pelvis"] + A3(-2.0, -1, 4.0), A3(-0.35, -1, 0), A3(1, 0, -1.0), 5.0, 2)
    scar(J["sh"][1] + (el[1] - J["sh"][1]) * 0.35, A3(0.8, -0.8, 0.3), A3(0, 0.3, -1), 5.0, 3)
    scar(V(-6.6, 4.0, 15.0), A3(-0.6, -1, 0.1), A3(0.5, 0, 1), 4.6, 2)
    ch, hp, nk = J["chest"], J["hump"], J["neck"]
    W, Ln, am = 1.35, 3.4, 0.62
    regs = [LockFur([(hp + A3(-3.5, 0.5, 0), hp + A3(3.5, 0.5, 0), 6.0)], _n(A3(0, 0.75, -0.8)), W, Ln, am, seed),
            LockFur([(hp + A3(0, 3.5, -3), J["pelvis"] + A3(0, 3.5, 2), 5.0)], _n(A3(0, 0.15, -1)), W, Ln, am, seed + 1),
            LockFur([(hp + A3(0, -3, -1), J["head"] + A3(0, 2.6, 0.4), 4.6)], _n(A3(0, 0.3, -1)), W, Ln, am, seed + 2)]
    for i, sg in enumerate((-1, 1)):
        fa = _n(wr[sg] - el[sg])
        regs.append(LockFur([(J["sh"][sg] + A3(0, 0, 1.0), J["sh"][sg] + (el[sg] - J["sh"][sg]) * 0.2, 3.9)], _n(A3(sg * 0.8, 0.1, -0.7)), W, Ln, am, seed + 3 + i))
        regs.append(LockFur([(el[sg], el[sg] + (wr[sg] - el[sg]) * 0.62, 3.6)], fa if sg > 0 else -fa * 0.6 - UP * 0.5, 1.2, 3.0, 0.55, seed + 5 + i))
        regs.append(LockFur([(knee[sg] + (hock[sg] - knee[sg]) * 0.35, hock[sg], 2.9), (hock[sg], feet[sg] + A3(0, 0, 3.4), 2.6)], _n(A3(0, 0.25, -1)), 1.1, 2.8, 0.5, seed + 7 + i))
        regs.append(LockFur([(V(sg * 5.5, 8.6, 16.5), knee[sg] + A3(0, 2.5, 1.5), 3.4)], _n(A3(0, 0.3, -1)), 1.2, 3.0, 0.5, seed + 9 + i))
    fur_pass(f, regs, _Bare(), quiet=[(Q(0, 0.8, 0), Q(0, 5, -1), 4.0)], band=1.0)

    # free locks: mane round the neck, chest ruff, elbows, fetlocks, tail tuft, forelock
    nz = Noise3(0.55, seed + 11)

    def lock(ops_, p, d, fall, ln, w=0.8, k=0.25):
        """A lock rooted at p (outward d) that lies along fall, kept from diving into the skin."""
        n = grad(f, p)
        if fall @ n < 0.12:
            fall = _n(fall - n * (fall @ n - 0.12))
        q = spline([p - d * 0.7 - fall * 0.4, p - d * 0.05 + fall * ln * 0.35, p + d * 0.15 + fall * ln * 0.7, p + d * 0.1 + fall * ln], 3)
        r = np.interp(np.linspace(0, 1, len(q)), (0, 0.4, 1), (0.8 * w, w, pick(0.32, 0.54)))
        ops_.append(("add", Displace(Tube(q, list(r), exact=True), lambda X, Y, Z: 0.09 * nz(X, Y, Z * 0.3), 0.12), k))

    lk = []
    neck_ax = _n(J["head"] - nk)
    for ring, (t, nn, ln0) in enumerate(((0.62, 17, 3.4), (0.25, 19, 4.2), (-0.15, 19, 4.6))):
        c = nk + A3(0, 1.0, 1.0) + (J["head"] - nk) * t
        u, v, _ = frame(neck_ax)
        for j in range(nn):
            a = 2 * math.pi * (j + 0.5 * (ring % 2)) / nn
            d = u * math.cos(a) + v * math.sin(a)
            q = f.surface_point(c, d, t_max=10.0)
            if q is not None:
                low = max(0.0, -d[2])
                lock(lk, q, d, _n(-neck_ax * 0.8 * (1 - low) - UP * (0.5 + 0.6 * low) + d * 0.18), ln0 * rng.uniform(0.85, 1.15) + 1.0 * low, 0.95)
    for row in range(3):  # crest over the hump
        for x in np.linspace(-1, 1, 7 - row):
            q = f.surface_point(hp + A3(x * 5.4, -1.5 + 2.6 * row, 0), A3(0.25 * x, 0.12 * row, 1), t_max=9.0)
            if q is not None:
                lock(lk, q, _n(A3(0.25 * x, 0, 1)), _n(A3(0.3 * x, 1.0, 0.05 - 0.2 * row)), rng.uniform(3.4, 4.6), 1.0)
    for sg in (-1, 1):
        fa = _n(wr[sg] - el[sg])
        e1 = _n(np.cross(fa, A3(0.2, 0.3, 1)))
        e2 = np.cross(fa, e1)
        for t, nn in ((0.06, 9), (0.34, 10)):
            for j in range(nn):
                a = 2 * math.pi * (j + t) / nn
                d = e1 * math.cos(a) + e2 * math.sin(a)
                q = f.surface_point(el[sg] + (wr[sg] - el[sg]) * t, d, t_max=5.5)
                if q is not None:
                    fl = _n((fa if sg > 0 else -fa * 0.8) + A3(0, 0, -0.35) + d * 0.2)
                    lock(lk, q, d, fl, rng.uniform(2.4, 3.3), 0.75)
        c = feet[sg] + A3(0, 0.5, 4.3)
        for j in range(15):  # fetlocks over the hooves
            a = 2 * math.pi * j / 15
            d = A3(math.cos(a), math.sin(a), 0)
            lock(lk, c + d * 2.1, d, _n(d * 0.55 - UP), rng.uniform(2.2, 3.0), 0.8)
    dt = _n(tail[-1] - tail[-3])
    sd = _n(np.cross(dt, UP))
    for ring, (nn, back, ln, out) in enumerate(((9, 1.2, 3.4, 0.30), (7, 0.2, 4.4, 0.16), (1, 0.0, 5.2, 0.0))):  # brush at the tip, curling forward
        for j in range(nn):
            a = 2 * math.pi * (j + 0.5 * ring) / nn
            d = sd * math.cos(a) + UP * math.sin(a)
            p0 = tail[-1] - dt * back + d * (0.7 if nn > 1 else 0.0)
            q = spline([p0 - dt * 0.5, p0 + dt * ln * 0.35 + d * out * 2.4, p0 + dt * ln * 0.7 + d * out * 2.0 - A3(0, 0.35, 0), p0 + dt * ln - d * 0.25 - A3(0, 1.1, 0)], 3)
            lk.append(("add", Tube(q, list(np.interp(np.linspace(0, 1, len(q)), (0, 0.45, 1), (0.8, 0.95, pick(0.34, 0.54)))), exact=True), 0.12))
    for x in np.linspace(-1, 1, 7):  # forelock
        lock(lk, Q(x * 1.1, 0.7 - 0.3 * abs(x), 2.25), Rh[:, 2], _n(aim * 0.9 - UP * 0.25 + Rh[:, 0] * x * 0.5), rng.uniform(2.2, 3.0), 0.68)
    f.apply_ops(lk)
    for sg in (-1, 1):
        cloven(det, feet[sg] - A3(0, 0, 0.8), sg)
    f.apply_ops(det)

    # ---- armbands with studs; the loincloth under a belt
    ops = []
    for sg in (-1, 1):
        fa = _n(wr[sg] - el[sg])
        c = wr[sg] - fa * 0.6
        e1 = _n(np.cross(fa, A3(0.2, 0.3, 1)))
        e2 = np.cross(fa, e1)
        ops.append(("add", Cone(c - fa * 0.7, c + fa * 0.7, 2.95), 0.0))
        for e in (-1, 1):
            ops.append(("add", Torus(c + fa * e * 2.1, fa, 2.72, 0.5), 0.08))
        for j in range(10):
            a = 2 * math.pi * j / 10
            d = e1 * math.cos(a) + e2 * math.sin(a)
            ops += [("add", p, 0.06) for p in spike(c + d * 2.6, d, 1.35, 0.6, pick(0.36, 0.54))]
    f.apply_ops(ops)
    bc = J["pelvis"] + A3(0, -0.2, 1.4)
    tilt = rot_matrix(14, 0, 0)
    ring = []
    for a in np.linspace(0, 2 * math.pi, 49):
        d = tilt @ A3(math.sin(a), -math.cos(a), 0)
        ts = np.arange(0, 9.5, f.h * 0.5)
        v = f.sample(bc + ts[:, None] * d)
        i = np.nonzero((v[:-1] < 0) & (v[1:] >= 0))[0]
        if len(i):
            ring.append(bc + d * ts[i[0]])
    ops = []
    for y, wd, ln in ((-1, 3.1, 10.0), (1, 3.4, 8.6)):
        d = A3(0, y, 0)
        q = min(ring, key=lambda p: abs(p[0]) * 3 - y * p[1])
        ops.append(("add", _flap(q - d * 0.2, np.cross(d, UP), d, ln, wd, wd * 1.15, pick(1.15, 1.4), 0.3, 3.0, seed + y, lean=0.1, jag=pick(0.45, 0.25)), 0.25))
    for dz in (-0.75, 0, 0.75):
        ops.append(("add", Tube([p + UP * dz for p in ring], [0.85 if dz == 0 else 0.7] * len(ring)), 0.1))
    bp = min(ring, key=lambda p: p[1] + 2 * abs(p[0])) + A3(0, -0.6, 0)
    ops += [("add", Cone(bp, bp + A3(0, -0.6, 0), 1.9, 1.8), 0.08), ("add", Torus(bp + A3(0, -2.0, 0), (0, 1, 0), 1.35, 0.34), 0.06),
            ("add", Sphere(bp + A3(0, -2.1, 0), 0.85), 0.08)]
    for sg in (-1, 1):
        ops += [("add", c, 0.1) for c in spike(bp + A3(sg * 1.2, -0.8, 0.9), A3(sg, -0.15, 0.7), 2.6, 0.7, pick(0.34, 0.54), bend=A3(-sg * 0.3, 0, 0.3))]
    f.apply_ops(ops)

    # ---- ballista bolts
    ops = []
    for o, d, L in ((hp + A3(-3.4, 1.5, 0), A3(-0.35, 0.55, 1.0), 10.0), (hp + A3(3.8, 2.0, -1.0), A3(0.45, 0.95, 0.75), 9.0),
                    (J["sh"][1] + A3(0, 0, 0), A3(0.55, 0.1, 1.0), 9.0)):
        d = _n(d)
        q = f.surface_point(o, d, t_max=12.0)
        bolt(ops, q, d, L)
    f.apply_ops(ops)

    # ---- the breach
    g = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 18.0), config.vox(0.18))
    ops, blocks, core = [], [], []
    knuckle = fc[1][2] - H - 1.6 * f_l  # height of the wall under the planted fist
    rampart(ops, blocks, core, 4.8, 20.6, -11.4, 6.0, lambda x: knuckle + 0.6 if x > 9.6 else (4.8 if x > 7.4 else 2.4), H, rng)
    rampart(ops, blocks, core, -20.6, -8.6, -11.2, -5.0, lambda x: 7.4 if x < -16.5 else (5.2 if x < -13.0 else 2.6), H, rng)
    for (x, y, z), e, r in (((-3.6, -16.2, 1.2), (2.5, 1.5, 1.2), (12, -8, 34)), ((2.6, -9.0, 1.1), (2.2, 1.5, 1.15), (-10, 12, -20)),
                            ((-4.6, -9.6, 0.9), (1.7, 1.3, 1.0), (6, 14, 62)), ((14.6, 2.2, 1.1), (2.3, 1.5, 1.15), (14, 6, 50)),
                            ((-16.8, 1.6, 1.0), (2.0, 1.4, 1.1), (-10, 10, 15)), ((17.6, 10.0, 0.7), (1.4, 1.2, 0.9), (10, 20, 80)),
                            ((5.6, -18.8, 0.8), (1.5, 1.2, 0.9), (16, 6, 10)), ((1.4, -13.6, 0.6), (1.2, 0.9, 0.8), (5, 22, 70))):
        Rb = rot_matrix(*r)
        ops.append(("add", Box(V(x, y, z), e, 0.3, Rb), 0.0))
        blocks.append((V(x, y, z), A3(*e), Rb))
    g.apply_ops(ops)
    for c, e, Rb in blocks:  # chipped corners and edges
        for _ in range(3):
            sg = rng.choice([-1.0, 1.0], 3)
            sg[rng.integers(3)] = rng.uniform(-0.8, 0.8)
            g.sub(Ellipsoid(c + Rb @ (sg * e), rng.uniform(0.35, 0.85, 3), rot_matrix(*rng.uniform(0, 90, 3))), k=0.12)
    g.apply_ops(core)  # no chip may cut through the wall
    # crushed helmet and split shield of the garrison
    hc = V(-9.8, -17.0, 1.3)
    Mh = rot_matrix(20, -28, 30)
    ops = [("add", Ellipsoid(hc, (1.75, 2.0, 1.75), Mh), 0.0), ("add", Torus(hc - Mh[:, 2] * 0.5, Mh[:, 2], 1.95, pick(0.35, 0.5)), 0.1),
           ("sub", Ellipsoid(hc + Mh @ A3(0.9, 0.2, 1.7), (1.0, 0.9, 0.7), Mh), 0.15),
           ("add", Cone(hc + Mh @ A3(0, -1.9, 0.9), hc + Mh @ A3(0, -2.15, -1.2), pick(0.35, 0.5)), 0.1)]
    sc, Ms = V(12.6, -17.4, 1.6), rot_matrix(38, 0, 20)
    pts = [(-2.3, 2.6), (2.3, 2.6), (2.4, 0.4), (1.5, -1.7), (0, -3.2), (-1.5, -1.7), (-2.4, 0.4)]
    ops += [("add", Plate(sc, Ms[:, 0], Ms[:, 1], pts, pick(0.95, 1.3), rr=0.12), 0.0), ("add", Sphere(sc + Ms[:, 2] * 0.35, 0.85), 0.1)]
    ops += [("add", Cone(sc + Ms @ A3(*p, 0.35), sc + Ms @ A3(*q, 0.35), pick(0.3, 0.42)), 0.05) for p, q in zip(pts, pts[1:] + pts[:1])]
    if not config.FDM:
        ops.append(("sub", Tube([sc + Ms @ A3(-0.3, 2.9, 0.6), sc + Ms @ A3(0.4, 1.9, 0.5), sc + Ms @ A3(0.1, 1.1, 0.5)], [0.4, 0.3, 0.15]), 0.05))
    g.apply_ops(ops)
    for _ in range(26):  # rubble
        a, r_ = rng.uniform(0, 2 * math.pi), rng.uniform(5, 21.5)
        q = rng.uniform(0.5, 1.0)
        g.add(Box(V(r_ * math.cos(a), r_ * math.sin(a) - 2 if r_ < 18 else r_ * math.sin(a), 0.5), (q, q * 0.8, q * 0.8), 0.2, rot_matrix(*rng.uniform(0, 90, 3))), k=0.05)
    gi = np.nonzero(np.abs(g.d) < 0.7)
    Pg = g.lo + g.h * np.stack(gi, 1)
    g.d[gi] += (0.09 * nB(*Pg.T)).astype(np.float32)
    n2 = g.d.shape[2]  # same origin and voxel: merge the wall into the figure
    f.d[:, :, :n2] = np.minimum(f.d[:, :, :n2], g.d)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    under = np.broadcast_to(Zg < H + 0.1, f.d.shape) & np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) < R_top - 0.3, f.d.shape)
    was = f.d[under]
    f.d[under] = np.minimum(was, -f.h)  # the base is solid here: closes the gaps under the masonry while the voids are filled
    f.fill_voids()
    lo_, hi_ = int(np.ceil((H + 0.1 - f.lo[2]) / f.h)), int((H + 2.5 - f.lo[2]) / f.h)
    covered = np.repeat((f.d[:, :, lo_:hi_] < 0).any(2)[:, :, None], f.d.shape[2], 2)[under]
    f.d[under] = np.where(covered, f.d[under], was)  # keep the packing only where masonry or a hoof hides it
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(hp[2] + 4.6 - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the hump above the base top (raised fist, horns and bolts excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goristro.py",
#  "items": [
#   {"id": "detail:goristro", "name": "Goristro", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/goristro.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["ballista bolts", "broken wall", "bull head", "hooves", "horns", "hump", "scars", "shaggy mane", "tail"],
#     "gear": ["armbands", "belt", "earrings", "horn bands", "loincloth", "nose ring"],
#     "pose": ["breaking through a wall, left knuckles on the masonry, right fist raised"],
#     "race": ["goristro"],
#     "role": ["siege demon"],
#     "weapons": ["fists", "horns"]}}
#  ]}
# ///
