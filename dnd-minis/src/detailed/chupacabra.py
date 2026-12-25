"""Chupacabra, Medium, 25 mm base: the "goat-sucker" of Latin American cryptid lore, caught at its kill in a goat pen.
It crouches over a drained nanny goat, one hand pinning her neck, and throws up its head and its quills at the lantern.

Detail pass: sculpted from scratch, no longer the human kit.
- Body: starved ribs and hip bones over a belly tight with blood, on a kangaroo's folded legs (`_leg`); pebbled skin
  with rows of larger scutes beside the backbone.
- Quills: three ranks from the crown to the tail root, longest over the shoulders, flared and swept back (`_quills`).
- Head: a long swollen skull, huge slanting eyes under a brow ridge, slit nostrils, a lipless gape of needle teeth with
  two long fangs, and the pointed tongue it drinks with (`_head`).
- Hands: three long fingers and a thumb with hooked claws (`_hand`), one sunk in the goat's neck, one raised to strike.
- Goat: on her side, legs stiff, head wrenched back, horns, beard and collar bell, two punctures in the throat (`_goat`).

Base (earth): a split-rail fence with its lower rail broken through, a prickly pear in fruit, and the three-toed tracks
of its approach.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _basis, _n, _smoothstep
from detailed.folk import Torus
from detailed.nemean_lion import _limb
from detailed.undead import Tube

META = {"name": "Chupacabra", "diam": 25.0, "size": "M", "height": 16.0, "color": (112, 116, 108)}
TAGS = {"category": "monster", "race": "chupacabra", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["quills", "big eyes", "fangs", "claws", "digitigrade legs", "tail", "dead goat", "fence", "cactus"],
        "pose": "crouched over a drained goat, one claw raised"}
HEAD_TOP = None


def _ground(R_top, seed):
    """Trodden dirt as a height above the base top; three-toed tracks lead in from the front right."""
    n1, n2, n3 = Noise2(3.4, seed), Noise2(0.9, seed + 1), Noise2(0.35, seed + 2)
    R = R_top - 0.25
    tracks = [(9.0, -3.3, 205), (7.4, -7.6, 215)]

    def top(x, y):
        z = 0.72 + 0.2 * n1(x, y) + 0.1 * n2(x, y) + 0.035 * n3(x, y)
        for cx, cy, a in tracks:
            w = 9.0
            for da in (-38, 0, 38):
                t = math.radians(a + da)
                u = (x - cx) * math.cos(t) + (y - cy) * math.sin(t)
                v = -(x - cx) * math.sin(t) + (y - cy) * math.cos(t)
                w = np.minimum(w, np.hypot(v, u - np.clip(u, 0, 1.7)) + 0.07 * np.clip(u, 0, 2))
            z = z - 0.34 * _smoothstep(0.42, 0.15, w) + 0.06 * np.exp(-((w - 0.58) / 0.16) ** 2)
        e = _smoothstep(R + 0.1, R - 1.2, np.sqrt(x * x + y * y)) ** 0.7
        return (z + 0.3) * e - 0.3
    return top


def _pebble(f, seed, amp, cell, mask=None):
    """Pebbled hide: raised grains with furrows between, laid on the surface of the whole field."""
    n1, n2 = Noise3(cell, seed), Noise3(2.4 * cell, seed + 1)
    X, Y, Z = f.grid()
    near = np.abs(f.d) < 0.5
    if mask is not None:
        near &= mask
    x, y, z = (np.broadcast_to(A, f.d.shape)[near] for A in (X, Y, Z))
    f.d[near] -= (amp * (np.abs(n1(x, y, z)) ** 0.7 * 1.5 - 0.6 + 0.5 * n2(x, y, z))).astype(np.float32)


# ------------------------------------------------------------------ creature
def _claw(f, p, d, dn, ln):
    """Hooked claw from p along d, curling toward dn."""
    r = config.fdm_pick(0.36, 0.52)
    f.add(_limb([p - d * 0.3, p + d * 0.4 * ln + dn * 0.02, p + d * 0.8 * ln + dn * 0.22 * ln, p + d * ln + dn * 0.55 * ln],
                [r, r, config.fdm_pick(0.31, 0.5), config.fdm_pick(0.25, 0.46)], 4), k=0.04)


def _hand(f, c, M, L, fan, curl, claw=1.3, thumb=1):
    """Long three-fingered hand. c: middle of the palm; M columns: fingers, side, back of the hand. The fingers start at
    the end of the palm, fan by `fan` degrees and bend toward the palm by the joint angles `curl`."""
    fw, sd, bk = M.T
    f.add(Ellipsoid(c, (1.15, 1.0, 0.52), M), k=0.3)
    r = config.fdm_pick(0.37, 0.5)
    for i, t in enumerate((-1, 0, 1)):
        a = math.radians(fan * t)
        d = fw * math.cos(a) + sd * math.sin(a)
        p = [c - fw * 0.5 + sd * 0.3 * t + bk * 0.2, c + fw * 0.75 + sd * 0.62 * t + bk * 0.12]
        ln = L * (1.0 if t == 0 else 0.87)
        ang = 0.0
        for q, da in zip((0.42, 0.33, 0.25), curl):
            ang += math.radians(da)
            p.append(p[-1] + (d * math.cos(ang) - bk * math.sin(ang)) * ln * q)
        f.add(_limb(p, [0.36, r * 1.12, r * 1.02, r * 1.0, r * 0.92], 5), k=0.12)
        for q in p[1:4]:
            f.add(Sphere(q + bk * 0.06, r * 1.17), k=0.12)  # knuckles
        e = _n(p[-1] - p[-2])
        _claw(f, p[-1], e, _n(-bk * math.cos(ang) - d * math.sin(ang)), claw)
    s = sd * thumb
    p = [c - fw * 0.5 + s * 0.5, c + fw * 0.05 + s * 1.25 - bk * 0.25, c + fw * 0.85 + s * 1.75 - bk * 0.75]
    f.add(_limb(p, [0.5, r * 1.15, r], 5), k=0.15)
    _claw(f, p[-1], _n(p[-1] - p[-2]), _n(-bk - s * 0.4), claw * 0.85)


def _leg(f, sx, P, top):
    hip, kn, hk = P(sx * 1.5, 4.0, 5.4), P(sx * 4.5, -0.5, 7.5), P(sx * 4.5, 3.9, 3.2)
    m = P(sx * 4.6, 0.4, 0.0)
    m[2] = top(m[0], m[1]) + 0.62
    f.apply_ops([("add", _limb([hip, (hip + kn) / 2 + (sx * 0.35, 0.3, 0.5), kn], [1.75, 1.7, 0.86], 6), 0.7),
                 ("add", _limb([hip + (sx * 0.5, 0.6, 0.6), (hip + kn) / 2 + (sx * 0.9, 0.2, 0.3), kn + (0, 0.3, 0)], [0.8, 0.95, 0.4], 6), 0.4),
                 ("add", Ellipsoid(kn + (0, -0.15, 0.1), (0.78, 0.85, 0.85)), 0.25),
                 ("add", _limb([kn, kn + (hk - kn) * 0.4 + (sx * 0.05, 0.1, -0.35), hk], [0.8, 0.98, 0.5], 6), 0.25),
                 ("add", _limb([kn + (hk - kn) * 0.3 + (0, 0, -0.5), hk + (0, 0.15, 0.1)], [0.5, 0.42], 3), 0.3),
                 ("add", Sphere(hk + (0, 0.2, 0.05), 0.6), 0.2),
                 ("add", _limb([hk, (hk + m) / 2 + (0, 0.2, 0.05), m], [0.55, 0.55, 0.66], 5), 0.2)])
    r = config.fdm_pick(0.42, 0.52)
    for t in (-30, 0, 30):
        a = math.radians(-90 + sx * 10 + t)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        ln = 1.0 if t == 0 else 0.86
        q = [m, m + d * 0.95 * ln + (0, 0, 0.22), m + d * 1.9 * ln]
        q[2][2] = top(q[2][0], q[2][1]) + 0.36
        f.add(_limb(q, [0.55, r * 1.15, r], 5), k=0.12)
        f.add(Sphere(q[1] + (0, 0, 0.05), r * 1.2), k=0.12)
        _claw(f, q[2] + (0, 0, 0.06), d, np.array([0, 0, -1.0]), 1.0)
    d = np.array([0, 1.0, 0])  # dewclaw
    _claw(f, m + d * 0.35 + (0, 0, 0.1), d, np.array([0, 0, -1.0]), 0.7)


def _head(f, c, M, s):
    """Local frame: -y forward, z up. Returns the local-to-world map."""
    P = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r) * s, M if R is None else M @ R)  # noqa: E731
    D = lambda x, y, z: _n(M @ np.array([x, y, z], float))  # noqa: E731
    ops = [("add", E((0, 0.75, 0.55), (1.5, 2.15, 1.35), rot_matrix(-14, 0, 0)), 0.5),  # long swollen skull
           ("add", E((0, -0.6, 0.15), (1.45, 1.35, 1.1)), 0.4),
           ("add", E((0, -1.75, -0.28), (0.92, 1.35, 0.62), rot_matrix(10, 0, 0)), 0.45),  # muzzle
           ("add", E((0, -1.25, -1.6), (0.8, 1.55, 0.42), rot_matrix(24, 0, 0)), 0.2)]  # dropped jaw
    for sx in (-1, 1):
        ops += [("add", _limb([P(sx * 1.35, 0.1, -0.1), P(sx * 1.2, -0.3, -0.75), P(sx * 0.72, -0.9, -1.35)], [0.45, 0.5, 0.36], 4), 0.25),  # cheekbone, jaw muscle
                ("add", _limb([P(sx * 0.2, -1.75, 0.45), P(sx * 0.95, -1.35, 1.05), P(sx * 1.6, -0.2, 1.35)], [0.3, 0.38, 0.3], 5), 0.25)]  # brow ridge
    f.apply_ops(ops)
    X, Y, Z = f.grid()
    o = P(0, 0.3, 0.7)
    _pebble(f, 77, 0.03, 0.27, (X - o[0]) ** 2 + (Y - o[1]) ** 2 + (Z - o[2]) ** 2 < (2.5 * s) ** 2)
    f.sub(E((0, -2.05, -1.02), (0.74, 1.5, 0.36), rot_matrix(15, 0, 0)), k=0.12)  # gape
    for sx in (-1, 1):
        # eye: a great slanting almond with a rim
        eo = P(sx * 0.95, -1.08, 0.38)
        B = _basis(D(sx * 0.75, -1.0, 0.12), D(sx * 0.55, 0.12, 1.0))
        sock, ball = np.array([0.55, 0.95, 0.5]) * s, np.array([0.47, 0.84, 0.55]) * s
        f.sub(Ellipsoid(eo + B[:, 2] * 0.42 * s, sock, B), k=0.1)
        f.add(Ellipsoid(eo + B[:, 2] * 0.12 * s, ball, B), k=0.0)
        rim = []
        for t in np.linspace(0, 2 * math.pi, 19):
            o = eo + B[:, 0] * 0.6 * s * math.cos(t) + B[:, 1] * 1.0 * s * math.sin(t)
            q = f.surface_point(o - B[:, 2] * 0.3, B[:, 2], t_max=2.0)
            rim.append(o if q is None else q)
        f.add(Tube(rim, [config.fdm_pick(0.15, 0.2)] * len(rim)), k=0.12)
        f.sub(_limb([P(sx * 0.2, -3.05, -0.05), P(sx * 0.36, -2.7, 0.25)], [0.13, 0.12], 3), k=0.05)  # slit nostril
        f.sub(Ellipsoid(P(sx * 1.5, 0.75, 0.05), np.array([0.3, 0.32, 0.45]) * s, M), k=0.12)  # earhole
        for i in range(3):  # wrinkles of the snarl
            f.sub(Tube([P(sx * 0.12, -2.2 + 0.36 * i, 0.42), P(sx * 0.6, -2.35 + 0.36 * i, 0.05)], [0.09, 0.07]), k=0.08)
    # teeth: two rows round the jaws, long fangs in front
    r0, r1 = config.fdm_pick(0.23, 0.4), config.fdm_pick(0.16, 0.36)
    n = config.fdm_pick(4, 2)
    for sx in (-1, 1):
        for i in range(n):
            q = i / max(n - 1, 1)
            up = P(sx * (0.42 + 0.3 * q), -2.62 + 1.2 * q, -0.68)
            ln = (1.05 if i == 0 else 0.5) * s
            f.add(_limb([up + D(0, 0, 1) * 0.15, up - D(0, 0, 1) * ln * 0.55, up - D(0, -0.2, 1) * ln], [r0 * (1.35 if i == 0 else 1), r0, r1], 3), k=0.04)
            lo = P(sx * (0.32 + 0.28 * q), -2.45 + 1.1 * q, -1.78 + 0.35 * q)
            f.add(_limb([lo - D(0, 0, 1) * 0.1, lo + D(0, 0.05, 1) * 0.52 * s], [r0, r1], 2), k=0.04)
    # tongue: hollow-pointed, out over the lower jaw
    f.add(_limb([P(0, -0.8, -1.05), P(0, -2.1, -1.35), P(0.05, -3.0, -1.75), P(0.22, -3.35, -2.5), P(0.3, -3.2, -3.15)],
                [0.4, 0.38, 0.36, config.fdm_pick(0.31, 0.48), config.fdm_pick(0.27, 0.46)], 5), k=0.06)
    return P


def _quills(f, line, rng):
    """Three ranks of quills along the back line [(point, outward), ...], ordered from the crown to the tail root."""
    n = len(line)
    tip = config.fdm_pick(0.27, 0.47)
    for row, off in ((0, 0.0), (-1, 0.5), (1, 0.5)):
        for i in range(n):
            q = min(i + off, n - 1)
            j = min(int(q), n - 2)
            p = line[j][0] + (line[j + 1][0] - line[j][0]) * (q - j)
            o = _n(line[j][1] + (line[j + 1][1] - line[j][1]) * (q - j))
            t = _n(line[j + 1][0] - line[j][0])  # toward the tail
            u = q / (n - 1)
            ln = (2.5 + 2.6 * math.exp(-((u - 0.36) / 0.24) ** 2) - 1.1 * u) * (0.8 if row else 1.0) * rng.uniform(0.9, 1.1)
            d = _n(o + t * 0.45 + np.array([row * 0.62, 0, 0]) + rng.normal(size=3) * 0.05)
            s = f.surface_point(p, d, t_max=3.2)
            if s is None:
                continue
            r = (0.47 if row == 0 else 0.42) * config.fdm_pick(1, 1.25)
            f.add(Sphere(s, r * 1.4), k=0.2)
            f.add(_limb([s - d * 0.4, s + d * ln * 0.45, s + d * ln * 0.95 + t * 0.16 * ln], [r, r * 0.88, tip], 5), k=0.08)


def _creature(f, P, top, rng, seed):
    # torso
    f.apply_ops([("add", _limb([P(0, 4.9, 4.9), P(0, 4.2, 7.0), P(0, 2.4, 9.0), P(0, -0.2, 10.0), P(0, -1.9, 10.9)], [1.75, 1.5, 2.1, 2.2, 1.45], 8), 0.0),
                 ("add", Ellipsoid(P(0, 0.6, 9.0), (2.45, 2.5, 2.2), rot_matrix(25, 0, 0)), 0.5),  # rib cage
                 ("add", Ellipsoid(P(0, 2.0, 6.3), (2.15, 2.1, 1.95)), 0.35),  # belly tight with blood
                 ("add", _limb([P(0, -1.2, 10.6), P(0, -2.5, 11.9), P(0.1, -3.2, 13.0)], [1.5, 1.05, 1.15], 5), 0.5)])
    for sx in (-1, 1):
        f.add(Ellipsoid(P(sx * 1.45, 4.6, 6.7), (0.5, 0.75, 0.95), rot_matrix(30, 0, 0)), k=0.3)  # hip bone
    # ribs, laid on the surface of the chest
    ribs = []
    for i in range(6):
        o = P(0, 2.7 - 0.72 * i, 8.75 + 0.32 * i)
        ax = _n(np.array([0, -1.0, 0.42]))
        for sx in (-1, 1):
            pts = []
            for a in np.linspace(35, 150, 10):
                t = math.radians(a)
                d = np.array([sx * math.sin(t), 0, 0]) + math.cos(t) * np.cross(ax, (-1.0, 0, 0)) + ax * 0.35 * (a - 35) / 115
                q = f.surface_point(o, d, t_max=4)
                if q is not None:
                    pts.append(q)
            ribs.append(Tube(pts, list(np.interp(np.linspace(0, 1, len(pts)), [0, 0.5, 1], [0.27, 0.38, 0.22]))))
    for r in ribs:
        f.add(r, k=0.18)
    # legs, arms
    for sx in (-1, 1):
        _leg(f, sx, P, top)
    arms = {-1: (P(-2.3, -0.7, 10.4), P(-5.6, -0.6, 8.4), P(-4.1, -3.4, 5.6)), 1: (P(2.3, -0.7, 10.4), P(5.6, 0.4, 9.0), P(7.2, -1.7, 11.3))}
    for sx, (a, b, c) in arms.items():
        m = (a + b) / 2
        e = _n(b - (a + c) / 2)
        f.apply_ops([("add", Ellipsoid(a, (1.15, 1.1, 1.15)), 0.5),
                     ("add", _limb([a + (-sx * 1.2, 0.9, 0.5), a + (0, 0.3, 0.4)], [0.7, 0.8], 3), 0.5),  # shoulder blade
                     ("add", _limb([a, m, b], [0.95, 0.72, 0.52], 6), 0.3),
                     ("add", _limb([a + (b - a) * 0.3 - e * 0.25, a + (b - a) * 0.6 - e * 0.28, b], [0.55, 0.55, 0.3], 4), 0.25),
                     ("add", Sphere(b + e * 0.18, 0.56), 0.18),
                     ("add", _limb([b, b + (c - b) * 0.32 + e * 0.1, c], [0.55, 0.76, 0.42], 6), 0.2)])
    # tail: lashing round over the dirt on its left
    tl = [P(0, 5.0, 5.4), P(0.2, 6.6, 3.9), P(1.6, 7.4, 1.9), P(4.2, 6.7, 1.1), P(6.6, 3.9, 0.9), P(7.7, 0.9, 1.0), P(8.9, -1.2, 1.7)]
    f.add(_limb(tl, [1.15, 0.85, 0.7, 0.62, 0.54, 0.48, config.fdm_pick(0.3, 0.5)], 7), k=0.5)
    _pebble(f, seed + 11, config.fdm_pick(0.05, 0.04), 0.27)
    # scutes in rows beside the backbone, and down the tail
    line = [P(0, -3.3, 12.6), P(0, -2.4, 11.6), P(0, -1.0, 10.6), P(0, 0.6, 9.7), P(0, 2.2, 8.8), P(0, 3.4, 7.7), P(0, 4.2, 6.6), P(0, 4.7, 5.4)]
    outw = [(0, 0.75, 0.75), (0, 0.6, 0.85), (0, 0.4, 0.95), (0, 0.45, 0.95), (0, 0.6, 0.8), (0, 0.85, 0.55), (0, 0.97, 0.3), (0, 1.0, 0.1)]
    for i in range(1, len(line)):
        for sx in (-1, 1):
            for j, t in enumerate((0.95, 1.5)):
                for u in (0.0, 0.5):
                    k = min(i, len(line) - 2)
                    p = line[k] + (line[k + 1] - line[k]) * u
                    q = f.surface_point(p, np.array(outw[i]) + (sx * t, 0, 0), t_max=3.5)
                    if q is not None:
                        f.add(Sphere(q, 0.27 - 0.04 * j), k=0.1)
    # head
    M = rot_matrix(8, -5, 14)
    s = 1.2
    hc = P(0.15, -4.0, 13.7)
    L = _head(f, hc, M, s)
    # quills
    crown = [(L(0, y, 0.9), M @ np.array([0, a, b])) for y, a, b in ((-0.55, -0.1, 1.0), (0.6, 0.35, 1.0), (1.7, 0.9, 0.7))]
    back = [(p, np.array(o)) for p, o in zip(line[1:], outw[1:])]
    dense = []
    for a, b in zip(back[:-1], back[1:]):
        dense += [a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)]
    _quills(f, crown + dense + back[-1:], rng)
    # hands: one closed over the goat's neck, one raised
    c = P(-3.6, -4.5, 4.55)
    fw, bk = _n(np.array([-0.12, -1.0, -0.12])), np.array([0, -0.1, 1.0])
    f.add(_limb([arms[-1][2], c + (0, 0.35, 0.1)], [0.45, 0.6], 4), k=0.2)
    B = _basis(bk, fw)
    _hand(f, c, np.stack([B[:, 1], -B[:, 0], B[:, 2]], 1), 2.7, 26, (18, 38, 30), thumb=1)
    w = arms[1][2]
    fw, bk = _n(np.array([0.25, -0.12, 1.0])), _n(np.array([0.25, 1.0, 0.25]))
    c = w + fw * 1.0
    B = _basis(bk, fw)
    f.add(_limb([w, c], [0.45, 0.6], 4), k=0.2)
    _hand(f, c, np.stack([B[:, 1], B[:, 0], B[:, 2]], 1), 3.2, 27, (8, 24, 26), claw=1.5, thumb=1)
    return float(L(0, 0.6, 1.95)[2])


# ------------------------------------------------------------------ goat
def _goat(g, P, top, seed):
    """A drained nanny goat on her right side: head to -x, legs toward the viewer."""
    P0 = P
    P = lambda x, y, z: P0(x + 0.9, y + 0.1, z)  # noqa: E731
    f = Field(P0(-11.4, -11.4, -0.6), P0(8.4, -1.4, 7.0), g.h)
    f.apply_ops([("add", _limb([P(-2.9, -5.5, 2.1), P(-0.2, -5.5, 2.15), P(2.6, -5.2, 2.1)], [1.95, 2.1, 1.85], 6), 0.0),
                 ("add", Ellipsoid(P(-0.1, -6.3, 1.7), (2.6, 1.7, 1.6)), 0.4),
                 ("add", Ellipsoid(P(3.4, -5.3, 2.1), (1.55, 1.75, 1.75)), 0.4),
                 ("add", Ellipsoid(P(2.9, -7.0, 1.7), (0.85, 0.75, 0.9)), 0.25),  # udder
                 ("add", _limb([P(-3.6, -5.2, 2.2), P(-5.2, -5.0, 2.3), P(-6.7, -4.9, 1.9)], [1.65, 1.2, 1.0], 6), 0.4)])
    # legs: near pair over far pair
    lr = [0.95, 0.6, 0.45, 0.47, 0.42]
    for pts, q in (([(-3.3, -6.4, 2.9), (-3.4, -8.0, 2.5), (-3.9, -9.2, 2.1), (-3.2, -10.1, 1.35), (-2.9, -10.6, 1.0)], lr),
                   ([(-3.0, -6.4, 1.2), (-2.2, -7.9, 0.95), (-1.6, -9.0, 0.95), (-1.2, -10.0, 0.95), (-0.9, -10.6, 0.95)], lr),
                   ([(3.6, -6.0, 2.8), (3.3, -7.6, 2.3), (4.8, -8.4, 1.8), (4.5, -9.4, 1.3), (4.4, -10.0, 1.1)], [1.35, 0.85, 0.5, 0.45, 0.42]),
                   ([(3.4, -6.0, 1.3), (1.9, -7.8, 1.0), (2.6, -9.0, 0.95), (2.2, -9.9, 0.95), (2.0, -10.5, 0.95)], [1.3, 0.8, 0.5, 0.45, 0.42])):
        p = [P(*a) for a in pts]
        f.add(_limb(p, q, 5), k=0.3)
        f.add(Sphere(p[2], 0.55), k=0.15)
        d = _n(p[-1] - p[-2])
        f.add(_limb([p[-1] - d * 0.15, p[-1] + d * 0.45], [0.5, 0.56], 2), k=0.05)  # hoof
        f.sub(_limb([p[-1] + d * 1.05 - (0, 0, 0.4), p[-1] + d * 1.05 + (0, 0, 0.6)], [0.16, 0.16], 2), k=0.04)
    f.add(_limb([P(4.7, -4.6, 2.5), P(5.7, -4.3, 2.2), P(6.2, -4.5, 1.3)], [0.55, 0.5, 0.32], 4), k=0.2)  # scut
    for i in range(5):  # ribs under the drained hide
        x = -2.2 + 0.85 * i
        pts = [f.surface_point(P(x, -5.6, 2.0), (0.1 * t, -math.sin(t), math.cos(t)), t_max=3.5) for t in np.linspace(-0.5, 1.3, 8)]
        f.add(Tube([p for p in pts if p is not None], [0.2] * sum(p is not None for p in pts)), k=0.22)
    # head, wrenched back
    mf, cu = _n(np.array([-0.42, -0.9, -0.03])), np.array([-0.88, 0.42, 0.2])
    B = _basis(-mf, cu)  # columns: side, crown, back of the head
    c = P(-7.6, -5.3, 1.95)
    Q = lambda fwd, up, sd: c + mf * fwd + B[:, 1] * up + B[:, 0] * sd * (1 if B[2, 0] > 0 else -1)  # noqa: E731  sd > 0: the upper side
    f.apply_ops([("add", Ellipsoid(Q(0.1, 0.25, 0), (0.98, 1.05, 1.3), B), 0.35),
                 ("add", _limb([Q(0.6, 0.0, 0), Q(2.2, -0.35, 0)], [0.85, 0.6], 4), 0.3),
                 ("add", _limb([Q(0.2, -0.6, 0), Q(1.9, -0.85, 0)], [0.55, 0.42], 4), 0.2)])
    # hide: short hair combed along the body
    n1 = Noise3(0.3, seed + 21)
    X, Y, Z = f.grid()
    near = np.abs(f.d) < 0.4
    x, y, z = (np.broadcast_to(A, f.d.shape)[near] for A in (X, Y, Z))
    f.d[near] -= (config.fdm_pick(0.11, 0.07) * n1(0.24 * x + 0.1 * z, y + 0.1 * x, z)).astype(np.float32)
    f.sub(_limb([Q(2.9, -0.5, 0.0), Q(2.1, -0.68, 0.45), Q(1.3, -0.72, 0.75)], [0.12, 0.13, 0.09], 4), k=0.04)  # mouth
    f.sub(Ellipsoid(Q(2.65, 0.0, 0.42), (0.14, 0.12, 0.24), B), k=0.04)
    e = Q(0.75, 0.4, 0.82)
    f.sub(Sphere(e, 0.42), k=0.08)
    f.add(Sphere(e - (0, 0, 0.12), 0.36), k=0.02)
    f.sub(_limb([e - mf * 0.2 + (0, 0, 0.27), e + mf * 0.2 + (0, 0, 0.27)], [0.08, 0.08], 2), k=0.02)  # slot pupil
    f.add(_limb([Q(-0.15, 0.5, 0.85), Q(-0.8, 0.35, 1.45), Q(-1.6, -0.1, 1.45)], [0.36, 0.48, config.fdm_pick(0.3, 0.48)], 5), k=0.1)  # ear
    for sd, tw in ((0.42, 0.55), (-0.42, -0.1)):  # horns
        p = [Q(0.15, 0.95, sd), Q(0.1, 1.9, sd + 0.3 * tw), Q(-0.55, 2.75, sd + 0.8 * tw), Q(-1.6, 3.1, sd + 1.3 * tw)]
        r = [0.52, 0.48, 0.4, config.fdm_pick(0.29, 0.46)]
        t = _limb(p, r, 6)
        f.add(t, k=0.08)
        S = _limb(p, r, 6).segs
        for s in S[2:-3:2]:  # growth rings
            f.add(Torus(s.a, _n(s.b - s.a), s.ra, 0.09), k=0.05)
    for i in range(3):  # beard
        f.add(_limb([Q(1.75 - 0.25 * i, -1.0, 0.1 * i), Q(1.9 - 0.3 * i, -1.4, 0.05), Q(2.0 - 0.4 * i, -1.85, -0.25)], [0.36, 0.34, config.fdm_pick(0.27, 0.46)], 4), k=0.1)
    # collar and bell, thrown forward on the dirt; punctures
    a = _n(np.array([-1.0, 0.05, -0.12]))
    cc = P(-4.05, -5.15, 2.25)
    pts = []
    B2 = _basis(a, (0, 0, 1))
    for t in np.linspace(0, 2 * math.pi, 28):
        q = f.surface_point(cc, B2[:, 0] * math.cos(t) + B2[:, 1] * math.sin(t), t_max=2.6)
        if q is not None:
            pts.append(q)
    f.add(Tube(pts, [config.fdm_pick(0.3, 0.42)] * len(pts)), k=0.04)
    b = P(-5.0, -7.6, 1.35)
    ax = _n(np.array([-0.35, -1.0, -0.2]))
    f.add(_limb([P(-4.3, -6.5, 1.9), b - ax * 0.6], [0.36, 0.36], 3), k=0.06)
    f.add(_limb([b - ax * 0.55, b + ax * 0.2, b + ax * 0.8], [0.5, 0.68, 0.9], 4), k=0.05)
    f.sub(Sphere(b + ax * 1.75, 0.72), k=0.05)
    for x, d in ((-6.8, (0, -0.5, 0.87)), (-6.7, (0, -1.0, 0.0))):  # the two fang marks, side by side
        q = f.surface_point(P(x, -5.0, 2.0), d, t_max=2.4)
        if q is not None:
            f.add(Sphere(q, 0.38), k=0.12)
            f.sub(Sphere(q + _n(d) * 0.36, 0.23), k=0.05)
    w = g._window(*[np.asarray(v) for v in (f.lo + 1e-6, f.lo + f.h * (f.n - 1) - 1e-6)])
    sl = tuple(slice(i, i + n) for i, n in zip(w[0], f.n))
    v = f.d[tuple(slice(0, s.stop - s.start) for s in (slice(*q.indices(m)) for q, m in zip(sl, g.d.shape)))]
    g.d[sl] = smin(g.d[sl], v, 0.12)


# ------------------------------------------------------------------ pen
def _split(a, b, w, t, seed, snap=0.0, up=(0, 0, 1.0)):
    """A split rail or post from a to b: half width w, half thickness t, long grain, splintered at b if snap > 0."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ln = float(np.linalg.norm(b - a))
    B = _basis(b - a, up)
    n1, n2 = Noise3(0.42, seed), Noise3(1.3, seed + 1)

    def fn(X, Y, Z):
        d = [X - a[0], Y - a[1], Z - a[2]]
        x, y, z = (B[0, i] * d[0] + B[1, i] * d[1] + B[2, i] * d[2] for i in range(3))
        x, y, z = np.broadcast_arrays(x, y, z)
        g = n1(x, y, 0.1 * z)
        side = smax(np.abs(x) - t - 0.1 * n2(x, y, 0.3 * z), np.abs(y) - w - 0.1 * n2(y, x, 0.3 * z + 9), 0.22) + 0.13 * g
        end = np.maximum(-z, z - ln + snap * config.fdm_pick(0.75, 0.4) * (0.5 + 1.1 * n1(1.4 * x + 7, 1.4 * y, 0.0 * z)))
        return smax(side, end, 0.1) * 0.75
    e = np.abs(B) @ np.array([t, w, ln / 2]) + 0.3
    return Func(fn, (a + b) / 2 - e, (a + b) / 2 + e)


def _pen(g, P, seed):
    g.add(_split(P(-6.9, 6.7, -0.3), P(-7.2, 6.8, 7.8), 0.8, 0.75, seed, up=(0.5, 1, 0)), k=0.12)
    g.add(_split(P(4.4, 9.3, -0.3), P(4.0, 9.6, 7.0), 0.75, 0.7, seed + 3, up=(-0.3, 1, 0)), k=0.12)
    g.add(_split(P(-9.0, 5.6, 5.7), P(5.6, 10.1, 5.9), 0.62, 0.52, seed + 6), k=0.05)
    g.add(_split(P(-8.7, 6.0, 2.9), P(-3.6, 7.9, 2.5), 0.62, 0.52, seed + 9, snap=0.9), k=0.05)  # broken lower rail
    g.add(_split(P(4.9, 9.6, 2.7), P(0.4, 9.2, 0.7), 0.6, 0.52, seed + 12, snap=0.9), k=0.08)
    # prickly pear
    def pad(c, r, yaw, lean, fruit=0):
        M = rot_matrix(lean, 0, 0)
        M = rot_matrix(0, 0, yaw) @ M
        th = config.fdm_pick(0.48, 0.6)
        g.add(Ellipsoid(c, (r * 0.82, th, r), M), k=0.12)
        for i in range(-3, 4):
            for j in range(-3, 4):
                u, v = (i + 0.5 * (j % 2)) * 0.62, j * 0.55
                if (u / (0.82 * r)) ** 2 + (v / r) ** 2 > 0.75:
                    continue
                w = th * math.sqrt(1 - (u / (0.82 * r)) ** 2 - (v / r) ** 2)
                for sy in (-1, 1):
                    g.add(Sphere(c + M @ np.array([u, sy * w, v]), 0.17), k=0.06)
        for i in range(fruit):
            t = (i - (fruit - 1) / 2) * 0.62
            q = c + M @ np.array([0.8 * r * math.sin(t), 0, r * math.cos(t)])
            d = M @ np.array([math.sin(t), 0, math.cos(t)])
            g.add(_limb([q - d * 0.1, q + d * 0.55], [0.36, 0.42], 2), k=0.06)
    pad(P(8.4, 5.4, 1.9), 1.75, 35, 4)
    pad(P(7.6, 5.0, 4.7), 1.5, 50, -6, 3)
    pad(P(9.1, 5.7, 4.2), 1.15, 5, 8, 2)
    rng = np.random.default_rng(seed)
    for x, y, s in ((-9.6, 2.2, 0.9), (-8.8, 3.4, 0.55), (9.9, 2.6, 0.7), (-2.4, 9.9, 0.6), (-8.6, -1.2, 0.6), (9.9, -0.6, 0.5)):
        g.add(Ellipsoid(P(x, y, 0.55), np.array([1.1, 0.85, 0.65]) * s, rot_matrix(*rng.uniform(-15, 15, 2), rng.uniform(0, 180))), k=0.12)


def build(seed=1995):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    box = ((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.5), config.vox(0.07))
    land = _ground(R_top, seed)
    top = lambda x, y: H + float(land(np.array([float(x)]), np.array([float(y)]))[0])  # noqa: E731
    f = Field(*box)
    HEAD_TOP = _creature(f, P, top, rng, seed) - H
    g = Field(*box)
    g.add(Func(lambda X, Y, Z: (Z - H - land(X, Y)) * 0.85, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 1.6)))
    _pen(g, P, seed)
    _goat(g, P, top, seed)
    f.d = smin(f.d, g.d, 0.06).astype(np.float32)
    del g
    X, Y, Z = f.grid()
    lim = np.maximum((H - 0.5) - np.broadcast_to(Z, f.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25))
    f.d = np.maximum(f.d, lim).astype(np.float32)
    f.d -= config.fdm_pick(0.04, 0.12)
    f.d = np.maximum(f.d, lim).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(0.005) if config.QUALITY == "print" else m


def measure_height(m):
    """Top of the skull above the base top (quills excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chupacabra.py",
#  "items": [
#   {"id": "detail:chupacabra", "name": "Chupacabra", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/chupacabra.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland"],
#     "features": ["big eyes", "cactus", "claws", "dead goat", "digitigrade legs", "fangs", "fence", "quills", "tail"],
#     "origin": ["latin american"],
#     "pose": ["crouched over a drained goat, one claw raised"],
#     "race": ["chupacabra"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
