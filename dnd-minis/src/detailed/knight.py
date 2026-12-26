"""Knight (#1061), Medium, 25 mm base: the last one standing in the breach of a castle wall.

- Pose: a long stride, the front knee bent, the greatsword drawn back over the right shoulder in both gauntlets for the
  one stroke that has to count. The trunk is wound up to the right; the helm looks straight at whoever comes next.
- Helm: a great helm with a brass cross on the face plate, sights and breaths; on it a twisted wreath, a crest of two
  upright wings, and the torn mantling streaming away in the wind.
- Harness: full plate under a surcoat: laminated pauldrons, couters, flared gauntlets, fluted cuisses, winged poleyns,
  ridged greaves, lapped sabatons, a mail skirt. One arrow has stuck in the left pauldron.
- Surcoat: a tower on the breast, belted, slit for the leading leg, the skirts blown back.
- Heavy crossbow slung on the back (the stat block's second weapon).
- Base: the flagstones of the wall walk, fallen masonry, spent arrows, and the knight's shield, dropped once it held too
  many of them, with the same tower.

FDM: thicker cloth, feathers, blade and shafts, coarser mail, no breaths.

SRD 5.2 (CC-BY-4.0) gives the size, hit points and weapons. The sculpt is an original design. The plate primitives
(shell, dome, lapped fingers) are those of the Death Knight, the crossbow is the Assassin's.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. Heights are above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, OpList, Sphere, rot_matrix, smax
from detailed.assassin import Sheet, crossbow
from detailed.canine import _basis, _n, _smoothstep
from detailed.death_knight import _finger, _local, dome, lap, rim, shell
from detailed.death_knight_aspirant import Sampled
from detailed.folk import Torus
from detailed.loft import no_specks
from detailed.undead import Tube, ik, spline

META = {"name": "Knight", "diam": 25.0, "size": "M", "height": 27.0, "color": (150, 156, 170)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "knight",
        "weapons": ["greatsword", "heavy crossbow"], "gear": ["surcoat", "great helm", "heater shield"], "armor": "plate",
        "features": ["winged crest", "mantling", "tower heraldry", "arrow-struck shield", "spent arrows", "fallen masonry"],
        "pose": "long stride forward, greatsword drawn back over the right shoulder in both hands"}
INFO = {}
pick = config.fdm_pick
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731

# ------------------------------------------------------------------ rig
O, RT = V(0, 0.2, 11.7), rot_matrix(0, 0, -20) @ rot_matrix(8, 0, 0)     # waist; wound up to the right
W = lambda *p: O + RT @ V(*p)  # noqa: E731
FRONT = RT @ V(0, -1, 0)
HIP = {-1: V(-1.6, 0.9, 10.4), 1: V(1.6, 0.0, 10.5)}
ANK = {-1: V(-3.9, 5.0, 1.35), 1: V(2.9, -4.3, 1.35)}
TOE = {-1: _n((-0.75, -0.75, 0)), 1: _n((0.12, -1.0, 0))}
KNEE = {-1: ik(HIP[-1], ANK[-1], 5.3, 5.4, V(-0.6, -1, 0.1)), 1: ik(HIP[1], ANK[1], 5.3, 5.4, V(0.2, -1, 0.3))}
SH = {s: W(s * 3.75, 0.15, 5.1) for s in (-1, 1)}
AX = _n(V(-0.26, 0.46, 0.86))                    # from the pommel to the point of the sword
HAND = {-1: V(-4.4, -3.7, 17.9)}
HAND[1] = HAND[-1] - AX * 2.75
EL = {-1: ik(SH[-1], HAND[-1], 4.5, 4.6, V(-1, 0.1, -0.35)), 1: ik(SH[1], HAND[1], 4.5, 4.9, V(0.5, -0.5, -0.9))}
GUARD, BLADE = 1.5, 14.2                         # along AX from the right hand
HC = W(0.0, -0.6, 8.75)
RH = rot_matrix(0, 0, 4) @ rot_matrix(6, 0, 0)


def tower(u, v):
    """Signed distance (roughly) to the badge: a tower with three merlons, a wider foot and a door."""
    box = lambda cx, cy, a, b: np.maximum(np.abs(u - cx) - a, np.abs(v - cy) - b)  # noqa: E731
    d = np.minimum(box(0, -0.05, 0.62, 0.95), box(0, -0.95, 0.9, 0.24))
    d = np.minimum(d, box(0, 0.75, 0.9, 0.2))
    for x in (-0.68, 0, 0.68):
        d = np.minimum(d, box(x, 1.08, 0.2, 0.26))
    door = np.where(v > -0.55, np.hypot(u, v + 0.55), np.abs(u)) - 0.25
    return np.maximum(d, -door)


# ------------------------------------------------------------------ body
def _mail(q, g, w, n=18):
    p = pick(0.62, 0.95)
    return pick(0.1, 0.07) * np.cos(2 * math.pi * w / (1.6 * p)) * np.cos(round(n / p) * g + math.pi * np.floor(w / (0.8 * p)))


def _trunk(f):
    f.add(Ellipsoid(V(0, 0.4, 10.5), (2.8, 2.0, 1.9)))
    skirt = [(0, 2.4, 1.9, 1.9), (0.45, 3.0, 2.35, 2.4), (1.0, 3.45, 2.6, 2.9)]
    f.add(shell(V(0, 0.35, 11.8), V(0, 0.5, 7.9), (0, -1, 0), skirt, _mail, edge=0.4), k=0.15)
    # surcoat over the breastplate: the fold lines hang from the shoulders into the belt, the badge stands proud
    rows = [(0, 2.4, 1.9, 1.75), (0.16, 2.5, 2.1, 1.85), (0.4, 3.05, 2.65, 2.1), (0.6, 3.35, 2.75, 2.25), (0.78, 3.0, 2.3, 1.95), (0.9, 2.2, 1.6, 1.55), (1, 1.6, 1.3, 1.3)]

    def coat(q, g, w):
        a = np.abs(g)
        d = tower(g * 2.55 / 1.12, (w - 3.75) / 1.12)
        quiet = _smoothstep(0.15, 0.7, d)
        fold = pick(0.17, 0.12) * np.sin(8.5 * g + 1.2 * np.sin(1.1 * w)) * _smoothstep(5.0, 0.6, w) * quiet
        return fold + pick(0.26, 0.26) * _smoothstep(0.07, -0.07, d) * (a < 1.2) + rim(q, 0.86 - 0.03 * np.cos(g), 0.04, 0.24)
    f.add(shell(W(0, 0, 0), W(0, 0, 6.5), FRONT, rows, coat, edge=0.15), k=0.05)
    # sword belt with a round buckle and its hanging tongue
    f.add(shell(W(0, 0, -0.5), W(0, 0, 0.55), FRONT, [(0, 3.05, 2.6, 2.55), (1, 2.95, 2.5, 2.4)],
                lambda q, g, w: 0.12 * np.sqrt(np.clip(1 - ((((g * 8 / math.pi) % 1) - 0.5) / 0.24) ** 2, 0, 1)), edge=0.14), k=0.04)
    f.add(Torus(W(0, -2.68, 0.0), FRONT, 0.7, pick(0.31, 0.44)), k=0.04)
    # gorget
    f.add(Cone(W(0, 0.1, 5.6), HC + V(0, 0.2, -1.0), 1.1, 1.1), k=0.2)
    f.add(shell(W(0, 0.1, 5.5), W(0, -0.15, 7.15), FRONT, ((0, 1.95, 1.75, 1.8), (1, 1.5, 1.4, 1.5)), lambda q, g, w: 0.18 * lap(1 - (w / 0.55) % 1)), k=0.06)


def _legs(f):
    for s in (-1, 1):
        h, k, a, t = HIP[s], KNEE[s], ANK[s], TOE[s]
        bend = _n(_n(k - h) - _n(a - k))
        fr = _n(bend + 0.4 * t)

        def cu(q, g, w):
            return rim(q, 0.72, 0.05, 0.24) - pick(0.12, 0.06) * (1 - np.abs(np.sin(3 * g))) * _smoothstep(0.75, 0.65, q)
        f.add(shell(h, k, fr, ((0, 1.75, 1.7, 1.85), (0.35, 1.65, 1.6, 1.7), (0.7, 1.3, 1.3, 1.3), (1.0, 1.12, 1.15, 1.1)), cu, keel=0.22), k=0.12)

        def gr(q, g, w):
            return rim(q, 0.2, 0.045, 0.2) + rim(q, 0.92, 0.05, 0.2) - 0.14 * np.exp(-((np.abs(g) - 1.6) / 0.09) ** 2)
        f.add(shell(k, a, t, ((0, 1.05, 1.05, 1.05), (0.2, 1.22, 1.15, 1.35), (0.42, 1.28, 1.15, 1.55), (0.75, 0.98, 0.95, 1.05), (1.0, 1.0, 1.0, 0.98)), gr, keel=0.3, keel_w=0.22), k=0.08)
        f.add(dome(k + fr * 0.2, fr, UP, (1.4, 1.5, 1.45), lames=2, step=0.26, th0=0.7, th1=1.7, ridge=0.1), k=0.06)
        f.add(Cone(k + fr * 1.2, k + fr * 1.85, 0.6, pick(0.36, 0.54)), k=0.2)
        o = _n(np.cross(t, UP)) * (1 if np.cross(t, UP)[0] * s > 0 else -1)
        for g in (-0.8, 0, 0.8):                             # fluted wing on the outer side
            e = _n(-fr * math.cos(g) + np.cross(fr, o) * math.sin(g))
            p = k + o * 1.1 - fr * 0.1
            f.add(Cone(p, p + e * 1.4 + o * 0.35, pick(0.44, 0.54), pick(0.33, 0.53)), k=0.22)

        def sab(X, Y, Z, a=a, t=t):
            X, Y, Z = np.broadcast_arrays(X - a[0], Y - a[1], Z)
            q, u = X * t[0] + Y * t[1], X * t[1] - Y * t[0]
            w = np.interp(q, (-1.3, -0.6, 0.6, 1.9, 2.9, 3.9), (0.6, 0.95, 1.0, 1.12, 0.8, 0.12))
            hh = np.interp(q, (-1.3, -0.4, 0.8, 1.8, 2.8, 3.9), (1.2, 1.55, 1.45, 0.98, 0.72, 0.42))
            hh = hh + pick(0.18, 0.14) * lap(1 - (q / 0.62) % 1) * _smoothstep(0.3, 0.7, q) * _smoothstep(3.4, 3.1, q)
            kk = np.sqrt((u / np.maximum(w, 0.1)) ** 2 + np.maximum(Z, 0) ** 2 / hh ** 2)
            return smax(smax((kk - 1) * np.minimum(w, hh) * 0.8, -1.35 - q, 0.3), -0.35 - Z, 0.1)
        f.add(Func(sab, a + (-4.4, -4.4, -a[2] - 0.4), a + (4.4, 4.4, -a[2] + 2.0)), k=0.08)


def _arms(f):
    for s in (-1, 1):
        sh, e, h = SH[s], EL[s], HAND[s]
        wr = e + (h - e) * 0.78
        bd = _n(_n(e - sh) - _n(h - e))
        out = _n(bd + V(0.4 * s, -0.1, 0.3))
        f.add(Cone(sh, e, 1.15, 1.0), k=0.2)
        f.add(shell(sh, e, out, ((0.2, 1.2, 1.2, 1.2), (1.0, 1.05, 1.05, 1.05)), lambda q, g, w: _mail(q, g, w, 7.5)), k=0.05)
        f.add(shell(sh, e, out, ((0.5, 1.32, 1.32, 1.32), (0.8, 1.18, 1.18, 1.18)), lambda q, g, w: rim(q, 0.55, 0.05, 0.16) + rim(q, 0.76, 0.05, 0.16), keel=0.15), k=0.04)
        f.add(dome(e + bd * 0.1, bd, UP, (1.3, 1.3, 1.35), lames=1, step=0.18, th0=0.85, th1=1.75, ridge=0.12), k=0.06)
        f.add(Cone(e + bd * 1.0, e + bd * 1.7, 0.58, pick(0.36, 0.54)), k=0.15)
        f.add(shell(e, wr, out, ((0.1, 1.0, 1.0, 1.0), (0.4, 1.08, 1.08, 1.05), (1.0, 0.78, 0.78, 0.78)),
                    lambda q, g, w: rim(q, 0.3, 0.05, 0.18) - pick(0.1, 0.05) * (1 - np.abs(np.sin(2.5 * g))), keel=0.2), k=0.06)
        f.add(shell(e, wr, out, ((0.5, 1.36, 1.36, 1.3), (0.76, 1.0, 1.0, 0.98), (1.0, 0.84, 0.84, 0.84)),
                    lambda q, g, w: rim(q, 0.56, 0.06, 0.14) - pick(0.12, 0.06) * (1 - np.abs(np.sin(4 * g))) * _smoothstep(1.0, 0.8, q), keel=0.12, edge=0.3), k=0.04)
        up = _n(V(s * 0.75, 0, 0.8) + 0.2 * _n(e - sh))
        up = _n(rot_matrix(0, 0, -20) @ up)
        c = sh + up * 0.05
        f.add(dome(c, up, FRONT, (2.05, 2.2, 1.75), lames=pick(3, 2), step=0.25, th0=0.55, th1=1.95), k=0.05)
        f.add(Ellipsoid(c + up * 1.75, (0.62, 0.62, 0.45), _basis(up, FRONT)), k=0.08)       # rosette
        for g in np.arange(6) * math.pi / 3:
            f.add(Sphere(c + up * 1.62 + _basis(up, FRONT) @ V(0.72 * math.cos(g), 0.72 * math.sin(g), 0), pick(0.34, 0.44)), k=0.05)


# ------------------------------------------------------------------ sword and hands
def _sword(f):
    e = _n(np.cross(AX, V(0.45, -1.0, 0)))       # across the blade: the flat is seen from the front
    e = _n(e - AX * (e @ AX))
    n = np.cross(AX, e)
    R = np.stack([e, n, AX], 1)
    o = HAND[-1] + AX * GUARD
    P = lambda u, v, q: o + R @ V(u, v, q)  # noqa: E731

    def blade(X, Y, Z):
        u, v, q = _local(X, Y, Z, o, R)
        au = np.abs(u)
        wd = np.interp(q, (0, 2.2, 2.3, BLADE - 2.4, BLADE), (0.75, 0.75, 1.1, 0.85, pick(0.0, 0.3)))
        th = pick(0.48, 0.7) * np.interp(q, (BLADE - 2.6, BLADE), (1, pick(0.6, 0.8))) * (1 - pick(0.36, 0.3) * np.clip((au / np.maximum(wd, 0.3) - 0.35) / 0.65, 0, 1.2))
        ful = pick(0.2, 0.14) * _smoothstep(0.36, 0.24, au) * _smoothstep(2.4, 3.0, q) * _smoothstep(9.6, 8.6, q)
        d = smax((np.abs(v) - th + ful) * 0.9, (au - wd) * 0.9, 0.1)
        for s, z0, r in ((-1, 6.1, 0.26), (1, 8.2, 0.3), (1, 9.4, 0.2)):        # nicks
            d = np.maximum(d, r * 1.3 - np.hypot(u - s * (wd + 0.35 * r), (q - z0) * 0.8))
        return np.maximum(d, np.maximum(q - BLADE, -q))
    c = np.stack([P(a, b, q) for a in (-1.3, 1.3) for b in (-0.9, 0.9) for q in (0, BLADE)])
    f.add(Func(blade, c.min(0), c.max(0)), k=0.02)
    for s in (-1, 1):
        f.add(Cone(P(s * 0.7, 0, 1.95), P(s * 1.45, 0, 2.45), pick(0.42, 0.54), pick(0.3, 0.52)), k=0.1)     # parrying lugs
        q = spline([P(0, 0, 0), P(s * 1.6, 0, 0.05), P(s * 3.0, 0, 0.55)], 5)
        f.add(Tube(q, list(np.linspace(0.6, pick(0.42, 0.56), len(q)))), k=0.08)
        f.add(Ellipsoid(q[-1], (0.66, 0.5, 0.6), R), k=0.06)
    f.add(Ellipsoid(P(0, 0, 0), (0.95, 0.75, 0.62), R), k=0.08)
    end = -(GUARD + 2.75 + 1.5)
    f.add(Cone(P(0, 0, 0), P(0, 0, end), pick(0.52, 0.56)), k=0.03)
    f.add(Ellipsoid(P(0, 0, end - 0.6), (0.95, 0.72, 0.9), R), k=0.06)
    f.add(Torus(P(0, 0, end + 0.15), AX, 0.45, 0.3), k=0.05)
    for s in (-1, 1):  # gauntlets: fingers running on from the forearm and round the grip
        h, el = HAND[s], EL[s]
        fo = h - el
        ft = _n(fo - AX * (fo @ AX))
        bck = np.cross(AX, ft)
        bck = bck * (1 if bck @ V(0.2 * s, -1, 0.1) > 0 else -1)
        f.add(Ellipsoid(h + bck * 0.8 - ft * 0.4, (0.58, 1.05, 1.1), np.stack([bck, ft, AX], 1) if np.linalg.det(np.stack([bck, ft, AX], 1)) > 0 else np.stack([-bck, ft, AX], 1)), k=0.15)
        f.add(Cone(el + (h - el) * 0.74, h + bck * 0.7 - ft * 0.55, 0.78, 0.72), k=0.2)
        for i in range(4):
            z = 0.88 - 0.58 * i
            q = [h + AX * z + bck * (0.88 * math.cos(g)) + ft * (0.95 * math.sin(g)) for g in (0.3, 1.25, 2.25, 3.2)]
            f.apply_ops(_finger(q, pick(0.33, 0.42)))
        f.apply_ops(_finger([h + AX * 0.85 - ft * 0.7 + bck * 0.3, h + AX * 0.95 - ft * 0.88 - bck * 0.45, h + AX * 0.55 - bck * 1.0], pick(0.36, 0.5)))


# ------------------------------------------------------------------ helm
def _helm(f):
    P = lambda x, y, z: HC + RH @ V(x, y, z)  # noqa: E731
    ax, fr = RH @ UP, RH @ V(0, -1, 0)
    f.add(shell(P(0, 0, -2.1), P(0, 0, 2.15), fr, ((0, 1.65, 2.05, 1.75), (0.22, 1.78, 2.1, 1.85), (0.6, 1.8, 1.95, 1.9), (0.84, 1.5, 1.5, 1.6), (1, 0.8, 0.8, 0.85)),
                lambda q, g, w: rim(q, 0.045, 0.05, 0.18) + rim(q, 0.72, 0.035, 0.14), keel=0.3, keel_w=0.18, edge=0.35), k=0.05)
    for s in (-1, 1):
        f.sub(Box(P(s * 0.98, -1.75, 0.45), (0.72, 0.8, pick(0.23, 0.27)), 0.05, RH @ rot_matrix(0, 0, s * 28)), k=0.04)      # sights
        for i in range(pick(3, 0)):                                                                                      # breaths
            for j in range(2):
                x = 0.62 + 0.5 * j
                f.sub(Cone(P(s * x, -2.6, -0.45 - 0.45 * i), P(s * x * 0.85, -1.45, -0.45 - 0.45 * i), 0.13), k=0.03)
    f.add(Tube([P(0, -2.32, -1.7), P(0, -2.38, -0.6), P(0, -2.28, 0.55), P(0, -2.0, 1.35)], [pick(0.3, 0.42)] * 4), k=0.04)     # cross
    g = np.linspace(-1.05, 1.05, 11)
    f.add(Tube([P(1.93 * math.sin(a), -(2.02 + 0.2 * math.exp(-(a / 0.2) ** 2)) * math.cos(a), 0.95) for a in g], [pick(0.29, 0.42)] * 11), k=0.04)
    # twisted wreath
    n = 72
    for ph in (0, math.pi):
        q = []
        for a in np.linspace(0, 2 * math.pi, n + 1):
            t = 5 * a + ph
            r = 1.32 + 0.24 * math.cos(t)
            q.append(P(r * math.sin(a), -r * math.cos(a), 1.72 + 0.24 * math.sin(t)))
        f.add(Tube(q, [0.36] * len(q)), k=0.05)
    f.add(Ellipsoid(P(0, 0, 1.9), (1.15, 1.15, 0.75), RH), k=0.1)
    # crest: two wings, each a stack of feathers fanned back from an upright leading edge
    for s in (-1, 1):
        base = P(s * 0.62, -0.1, 2.05)
        for i, (a, ln) in enumerate(((-14, 4.7), (6, 4.5), (25, 3.9), (43, 3.1), (62, 2.3))):
            t = math.radians(a)
            d = RH @ _n(V(s * (0.3 + 0.95 * max(math.sin(t), 0)), 0.75 * math.sin(t), math.cos(t)))
            bow = RH @ V(0, 1, 0) * (0.32 + 0.1 * i)
            q = spline([base, base + d * ln * 0.5 - bow * 0.35, base + d * ln + bow], 6)
            r = np.interp(np.linspace(0, 1, len(q)), (0, 0.55, 0.85, 1), (0.42, pick(0.5, 0.6), pick(0.44, 0.56), pick(0.3, 0.52)))
            f.add(Tube(q, list(r)), k=pick(0.07, 0.1))
        q = spline([base - RH @ V(0, 0.25, 0.2), base + RH @ V(s * 0.45, -0.75, 1.5), base + RH @ V(s * 0.85, -0.85, 3.0)], 6)
        f.add(Tube(q, list(np.linspace(0.6, 0.42 if not config.FDM else 0.54, len(q)))), k=0.12)
    return float(P(0, 0, 0)[2])


def _mantling(f):
    """Torn cloth from under the wreath, over the back of the helm and away to the left on the wind."""
    nu, nv = 90, 150
    u, v = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    v = v * np.interp(u, (-1, -0.8, -0.62, -0.5, -0.25, -0.08, 0.05, 0.3, 0.48, 0.6, 0.85, 1), (0.6, 0.72, 0.5, 0.5, 0.86, 0.9, 0.62, 0.98, 0.96, 0.66, 0.84, 0.7))
    c = np.array(spline([HC + V(0.0, 1.35, 1.75), HC + V(0.25, 2.1, 0.9), HC + V(0.8, 2.75, -0.5), HC + V(2.1, 3.7, -1.5), HC + V(4.0, 4.9, -1.6), HC + V(6.0, 5.6, -0.9)], 24))
    s = np.linspace(0, 1, len(c))
    C = np.stack([np.interp(v, s, c[:, i]) for i in range(3)], -1)
    # across: round the back of the helm at first, then a hanging, waving band
    wrap = np.stack([1.75 * np.sin(1.35 * u), 1.75 * (np.cos(1.35 * u) - 1), 0 * u], -1)
    band = np.stack([-0.55 * u, 0.75 * u, -1.75 * u], -1)
    m = _smoothstep(0.12, 0.6, v)[..., None]
    w = 0.42 * np.sin(6.2 * u + 5.5 * v) * np.clip(2 * v, 0, 1)
    S = C + wrap * (1 - m) + band * m + np.stack([-0.6 * w, 0.8 * w, 0.25 * w], -1)
    f.add(Sheet(S, pick(0.8, 1.25)), k=0.06)


# ------------------------------------------------------------------ surcoat skirts
def _skirt(f):
    nu, nv = 330, 130
    u, v = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    slit = 0.14                                                    # over the leading leg; g runs to the left from the front
    lo, hi = slit + 0.12 + 0.55 * v ** 0.8, slit + 2 * math.pi - 0.12 - 0.5 * v ** 0.8
    g = lo + (hi - lo) * u
    hem = 1 - 0.05 * np.sin(5 * g + 1) - 0.12 * np.exp(-((g - 4.4) / 0.09) ** 2) - 0.10 * np.exp(-((g - 2.2) / 0.08) ** 2)
    q = v * hem
    back = 0.5 - 0.5 * np.cos(g)
    rx = np.interp(q, (0, 0.2, 0.5, 1), (2.4, 3.05, 3.55, 4.1))
    ry = np.interp(q, (0, 0.2, 0.5, 1), (1.95, 2.6, 3.2, 3.9)) + back * q * 1.9
    fold = np.sin(11 * g + 0.8 * np.sin(2 * g) + 1.1 * q) * pick(0.46, 0.42) * np.clip(1.6 * q, 0.06, 1)
    x = (rx + fold) * np.sin(g) + 1.9 * q ** 1.6 * (0.35 + 0.65 * back)            # the wind takes it back and to the left
    y = -(ry + fold) * np.cos(g) + 0.35
    z = 11.3 - (6.7 - 1.5 * back * np.clip(np.sin(g), 0, 1)) * q
    f.add(Sheet(np.stack([x, y, z], -1), pick(0.84, 1.3)), k=0.06)


# ------------------------------------------------------------------ shield, arrows, masonry
def _arrow(f, p, d, ln, head=False):
    """Arrow standing in something at p, its shaft running out along d: shaft, nock, three vanes."""
    d = _n(d)
    r = pick(0.34, 0.54)
    f.add(Cone(p - d * 0.9, p + d * ln, r), k=0.05)
    u = _n(np.cross(d, V(0.3, 0.2, 1) if abs(d[2]) < 0.9 else V(1, 0.3, 0)))
    v = np.cross(d, u)
    for i in range(3):
        a = 2 * math.pi * i / 3 + 0.4
        o = u * math.cos(a) + v * math.sin(a)
        n = np.cross(d, o)

        def vane(X, Y, Z, o=o, n=n):
            q, w, h = _local(X, Y, Z, p + d * (ln - 1.35), np.stack([d, n, o], 1))
            top = np.interp(q, (-1.1, -0.5, 0.8, 1.15), (0.3, 0.95, 1.0, 0.7))
            return smax(np.abs(w) - pick(0.31, 0.5), smax(np.abs(q) - 1.1, np.maximum(h - top, -0.2 - h), 0.1), 0.1) * 0.85
        c = p + d * (ln - 1.35)
        f.add(Func(vane, c - 1.6, c + 1.6), k=0.05)


def _shield(f):
    """Heater shield leaning against a fallen block, its tower badge and three arrows to the front."""
    n = _n(V(-0.35, -1, 0.5))
    up = _n(UP - n * n[2])
    sd = np.cross(up, n)
    c = V(-6.1, -5.6, 3.15)
    R = np.stack([sd, n, up], 1)
    if np.linalg.det(R) < 0:
        R[:, 0] *= -1

    def fn(X, Y, Z):
        u, w, v = _local(X, Y, Z, c, R)
        au = np.abs(u)
        half = 2.65 * np.sqrt(np.clip(1 - np.clip((0.6 - v) / 4.35, 0, 1) ** 1.75, 0, 1))
        e = np.maximum((au - half) * np.interp(v, (-3.8, -2.4, 0.5), (0.45, 0.7, 1)), v - 2.75)
        k = w + 0.075 * u * u
        rel = pick(0.26, 0.24) * _smoothstep(-0.62, -0.5, e) + 0.24 * _smoothstep(0.07, -0.07, tower(u / 1.28, (v - 0.55) / 1.28))
        return smax(np.maximum(k - 0.42 - rel, -k - pick(0.4, 0.6)) * 0.9, e, 0.15)
    f.add(Func(fn, c - 4.4, c + 4.4), k=0.04)
    P = lambda u, v: c + R @ V(u, 0.3 - 0.075 * u * u, v)  # noqa: E731
    _arrow(f, P(1.75, 1.75), n + V(0.25, 0.1, 0.3), 3.3)
    _arrow(f, P(-0.5, -2.35), n + V(-0.35, 0.2, 0.55), 3.0)
    f.add(Cone(P(-1.7, 1.7), P(-1.7, 1.7) + n * 1.5 + V(0, 0, 0.2), pick(0.34, 0.54)), k=0.05)         # snapped shaft


def _block(f, c, e, R, seed):
    """Dressed stone with chipped edges."""
    rng = np.random.default_rng(seed)
    o = OpList()
    o.add(Box(c, e, 0.18, R), 0.05)
    for _ in range(7):
        s = rng.choice([-1, 1], 3).astype(float)
        i = rng.integers(3)
        s[i] = rng.uniform(-0.8, 0.8)
        d = _n(np.where(np.arange(3) == i, 0, s) + rng.normal(size=3) * 0.2)
        o.sub(Box(c + R @ (s * e + d * 0.55), (0.75, 0.75, 0.7), 0.05, R @ rot_matrix(*rng.uniform(-50, 50, 3))), 0.05)
    g = Field(c - 4.5, c + 4.5, f.h * 1.5)
    g.apply_ops(o.ops)
    f.add(Sampled(g), k=0.06)


def _ground(f, seed):
    def fl(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        h = heightfield("flagstone", X, Y, seed) + 0.12
        return Z - np.maximum(h, 0.02) * np.clip((11.4 - np.hypot(X, Y)) / 0.8, 0, 1)
    f.add(Func(fl, (-12, -12, -0.7), (12, 12, 1.0)), k=0.05)
    _block(f, V(-6.0, -2.9, 1.2), V(1.9, 1.3, 1.6), rot_matrix(6, -7, 24), 1)          # holds up the shield
    _block(f, V(6.6, 4.6, 1.3), V(2.2, 1.6, 1.6), rot_matrix(-9, 12, 38), 2)
    _block(f, V(5.0, 7.6, 0.7), V(1.4, 1.2, 1.1), rot_matrix(14, 5, -20), 3)
    _block(f, V(8.6, 1.3, 0.5), V(1.0, 0.9, 0.8), rot_matrix(-12, 10, 15), 4)
    rng = np.random.default_rng(seed)
    for _ in range(16):
        a, r = rng.uniform(-0.3, 2.3), rng.uniform(5.5, 10.2)
        s = rng.uniform(0.35, 0.65)
        f.add(Box(V(r * math.cos(a), r * math.sin(a), 0.25 + 0.3 * s), (s, s * 0.8, s * 0.8), 0.1, rot_matrix(*rng.uniform(-40, 40, 3))), k=0.06)
    _arrow(f, V(7.4, -4.6, 0.2), V(0.12, -0.25, 1), 5.6)
    _arrow(f, V(-1.8, -8.6, 0.2), V(-0.2, -0.05, 1), 4.6)
    _arrow(f, V(-8.0, 5.6, 0.2), V(-0.12, 0.3, 1), 5.2)


# ------------------------------------------------------------------ build
def build(seed=1061):
    _, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 34.5), config.vox(pick(0.085, 0.088)))
    _ground(f, seed)
    _trunk(f)
    _legs(f)
    _skirt(f)
    _arms(f)
    bow = OpList()       # crossbow on the back, muzzle up
    crossbow(bow, W(0, 3.0, 0.2), RT @ UP, 0.98)
    f.apply_ops(bow.ops)
    INFO["helm"] = _helm(f)
    _mantling(f)
    _sword(f)
    _shield(f)
    _arrow(f, SH[1] + V(1.6, -0.6, 1.36), V(0.75, -0.9, 0.55), 3.9)
    if config.FDM:
        f.d -= 0.06      # grow every surface a little, as the roster's FDM_GROW does
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids"] = f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    INFO["dropped"] = [(round(q.volume(), 3), [round(x, 1) for x in q.bounding_box()]) for q in parts[1:]]
    print(INFO)
    if parts[1:] and parts[1].volume() > 0.05:
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Tips of the crest above the base top (the sword rises beside it)."""
    return INFO["helm"] + 6.8


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/knight.py",
#  "items": [
#   {"id": "detail:knight", "name": "Knight", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/knight.jpg", "hp": 52, "armor_class": 18, "challenge": 3.0, "stat_block": "Knight (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["ruins", "urban"],
#     "features": ["arrow-struck shield", "fallen masonry", "mantling", "spent arrows", "tower heraldry", "winged crest"],
#     "gear": ["great helm", "heater shield", "surcoat"],
#     "pose": ["long stride forward, greatsword drawn back over the right shoulder in both hands"],
#     "race": ["human"],
#     "role": ["knight"],
#     "weapons": ["greatsword", "heavy crossbow"]}}
#  ]}
# ///
