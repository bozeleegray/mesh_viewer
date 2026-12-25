"""Mind Flayer Arcanist, Medium, 25 mm base: an illithid that has taken up wizardry, to the disgust of its kin.

It stands on a low step of rock in a trailing robe. The left hand is raised with a rune ring turning round its three
fingers; the right holds a staff whose claws grip a preserved brain.

Head: a long, swollen skull with brain-like furrows, blank tilted eyes in heavy sockets, and four tentacles: the inner
pair hang over the chest and curl outward, the outer pair lift and coil.
Dress: a folded robe with a bordered panel of glyphs, crossed lapels, a medallion, a cloak with a high three-pointed
collar, shoulder plates, a sash with a sealed scroll and a purse, and wide sleeves with rolled cuffs.

Base (rocky): the step, stacks of stolen spellbooks, a candle, an open book, a skull with the crown gone, stalagmites.

No SRD stat block, so the base is engraved with the name only. Size (Medium), the Underdark and the mix of psionics and
wizardry are from the summary at https://www.aidedd.org/monster/mind-flayer-arcanist; the staff, dress, pose and scene
are original. The plain mind flayer is `mind_flayer`.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import functools
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import _Cyl
from detailed.spined_devil import GROW, _flame, _horn, _slab, _taper
from detailed.undead import Tube, spline

META = {"name": "Mind Flayer Arcanist", "diam": 25.0, "size": "M", "height": 34.0, "color": (118, 92, 132)}
TAGS = {"category": "monster", "race": "mind flayer", "creature_type": "aberration", "role": "wizard",
        "weapons": ["staff", "tentacles"], "gear": ["robe", "cloak", "scroll", "purse", "spellbooks", "candle"], "armor": "none",
        "features": ["face tentacles", "swollen skull", "blank eyes", "high collar", "rune ring", "caged brain"],
        "pose": "standing on a rock step, casting with a raised hand, staff in the other"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])
_mx = functools.partial(functools.reduce, np.maximum)
STEP = 2.6  # top of the basalt step
CY = 1.6    # axis of the figure

# height above the step, half width in x, half depth in y, shift of the centre in y
ROBE = np.array([(-0.6, 6.0, 5.6, 1.1), (0.6, 5.5, 5.1, 0.9), (4.0, 4.5, 3.9, 0.4), (9.0, 3.6, 3.0, 0.1), (14.0, 2.75, 2.3, 0.0), (17.0, 2.9, 2.3, -0.1),
                 (20.5, 3.7, 2.4, 0.0), (22.6, 3.4, 2.1, 0.1), (24.2, 1.9, 1.6, 0.0), (25.2, 1.2, 1.2, -0.2)])


_CURVES = PchipInterpolator(ROBE[:, 0], ROBE[:, 1:])


def _prof(z):
    return np.moveaxis(_CURVES(np.clip(z, ROBE[0, 0], ROBE[-1, 0])), -1, 0)


def _front(z, x=0.0, out=0.0):
    """Point on the front of the robe at height z over the step, x to the side."""
    a, b, s = _prof(z)
    return np.array([x, CY + s - b * math.sqrt(max(1 - (x / a) ** 2, 0)) - out, STEP + z])


def _grip(f, p, axis, wrist, r, s):
    """Thin fist closed round a grip of radius r at p, the palm on the wrist's side."""
    a = _n(axis)
    w = np.asarray(wrist, float) - p
    w = _n(w - a * (w @ a))
    q = np.cross(a, w)
    fr = 0.5 * s
    R = r + fr * 0.8
    f.add(Ellipsoid(p + w * (r + 0.55 * s), (0.95 * s, 0.75 * s, 1.55 * s), np.stack([q, w, a], 1)), 0.3)
    for dz, sg, a1 in ((1.05, 1, 235), (0.0, 1, 245), (-1.05, 1, 235), (0.5, -1, 130)):
        th = np.radians(np.linspace(15, a1, 14))
        f.add(Tube([p + a * dz * s + (w * math.cos(t) + q * sg * math.sin(t)) * R for t in th], _taper(fr * 1.05, fr * 0.8, 14)), 0.05)
        t = math.radians(75)
        f.add(Sphere(p + a * dz * s + (w * math.cos(t) + q * sg * math.sin(t)) * (R + 0.05), fr * 1.2), 0.08)


def _hand(f, wr, d, palm, inner, s):
    """Open hand with three very long, slightly bent, nailed fingers along d; the thumb is on the side of `inner`."""
    d = _n(d)
    n = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    q = np.cross(d, n)
    if q @ np.asarray(inner, float) < 0:
        q = -q
    f.add(Ellipsoid(wr + d * 1.2 * s, np.array((1.2, 0.62, 1.4)) * s, np.stack([q, n, d], 1)), 0.35)
    r = config.fdm_pick(0.46, 0.47)
    for off, ln, bend in ((0.85, 1.0, 0.25), (0.0, 1.16, 0.12), (-0.85, 0.98, 0.5)):
        e = _n(d + q * off * 0.42)
        b = wr + (d * 1.9 + q * off) * s
        k1 = b + e * 1.7 * ln * s
        k2 = k1 + _n(e + n * bend) * 1.4 * ln * s
        k3 = k2 + _n(e + n * bend * 2.6) * 1.2 * ln * s
        f.add(Tube([b, k1, k2, k3], [r * 1.12, r * 1.05, r, r * 0.68]), 0.1)
        for k in (k1, k2):
            f.add(Sphere(k - n * 0.04, r * 1.22), 0.06)
    b = wr + (d * 0.8 + q * 0.95) * s
    k1 = b + _n(q + n * 0.3 + d * 0.5) * 1.35 * s
    f.add(Tube([b, k1, k1 + _n(q * 0.4 + n * 0.3 + d) * 1.5 * s], [r * 1.25, r * 1.1, r * 0.85]), 0.12)


def build(seed=1145):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fdm = config.FDM
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 38.0), config.vox(config.fdm_pick(0.13, 0.135)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    V = lambda p: np.asarray(p, float) + (0, 0, H)  # noqa: E731
    n3, n1 = Noise3(2.4, seed + 1), Noise3(0.8, seed + 2)
    stone = lambda X, Y, Z: 0.18 * n3(X, Y, Z) + 0.08 * n1(X, Y, Z)  # noqa: E731

    # ---- robe: folds that open toward the hem; the front panel is smooth
    def robe(X, Y, Zg):
        z = Zg - H - STEP
        a, b, s = _prof(z)
        dx, dy = X, Y - CY - s
        ang = np.arctan2(dx, -dy)
        k = np.sqrt((dx / a) ** 2 + (dy / b) ** 2)
        low = np.clip((13.5 - z) / 13.5, 0, 1)
        side = np.clip((np.abs(ang) - 0.42) / 0.3, 0, 1)
        fold = (np.sin(11 * ang + 0.12 * z + 0.5 * np.sin(3 * ang)) * 0.42 + np.sin(19 * ang + 1.0) * 0.12) * low ** 0.7 * side
        d = (k - 1) * np.minimum(a, b) + fold
        return np.maximum(d * 0.8, np.maximum(z - 25.0, -0.8 - z))
    f.add(Func(robe, (-7.5, -7.5, H + STEP - 0.8), (7.5, 9.8, H + STEP + 25.0)))

    # ---- cloak: a second, heavier layer over the back and sides
    def cloak(X, Y, Zg):
        z = Zg - H - STEP
        a, b, s = _prof(z)
        q = np.clip((22 - z) / 22, 0, 1)
        dx, dy = X, Y - CY - s - 1.5 * q ** 2.2
        ang = np.arctan2(dx, dy)  # 0 = back
        k = np.sqrt((dx / (a + 0.8)) ** 2 + (dy / (b + 0.8)) ** 2)
        fold = np.sin(9 * ang + 0.1 * z + 0.7) * (0.12 + 0.5 * q ** 0.8) + np.sin(17 * ang) * 0.12 * q
        d = (k - 1) * (np.minimum(a, b) + 0.8) + fold
        return _mx([d * 0.8, (np.abs(ang) - 1.62) * np.maximum(np.hypot(dx, dy), 0.6), z - 22.6, -3.2 - z])
    f.add(Func(cloak, (-8.5, -3.0, H - 0.6), (8.5, 11.5, H + STEP + 22.6)), 0.12)
    for sx in (-1, 1):  # rolled hem down each front edge
        pts = []
        for z in np.linspace(0.1, 21.6, 30):
            a, b, s = _prof(z)
            q = (22 - z) / 22
            t = sx * 1.6
            fold = math.sin(9 * t + 0.1 * z + 0.7) * (0.12 + 0.5 * q ** 0.8) + math.sin(17 * t) * 0.12 * q
            k = 1 - (fold + 0.12) / (min(a, b) + 0.8)
            pts.append(V(((a + 0.8) * k * math.sin(t), CY + s + 1.5 * q ** 2.2 + (b + 0.8) * k * math.cos(t), STEP + z)))
        f.add(Tube(pts, np.full(30, 0.5)), 0.12)

    # ---- front panel: a bordered strip with a glyph, from the sash to the hem
    zs = np.linspace(13.4, 0.2, 16)
    for sx in (-1, 1):
        f.add(Tube([V(_front(z, sx * (1.0 + 0.035 * (13.4 - z)), 0.0)) for z in zs], np.full(16, 0.34)), 0.06)
    for z in (0.5, 2.2, 11.6):
        f.add(Tube([V(_front(z, x, 0.0)) for x in np.linspace(-1, 1, 5) * (1.0 + 0.035 * (13.4 - z))], np.full(5, 0.32)), 0.05)
    c = V(_front(6.6, 0, 0.05))
    f.add(Torus(c, (0, -1.0, 0.18), 0.72, 0.27), 0.04)  # an eye over a pair of scales, in short strokes
    f.add(Sphere(c, 0.34), 0.03)
    f.add(Tube([V(_front(4.6, 0, 0.05)), V(_front(5.6, 0, 0.05))], [0.27, 0.27]), 0.04)
    f.add(Tube([V(_front(4.0, -0.75, 0.05)), V(_front(4.7, 0, 0.05)), V(_front(4.0, 0.75, 0.05))], [0.27] * 3), 0.04)
    for z, w in ((8.5, 0.62), (9.4, 0.42)):
        f.add(Tube([V(_front(z, -w, 0.05)), V(_front(z - 0.3, 0, 0.05)), V(_front(z, w, 0.05))], [0.27] * 3), 0.04)
    f.add(Sphere(V(_front(10.4, 0, 0.05)), 0.36), 0.03)

    # ---- chest: crossed lapels with a rolled edge, soft folds, and a medallion on a chain
    for sx, lift in ((1, 0.0), (-1, 0.22)):
        for u, w in ((0.0, 0.5), (0.85, 0.34), (1.6, 0.32)):
            pts = [_front(z, sx * (-1.1 + 0.36 * (z - 14.6)) + sx * u * min(1, (z - 14.0) / 4), lift + 0.05) for z in np.linspace(15.0, 22.4 - 0.3 * u, 9)]
            f.add(Tube([V(q) for q in pts], np.full(9, w)), 0.16)
    chain = [V(_front(z, x, 0.42)) for x, z in ((-1.9, 22.4), (-1.3, 20.6), (-0.6, 19.4), (0, 19.0), (0.6, 19.4), (1.3, 20.6), (1.9, 22.4))]
    f.add(Tube(spline(chain, 5), np.full(31, 0.32)), 0.06)
    c = V(_front(18.1, 0, 0.45))
    f.add(_Cyl(c, (0, -1.0, 0.1), 1.05, 0.4, 0.12), 0.06)
    f.add(Ellipsoid(c + [0, -0.35, 0], (0.6, 0.4, 0.36)), 0.03)

    # ---- sash, scroll and purse
    for z, r, tilt in ((14.9, 0.55, 0.12), (14.0, 0.5, -0.08), (13.2, 0.45, 0.1)):
        a, b, s = _prof(z)
        f.add(Tube([V((a * math.sin(t), CY + s - b * math.cos(t), STEP + z + tilt * 2 * math.sin(t))) for t in np.linspace(0, 2 * math.pi, 37)], np.full(37, r)), 0.1)
    f.add(Ellipsoid(V(_front(14.1, 0, 0.35)), (0.95, 0.5, 1.15)), 0.08)  # clasp
    f.sub(Torus(V(_front(14.1, 0, 0.9)), (0, -1.0, 0), 0.5, 0.17), 0.04)
    q = V(_front(12.0, 2.0, 0.5))
    d = _n((0.75, -0.25, -0.62))
    f.add(_Cyl(q + d * 0.7, d, 0.68, 2.2, 0.15), 0.06)
    for t in (-1.5, 2.9):
        f.add(Torus(q + d * t, d, 0.55, 0.3), 0.04)
    f.add(Ellipsoid(q + d * 0.7 + np.array([0, -0.62, 0.1]), (0.62, 0.4, 0.62)), 0.04)  # wax seal
    q = V(_front(11.4, -2.1, 0.5))
    f.add(Ellipsoid(q, (0.95, 0.85, 1.2)), 0.08)
    f.add(Torus(q + UP * 1.15, (0, 0, 1), 0.5, 0.26), 0.06)

    # ---- shoulders, sleeves and arms
    gr = P(-5.6, -6.3, 14.6)
    eR, wR = P(-7.2, 0.0, 16.6), P(-5.9, -4.2, 15.1)
    eL, wL = P(7.8, -0.8, 18.0), P(7.6, -4.6, 23.8)
    for sx, el, wr in ((-1, eR, wR), (1, eL, wL)):
        sh = P(sx * 3.4, CY, STEP + 21.0)
        f.add(Sphere(sh, 1.75), 0.6)
        f.add(Tube(spline([sh, (sh + el) / 2 + [sx * 0.35, 0.1, 0], el], 5), np.linspace(1.6, 1.5, 11)), 0.5)
        d = _n(wr - el)
        cuff = el + (wr - el) * 0.66
        drop = _n(-UP - d * float(-UP @ d))
        ln = float(np.linalg.norm(cuff - el))
        S = np.stack([np.cross(drop, d), drop, d], 1)

        def sleeve(X, Y, Z, el=el, S=S, ln=ln, inner=0.0):
            dx, dy, dz = X - el[0], Y - el[1], Z - el[2]
            x, y, z = (S[0, i] * dx + S[1, i] * dy + S[2, i] * dz for i in range(3))
            q = np.clip(z / ln, 0, 1)
            y = y - np.clip(y, 0, 2.9 * q ** 1.3)  # the open end hangs down
            rr = 1.45 + 0.3 * q - inner
            fold = 0.13 * np.sin(4.2 * x + 2.0 * y) * q
            back = np.minimum(z, 0)
            return _mx([np.sqrt(x * x + y * y + back * back) - rr + fold, z - ln]) * 0.9
        rad = np.full(3, ln + 5.0)
        f.add(Func(sleeve, el - rad, el + rad), 0.3)
        f.sub(Func(lambda X, Y, Z, g=sleeve, c=cuff - d * 1.7, d=d: _mx([g(X - d[0] * 0.3, Y - d[1] * 0.3, Z - d[2] * 0.3, inner=config.fdm_pick(0.78, 0.7)),
                                                                        -((X - c[0]) * d[0] + (Y - c[1]) * d[1] + (Z - c[2]) * d[2])]), el - rad, el + rad), 0.08)
        f.add(Tube([cuff - d * 2.4, wr], [0.95, 0.72]), 0.15)
        rim = [(1.42 * math.cos(a), 1.42 * math.sin(a) + (2.9 if math.sin(a) > 0 else 0)) for a in np.linspace(0, 2 * math.pi, 29)]
        rim = [cuff - d * 0.25 + S[:, 0] * x + S[:, 1] * y for x, y in rim]
        f.add(Tube(rim, np.full(29, config.fdm_pick(0.44, 0.5))), 0.12)  # rolled cuff
        o = _n(np.cross(el - sh, d))
        for u in (0.55, 0.8):  # folds gathered at the elbow
            m = sh + (el - sh) * u
            e1 = _n(el - sh)
            e2 = np.cross(o, e1)
            f.add(Tube([m + (o * math.cos(a) + e2 * math.sin(a)) * 1.42 + e1 * 0.45 * math.sin(a) for a in np.linspace(-1.2, 1.2, 9)], _taper(0.42, 0.3, 9)), 0.25)
        # two lapped shoulder plates
        o = _n((sx * 1.0, 0, 0.75))
        for r, h, k in ((2.35, 0.0, 0.0), (1.85, 0.62, 0.0)):
            M = np.stack([_n(np.cross((0, 1.0, 0), o)), np.array([0, 1.0, 0]), o], 1)
            f.add(Ellipsoid(sh + o * (0.75 + h), (r, r * 1.02, 0.95), M), 0.05)
        _horn(f, [sh + o * 1.9, sh + o * 2.9 + UP * 0.3, sh + o * 3.6 + UP * 1.3], 0.65, 0.28, 0.15)
    _hand(f, wL, (0.12, -0.12, 1.0), (-0.15, -1.0, 0), (-1.0, 0, 0), 0.9)

    # ---- rune ring turning round the raised fingers
    rc, rn = wL + np.array([0.12, -0.35, 3.0]), _n((0.1, -1.0, 0.1))
    f.add(Torus(rc, rn, 2.75, config.fdm_pick(0.36, 0.42)), 0.05)
    u = _n(np.cross(rn, UP))
    for i in range(8):
        a = math.pi * (i + 0.5) / 4
        o = u * math.cos(a) + np.cross(u, rn) * math.sin(a)
        if i % 2:
            f.add(Cone(rc + o * 2.7, rc + o * 3.55, 0.48, 0.38), 0.05)
        else:
            f.add(Ellipsoid(rc + o * 2.75, (0.72, 0.6, 0.72)), 0.04)

    # ---- staff: a knotted shaft with a brain gripped in four claws
    ax = _n((-0.07, 0.05, 1.0))
    foot, top = gr - ax * 14.4, gr + ax * 11.0
    r0 = config.fdm_pick(0.56, 0.58)
    shaft = [foot + (top - foot) * t + np.array([0.12 * math.sin(9 * t), 0.12 * math.cos(11 * t), 0]) for t in np.linspace(0, 1, 26)]
    f.add(Tube(shaft, np.full(26, r0)), 0.05)
    f.add(Cone(foot, foot + ax * 1.6, 0.85, 0.7), 0.06)
    for t in (3.4, 4.4, 8.6, 9.6, 10.4):
        f.add(Torus(gr + ax * t, ax, r0, 0.3), 0.05)
    for t in (-3.6, -7.0):
        f.add(Ellipsoid(gr + ax * t, (0.85, 0.85, 0.7)), 0.2)
    bc = top + ax * 1.9
    f.add(Sphere(bc, 1.55), 0.1)

    def folds(X, Y, Z):
        x, y, z = np.abs(X - bc[0]), Y - bc[1], Z - bc[2]
        return 0.26 * np.exp(-(np.sin(3.6 * y + 1.8 * np.sin(2.6 * z + 1.5 * x)) / 0.45) ** 2)
    f.add(Displace(Ellipsoid(bc, (1.6, 1.85, 1.6)), folds, 0.3), 0.03)
    f.sub(Tube([bc + [0, 2.0 * math.sin(a), 1.75 * math.cos(a)] for a in np.linspace(-1.5, 1.5, 14)], np.full(14, 0.24)), 0.08)
    for i in range(4):
        a = math.pi * (i + 0.5) / 2
        o = np.array([math.cos(a), math.sin(a), 0])
        _horn(f, [top - ax * 0.4, top + o * 1.5 + ax * 0.4, bc + o * 2.05 + ax * 0.3, bc + o * 1.7 + ax * 1.7, bc + o * 1.15 + ax * 2.5], 0.6, 0.3, 0.1, 2.2)
    _grip(f, gr, ax, wR, r0, 0.95)

    # ---- collar: a high shell behind the head, rising to three points
    zc = H + STEP + 21.6

    def collar(X, Y, Zg):
        z = Zg - zc
        dx, dy = X, Y - CY + 0.1
        ang = np.abs(np.arctan2(dx, dy))
        r = 2.5 + 0.3 * z + 0.024 * z * z
        rho = np.hypot(dx, dy * 1.08)
        z = z + (0.3 + 0.048 * z) * (rho - r)  # the rim is cut square to the wall
        top = 6.0 + 1.5 * np.cos(2 * math.pi * ang / 1.3)
        rib = 0.14 * np.exp(-((ang - 0.62) / 0.07) ** 2)
        return _mx([np.abs(rho - r) - config.fdm_pick(0.64, 0.72) - rib, (ang - 1.7) * np.maximum(r, 0.5), (z - top) * 0.55, -z]) * 0.85
    f.add(Func(collar, (-7.5, -4.0, zc), (7.5, 9.0, zc + 8.2)), 0.2)

    # ---- neck and head
    K = Local(P(0, 0.5, STEP + 29.0), rot_matrix(10, 0, 4), 1.42)
    f.add(Cone(P(0, CY - 0.1, STEP + 23.5), K.p((0, 0.35, -1.2)), 1.05, 0.95), 0.4)
    f.add(K.ell((0, 0.35, 0.75), (1.75, 2.15, 1.85)), 0.0)  # long cranium
    f.add(K.ell((0, 1.5, 1.5), (1.6, 1.75, 1.5)), 0.6)
    f.add(K.ell((0, -0.5, -0.9), (1.15, 1.05, 1.0)), 0.5)  # hub of the tentacles
    X, Y, Z = f.grid()
    c0 = K.p((0, 0.9, 1.1))
    near = np.broadcast_to((X - c0[0]) ** 2 + (Y - c0[1]) ** 2 + (Z - c0[2]) ** 2 < 4.6 ** 2, f.d.shape) & (np.abs(f.d) < 0.8)
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[near] for q in (X, Y, Z))
    loc = (np.stack([Xb, Yb, Zb], 1) - K.c) @ K.R / K.s
    up = np.clip((loc[:, 2] - 0.75 + 0.45 * loc[:, 1]) / 0.6, 0, 1) * np.clip((loc[:, 2] + 0.6) / 0.6, 0, 1)
    lx, ly, lz = np.abs(loc[:, 0]), loc[:, 1], loc[:, 2]
    gyri = np.sin(3.3 * ly - 1.4 * lz + 1.9 * np.sin(2.5 * lx + 1.1 * lz) + 0.8 * np.sin(4.1 * lz + ly))
    furrow = np.exp(-(gyri / config.fdm_pick(0.42, 0.55)) ** 2) + 1.2 * np.exp(-(loc[:, 0] / 0.13) ** 2)
    f.d[near] += (0.3 * np.minimum(furrow, 1.2) * up).astype(np.float32)
    for sx in (-1, 1):
        Me = rot_matrix(0, sx * 48, 0) @ rot_matrix(0, 0, sx * 24)
        e = np.array([sx * 0.95, -1.42, 0.35])
        f.sub(K.ell(e + (0, -0.25, 0), (0.62, 0.5, 0.95), Me), 0.12)
        f.add(K.ell(e + (0, 0.05, 0), (0.42, 0.42, 0.72), Me), 0.03)  # blank eye
        f.add(Tube(spline([K.p((sx * 0.12, -1.85, 0.35)), K.p((sx * 0.75, -1.9, 1.05)), K.p((sx * 1.65, -1.15, 1.35)), K.p((sx * 1.95, -0.3, 1.0))], 6),
                   0.36 + 0.24 * np.sin(np.linspace(0, math.pi, 19))), 0.15)  # scowling brow
        f.add(Tube(spline([K.p((sx * 0.35, -1.7, -0.3)), K.p((sx * 1.1, -1.5, -0.4)), K.p((sx * 1.7, -0.8, 0.0))], 6), np.full(13, 0.36)), 0.2)  # cheek
        for pts, r0, n in (([(0.38, -0.95, -1.0), (0.42, -1.75, -2.0), (0.5, -2.1, -3.4), (0.8, -2.25, -4.6), (1.5, -2.6, -5.1), (2.0, -3.1, -4.6), (1.75, -3.35, -4.0)], 0.82, 1),
                           ([(0.95, -0.8, -0.9), (1.6, -1.5, -1.7), (2.35, -2.2, -2.7), (3.2, -2.6, -2.5), (3.6, -2.75, -1.5), (3.1, -2.95, -0.8), (2.55, -3.05, -1.2)], 0.74, 2)):
            Q = spline([K.p((sx * a, b, c)) for a, b, c in pts], 8)
            rq = _taper(r0, config.fdm_pick(0.36, 0.42), len(Q), 1.1)
            f.add(Tube(Q, rq, exact=True), 0.22)
            for i in range(9, len(Q) - 3, 3):  # suckers on the outer face of the curl
                m = Q[i] + _n(np.array([0, -1.0, -0.15])) * rq[i] * 0.85
                f.add(Sphere(m, max(rq[i] * 0.5, 0.27)), 0.04)
    f.add(K.ell((0, -1.35, 0.05), (0.3, 0.6, 0.85)), 0.3)  # ridge between the eyes

    # ---- ground: the step, columns, lava, coins and helmet
    f.add(_slab((0.3, 2.0), 7.9, H - 0.6, H + STEP, (0.0, 0.0), seed + 5, stone), 0.08)
    f.add(_slab((1.6, -4.6), 4.7, H - 0.6, H + 1.3, (0.02, 0.0), seed + 6, stone), 0.08)
    # stolen spellbooks in two stacks, a candle on the taller one
    for x, y, z, w, d, h, yaw in ((8.7, 4.4, 0.8, 1.9, 2.4, 0.85, 12), (8.5, 4.6, 2.35, 1.75, 2.2, 0.75, -14), (8.8, 4.3, 3.75, 1.55, 2.0, 0.7, 24),
                                  (-8.8, 4.0, 0.7, 1.7, 2.2, 0.8, -20), (-8.6, 4.2, 2.1, 1.55, 2.0, 0.7, 8)):
        B = Local(P(x, y, z), rot_matrix(0, 0, yaw))
        f.add(B.box((0, 0, 0), (w, d, h), 0.18), 0.0)
        g = 1 if x < 0 else -1  # the spine faces outward, the cut pages inward and to the front
        f.sub(B.box((g * w, 0, 0), (0.3, d * 0.96, h - 0.34), 0.05), 0.04)
        f.sub(B.box((g * 0.25, -d, 0), (w * 0.92, 0.3, h - 0.34), 0.05), 0.04)
        f.add(B.box((-g * w * 0.98, 0, 0), (0.3, d * 0.97, h), 0.2), 0.1)
        for v in (-0.5, 0.5):
            f.add(B.box((-g * (w + 0.12), v * d, 0), (0.3, 0.3, h * 0.96), 0.12), 0.05)
    f.add(_Cyl(P(8.8, 4.3, 5.4), (0, 0, 1), 0.72, 1.1, 0.15), 0.1)
    f.add(Sphere(P(8.4, 3.7, 5.2), 0.42), 0.15)
    _flame(f, P(8.8, 4.3, 7.1), 2.0, 0.6, 1.0)
    for x, y, r, h in ((5.6, 9.2, 1.5, 5.4), (-6.0, 8.8, 1.35, 4.0), (-3.4, 10.4, 1.0, 2.2)):  # stalagmites
        z = np.linspace(-0.4, h, 14)
        f.add(Tube([P(x, y, q) for q in z], np.interp(z / h, [0, 0.15, 1], [r, r * 0.7, 0.36]) + 0.1 * np.sin(z * 4.2)), 0.12)
    # open book in front of the step
    B = Local(P(0.8, -8.9, 1.25), rot_matrix(16, 0, -10))
    f.add(B.box((0, 0, -0.6), (2.5, 1.65, 0.65), 0.1), 0.05)
    for sx in (-1, 1):
        f.add(B.ell((sx * 1.15, 0, 0.0), (1.25, 1.6, 0.42)), 0.05)
        for v in (-0.85, -0.2, 0.45, 1.05):
            f.sub(B.cone((sx * 0.55, v, 0.48), (sx * 1.75, v, 0.44), 0.14), 0.04)
    f.sub(B.cone((0, -1.7, 0.35), (0, 1.7, 0.35), 0.2), 0.06)
    Q = Local(P(7.2, -5.6, 1.35), rot_matrix(-8, 14, 28), 1.0)  # skull, the crown gone
    f.add(Q.ell((0, 0.35, 0.3), (1.55, 1.85, 1.5)), 0.0)
    f.add(Q.box((0, -1.15, -0.85), (0.85, 0.7, 0.7), 0.3), 0.3)
    f.sub(Q.ell((0, 0.5, 1.75), (1.05, 1.3, 1.0)), 0.08)
    for sx in (-1, 1):
        f.sub(Q.sphere((sx * 0.68, -1.35, 0.1), 0.48), 0.06)
        f.add(Q.ell((sx * 1.05, -0.95, -0.45), (0.4, 0.55, 0.28)), 0.1)
    f.sub(Q.ell((0, -1.75, -0.45), (0.2, 0.4, 0.3)), 0.04)
    for x in (-0.3, 0.3):
        f.sub(Q.cone((x, -1.9, -1.05), (x, -1.9, -1.6), 0.12), 0.03)
    for x, y, r in ((10.2, -1.2, 0.8), (-9.4, -2.6, 0.9), (-7.4, -8.0, 0.7), (-3.6, -10.4, 0.6), (4.4, -10.4, 0.6)):
        f.add(Displace(Ellipsoid(P(x, y, 0.15), (r * 1.2, r, r * 0.8), rot_matrix(8, 11, 53 * x)), stone, 0.3), 0.15)

    if fdm:
        f.d -= GROW
    # ---- trim to the base
    X, Y, Z = f.grid()
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(K.p((0, 0.6, 2.7))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the collar, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mind_flayer_arcanist.py",
#  "items": [
#   {"id": "detail:mind_flayer_arcanist", "name": "Mind Flayer Arcanist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/mind_flayer_arcanist.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["blank eyes", "caged brain", "face tentacles", "high collar", "rune ring", "swollen skull"],
#     "gear": ["candle", "cloak", "purse", "robe", "scroll", "spellbooks"],
#     "pose": ["standing on a rock step, casting with a raised hand, staff in the other"],
#     "race": ["mind flayer"],
#     "role": ["wizard"],
#     "weapons": ["staff", "tentacles"]}}
#  ]}
# ///
