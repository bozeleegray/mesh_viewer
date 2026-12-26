"""Death Knight Aspirant (#1118), Medium, 25 mm base: a knight in the hour of the black oath, no longer alive and not
yet a death knight.

- Pose: down on the right knee inside a ritual circle, both gauntlets on the grip of a sword driven through the
  flagstones, the bare head lifted to whatever is answering.
- Head: the right half is still a man, gaunt, with an ear and lank hair; the left half has already gone to bare skull,
  with an ember in the socket. The edge between them is torn.
- Harness: a breastplate embossed with a ribcage, plackart, fauld over mail, laminated pauldrons (iron thorns have burst
  through the left one), couters, flared gauntlets, winged poleyns, ridged greaves, lapped sabatons.
- Oath: a chain runs from the right wrist to a ring in the floor; two souls wind up the blade from the cracks.
- Cape: from both shoulders down the back, pooled over the trailing foot, its hem in tatters.
- Base: flagstones with the circle and its runes cut in them, burning candles, the helm he has taken off, a skull.

FDM: thicker chain, thorns, souls and cape; runes, teeth and the finest relief left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design. The plate primitives (shell,
dome, lapped fingers) are those of the Death Knight; the harness, pose and head are its own.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. Heights are above the base top.
"""
import math

import numpy as np
from scipy.ndimage import map_coordinates

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, rot_matrix, smax
from detailed import bandit_kit as bk
from detailed.assassin import Sheet
from detailed.canine import _basis, _n, _smoothstep
from detailed.death_knight import _finger, _local, dome, lap, rim, shell
from detailed.folk import Torus
from detailed.loft import no_specks
from detailed.undead import Tube, ik, skull_ops, spline

META = {"name": "Death Knight Aspirant", "diam": 25.0, "size": "M", "height": 19.0, "color": (122, 120, 134)}
TAGS = {"category": "monster", "race": "death knight", "creature_type": "undead", "role": "warrior",
        "weapons": ["longsword"], "gear": ["cape", "oath chain", "helm"], "armor": "plate",
        "features": ["half skull face", "burning eye", "ribcage breastplate", "iron thorns", "tattered cape",
                     "rising souls", "ritual circle", "candles"],
        "pose": "kneeling on one knee, both hands on a sword driven into a ritual circle, head raised"}
INFO = {}
pick = config.fdm_pick
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731

# ------------------------------------------------------------------ rig
O, RT = V(0, 0.7, 7.9), rot_matrix(7, 0, 0)     # waist; the trunk leans a little over the sword
W = lambda *p: O + RT @ V(*p)  # noqa: E731
HIP = {-1: V(-1.6, 0.9, 6.7), 1: V(1.7, 0.5, 6.8)}
KNEE = {-1: V(-2.5, -0.3, 1.45), 1: V(3.5, -4.4, 7.3)}
ANK = {-1: V(-2.7, 5.2, 2.0), 1: V(3.7, -3.7, 1.35)}
TOE = _n((0.16, -1.0, 0))
SH = {s: W(s * 3.75, 0.15, 5.1) for s in (-1, 1)}
TIP = V(-0.7, -6.6, -0.3)                        # where the blade enters the floor
AX = _n(V(0.0, 0.05, 1))                         # up the sword
GUARD = 7.7                                      # height of the guard above TIP
HAND = {-1: TIP + AX * (GUARD + 4.25), 1: TIP + AX * (GUARD + 1.4)}
EL = {-1: ik(SH[-1], HAND[-1], 4.5, 4.7, V(-1, 0.25, -0.5)), 1: ik(SH[1], HAND[1], 4.5, 4.8, V(1, 0.2, -0.25))}
HC, HS = W(0.05, -0.75, 9.0), 0.9
RH = rot_matrix(-9, 0, 10)


def on(f, o, d, lift=0.0, t_max=6.0):
    """Point on the surface seen from o along d, raised by lift; None if the ray leaves without a surface."""
    d = _n(d)
    p = f.surface_point(o, d, t_max=t_max)
    return None if p is None else p + d * lift


# ------------------------------------------------------------------ harness
def _trunk(f):
    f.add(Ellipsoid(V(0, 0.8, 6.9), (2.9, 2.0, 2.0)))
    front = RT @ V(0, -1, 0)
    # mail skirt, spread over the thighs, then the fauld in three lames
    skirt = [(0, 2.5, 1.95, 1.9), (0.45, 3.2, 2.45, 2.5), (1.0, 3.75, 2.9, 3.2)]

    def mail(q, g, w):
        p = pick(0.62, 0.95)
        n = round(18 / p)
        return pick(0.1, 0.07) * np.cos(2 * math.pi * w / (1.6 * p)) * np.cos(n * g + math.pi * np.floor(w / (0.8 * p)))
    f.add(shell(V(0, 0.75, 8.0), V(0, 1.0, 3.9), (0, -1, 0), skirt, mail, edge=0.4), k=0.15)

    def lames(q, g, w):
        return pick(0.23, 0.22) * lap((w / 0.98) % 1) + 0.12 * np.exp(-(g / 0.12) ** 2)
    f.add(shell(V(0, 0.7, 8.3), V(0, 0.9, 5.4), (0, -1, 0), [(0, 2.5, 1.95, 1.85), (0.5, 3.15, 2.45, 2.4), (1.0, 3.6, 2.8, 2.95)], lames, edge=0.3), k=0.05)

    # breastplate embossed with a ribcage: ribs falling away from a raised sternum, over a plain plackart
    H = 6.5
    rows = [(0, 2.35, 1.85, 1.7), (0.16, 2.45, 2.05, 1.8), (0.4, 3.05, 2.65, 2.1), (0.6, 3.35, 2.7, 2.25), (0.78, 3.0, 2.25, 1.95), (0.9, 2.2, 1.6, 1.55), (1, 1.6, 1.3, 1.3)]

    def cage(q, g, w):
        a = np.abs(g)
        z = w + 1.05 * np.clip(a - 0.12, 0, 1.4) ** 1.15          # ribs run down and outward
        r = np.abs(((z - 2.15) / 0.82) % 1 - 0.5)
        ribs = pick(0.3, 0.2) * np.sqrt(np.clip(1 - (r / 0.34) ** 2, 0, 1))
        zone = _smoothstep(1.35, 1.2, a) * _smoothstep(1.85, 2.05, w + 0.5 * a) * _smoothstep(5.35, 5.2, z)
        st = 0.34 * np.exp(-(a / 0.13) ** 4) * _smoothstep(1.7, 2.1, w) * _smoothstep(5.5, 5.2, w)
        plack = 0.22 * _smoothstep(0.1, -0.1, w - 1.45 - 0.55 * np.exp(-(a / 0.35) ** 2))
        back = pick(0.16, 0.1) * np.abs(np.sin(3.2 * g)) * (a > 1.7) * _smoothstep(5, 4.4, w)
        return np.maximum(ribs * zone, st) + plack + back + rim(q, 0.83 - 0.03 * np.cos(g), 0.045, 0.28)
    f.add(shell(W(0, 0, 0), W(0, 0, H), front, rows, cage, edge=0.15), k=0.05)
    # belt with a plain ring buckle and a pouch
    f.add(shell(W(0, 0, -0.35), W(0, 0, 0.6), front, [(0, 2.85, 2.3, 2.2), (1, 2.8, 2.25, 2.15)],
                lambda q, g, w: 0.1 * np.sqrt(np.clip(1 - ((((g * 8 / math.pi) % 1) - 0.5) / 0.22) ** 2, 0, 1)), edge=0.14), k=0.04)
    c = W(0, -2.4, 0.12)
    f.add(Torus(c, front, 0.72, pick(0.3, 0.42)), k=0.04)
    f.add(Box(W(-2.2, -1.75, -0.75), (0.8, 0.5, 0.85), 0.25, rot_matrix(6, 0, -42)), k=0.08)
    f.add(Box(W(-2.28, -1.85, -0.4), (0.88, 0.55, 0.42), 0.2, rot_matrix(6, 0, -42)), k=0.03)
    # gorget: three lapped rings
    f.add(Cone(W(0, 0.1, 5.6), HC + V(0, 0.4, -1.2), 1.05, 1.0), k=0.2)
    f.add(shell(W(0, 0.1, 5.5), W(0, -0.15, 7.15), front, ((0, 1.9, 1.7, 1.8), (1, 1.42, 1.35, 1.45)), lambda q, g, w: 0.18 * lap(1 - (w / 0.55) % 1)), k=0.06)


def _legs(f):
    for s in (-1, 1):
        h, k, a = HIP[s], KNEE[s], ANK[s]
        fr = V(-0.1, -1, 0.1) if s < 0 else V(0.1, -0.35, 1)       # outer face of the thigh

        def cu(q, g, w):
            return rim(q, 0.72, 0.05, 0.24) - pick(0.12, 0.06) * (1 - np.abs(np.sin(3 * g))) * _smoothstep(0.75, 0.65, q)
        f.add(shell(h, k, fr, ((0, 1.75, 1.7, 1.85), (0.35, 1.65, 1.6, 1.7), (0.7, 1.3, 1.3, 1.3), (1.0, 1.12, 1.15, 1.1)), cu, keel=0.22), k=0.12)
        sf = V(0, 0, -1) if s < 0 else V(TOE[0], TOE[1], 0.0)       # the shin of the kneeling leg faces the floor

        def gr(q, g, w):
            return rim(q, 0.2, 0.045, 0.2) + rim(q, 0.92, 0.05, 0.2) - 0.14 * np.exp(-((np.abs(g) - 1.6) / 0.09) ** 2)
        f.add(shell(k, a, sf, ((0, 1.05, 1.05, 1.05), (0.2, 1.22, 1.15, 1.35), (0.42, 1.28, 1.15, 1.55), (0.75, 0.98, 0.95, 1.05), (1.0, 1.0, 1.0, 0.98)), gr, keel=0.3, keel_w=0.22), k=0.08)
        # poleyn: pointed cap, with a fluted wing on the outer side
        ax = _n((k - h) / np.linalg.norm(k - h) - 0.9 * _n(a - k)) if s > 0 else _n(V(-0.12, -1, 0.15))
        f.add(dome(k + ax * 0.2, ax, (0, 0, 1.0) if s < 0 else (0, -0.3, 1.0), (1.4, 1.5, 1.45), lames=2, step=0.26, th0=0.7, th1=1.7, ridge=0.1), k=0.06)
        f.add(Cone(k + ax * 1.2, k + ax * 2.05, 0.6, pick(0.34, 0.54)), k=0.2)
        o = V(s, 0, 0)
        for g in (-0.8, 0, 0.8):
            e = _n(-ax * math.cos(g) + np.cross(ax, o) * math.sin(g))
            p = k + o * 1.1 - ax * 0.1
            f.add(Cone(p, p + e * 1.4 + o * 0.35, pick(0.44, 0.54), pick(0.33, 0.53)), k=0.22)
    # planted foot: sabaton lapped along the foot to a pointed toe
    a, t = ANK[1], TOE

    def sab(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - a[0], Y - a[1], Z)
        q, u = X * t[0] + Y * t[1], X * t[1] - Y * t[0]
        w = np.interp(q, (-1.3, -0.6, 0.6, 1.9, 2.9, 3.9), (0.6, 0.95, 1.0, 1.12, 0.8, 0.12))
        hh = np.interp(q, (-1.3, -0.4, 0.8, 1.8, 2.8, 3.9), (1.2, 1.55, 1.45, 0.98, 0.72, 0.42))
        hh = hh + pick(0.18, 0.14) * lap(1 - (q / 0.62) % 1) * _smoothstep(0.3, 0.7, q) * _smoothstep(3.4, 3.1, q)
        kk = np.sqrt((u / np.maximum(w, 0.1)) ** 2 + np.maximum(Z, 0) ** 2 / hh ** 2)
        return smax(smax((kk - 1) * np.minimum(w, hh) * 0.8, -1.35 - q, 0.3), -0.35 - Z, 0.1)
    f.add(Func(sab, a + (-4.4, -4.4, -a[2] - 0.4), a + (4.4, 3.0, -a[2] + 2.0)), k=0.08)
    # trailing foot: up on its toes behind, heel in the air
    a = ANK[-1]
    f.add(Ellipsoid(a + V(0, 0.55, 0.25), (1.05, 0.95, 1.2)), k=0.25)
    f.add(Cone(a + V(0, 1.0, 0.5), a + V(-0.05, 1.35, -1.2), 0.85, 0.95), k=0.2)
    f.add(Cone(a + V(-0.05, 1.2, -1.3), a + V(-0.1, -0.1, -1.55), 0.8, 0.5), k=0.15)


def _tasset(f):
    """Plate hinged to the fauld, lying along the raised thigh."""
    n = _n(KNEE[1] - HIP[1])
    up = _n(UP - n * n[2])
    sd = np.cross(n, up)
    for j in range(3):
        c = HIP[1] + n * (1.35 + 0.92 * j) + up * (1.72 - 0.06 * j)
        R = np.stack([sd, up, n], 1) @ rot_matrix(-7, 0, 0)

        def plate(X, Y, Z, c=c, R=R, j=j):
            u, v, q = _local(X, Y, Z, c, R)
            bow = v + 0.17 * u * u - 0.2 * np.exp(-(u / 0.3) ** 2)
            d = smax(np.abs(bow) * 0.93 - pick(0.42, 0.56), smax(np.abs(u) - 1.6 + 0.06 * j, np.abs(q) - 0.62 + (0.2 * u * u if j == 2 else 0), 0.25), 0.12)
            return np.minimum(d * 0.85, np.maximum(np.hypot(np.abs(u) - 1.1, q - 0.05) - 0.32, bow - 0.58))
        f.add(Func(plate, c - 2.3, c + 2.3), k=0.05)


def _arms(f):
    for s in (-1, 1):
        sh, e, h = SH[s], EL[s], HAND[s]
        wr = e + (h - e) * 0.78
        out = _n((s, -0.2, 0.3))
        f.add(Cone(sh, e, 1.15, 1.0), k=0.2)

        def mail(q, g, w):
            p = pick(0.62, 0.95)
            return pick(0.09, 0.07) * np.cos(2 * math.pi * w / p) * np.cos(np.round(7.5 / p) * g + math.pi * np.floor(w / p))
        f.add(shell(sh, e, out, ((0.2, 1.2, 1.2, 1.2), (1.0, 1.05, 1.05, 1.05)), mail), k=0.05)
        f.add(shell(sh, e, out, ((0.5, 1.32, 1.32, 1.32), (0.8, 1.18, 1.18, 1.18)), lambda q, g, w: rim(q, 0.55, 0.05, 0.16) + rim(q, 0.76, 0.05, 0.16), keel=0.15), k=0.04)
        bd = _n(_n(e - sh) - _n(h - e))
        f.add(dome(e + bd * 0.1, bd, (0, 0, 1.0), (1.3, 1.3, 1.35), lames=1, step=0.18, th0=0.85, th1=1.75, ridge=0.12), k=0.06)
        f.add(Cone(e + bd * 1.0, e + bd * 1.95, 0.58, pick(0.34, 0.54)), k=0.15)
        f.add(shell(e, wr, out, ((0.1, 1.0, 1.0, 1.0), (0.4, 1.08, 1.08, 1.05), (1.0, 0.78, 0.78, 0.78)),
                    lambda q, g, w: rim(q, 0.3, 0.05, 0.18) - pick(0.1, 0.05) * (1 - np.abs(np.sin(2.5 * g))), keel=0.2), k=0.06)
        f.add(shell(e, wr, out, ((0.5, 1.36, 1.36, 1.3), (0.76, 1.0, 1.0, 0.98), (1.0, 0.84, 0.84, 0.84)),
                    lambda q, g, w: rim(q, 0.56, 0.06, 0.14) - pick(0.12, 0.06) * (1 - np.abs(np.sin(4 * g))) * _smoothstep(1.0, 0.8, q), keel=0.12, edge=0.3), k=0.04)


def _pauldrons(f):
    for s in (-1, 1):
        up = _n((s * 0.75, -0.12, 0.8))
        c = SH[s] + (s * 0.1, -0.05, 0.1)
        f.add(dome(c, up, (0, -1.0, 0), (2.05, 2.2, 1.75), lames=pick(3, 2), step=0.25, th0=0.55, th1=1.95), k=0.05)
        if s < 0:
            f.add(Ellipsoid(c + up * 1.75, (0.62, 0.62, 0.42), _basis(up, V(0, -1, 0))), k=0.08)  # the old rosette, still whole
            for g in np.arange(6) * math.pi / 3:
                f.add(Sphere(c + up * 1.62 + _basis(up, V(0, -1, 0)) @ V(0.72 * math.cos(g), 0.72 * math.sin(g), 0), pick(0.34, 0.44)), k=0.05)
            continue
        # thorns of iron grown through the plate, the metal lifted round the root of each
        for x, y, ln, r in ((-0.35, 0.1, 3.1, 0.85), (0.6, -1.25, 1.9, 0.7), (0.35, 1.35, 2.2, 0.72), (1.5, 0.45, 1.5, 0.66), (1.2, -0.75, 1.0, 0.6)):
            d = _n(up + V(0.6 * x, 0.65 * y, 0.05))
            p = c + d * 1.3
            f.add(Cone(p, p + d * ln * 0.45, r, 0.62 * r), k=0.14)
            f.add(Cone(p + d * ln * 0.4, p + d * (ln + 0.3) + V(0, 0, 0.12 * ln), 0.62 * r, pick(0.3, 0.53)), k=0.06)


# ------------------------------------------------------------------ sword, hands, chain, souls
def _sword(f):
    e = V(1.0, 0, 0)
    n = np.cross(AX, e)
    R = np.stack([e, n, AX], 1)
    P = lambda u, v, q: TIP + R @ V(u, v, q)  # noqa: E731

    def blade(X, Y, Z):
        u, v, q = _local(X, Y, Z, TIP, R)
        au = np.abs(u)
        wd = np.interp(q, (0, GUARD), (1.02, 1.2))
        th = pick(0.62, 0.76) * (1 - 0.48 * np.clip((au / wd - 0.35) / 0.65, 0, 1.2))
        ful = pick(0.2, 0.14) * _smoothstep(0.42, 0.3, au) * _smoothstep(2.2, 2.7, q)
        d = smax((np.abs(v) - th + ful) * 0.9, (au - wd) * 0.95, 0.1)
        for s, z0, r in ((-1, 3.1, 0.28), (1, 4.6, 0.22), (1, 6.4, 0.3)):   # nicks
            d = np.maximum(d, r * 1.3 - np.hypot(u - s * (wd + 0.35 * r), (q - z0) * 0.8))
        return np.maximum(d, np.maximum(q - GUARD, -0.4 - q))
    f.add(Func(blade, P(-1.5, -1.0, -0.4), P(1.5, 1.0, GUARD) + V(0, 0.2, 0.1)), k=0.02)
    # guard: two arms with finger-bone ends, a small skull at the crossing
    for s in (-1, 1):
        q = spline([P(0, 0, GUARD), P(s * 1.4, 0, GUARD + 0.05), P(s * 2.6, 0, GUARD - 0.35)], 5)
        f.add(Tube(q, list(np.linspace(0.6, pick(0.42, 0.56), len(q)))), k=0.08)
        f.add(Sphere(q[-1], pick(0.56, 0.66)), k=0.06)
        f.add(Sphere(P(s * 1.45, 0, GUARD + 0.05), pick(0.56, 0.64)), k=0.06)
    c = P(0, -0.45, GUARD - 0.05)
    f.add(Ellipsoid(c + V(0, 0, 0.12), (0.85, 0.75, 0.75)), k=0.08)
    f.add(Ellipsoid(c + V(0, -0.2, -0.5), (0.52, 0.52, 0.45)), k=0.12)
    for s in (-1, 1):
        f.sub(Sphere(c + V(s * 0.34, -0.72, 0.05), 0.24), k=0.05)
    top = GUARD + 5.35
    f.add(Cone(P(0, 0, GUARD), P(0, 0, top), pick(0.52, 0.56)), k=0.03)
    f.add(Torus(P(0, 0, top + 0.05), AX, 0.42, 0.32), k=0.05)
    f.add(Ellipsoid(P(0, 0, top + 0.8), (0.95, 0.72, 0.85), R), k=0.06)
    f.add(Torus(P(0, -0.55, top + 0.8), V(0, -1, 0), 0.45, pick(0.2, 0.3)), k=0.04)

    for s in (-1, 1):  # gauntlets: back of the hand outward and forward, plated fingers round the grip
        h, el = HAND[s], EL[s]
        fo = _n(h - el)
        b = V(s * 1.0, -0.3, 0.0)
        bck = _n(b - AX * (b @ AX))
        ft = np.cross(AX, bck)
        ft = ft if ft @ fo > 0 else -ft
        f.add(Ellipsoid(h + bck * 0.8 - ft * 0.4, (0.58, 1.05, 1.1), np.stack([bck, ft, AX], 1)), k=0.15)
        f.add(Cone(el + (h - el) * 0.74, h + bck * 0.7 - ft * 0.55, 0.78, 0.72), k=0.2)
        for i in range(4):
            z = 0.88 - 0.58 * i
            q = [h + AX * z + bck * (0.88 * math.cos(g)) + ft * (0.95 * math.sin(g)) for g in (0.3, 1.25, 2.25, 3.2)]
            f.apply_ops(_finger(q, pick(0.33, 0.42)))
        f.apply_ops(_finger([h + AX * 0.85 - ft * 0.7 + bck * 0.3, h + AX * 0.95 - ft * 0.88 - bck * 0.45, h + AX * 0.55 - bck * 1.0], pick(0.36, 0.5)))
    return P


def _chain(f, pts, pitch=1.02):
    """Links along a spline, each a stretched ring turned a quarter turn from the one before."""
    Q = np.array(spline(pts, 30))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    n = max(2, int(round(s[-1] / pitch)))
    P = np.stack([np.interp(np.linspace(0, s[-1], n + 1), s, Q[:, i]) for i in range(3)], 1)
    r = pick(0.3, 0.5)
    for i in range(n):
        a, b = P[i], P[i + 1]
        d = _n(b - a)
        side = _n(np.cross(d, V(0.3, 0.9, 0.2)))
        side = side if i % 2 else np.cross(d, side)
        m, ln = (a + b) / 2, np.linalg.norm(b - a) * 0.5 + 0.12
        g = np.linspace(0, 2 * math.pi, 17)
        q = [m + d * ln * math.cos(x) + side * pick(0.42, 0.3) * math.sin(x) for x in g]
        f.add(Tube(q, [r] * 17), k=0.03)


def _oath(f):
    e, h = EL[-1], HAND[-1]
    d = _n(h - e)
    w = e + (h - e) * 0.72
    u = _n(np.cross(d, UP))
    v = np.cross(u, d)
    ring = [w + (u * math.cos(g) + v * math.sin(g)) * 1.12 + d * 0.12 * math.sin(g) for g in np.linspace(0, 2 * math.pi, 14)]
    _chain(f, ring, pitch=0.95)
    lo = w - v * 1.12 * (1 if v[2] > 0 else -1)
    _chain(f, [lo, lo + V(-0.25, -0.1, -2.6), V(-4.6, -6.2, 3.0), V(-5.0, -7.0, 0.75), V(-5.4, -8.2, 0.55)])
    c = V(-5.5, -8.7, 0.35)     # ring bolted to the floor
    f.add(Box(c + V(0, 0, 0.0), (0.95, 0.8, 0.45), 0.15, rot_matrix(0, 0, 25)), k=0.05)
    f.add(Torus(c + V(0, 0, 0.75), _n(V(0.5, -1, 0.2)), 0.62, pick(0.32, 0.46)), k=0.05)


def _souls(f):
    """Two souls winding up the blade from the cracked floor: a thin tail, a swelling body, a wailing face in a ragged hood."""
    c = TIP + V(0, 0, 0.2)
    for turn, end, top, s in ((7.6, -1.75, 4.9, 1.0), (4.4, -0.45, 2.7, 0.9)):
        t = np.linspace(0, 1, 60)
        a = end - turn * (1 - t)
        rr = 1.75 - 0.15 * t
        q = [c + V(r * math.cos(x), 0.9 * r * math.sin(x), -0.1 + top * u ** 1.1) for r, x, u in zip(rr, a, t)]
        f.add(Tube(q, list(np.interp(t, (0, 0.5, 0.85, 1), (pick(0.36, 0.54), pick(0.42, 0.56), 0.62 * s, 0.8 * s)))), k=0.12)
        for i in (14, 28, 42, 54):                      # held to the blade
            f.add(Cone(q[i], V(c[0] + np.clip(q[i][0] - c[0], -0.7, 0.7), c[1], q[i][2]), pick(0.4, 0.55)), k=0.15)
        p, d = q[-1], _n(q[-1] - q[-3])
        out = _n(V(math.cos(end), math.sin(end) - 0.4, 0.12))
        R = _basis(_n(UP + 0.25 * d), out)
        o = p + V(0, 0, 0.45) + out * 0.25
        E = lambda x, y, z, r, R=R, o=o, s=s: Ellipsoid(o + R @ V(x, y, z) * s, V(*r) * s, R)  # noqa: E731
        f.add(E(0, 0, 0, (0.98, 0.92, 1.25)), k=0.15)
        q = spline([o + R @ V(*w) * s for w in ((0, -0.1, 0.5), (0.1, -0.6, 1.35), (0.45, -1.3, 1.75), (0.6, -2.0, 1.6))], 5)
        f.add(Tube(q, list(np.linspace(0.8 * s, pick(0.31, 0.53), len(q)))), k=0.2)     # hood blown back to a point
        for x in (-1, 1):
            f.sub(E(x * 0.4, 0.92, 0.3, (0.27, 0.42, 0.32)), k=0.04)
        f.sub(E(0, 0.92, -0.55, (0.27, 0.45, 0.46)), k=0.04)


# ------------------------------------------------------------------ head
class Sampled(Func):
    """A finished field as a primitive."""

    def __init__(self, g):
        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            c = np.stack([(q.ravel() - lo) / g.h for q, lo in zip((X, Y, Z), g.lo)])
            return map_coordinates(g.d, c, order=1, mode="nearest").reshape(X.shape)
        super().__init__(fn, g.lo + 0.4, g.lo + g.h * (g.n - 1) - 0.4)


def _scalp(X, Y, Z):
    """Hair lying close to the skull on the living side and over the back of the head."""
    x, y, z = (q / HS for q in _local(X, Y, Z, HC, RH))
    d = np.sqrt((x / 2.08) ** 2 + ((y - 0.32) / 2.46) ** 2 + ((z - 0.2) / 2.34) ** 2) - 1
    line = np.maximum(x - 0.45 - 0.12 * np.sin(4 * y), 0.85 - 1.15 * (y + 1.45) - z)       # hairline: parting, temple, nape
    return smax(d * 1.9, np.maximum(line * 0.7, -1.5 - z), 0.2) * HS


def _head(f):
    P = lambda *q: HC + RH @ (V(*q) * HS)  # noqa: E731
    lo, hi = HC - 3.9, HC + 3.9
    flesh, bone = Field(lo, hi, f.h), Field(lo, hi, f.h)
    body, det, _ = bk.head_ops({"head": HC, "Rh": RH, "hs": HS}, hair=None, jaw=0.95, age=1.0)
    flesh.apply_ops(body + det)
    flesh.sub(Ellipsoid(P(-1.45, -1.75, -1.15), V(0.42, 0.5, 0.6) * HS, RH), k=0.3)      # hollow cheek
    ops, _ = skull_ops(P(0, 0.08, 0.12), RH, HS * 0.95, jaw_open=0.0, teeth=False)
    bone.apply_ops(ops)
    bone.add(Ellipsoid(P(0, -1.42, -1.75), V(0.92, 0.86, 0.62) * HS, RH), k=0.15)     # the closed rows of teeth, cut apart below
    arc = lambda g, z, e=0.0: P((0.92 + e) * math.sin(g), -1.42 - (0.86 + e) * math.cos(g), z)  # noqa: E731
    bone.sub(Tube([arc(g, -1.72) for g in np.linspace(-0.2, 1.5, 9)], [pick(0.12, 0.17)] * 9), k=0.03)
    for g in pick(np.arange(0.12, 1.4, 0.3), ()):
        bone.sub(Cone(arc(g, -1.38, 0.02), arc(g, -2.08, 0.02), 0.085), k=0.03)
    bone.add(Sphere(P(0.8, -1.55, -0.24), 0.3 * HS), k=0.03)     # ember in the socket
    X, Y, Z = flesh.grid()
    x, _, z = _local(X, Y, Z, HC, RH)
    edge = 0.08 + 0.2 * np.sin(3.1 * z + 0.6) + 0.1 * np.sin(7.3 * z)      # the torn border
    flesh.d = smax(flesh.d, (x - edge * HS).astype(np.float32), 0.12).astype(np.float32)
    flesh.d = np.minimum(flesh.d, bone.d)
    f.add(Sampled(flesh), k=0.08)
    # lank hair: from the hairline over the crown and down the back, thinning out on the dead side
    rng = np.random.default_rng(11)
    f.add(Func(lambda X, Y, Z: _scalp(X, Y, Z), HC - 2.6, HC + 2.6), k=0.08)
    n = pick(15, 8)
    for i, s in enumerate(np.linspace(-1.0, 0.3, n)):
        j = rng.uniform(-1, 1, 4)
        side = np.clip(-s * 1.7 - 0.4, 0, 1)      # 0 on the crown, 1 at the temple
        up = 0.13 * (i % 2)                       # every other lock lies over its neighbours
        q = spline([P(*p) for p in ((1.55 * s, -1.6 + 0.8 * side, 1.35 - 0.55 * side),
                                    (1.85 * s, 0.2 + 0.2 * side, 2.1 + 0.6 * up - 0.25 * s * s - 0.9 * side),
                                    (1.95 * s - up, 2.0 - 0.6 * side + up, 1.0 - 1.1 * side),
                                    (1.85 * s + 0.12 * j[0] - up, 2.35 - 0.75 * side + up, -0.9 - 0.5 * side),
                                    (2.1 * s + 0.3 * j[1], 2.6 - 0.9 * side + 0.25 * j[2], -2.5 - 0.5 * side - 0.5 * j[3]))], 6)
        f.add(Tube(q, list(np.interp(np.linspace(0, 1, len(q)), (0, 0.25, 0.75, 1), (pick(0.2, 0.5), pick(0.33, 0.55), pick(0.36, 0.56), pick(0.31, 0.54))))), k=0.04)
    return float(P(0, 0.4, 2.4)[2])


# ------------------------------------------------------------------ cape
def _cape(f):
    nu, nv = 150, 230
    u, v = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    hx, hv = zip(*((-1, 0.72), (-0.86, 0.9), (-0.74, 0.88), (-0.62, 0.64), (-0.55, 0.64), (-0.45, 0.94), (-0.25, 1.0), (-0.14, 0.8), (-0.06, 0.8),
                   (0.04, 0.98), (0.24, 0.96), (0.36, 0.56), (0.42, 0.56), (0.5, 0.92), (0.68, 0.94), (0.78, 0.7), (0.84, 0.7), (0.92, 0.88), (1, 0.76)))
    v = v * np.interp(u, hx, hv)
    M = np.array(spline([(2.0, 13.75), (3.1, 12.3), (4.2, 9.6), (5.5, 6.3), (6.9, 3.4), (8.1, 1.5), (9.3, 0.8), (10.7, 0.62)], 30))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(M, axis=0), axis=1))] / np.linalg.norm(np.diff(M, axis=0), axis=1).sum()
    T = np.gradient(M, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    y, z = np.interp(v, s, M[:, 0]), np.interp(v, s, M[:, 1])
    ny, nz = -np.interp(v, s, T[:, 1]), np.interp(v, s, T[:, 0])           # outward: back and up
    half = 3.3 + 2.7 * v ** 0.8
    x = u * half + 0.9 * np.sin(2.6 * v) * v - 0.35 * np.sin(6 * v)
    amp = pick(0.72, 0.6) * np.clip(2.2 * v, 0.1, 1) * (1 - 0.55 * _smoothstep(0.7, 0.92, v))
    fold = amp * (np.sin(9.0 * u + 2.2 * u * u + 1.7 * np.sin(3.2 * v) + 0.6) + pick(0.32, 0.0) * np.sin(21 * u + 5 * v + 1.5 * np.sin(4 * u)))
    fold = fold + 0.3 * _smoothstep(0.7, 0.9, v)
    y = y + ny * fold - (0.115 - 0.05 * v) * x * x
    z = np.maximum(z + nz * fold, 0.45)
    f.add(Sheet(np.stack([x, y, z], -1), pick(0.86, 1.3)), k=0.06)
    q = spline([SH[-1] + V(0.3, -0.7, 1.35), SH[-1] + V(0.7, 1.4, 0.9), V(-1.5, 2.15, 14.0), V(1.5, 2.15, 14.0), SH[1] + V(-0.7, 1.4, 0.9), SH[1] + V(-0.3, -0.7, 1.35)], 6)
    f.add(Tube(q, [0.62] * len(q)), k=0.2)                                  # rolled collar
    for s_ in (-1, 1):
        c = on(f, W(s_ * 1.9, 0, 4.9), V(0.1 * s_, -1, 0.25), 0.05)          # clasps
        if c is not None:
            f.add(Ellipsoid(c, (0.62, 0.42, 0.62)), k=0.06)


# ------------------------------------------------------------------ base
def _candle(f, x, y, h, r, seed):
    rng = np.random.default_rng(seed)
    f.add(shell(V(x, y, -0.3), V(x, y, h), V(0, -1, 0), ((0, r * 1.05, r * 1.05, r * 1.05), (1, r, r, r)), lambda q, g, w: 0.12 * np.exp(-((w - h - 0.15) / 0.2) ** 2), edge=0.15), k=0.12)
    f.add(Ellipsoid(V(x, y, 0.2), (r * 1.6, r * 1.5, 0.38)), k=0.15)        # wax run over the floor
    for g in np.arange(3) * 2.1 + rng.uniform(0, 2):
        o = V(math.cos(g), math.sin(g), 0) * r
        f.add(Tube([V(x, y, h - 0.2) + o * 0.9, V(x, y, h * rng.uniform(0.3, 0.7)) + o], [0.22, pick(0.3, 0.45)]), k=0.08)
    q = [V(x, y, h - 0.1), V(x, y, h + 0.35), V(x + 0.03, y, h + 0.85), V(x - 0.05, y + 0.05, h + 1.35), V(x + 0.06, y + 0.1, h + 2.0)]
    f.add(Tube(q, [0.32, 0.42, 0.56, 0.44, 0.3] if not config.FDM else [0.55, 0.56, 0.62, 0.56, 0.52]), k=0.03)


def _helm(f, c, R):
    """The great helm he has taken off, set down beside him."""
    ax, fr = R @ UP, R @ V(0, -1, 0)
    f.add(shell(c - ax * 1.7, c + ax * 2.0, fr, ((0, 1.65, 1.95, 1.8), (0.25, 1.75, 2.0, 1.85), (0.62, 1.75, 1.85, 1.85), (0.85, 1.35, 1.35, 1.45), (1, 0.55, 0.55, 0.6)),
                lambda q, g, w: rim(q, 0.045, 0.05, 0.2) + rim(q, 0.62, 0.035, 0.16), keel=0.3, keel_w=0.18, edge=0.3), k=0.05)
    p = lambda x, y, z: c + R @ V(x, y, z)  # noqa: E731
    for s in (-1, 1):       # sights, breaths
        f.sub(Box(p(s * 0.92, -1.75, 0.2), (0.66, 0.75, pick(0.24, 0.28)), 0.05, R @ rot_matrix(0, 0, s * 28)), k=0.05)
        for i in range(pick(3, 0)):
            f.sub(Cone(p(s * (0.75 + 0.05 * i), -2.3, -0.45 - 0.42 * i), p(s * 0.6, -1.5, -0.45 - 0.42 * i), 0.13), k=0.03)
    f.add(Box(p(0, -1.95, 0.0), (0.24, 0.3, 1.6), 0.1, R), k=0.05)
    f.sub(Ellipsoid(p(0, 0, -1.95), (0.95, 1.1, 0.6), R), k=0.15)           # open at the neck
    f.add(Ellipsoid(p(0, 0, 2.0), (0.42, 0.42, 0.6), R), k=0.1)


def _ground(f, seed):
    ray = np.sort(np.random.default_rng(seed).uniform(0, 2 * math.pi, 7))
    runes = []
    if not config.FDM:
        rng = np.random.default_rng(3)
        for i in range(20):
            g = 2 * math.pi * (i + 0.5) / 20
            o, t = V(math.cos(g), math.sin(g)), V(-math.sin(g), math.cos(g))
            for _ in range(3):
                a, b = rng.choice([-0.5, 0, 0.5], 2), rng.choice([-0.55, 0, 0.55], 2)
                if a[0] == a[1] and b[0] == b[1]:
                    a = (0.0, 0.0)
                    b = (-0.55, 0.55)
                runes.append((o * (9.05 + b[0]) + t * a[0], o * (9.05 + b[1]) + t * a[1]))

    def fl(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        r = np.hypot(X, Y)
        h = heightfield("flagstone", X, Y, seed) + 0.12
        for r0 in (8.0, 10.1):
            h = h - pick(0.34, 0.28) * _smoothstep(pick(0.26, 0.42), pick(0.1, 0.2), np.abs(r - r0))
        for a, b in runes:
            d = b - a
            t = np.clip(((X - a[0]) * d[0] + (Y - a[1]) * d[1]) / (d @ d), 0, 1)
            h = h - 0.28 * _smoothstep(0.2, 0.08, np.hypot(X - a[0] - t * d[0], Y - a[1] - t * d[1]))
        dx, dy = X - TIP[0], Y - TIP[1]
        q, g = np.hypot(dx, dy), np.arctan2(dy, dx) + 0.16 * np.sin(2.3 * np.hypot(dx, dy))
        for a in ray:       # cracks running out from the blade
            off = np.abs((g - a + math.pi) % (2 * math.pi) - math.pi) * q
            h = h - 0.3 * _smoothstep(pick(0.2, 0.3), 0.06, off) * _smoothstep(5.2, 3.2, q)
        return Z - np.maximum(h, 0.02) * np.clip((11.4 - r) / 0.8, 0, 1)
    f.add(Func(fl, (-12, -12, -0.7), (12, 12, 1.0)), k=0.05)
    for i, a in enumerate(ray):     # stones heaved up round the blade
        c = TIP + V(1.75 * math.cos(a + 0.35), 1.55 * math.sin(a + 0.35), 0.55)
        f.add(Box(c, (0.75, 0.6, 0.42), 0.1, rot_matrix(24 * math.sin(a), -24 * math.cos(a), 50 * a)), k=0.05)


# ------------------------------------------------------------------ build
def build(seed=1118):
    _, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 21.6), config.vox(pick(0.082, 0.085)))
    _ground(f, seed)
    _trunk(f)
    _legs(f)
    _tasset(f)
    _cape(f)
    _arms(f)
    _pauldrons(f)
    INFO["crown"] = _head(f)
    _souls(f)
    _sword(f)
    _oath(f)
    for i, (x, y, h, r) in enumerate(((8.7, 1.2, 3.3, 0.85), (7.6, 3.4, 2.1, 0.8), (9.6, -1.2, 1.5, 0.75), (-9.0, 2.3, 2.7, 0.85), (-7.7, 4.0, 1.6, 0.75))):
        _candle(f, x, y, h, r, i)
    _helm(f, V(-7.3, -2.4, 1.85), rot_matrix(0, 0, 30) @ rot_matrix(-24, 16, 0))
    ops, _ = skull_ops(V(7.7, -5.3, 1.6), rot_matrix(0, 0, 24) @ rot_matrix(-10, 8, 0), pick(0.8, 0.86), jaw_open=0, teeth=False)
    f.apply_ops(ops)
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
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Crown of the head above the base top (the thorns rise beside it)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_knight_aspirant.py",
#  "items": [
#   {"id": "detail:death_knight_aspirant", "name": "Death Knight Aspirant", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/death_knight_aspirant.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb"],
#     "features": ["burning eye", "candles", "half skull face", "iron thorns", "ribcage breastplate", "rising souls", "ritual circle", "tattered cape"],
#     "gear": ["cape", "helm", "oath chain"],
#     "pose": ["kneeling on one knee, both hands on a sword driven into a ritual circle, head raised"],
#     "race": ["death knight"],
#     "role": ["warrior"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
