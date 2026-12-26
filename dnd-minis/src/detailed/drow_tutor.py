"""Drow Tutor (#1842), Medium NPC, 25 mm base: a tutor of the Sorcerers' Academy burning a failed exam.

He holds the paper up by its top edge between two fingers, the other fingers fanned, and feeds its corner to a black flame in
his other palm. He does not watch it burn: chin up, one brow raised, he looks down his nose at the student.

Clothes: a floor-length robe (`Robe`, an elliptical profile swept up a gently bent centre line) that opens over a pleated
under-robe, trimmed edges, a sash, wide bell sleeves, a tall flaring collar. Monocle on a cord, hair slicked back into a
narrow braid down the back, wand through the sash, a spell book hanging from a chain.

Base: academy floor with an engraved spell circle, a stack of books carrying a skull inkwell, earlier exams as paper balls.

Village NPC; the SRD has no drow tutor, so the base carries the Mage stand-in (HP 40).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.alchemist import to_local
from detailed.bandit_kit import head_ops, open_hand_ops
from detailed.biped import boot_ops, grad
from detailed.canine import _n
from detailed.elf_wizard import face_ops
from detailed.folk import Torus
from detailed.human import Diff, Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Drow Tutor", "diam": 25.0, "size": "M", "height": 26.4, "color": (112, 98, 146)}
TAGS = {"category": "npc", "race": "drow", "creature_type": "humanoid", "role": "tutor",
        "weapons": ["wand"], "gear": ["exam paper", "monocle", "spell book", "book chain", "skull inkwell", "quill", "books"], "armor": "none",
        "features": ["black flame", "high collar", "narrow braid", "pointed ears", "bell sleeves", "spell circle", "crumpled papers"],
        "pose": "burning a failed exam over a flame in his palm, chin up, looking down at the student"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
FLOOR = 0.35
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(0.55, 0.55, 23.75), 1.04
HEAD_R = rot_matrix(-9, 4, 20)
PINCH = V(-5.3, -5.7, 20.9)  # top edge of the paper between finger and thumb
PALM = V(-2.0, -5.5, 13.3)
# rows: z, half-width x, half-depth y, centre x, centre y
ROBE = np.array([(0.2, 5.0, 4.7, -0.9, 1.1), (1.5, 4.5, 4.2, -0.85, 1.0), (4.0, 3.75, 3.4, -0.7, 0.7), (8.0, 3.05, 2.65, -0.45, 0.2), (11.0, 2.75, 2.3, -0.2, 0.0),
                 (13.4, 2.2, 1.85, 0.0, 0.2), (16.4, 2.85, 2.05, 0.2, 0.5), (18.4, 2.95, 1.75, 0.3, 0.75), (19.7, 1.9, 1.4, 0.4, 0.85), (20.8, 1.1, 1.1, 0.45, 0.8)])
RX, RY, CX, CY = (PchipInterpolator(ROBE[:, 0], ROBE[:, i]) for i in range(1, 5))


def opening(z):
    """Angle of the middle and half-width of the front opening at height z."""
    return 0.16, np.interp(z, [0, 4, 11, 13], [0.62, 0.44, 0.1, 0.03])


class Robe(Func):
    def __init__(self):
        super().__init__(self._d, V(-7.0, -5.2, -0.2), V(5.6, 7.2, 21.0))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, ROBE[0, 0], ROBE[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        low = np.clip((12.0 - z) / 10.0, 0, 1)
        rc = rc + near * low ** 0.8 * (0.34 * np.cos(11 * th + 0.9 * np.sin(2 * th)) + 0.14 * np.cos(5 * th + 1))
        c, w = opening(z)
        a = (np.abs(th - c) - w) * rc  # arc length outside the opening
        inn = np.clip(0.5 - a / 0.24, 0, 1) * np.clip((13.0 - z) / 1.0, 0, 1)
        pleat = config.fdm_pick(0.13, 0.06) * np.cos(26 * th)
        rc = rc - near * inn * (0.62 + pleat)
        trim = np.clip(1.3 - np.abs(a - 0.5) / 0.42, 0, 1) * np.clip((13.2 - z) / 0.5, 0, 1)
        rc = rc + 0.2 * near * trim
        rc = rc + 0.2 * near * np.clip(1.4 - np.abs(z - 1.3) / 0.55, 0, 1) * (1 - inn) * (1 - trim)
        # crossed fronts above the sash
        rc = rc + near * 0.2 * np.clip((th - 0.05 + 0.13 * (z - 13.4)) / 0.07, 0, 1) * np.clip((1.3 - th) / 0.6, 0, 1) * np.clip((z - 13.2) / 0.5, 0, 1) * np.clip((19 - z) / 1.0, 0, 1)
        return smax(0.82 * (r - rc), np.maximum(-Z + H + 0.0, Z - H - ROBE[-1, 0]), 0.2)


def on_robe(f, deg, z, t_max=6.5):
    a = math.radians(deg)
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, grad(f, q)


def surface_local(q, n):
    """Frame at q: local x to the viewer's right, -y outward, z up."""
    v = _n(UP - n * n[2])
    return Local(q, np.stack([np.cross(v, -n) * -1.0, -n, v], 1) @ np.diag([-1.0, 1.0, 1.0]))


# ------------------------------------------------------------------ robe and what hangs from it
def clothes(f):
    f.add(Robe(), k=0.1)
    # toes of the boots under the hem
    for a, fwd in ((V(-2.3, -2.5, 1.4), (-0.3, -1.0)), (V(1.0, -3.2, 1.4), (0.3, -1.0))):
        body, det = boot_ops(a, fwd, s=0.82, ground=H + FLOOR - 0.1, cuff=False)
        f.apply_ops(body[:2] + det)
    fat = config.fdm_pick(0.0, 0.1)
    # sash, knotted at the front with two hanging ends
    ring = [on_robe(f, a, 13.1) for a in np.linspace(0, 360, 49)]
    for dz, r in ((-0.65, 0.34), (-0.2, 0.4), (0.25, 0.4), (0.7, 0.34)):
        f.add(Tube([q + UP * (dz + 0.1 * math.sin(5 * i / 48 * 2 * math.pi)) for i, (q, _) in enumerate(ring)], [r + fat] * len(ring)), k=0.06)
    q, n = on_robe(f, 34, 13.0)
    f.add(Ellipsoid(q + n * 0.1, (0.72, 0.6, 0.62)), k=0.1)
    for d0, d1, zb in ((36, 24, 8.8), (40, 44, 7.6)):
        P = []
        for t in np.linspace(0, 1, 12):
            p, m = on_robe(f, d0 + (d1 - d0) * t, 12.7 + (zb - 12.7) * t)
            P.append(p + m * 0.12)
        f.add(Tube(P, np.linspace(0.42 + fat, 0.62, 12)), k=0.06)
    # chest brooch: a spider
    q, n = on_robe(f, 9, 18.0)
    L = surface_local(q, n)
    if config.FDM:
        f.add(L.ell((0, -0.1, 0), (0.75, 0.5, 0.95)), k=0.05)
    else:
        f.add(L.ell((0, -0.1, -0.35), (0.42, 0.38, 0.55)), k=0.03)
        f.add(L.sphere((0, -0.15, 0.36), 0.34), k=0.03)
        for sx in (-1, 1):
            for z0, x1, z1, x2, z2 in ((0.4, 0.7, 1.0, 0.75, 1.5), (0.2, 1.0, 0.5, 1.35, 0.75), (0.0, 1.0, -0.2, 1.35, -0.6), (-0.1, 0.75, -0.7, 0.8, -1.35)):
                f.add(Tube([L.p((0, -0.05, z0)), L.p((sx * x1, -0.06, z1)), L.p((sx * x2, 0.05, z2))], [0.26, 0.26, 0.22]), k=0.03)
    book_on_chain(f)
    # wand through the sash at the right hip
    q, n = on_robe(f, -62, 13.1)
    t = _n(np.cross(n, UP) * 0.42 + UP + n * 0.12)
    r = config.r_haft(0.36)
    c = q + n * 0.25
    f.add(Tube([c - t * 4.4 + n * 0.25, c, c + t * 1.6], [config.fdm_pick(0.34, 0.52), r, r]), k=0.05)
    f.add(Cone(c + t * 1.4, c + t * 2.6, r + 0.08, r + 0.14), k=0.05)
    f.add(Sphere(c + t * 3.0, 0.62), k=0.05)
    f.add(Torus(c + t * 1.4, t, r + 0.02, 0.24), k=0.03)
    collar(f)


def book_on_chain(f):
    fat = config.fdm_pick(0.0, 0.12)
    q, n = on_robe(f, 74, 6.9)
    B = surface_local(q + n * 0.55, _n(n * np.array([1, 1, 0.0])))
    B = Local(B.c, B.R @ rot_matrix(0, 9, 0))
    w, h, d = 1.55, 2.0, config.fdm_pick(0.82, 1.15)
    # chain from the sash
    P = []
    for t in np.linspace(0, 1, 15):
        p, m = on_robe(f, 62 + 12 * t, 12.6 - 3.7 * t)
        P.append(p + m * (0.22 + 0.3 * t))
    if config.FDM:
        f.add(Tube(P, [0.52] * len(P)), k=0.08)
    else:
        for i, p in enumerate(P[1:]):
            d_ = _n(P[i + 1] - P[i])
            side = _n(np.cross(d_, n)) if i % 2 else n
            f.add(Torus(p, _n(side + n * 0.3), 0.27, 0.17), k=0.02)
        f.add(Tube(P, [0.2] * len(P)), k=0.02)
    c = config.fdm_pick(0.5, 0.75)
    for s in (-1, 1):
        f.add(B.box((0, s * (d - c / 2), 0), (w, c / 2 + 0.05, h), 0.08), k=0.02)
    f.add(B.box((-0.08, 0, 0), (w - 0.22, d - 0.05, h - 0.2), 0.05), k=0.02)
    f.add(B.box((-w + 0.15, 0, 0), (0.28, d, h), 0.2), k=0.03)
    f.add(B.ell((0, -d, 0), (0.6 + fat, 0.28, 0.78 + fat)), k=0.03)  # boss
    if not config.FDM:
        f.sub(B.ell((0, -d - 0.3, 0), (0.2, 0.25, 0.5)), k=0.03)  # slit pupil: the book is looking
        for sx in (-1, 1):
            for sz in (-1, 1):
                f.add(B.sphere((sx * (w - 0.25), -d + 0.02, sz * (h - 0.25)), 0.27), k=0.03)
        f.add(B.box((w - 0.05, 0, 0.0), (0.18, d + 0.05, 0.3), 0.08), k=0.03)  # clasp
    f.add(B.sphere((0, 0, h + 0.1), 0.45 + fat), k=0.05)


def collar(f):
    """Tall collar, open at the throat and flaring up behind the head to points beside the jaw."""
    N = V(0.45, 0.75, 19.4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - N[0], Y - N[1] - 0.12 * np.clip(Z - N[2], 0, 9), Z - N[2]
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        t = config.fdm_pick(0.36, 0.55)
        zz = np.clip(z, 0, 5)
        a = np.abs(th)
        top = 1.0 + 2.3 * np.clip((a - 0.5) / 0.55, 0, 1) - 0.5 * np.clip((a - 1.1) / 0.8, 0, 1) + 0.9 * np.clip((a - 2.0) / 1.1, 0, 1)
        gap = (0.33 + 0.1 * zz - a) * np.maximum(r, 0.5)
        shell = (np.abs(r - 1.85 - 0.26 * zz - 0.045 * zz * zz) - t) * 0.85
        rim = np.sqrt(np.clip(shell + t, 0, 9) ** 2 + (z - top + 0.1) ** 2) - t * 1.3
        return np.minimum(smax(shell, np.maximum(np.maximum((z - top) * 0.75, -0.7 - z), gap), 0.15), np.maximum(rim, gap))
    f.add(Func(fn, N - np.array([4.6, 4.6, 1.0]), N + np.array([4.6, 4.9, 4.6])), k=0.1)


# ------------------------------------------------------------------ arms
def bell(E, C, d):
    """Bell sleeve from the elbow to a flat, hollow mouth round C, its lower side hanging."""
    down = _n(-UP + d * (UP @ d))
    M = np.stack([np.cross(d, down) * -1.0, down, d], 1)
    L = Local(E, M)
    ln = float((C - E) @ d)
    t = config.fdm_pick(0.36, 0.55)

    def fn(X, Y, Z):
        x, y, z = to_local(L, *np.broadcast_arrays(X, Y, Z))
        u = np.clip(z / ln, 0, 1)
        g = u * u * (3 - 2 * u)
        rx, ry, cy = 1.12 + 0.16 * g, 1.12 + 1.0 * g, 0.95 * g
        th = np.arctan2(x / rx, (y - cy) / ry)
        q = np.sqrt((x / rx) ** 2 + ((y - cy) / ry) ** 2)
        r = np.hypot(x, y - cy)
        rc = r / np.maximum(q, 1e-3)
        rc = rc + np.clip(q * 2 - 0.6, 0, 1) * (0.12 * u * np.cos(7 * th + 2 * u) + 0.16 * np.clip(1.3 - np.abs(z - ln + 0.35) / 0.3, 0, 1))
        out = smax((r - rc) * 0.8, np.maximum(-z - 0.6, z - ln), 0.14)
        hole = smax((r - (rc - 2 * t)) * 0.8, ln - config.fdm_pick(1.5, 0.8) - z, 0.3)
        return smax(out, -hole, 0.08)
    return Func(fn, np.minimum(E, C) - 3.6, np.maximum(E, C) + 3.6)


def arms(f):
    for sx, S, hand, pole in ((-1, V(-2.75, 1.0, 18.35), PINCH + np.array([-0.4, 1.8, 0.6]), (-1.0, 0.25, -0.75)),
                              (1, V(3.35, 0.0, 18.35), PALM + np.array([0.75, 0.75, 0.05]), (0.9, 0.1, -0.7))):
        E, W = two_bone(S, hand, 4.85, 4.85, pole)
        d, e = _n(W - E), _n(E - S)
        C = W - d * 1.2  # middle of the wrist in the mouth of the sleeve
        upper = Union([Sphere(S, 1.45), Cone(S, E, 1.4, 1.15), Sphere(E, 1.2)], 0.3)
        f.add(Diff(upper, Torus(S + (E - S) * 0.8, _n(e + d * 0.3), 1.36, 0.16), 0.18), k=0.45)
        f.add(bell(E, C, d), k=0.25)
        f.add(Cone(C - d * 0.4, W, 0.72, 0.6), k=0.08)
        if sx > 0:
            palm_hand(f, W, d)
        else:
            pinch_hand(f, W, d)


def palm_hand(f, W, d):
    fwd = _n(np.array([d[0], d[1], 0.1]))
    ops = open_hand_ops(PALM, fwd, UP, s=config.fdm_pick(1.4, 1.2), curl=0.5, spread=config.fdm_pick(0.45, 0.35))
    for _, p, _k in ops:  # fingertips no thinner than the print limit
        if isinstance(p, Cone):
            p.ra, p.rb = max(p.ra, config.fdm_pick(0.33, 0.56)), max(p.rb, config.fdm_pick(0.32, 0.54))
    f.apply_ops(ops)
    f.add(Cone(W, PALM - UP * 0.1, 0.6, 0.55), k=0.2)


def pinch_hand(f, W, d):
    """Paper between the thumb and the first finger, the other fingers fanned out."""
    rf = config.fdm_pick(0.31, 0.52)
    c = PINCH + np.array([-0.4, 1.35, 0.85])
    fw = _n(np.array([0.1, -1.0, -0.1]))
    f.add(Cone(W, c, 0.6, 0.6), k=0.2)
    f.add(Ellipsoid(c, (0.5, 0.95, 0.85), rot_matrix(0, 10, 0)), k=0.2)
    p = PINCH
    f.add(Tube(spline([c + fw * 0.6 + UP * 0.25, p + np.array([-0.05, -0.1, 0.95]), p + np.array([0, -0.55, 0.4]), p + np.array([0, -0.52, -0.5])], 4), [rf * 1.05] * 13), k=0.08)
    f.add(Tube(spline([c - UP * 0.45, p + np.array([0.2, 0.75, 0.0]), p + np.array([0.1, 0.5, -0.5])], 4), [rf * 1.15] * 9), k=0.1)
    fans = ((-0.15, 0.75, -1.0, 0.75), (-0.45, 0.6, -0.85, 1.3), (-0.8, 0.35, -0.6, 1.75))
    for i, (x, z, dy, dz) in enumerate(fans if not config.FDM else fans[::2]):
        a = c + np.array([x * 0.5, -0.45 + 0.2 * i, 0.3 + 0.12 * i])
        b = a + _n((x, dy, dz)) * 1.05
        e = b + _n((x * 0.7, dy * 1.5, dz * 0.45)) * 0.85
        f.add(Tube(spline([a, b, e], 4), [rf] * 9), k=0.06)


# ------------------------------------------------------------------ exam and flame
PW, PH = 2.55, 6.3  # half-width, height of the sheet
PAPER = Local(PINCH + np.array([-0.35, 0.0, 0.1]), rot_matrix(4, -9, -6))
BURN = (PW + 0.3, -PH - 0.2)  # corner that has gone


def paper_w(u, v):
    """Offset of the sheet along its normal: a lazy curl, the lower edge lifting."""
    t = np.clip(-v / PH, 0, 1)
    return 0.38 * np.sin(1.5 * u / PW + 0.6) * (0.25 + t) - 0.75 * np.clip(t - 0.55, 0, 1) ** 2 * 3.0 * np.clip(-u / PW + 0.2, 0, 1.2)


def seg_d(u, v, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = np.clip(((u - a[0]) * dx + (v - a[1]) * dy) / (dx * dx + dy * dy), 0, 1)
    return np.hypot(u - a[0] - t * dx, v - a[1] - t * dy)


def burn_d(u, v):
    a = np.arctan2(v - BURN[1], u - BURN[0])
    return np.hypot(u - BURN[0], v - BURN[1]) - (2.35 + 0.22 * np.sin(9 * a) + 0.12 * np.sin(17 * a + 1))


def paper(f):
    L = PAPER
    t = config.fdm_pick(0.38, 0.6)
    gw = config.fdm_pick(0.16, 0.24)
    # local -y faces the reader; x runs to the viewer's right
    F = [((-0.75, -2.35), (-0.75, -4.5)), ((-0.75, -2.35), (0.6, -2.35)), ((-0.75, -3.35), (0.3, -3.35))]
    lines = [((-1.9, -0.95), (-0.9, -0.95)), ((0.9, -0.95), (1.9, -0.95)), ((-2.0, -5.35), (-0.6, -5.35))]

    def fn(X, Y, Z):
        u, w, v = to_local(L, *np.broadcast_arrays(X, Y, Z))
        w = w - paper_w(u, v)
        edge = np.maximum(np.maximum(np.abs(u) - PW, v), -v - PH)
        b = burn_d(u, v)
        edge = smax(edge, -b, 0.1)
        th = t + 0.12 * np.clip(1 - np.abs(b - 0.3) / 0.35, 0, 1)  # charred lip
        d = smax((np.abs(w) - th) * 0.88, edge * 0.9, 0.16)
        g = np.full(u.shape, 9.0)
        for a, c in F:
            g = np.minimum(g, seg_d(u, v, a, c) - gw * 1.45)
        if not config.FDM:
            g = np.minimum(g, np.abs(np.hypot((u + 0.1) / 1.0, v + 3.4) - 1.72) - gw * 0.8)  # ringed mark
            for a, c in lines:
                g = np.minimum(g, seg_d(u, v, a, c) - 0.13)
        return smax(d, -np.maximum(g, w + t - config.fdm_pick(0.2, 0.25)), 0.05)
    f.add(Func(fn, L.c - np.array([4.4, 2.6, 7.4]), L.c + np.array([4.4, 2.6, 1.4])), k=0.05)


def flame(f):
    """Black flame standing in the palm, its tongues wrapping the burnt corner."""
    c = PALM + UP * 0.35
    k = config.fdm_pick(0.12, 0.25)
    tip = config.fdm_pick(0.33, 0.52)
    f.add(Union([Sphere(c + UP * 0.7, 0.95), Cone(c + UP * 0.8, c + UP * 2.6 + np.array([-0.3, 0, 0]), 1.0, 0.55)], 0.4), k=0.12)
    tongues = [((0.5, -0.2), (0.7, -0.4, 1.8), (0.2, -0.3, 3.4), (0.9, -0.2, 5.1), 0.72),
               ((-0.4, -0.3), (-0.9, -0.5, 1.6), (-0.5, -0.4, 2.9), (-1.3, -0.5, 4.3), 0.72),
               ((-0.4, 0.4), (-0.7, 0.6, 1.9), (-0.3, 0.6, 3.7), (-1.0, 0.7, 5.6), 0.72),
               ((0.4, 0.5), (1.0, 0.6, 1.3), (0.9, 0.5, 2.4), (1.5, 0.5, 3.4), 0.6),
               ((0.0, -0.6), (0.1, -1.0, 1.1), (-0.2, -0.9, 2.1), (0.2, -1.1, 3.1), 0.58)]
    for (x, y), a, b, e, r in tongues[:config.fdm_pick(5, 4)]:
        Q = spline([c + np.array([x, y, 0.3]), c + np.array(a), c + np.array(b), c + np.array(e)], 6)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.35, 1], [r * 0.9, r, tip])), k=k)
    # little flames running along the burnt edge
    L = PAPER
    for a, ln in ((172, 1.0), (140, 1.5), (106, 1.3))[:config.fdm_pick(3, 2)]:
        a = math.radians(a)
        u, v = BURN[0] + 2.4 * math.cos(a), BURN[1] + 2.4 * math.sin(a)
        q = L.p((u, float(paper_w(u, v)) - 0.25, v))
        f.add(Tube(spline([q - UP * 0.3, q + np.array([0.2, -0.3, 0.5 * ln]), q + np.array([-0.05, -0.2, 1.2 * ln])], 5), np.linspace(config.fdm_pick(0.45, 0.6), tip, 11)), k=0.1)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(0.45, 0.8, 19.8), L.p((0, 0.4, -1.3)), 1.1, 1.02), k=0.3)
    J = {"hs": HS, "head": HEAD_C, "Rh": HEAD_R}
    body, det, P = head_ops(J, hair="none", jaw=0.82, ears=False)
    face, _ears = face_ops(J, P)
    f.apply_ops(body + det + face)
    for sx in (-1, 1):  # long drow ears, swept out and up
        a, b, t = (sx * 1.75, 0.2, -0.35), (sx * 2.85, 0.75, 0.3), (sx * 4.05, 1.35, 1.35)
        f.add(Tube([L.p(q) for q in (a, b, t)], [0.62, 0.55, rf(0.32)]), k=0.12)
        if not config.FDM:
            f.sub(L.cone((sx * 2.05, -0.28, -0.15), (sx * 3.0, 0.3, 0.52), 0.2, 0.12), k=0.1)
            f.add(L.sphere((sx * 1.95, -0.15, -0.95), 0.26), k=0.03)  # stud
    # sneer: one corner of the mouth pulled down, deep fold
    if not config.FDM:
        f.sub(L.cone((-0.5, -2.2, -1.47), (-0.82, -1.95, -1.75), 0.09), k=0.06)
        f.sub(L.cone((0.5, -2.2, -1.45), (0.78, -2.0, -1.38), 0.08), k=0.06)
        for sx in (-1, 1):
            f.add(L.cone((sx * 0.08, -2.2, -1.25), (sx * 0.4, -2.17, -1.3), 0.13), k=0.06)
    f.add(L.cone((0, -1.95, -2.1), (0, -2.3, config.fdm_pick(-2.95, -2.65)), config.fdm_pick(0.46, 0.6), rf(0.3)), k=0.25)  # pointed beard
    # brows: the right one flat and heavy, the left one arched over the monocle
    f.add(Tube([L.p(q) + L.R[:, 1] * config.fdm_pick(0, 0.28) for q in ((-0.22, -2.3, 0.4), (-0.75, -2.18, 0.5), (-1.35, -1.8, 0.6))], [rf(0.24), rf(0.24), rf(0.16)]), k=0.07)
    f.add(Tube(spline([L.p(q) + L.R[:, 1] * config.fdm_pick(0, 0.28) for q in ((0.22, -2.3, 0.62), (0.75, -2.08, 1.22), (1.4, -1.6, 0.95))], 4), [rf(0.22)] * 9), k=0.07)
    # monocle and its cord
    c, n = L.p((0.68, -2.16, -0.05)), L.R @ _n((0.22, -1, 0.0))
    f.add(Disc(c - n * 0.35, c + n * 0.12, 0.5 * HS), k=0.04)
    f.add(Torus(c + n * 0.12, n, 0.62 * HS, config.fdm_pick(0.23, 0.36)), k=0.03)
    if not config.FDM:
        f.sub(Ellipsoid(c + n * 0.34, (0.46, 0.46, 0.27), np.stack(frame(n), 1)), k=0.03)
        cord = spline([L.p((1.1, -2.0, -0.35)), L.p((1.4, -1.55, -1.1)), L.p((1.45, -1.3, -2.0)), V(2.35, -0.9, 20.7), V(2.05, -1.3, 18.9)], 5)
        f.add(Tube(cord, [0.33] * len(cord)), k=0.05)
    # slicked hair: a cap with a widow's peak, combed grooves running back to the braid
    f.add(L.ell((0, 0.5, 0.72), (1.95, 2.18, 1.98)), k=0.06)
    # hairline: a raised edge from the temples up and down again to a widow's peak
    line = []
    for a, z in ((-72, 0.55), (-60, 1.25), (-42, 1.75), (-22, 1.8), (0, 1.3), (22, 1.8), (42, 1.75), (60, 1.25), (72, 0.55)):
        a = math.radians(a)
        q = f.surface_point(L.p((0, 0.4, 0.3)), L.R @ np.array([math.sin(a) * 1.8, -math.cos(a) * 1.8, z - 0.3]), t_max=3.2)
        line.append(q)
    line = spline(line, 5)
    top = L.p((0, 0.3, 1.0))
    for j in range(6):  # solid hair from the edge back over the crown
        f.add(Tube([top + (q - top) * (1.03 - 0.09 * j) + L.R[:, 2] * 0.11 * j for q in line], [config.fdm_pick(0.3, 0.36)] * len(line)), k=0.12)
    for sx in (-1, 1):
        f.add(L.cone((sx * 1.35, -0.55, 1.2), (sx * config.fdm_pick(1.72, 1.45), -0.75, -0.2), 0.45, rf(0.3)), k=0.2)  # sideburn
    n = config.fdm_pick(17, 8)
    for i in range(n):
        a = math.radians(-96 + 192 * i / (n - 1))
        Q = []
        for t in np.linspace(config.fdm_pick(0.2, 0.32), 0.92, 12):
            b = math.pi * t
            q = np.array([math.sin(a) * math.sin(b), -math.cos(b), math.cos(a) * math.sin(b)])
            p = f.surface_point(L.p((0, 0.5, 0.7)), L.R @ q, t_max=2.6)
            if p is not None:
                Q.append(p)
        if len(Q) > 3:
            f.sub(Tube(Q, [config.fdm_pick(0.1, 0.16)] * len(Q)), k=config.fdm_pick(0.12, 0.2))
    CROWN = float(L.p((0, 0.5, 2.7))[2] - H)
    braid(f, L)


def braid(f, L):
    a = L.p((0, 2.45, 0.5))
    B = [a, L.p((-0.05, 3.35, -0.35)), np.array([0.35, 4.75, H + 21.4]), np.array([0.2, 3.55, H + 19.4])]
    for z in (17.6, 15.6, 13.4, 11.4, 9.6):
        q, n = on_robe(f, 180 + 3 * math.sin(z), z)
        B.append(q + n * 0.42)
    B = spline(B, 8)
    w = np.linspace(0.86, 0.66, len(B))
    f.add(Tube(B, w * 0.72), k=0.1)
    ph = np.linspace(0, 2 * math.pi * 4.6, len(B))
    for j in range(3):
        Q = []
        for i, c in enumerate(B):
            d = _n(B[min(i + 1, len(B) - 1)] - B[max(i - 1, 0)])
            x = _n(np.array([1.0, 0, 0]) - d * d[0])
            t = ph[i] + j * 2 * math.pi / 3
            Q.append(c + w[i] * (x * 0.62 * math.sin(t) + np.cross(d, x) * 0.42 * math.sin(2 * t)))
        f.add(Tube(Q, w * config.fdm_pick(0.44, 0.52)), k=config.fdm_pick(0.04, 0.15))
    d = _n(B[-1] - B[-3])
    for q in (B[0], B[-1]):  # clasps
        f.add(Torus(q, d if q is B[-1] else _n(B[1] - B[0]), 0.62, config.fdm_pick(0.32, 0.42)), k=0.04)
    f.add(Cone(B[-1], B[-1] + d * 1.7, 0.62, config.r_feature(0.32)), k=0.08)


# ------------------------------------------------------------------ base dressing
CIRCLE = (-0.6, -0.2)
STACK = np.array([6.9, 4.6])


def runes():
    """Strokes of the runes between the two rings, as 2-D segments."""
    glyphs = [[((0, -1), (0, 1)), ((0, 1), (0.7, 0.3))], [((-0.6, -1), (0.6, 1)), ((-0.6, 1), (0.6, -1))], [((-0.5, -1), (-0.5, 1)), ((-0.5, 0), (0.6, 0.9)), ((-0.5, 0), (0.6, -0.9))],
              [((-0.6, -1), (0, 1)), ((0, 1), (0.6, -1))], [((0, -1), (0, 1)), ((-0.7, 0.2), (0, 1)), ((0.7, 0.2), (0, 1))]]
    out = []
    n = config.fdm_pick(18, 12)
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n
        o, t = np.array([math.cos(a), math.sin(a)]), np.array([-math.sin(a), math.cos(a)])
        c = np.array(CIRCLE) + o * 8.75
        s = config.fdm_pick(0.6, 0.62)
        for p, q in glyphs[(i * 2) % 5]:
            out.append((c + (t * p[0] + o * p[1]) * s, c + (t * q[0] + o * q[1]) * s))
    return out


def floor_ops(R_top):
    n2 = Noise2(0.8, 12)
    gw, gd = config.fdm_pick(0.2, 0.3), config.fdm_pick(0.34, 0.4)
    segs = runes()
    star = [np.array(CIRCLE) + 7.5 * np.array([math.cos(a), math.sin(a)]) for a in np.arange(7) * 2 * math.pi / 7 - math.pi / 2]
    segs += [(star[i], star[(i + 3) % 7]) for i in range(7)]

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        cx, cy = x - CIRCLE[0], y - CIRCLE[1]
        rr = np.hypot(cx, cy)
        g = np.minimum(np.abs(rr - 7.6), np.abs(rr - 9.9)) - 0.06
        for a, b in segs:
            g = np.minimum(g, seg_d(x, y, a, b))
        top = FLOOR + 0.025 * n2(x, y)
        # joints of the paving outside the circle
        th = np.arctan2(cy, cx)
        j = np.abs(((th * 12 / (2 * math.pi)) % 1) - 0.5) * rr * 2 * math.pi / 12
        top = top - 0.3 * np.clip(1.2 - j / 0.2, 0, 1) * (rr > 9.9)
        top = top - gd * np.clip(1.4 - g / gw, 0, 1)
        top = top - 0.5 * np.clip((r - R_top + 0.8) / 0.8, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 0.9)), 0.0)]


def stack_ops():
    """Books with the skull inkwell and its quill on top."""
    ops = []
    z = FLOOR - 0.1
    for i, (w, d, h, a, ox, oy) in enumerate(((2.65, 2.05, 0.95, 68, 0, 0), (2.4, 1.9, 0.8, 42, 0.0, 0.05), (2.35, 1.75, 0.95, 80, 0.05, -0.1), (2.0, 1.6, 0.75, 55, -0.05, 0.1))[:config.fdm_pick(4, 3)]):
        k = config.fdm_pick(0.6, 0.9)
        h = config.fdm_pick(h, h + 0.3)
        L = Local(V(STACK[0] + ox, STACK[1] + oy, z + h), rot_matrix(0, 0, a))
        for s in (-1, 1):
            ops.append(("add", L.box((0, 0, s * (h - k / 2)), (w, d, k / 2), 0.1), 0.0))
        ops.append(("add", L.box((-0.12, 0, 0), (w - config.fdm_pick(0.35, 0.27), d - config.fdm_pick(0.3, 0.13), h - 0.1), 0.05), 0.02))
        ops.append(("add", L.box((-w + 0.2, 0, 0), (0.35, d, h), 0.3), 0.05))
        if not config.FDM:
            for t in (-0.55, 0.0, 0.55):
                ops.append(("add", L.box((-w + 0.05, t * d, 0), (0.32, 0.17, h * 0.92), 0.12), 0.05))
        z += 2 * h - 0.04
    # skull, turned to the front
    s = 0.82
    L = Local(V(STACK[0], STACK[1] - 0.1, z + 1.55 * s), rot_matrix(0, 0, 14), s)
    ops += [("add", L.ell((0, 0.3, 0.35), (1.6, 1.85, 1.6)), 0.1), ("add", L.ell((0, -1.0, -0.7), (1.05, 0.8, 1.05)), 0.4),
            ("add", L.box((0, 0.1, -1.4), (1.0, 1.2, 0.4), 0.2), 0.3)]
    for sx in (-1, 1):
        ops.append(("add", L.ell((sx * 1.05, -1.0, -0.35), (0.45, 0.5, 0.3)), 0.15))
        ops.append(("sub", L.ell((sx * 0.62, -1.7, 0.05), (0.46, 0.7, 0.46)), 0.08))
        ops.append(("sub", L.ell((sx * 1.6, -0.6, 0.0), (0.4, 0.6, 0.6)), 0.2))
    ops.append(("sub", L.cone((0, -1.85, -0.75), (0, -1.75, -0.45), 0.24, 0.12), 0.05))
    if not config.FDM:
        for x in (-0.6, -0.3, 0.0, 0.3, 0.6):
            ops.append(("sub", L.cone((x, -1.95 + 0.4 * x * x, -1.2), (x, -1.95 + 0.4 * x * x, -1.75), 0.09), 0.03))
    top = L.p((0, 0.35, 1.8))
    ops.append(("add", Torus(top, UP, 0.82, config.fdm_pick(0.3, 0.42)), 0.05))  # brass rim of the well
    if not config.FDM:
        ops.append(("sub", Ellipsoid(top + UP * 0.35, (0.62, 0.62, 0.75)), 0.05))
    # quill
    a = top + np.array([-0.15, 0, -0.5])
    q = spline([a, a + np.array([0.5, 0.2, 1.9]), a + np.array([1.15, 0.6, 3.7]), a + np.array([1.5, 1.2, 5.4])], 6)
    r0 = config.fdm_pick(0.36, 0.55)
    ops.append(("add", Tube(q, np.linspace(r0, r0, len(q))), 0.05))
    d = _n(q[-1] - q[5])
    side = _n(np.cross(d, (0.3, -1.0, 0.2)))
    n = np.cross(d, side)
    c = q[12]
    vane = Ellipsoid(c + d * 0.3, (0.95, config.fdm_pick(0.55, 0.72), 2.5), np.stack([side, n, d], 1))
    ops.append(("add", vane, 0.08))
    if not config.FDM:
        for t in (-1.3, -0.5, 0.3, 1.1):  # split barbs
            p = c + d * (0.3 + t)
            for sg in (-1, 1):
                ops.append(("sub", Cone(p + side * sg * 0.62, p + side * sg * 1.1 + d * 0.35, 0.08, 0.13), 0.04))
    return ops


def litter_ops():
    """Earlier exams: crumpled balls, a scorched sheet and flakes of ash."""
    ops = []
    for i, (x, y, r) in enumerate(((5.9, -5.6, 1.25), (8.6, -3.0, 0.95), (2.6, -9.0, 1.0))):
        c = V(x, y, FLOOR + r * 0.78)

        rg = np.random.default_rng(60 + i)
        N = rg.normal(size=(26, 3))
        N /= np.linalg.norm(N, axis=1)[:, None]
        D = r * rg.uniform(0.8, 1.05, len(N))

        def ball(X, Y, Z, c=c, N=N, D=D):  # facets, with a groove along some of the creases between them
            P = np.stack(np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2]), -1)
            h = np.sort(P @ N.T - D, -1)
            pit = config.fdm_pick(0.2, 0.0) * np.clip(1 - (h[..., -1] - h[..., -2]) / 0.22, 0, 1) * (np.sin(3 * P[..., 0] + 4 * P[..., 2]) > -0.2)
            return (h[..., -1] + pit) * 0.7
        ops.append(("add", Func(ball, c - r - 0.5, c + r + 0.5), 0.03))
    L = Local(V(-6.4, -6.6, FLOOR + 0.1), rot_matrix(0, 0, 32))

    def sheet(X, Y, Z):
        u, v, w = to_local(L, *np.broadcast_arrays(X, Y, Z))
        w0 = 0.12 + 0.28 * np.clip(-u / 1.8, 0, 1.2) ** 2
        a = np.arctan2(v - 2.0, u - 1.7)
        e = np.maximum(np.maximum(np.abs(u) - 1.8, np.abs(v) - 2.3), 1.7 + 0.22 * np.sin(8 * a) - np.hypot(u - 1.7, v - 2.0))
        g = np.full(u.shape, 9.0)
        for q in (-1.5, -0.7, 0.1):
            g = np.minimum(g, seg_d(u, v, (-1.2, q), (0.9 if q < 0 else 0.0, q)) - 0.1)
        return smax(smax(np.maximum(w - w0 - 0.3, -w - 0.4) * 0.85, e, 0.12), -np.maximum(g, w0 + 0.12 - w), 0.04)
    ops.append(("add", Func(sheet, L.c - np.array([3.2, 3.2, 0.5]), L.c + np.array([3.2, 3.2, 1.2])), 0.02))
    rng = np.random.default_rng(42)
    for x, y in ((-2.6, -8.4), (-1.0, -7.4), (-4.0, -9.4), (-8.7, -3.4), (0.6, -8.0))[:config.fdm_pick(5, 0)]:
        ops.append(("add", Ellipsoid(V(x, y, FLOOR), (rng.uniform(0.45, 0.7), rng.uniform(0.35, 0.5), 0.32), rot_matrix(8, 5, rng.uniform(0, 180))), 0.03))
    return ops


def build(seed=1842):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 28.5), config.vox(0.115))
    clothes(f)
    arms(f)
    head(f)
    paper(f)
    flame(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(floor_ops(R_top) + stack_ops() + litter_ops(), config.vox(0.115), pad=0.6)
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    out = bevel_base(META["diam"]) + g.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hair above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drow_tutor.py",
#  "items": [
#   {"id": "detail:drow_tutor", "name": "Drow Tutor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.4, "preview": "dnd-minis/previews/detail/drow_tutor.jpg", "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)", "engraved": "HP 40 (Mage)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark", "urban"],
#     "features": ["bell sleeves", "black flame", "crumpled papers", "high collar", "narrow braid", "pointed ears", "spell circle"],
#     "gear": ["book chain", "books", "exam paper", "monocle", "quill", "skull inkwell", "spell book"],
#     "pose": ["burning a failed exam over a flame in his palm, chin up, looking down at the student"],
#     "race": ["drow"],
#     "role": ["tutor"],
#     "weapons": ["wand"]}}
#  ]}
# ///
