"""Jailer (#1690), Medium NPC, 25 mm base: a thickset half-orc on the night round, robbed while he looks for the right key.

Lantern up beside his head, he squints down at the key ring in his other fist, one key pushed up for a closer look. Behind him a
starved prisoner kneels at the cell door, face pressed between the bars, one arm through them and round the spare key on his belt.

Clothes: `Body` is one distance function of elliptical rows: a leather jerkin over a mail shirt, whose rings are relief on the
skirt, the open neck and the sleeves (`MailCone`). `key` is used for every key. Base: cell flagstones, a barred door hung on a
broken stone jamb, a bowl of gruel and a rat.

Townsfolk NPC; the SRD has no jailer, so the base carries the Guard stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import arm_ops, ear_ops, grip_ops, head_ops
from detailed.biped import boot_ops, grad, strap
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Jailer", "diam": 25.0, "size": "M", "height": 22.0, "color": (118, 112, 124)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "jailer",
        "weapons": ["club"], "gear": ["key ring", "lantern", "cudgel", "spare key"], "armor": "mail",
        "features": ["tusks", "torn ear", "sideburns", "topknot", "leather jerkin", "cell door", "prisoner", "shackle", "rat", "bowl"],
        "pose": "lantern raised, choosing a key, while a prisoner takes the spare one off his belt"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
A3 = lambda *a: np.array(a, float)


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(0.55, -2.0, 18.9), 1.12
HEAD_R = rot_matrix(20, -4, -26)
LAMP_HAND = V(7.7, -4.0, 19.6)
KEY_HAND = V(-4.3, -6.5, 13.4)
KEY_AX = _n(A3(0.95, -0.3, 0.12))  # the ring runs through the fist along this axis
RING_R = 2.05
DOOR_Y = 7.0
BARS = (-5.9, -3.7, -1.5, 0.7, 2.9)
THIEF_HAND = V(-0.5, 4.0, 6.5)  # prisoner's hand, round the spare key
PHEAD, PHS = V(-2.6, 8.55, 9.3), 0.8

# rows: z, half-width x, half-depth y, centre x, centre y
ROWS = np.array([(4.3, 3.75, 3.3, 1.0, -0.2), (6.0, 3.65, 3.2, 1.0, -0.25), (7.6, 3.6, 3.2, 1.0, -0.35), (9.4, 3.85, 3.55, 1.0, -0.65),
                 (11.2, 3.8, 3.4, 0.95, -0.7), (13.0, 3.7, 2.85, 0.9, -0.6), (14.8, 3.4, 2.35, 0.85, -0.6), (16.0, 2.3, 1.8, 0.75, -0.7),
                 (16.9, 1.3, 1.3, 0.7, -0.9)])
RX, RY, CX, CY = (PchipInterpolator(ROWS[:, 0], ROWS[:, i]) for i in range(1, 5))
SH = {-1: V(-2.8, -0.9, 14.7), 1: V(4.55, -0.9, 14.9)}
BELT = 7.7
HEM = 6.0  # of the jerkin


def rings(u, v):
    """Mail relief: staggered rings (domes on FDM) over the surface coordinates u (round) and v (along), in mm."""
    p = config.fdm_pick(0.95, 1.7)
    q = p * 0.8
    row = np.floor(v / q)
    du = (u / p + 0.5 * (row % 2)) % 1.0 - 0.5
    dv = (v / q) % 1.0 - 0.5
    r = np.sqrt((du * p) ** 2 + (dv * q) ** 2)
    if config.FDM:
        return 0.24 * np.clip(1 - (r / 0.8) ** 2, 0, 1)
    return 0.17 * np.exp(-((r - 0.27) / 0.13) ** 2)


class MailCone(Func):
    """Tapered sleeve of mail from a to b, flat-ended at b."""

    def __init__(self, a, b, ra, rb):
        self.a, self.L, self.ra, self.rb = a, float(np.linalg.norm(b - a)), ra, rb
        self.u, self.v, self.w = frame(b - a)
        m = max(ra, rb) + 0.3
        super().__init__(self._d, np.minimum(a, b) - m, np.maximum(a, b) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        c = [dx * e[0] + dy * e[1] + dz * e[2] for e in (self.u, self.v, self.w)]
        r, th = np.sqrt(c[0] ** 2 + c[1] ** 2), np.arctan2(c[1], c[0])
        rc = self.ra + (self.rb - self.ra) * np.clip(c[2] / self.L, 0, 1)
        n = max(6, round(2 * math.pi * self.rb / config.fdm_pick(0.95, 1.7)))
        d = r - rc - rings(th / (2 * math.pi) * n * config.fdm_pick(0.95, 1.7), c[2])
        return smax(d * 0.85, np.maximum(-c[2] - 0.6, c[2] - self.L), 0.15)


# ------------------------------------------------------------------ body and clothes
def neck_edge(z):
    """Half-angle of the open neck of the jerkin."""
    return np.interp(z, [12.6, 13.4, 15.0, 16.2], [0.0, 0.2, 0.62, 1.0])


class Body(Func):
    def __init__(self):
        super().__init__(self._d, V(-4.2, -5.2, 3.6), V(6.2, 4.2, 17.3))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, ROWS[0, 0], ROWS[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        a = np.abs(th)
        slit = np.clip((0.13 + 0.05 * (HEM - z) - a) * 3.4 / 0.3, 0, 1) * np.clip((BELT - 0.4 - z) / 0.3, 0, 1)  # split up the front of the skirts
        on = np.clip((a - neck_edge(z)) * 3.2 / 0.3, 0, 1) * np.clip((z - HEM - 0.2 * np.sin(5 * th)) / 0.25, 0, 1) * (1 - slit)
        fold = np.clip((12.5 - z) / 5, 0, 1) * 0.1 * np.cos(11 * th + 0.5) * np.clip((z - HEM + 2) / 2, 0, 1)
        nr = config.fdm_pick(24, 14)
        p = config.fdm_pick(0.95, 1.7)
        low = np.clip((HEM + 0.3 - z) / 0.3, 0, 1)
        fl = low * 0.16 * np.cos(6 * th + 0.4) * np.clip((HEM - z) / 1.5, 0, 1)
        rc = rc + on * (0.45 + fold) + (1 - on) * (rings(th / (2 * math.pi) * nr * p, z) + fl)
        rc = np.where(r < 0.6, 1.0, rc)
        hem = ROWS[0, 0] + H + 0.2 * np.sin(7 * th) + slit * 1.1
        return smax(0.8 * (r - rc), np.maximum(hem - Z, Z - H - ROWS[-1, 0]), 0.3)


def on_body(f, th, z, t_max=6.0):
    n = A3(math.sin(th), -math.cos(th), 0)
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), n, t_max=t_max)
    return q, grad(f, q)


def legs(f):
    for sx, hip, knee, ankle, fwd in ((-1, V(-0.6, 0.0, 5.6), V(-1.5, -1.3, 4.0), V(-1.7, -0.9, 1.8), (-0.45, -1.0)),
                                      (1, V(2.5, 0.0, 5.6), V(3.4, 0.0, 4.0), V(3.5, 1.0, 1.8), (0.5, -1.0))):
        top = ankle + UP * 1.0
        f.add(Union([Cone(hip, knee, 1.75, 1.5), Cone(knee, top, 1.5, 1.35)], 0.4), k=0.3)
        body, det = boot_ops(ankle, fwd, s=1.05, ground=H + 0.2)
        f.apply_ops(body)
        f.apply_ops(det)
        # boot strap and buckle
        c, fw = ankle + UP * 0.9, _n(A3(fwd[0], fwd[1], 0))
        f.add(Torus(c, UP, 1.28, config.fdm_pick(0.24, 0.32)), k=0.05)
        f.add(Box(c + _n(fw + A3(sx * 0.9, 0, 0)) * 1.35, (0.38, 0.38, 0.42), 0.1), k=0.05)


def clothes(f):
    fp = config.fdm_pick
    f.add(Body(), k=0.15)
    # seam and laces down the front, below the open neck
    zs = np.linspace(12.4, 8.8, 13)
    P = [on_body(f, 0.0, z) for z in zs]
    if not config.FDM:
        f.sub(Tube([q for q, _ in P], [0.17] * len(P)), k=0.05)
    for z in np.linspace(12.0, 9.2, fp(5, 3)):
        for g in ((-1, 1) if not config.FDM else (1,)):
            (a, na), (b, nb) = on_body(f, -0.17 * g, z - 0.28), on_body(f, 0.17 * g, z + 0.28)
            f.add(Cone(a + na * 0.05, b + nb * 0.05, fp(0.17, 0.45)), k=0.03)
    # rolled edge round the neck opening
    Q = []
    for z in np.linspace(16.0, 12.7, 9):
        Q.append(on_body(f, -float(neck_edge(z)) - 0.04, z)[0])
    for z in np.linspace(12.7, 16.0, 9):
        Q.append(on_body(f, float(neck_edge(z)) + 0.04, z)[0])
    f.add(Tube(Q, [fp(0.24, 0.42)] * len(Q)), k=0.06)
    # studs over the shoulders and down the chest
    for z, ths in ((13.6, (0.75, 1.15)), (12.0, (0.6, 1.05)), (10.4, (0.55, 1.0))):
        for th in ths:
            for g in (-1, 1):
                q, n = on_body(f, g * th, z)
                f.add(Sphere(q + n * 0.02, fp(0.3, 0.42)), k=0.04)
    # belt and buckle
    ring = [on_body(f, t, BELT) for t in np.linspace(0, 2 * math.pi, 37)[:-1]]
    strap(f, [(q + n * 0.05, n) for q, n in ring], 1.35, fp(0.5, 0.6), k=0.05, closed=True)
    q, n = on_body(f, 0.0, BELT)
    B = Local(q + n * 0.1, np.stack([np.cross(UP, n), n, UP], 1))
    f.add(B.box((0, 0, 0), (1.15, 0.4, 1.0), 0.2), k=0.04)
    if not config.FDM:
        f.sub(B.box((0, 0.45, 0), (0.7, 0.3, 0.55), 0.1), k=0.04)
        f.add(B.cone((-0.75, 0.32, 0), (0.7, 0.32, 0), 0.19), k=0.03)
    # back seam
    if not config.FDM:
        f.sub(Tube([on_body(f, math.pi, z)[0] for z in np.linspace(15.2, 9.2, 14)], [0.14] * 14), k=0.05)


def cudgel(f):
    """Knobbed cudgel through a loop at his right hip."""
    q, n = on_body(f, -1.75, BELT)
    d = _n(A3(-0.1, 0.28, -1.0))
    c = q + n * 0.7
    r = config.fdm_pick
    f.add(Tube([c - d * 2.6, c - d * 0.6, c + d * 2.0, c + d * 4.4], [0.55, 0.55, 0.72, 0.98]), k=0.08)
    f.add(Sphere(c - d * 2.8, 0.72), k=0.08)
    f.add(Torus(c, d, 0.68, r(0.3, 0.42)), k=0.08)
    u, v, _ = frame(d)
    for i, a in enumerate(np.linspace(0, 2 * math.pi, r(9, 6), endpoint=False)):  # iron studs
        e = u * math.cos(a) + v * math.sin(a)
        f.add(Sphere(c + d * (2.9 + 0.85 * (i % 2)) + e * (0.86 + 0.07 * (i % 2)), r(0.27, 0.38)), k=0.04)


# ------------------------------------------------------------------ keys and lantern
def key(f, p, d, flat, ln=2.9, s=1.0, bow=True):
    """Key hanging from p along d; its bow and bit lie in the plane of d and flat."""
    fp = config.fdm_pick
    d = _n(d)
    e = _n(np.asarray(flat, float) - d * (np.asarray(flat, float) @ d))
    n = np.cross(d, e)
    r = fp(0.34, 0.52)
    if bow:
        f.add(Torus(p + d * 0.75 * s, n, 0.72 * s, fp(0.31, 0.5)), k=0.04)
    a, b = p + d * 1.5 * s, p + d * (1.4 * s + ln)
    f.add(Cone(a, b, r), k=0.05)
    f.add(Sphere(a + d * 0.2, r + 0.13), k=0.05)
    M = np.stack([e, n, d], 1)
    f.add(Box(b - d * 0.55 + e * 0.7, (0.75, fp(0.33, 0.5), 0.72), 0.1, M), k=0.04)
    if not config.FDM:
        f.sub(Box(b - d * 0.55 + e * 1.2, (0.45, 0.6, 0.16), 0.03, M), k=0.03)


def key_ring(f):
    fp = config.fdm_pick
    dn = _n(-UP - KEY_AX * (-UP @ KEY_AX))
    c = KEY_HAND + dn * RING_R
    n = np.cross(KEY_AX, dn)
    f.add(Torus(c, n, RING_R, fp(0.36, 0.52)), k=0.05)
    for i, a in enumerate(fp((-62, -22, 20, 60), (-52, 0, 52))):
        t = math.radians(a)
        e = dn * math.cos(t) + KEY_AX * math.sin(t)
        d = _n(-UP + KEY_AX * math.sin(t) * 0.75 + n * 0.22 * (-1) ** i)
        key(f, c + e * (RING_R - 0.25), d, (KEY_AX if a > 0 else -KEY_AX) + n * 0.3, ln=(2.5, 2.1, 2.7, 2.2)[i], s=0.95)
    # the key he is looking at, thumbed up out of the fist
    key(f, KEY_HAND + UP * 0.7, UP + A3(0.05, -0.12, 0), KEY_AX, ln=2.9, s=1.0)


def lantern(f):
    fp = config.fdm_pick
    c = LAMP_HAND - UP * 5.0
    L = Local(c, rot_matrix(3, 4, 20))
    f.add(Torus(L.p((0, 0, 3.35)) + UP * 0.35, _n(A3(0.35, 1, 0)), 1.25, fp(0.34, 0.5)), k=0.05)  # bail through the fist
    f.add(Disc(L.p((0, 0, -2.3)), L.p((0, 0, -1.75)), 1.75, 1.75, 0.15), k=0.04)
    f.add(Disc(L.p((0, 0, -1.8)), L.p((0, 0, -1.45)), 1.5, 1.35, 0.1), k=0.04)
    f.add(Disc(L.p((0, 0, 1.2)), L.p((0, 0, 1.65)), 1.75, 1.75, 0.15), k=0.04)
    f.add(Disc(L.p((0, 0, 1.6)), L.p((0, 0, 2.75)), 1.6, 0.65, 0.12), k=0.05)
    f.add(Disc(L.p((0, 0, 2.6)), L.p((0, 0, 3.15)), 0.8, 0.7, 0.12), k=0.05)
    f.add(Disc(L.p((0, 0, -1.7)), L.p((0, 0, 1.4)), 1.12, 1.12, 0.1), k=0.04)  # glass, solid
    m = fp(6, 5)
    for i in range(m):
        a = 2 * math.pi * i / m + 0.3
        e = A3(math.cos(a), math.sin(a), 0) * 1.42
        f.add(L.cone(e + [0, 0, -1.8], e + [0, 0, 1.4], fp(0.31, 0.42)), k=0.05)
    f.add(Torus(L.p((0, 0, -0.1)), L.R[:, 2], 1.4, fp(0.27, 0.36)), k=0.05)
    if not config.FDM:  # flame behind the glass, on the panes toward the front
        for i in range(m):
            a = 2 * math.pi * (i + 0.5) / m + 0.3
            e = A3(math.cos(a), math.sin(a), 0) * 1.08
            f.add(Tube([L.p(e + [0, 0, -1.2]), L.p(e + [0, 0, -0.75]), L.p(e * 1.02 + [0, 0, 0.75])], [0.22, 0.3, 0.1]), k=0.05)


def arms(f):
    fp = config.fdm_pick
    J = {"s": 1.18}
    out = {-1: _n(A3(-0.55, -0.75, 0.5)), 1: _n(A3(0.3, 1.0, -0.15))}
    tgt = {-1: KEY_HAND + A3(-0.5, 1.0, -0.1), 1: LAMP_HAND + A3(0.1, 1.2, -0.5)}
    for sx, l1, l2, pole in ((-1, 4.6, 4.6, (-1.0, 0.1, -0.5)), (1, 4.4, 4.6, (0.75, 0.3, -1.0))):
        E, W = two_bone(SH[sx], tgt[sx], l1, l2, pole)
        d, b = _n(W - E), _n(E - SH[sx])
        J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)] = SH[sx], E, W - d * 0.6
        f.add(Sphere(SH[sx] + A3(-sx * 0.4, 0, 0), 1.7), k=0.5)
        f.apply_ops(arm_ops(J, sx, sleeve=1.0, bare_forearm=True))
        f.add(MailCone(SH[sx] + b * 0.5, SH[sx] + b * (l1 - 0.9), 1.5, 1.45), k=0.1)
        # shoulder of the jerkin: a stitched cap over the mail
        f.add(Ellipsoid(SH[sx] + b * 0.15 - A3(sx * 0.1, 0, 0), (1.85, 1.85, 1.45), np.stack(frame(b), 1)), k=0.15)
        f.add(Torus(SH[sx] + b * 0.85, b, 1.6, fp(0.27, 0.36)), k=0.06)
        # bracer laced over the forearm
        a_, b_ = E + (W - E) * 0.36, E + (W - E) * 0.74
        f.add(Cone(a_, b_, 1.02, 0.85), k=0.05)
        for q, r in ((a_, 1.02), ((a_ + b_) / 2, 0.98), (b_, 0.86)):
            f.add(Torus(q, d, r, fp(0.21, 0.32)), k=0.05)
    f.apply_ops(grip_ops(KEY_HAND, KEY_AX, _n(A3(-0.35, 0.75, 0.35)), 0.42, s=1.28))
    f.apply_ops(grip_ops(LAMP_HAND, _n(A3(1.0, -0.35, 0)), out[1], fp(0.4, 0.5), s=1.28, thumb_end=-1))


# ------------------------------------------------------------------ head
def head(f):
    fp, rf = config.fdm_pick, config.r_feature
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(0.75, -0.7, 15.6), L.p((0, 0.4, -1.3)), 1.8, 1.65), k=0.5)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.45, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):  # heavy jowls
        f.add(L.ell((sx * 1.15, -1.0, -1.75), (0.75, 0.9, 0.85)), k=0.3)
    f.add(L.ell((0, -1.85, -2.05), (1.2, 0.85, 0.65)), k=0.3)
    f.apply_ops(det)
    f.add(L.ell((0, -2.35, -0.72), (0.72, 0.5, 0.42)), k=0.15)  # broad flat nose
    for sx in (-1, 1):
        f.add(L.sphere((sx * 0.52, -2.35, -0.8), 0.34), k=0.1)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.27, -2.75, -0.98), 0.15), k=0.05)
        up = 0.32 if sx > 0 else 0.0  # one brow up, the other eye screwed small
        f.sub(L.ell((sx * 0.72, -2.2, 0.06), (0.52, 0.36, 0.3 + 0.35 * up), rot_matrix(0, -sx * 8, 0)), k=0.08)
        f.add(L.sphere((sx * 0.7, -1.82, 0.05), 0.42), k=0.03)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.68 - 0.06, -2.24, -0.05), 0.13), k=0.03)
            if sx < 0:
                f.add(L.ell((sx * 0.7, -2.1, -0.28), (0.5, 0.24, 0.17)), k=0.06)  # squeezed lower lid
        Q = [L.p((sx * 0.3, -2.33, 0.42 + up * 0.8)), L.p((sx * 0.85, -2.2, 0.55 + up * 1.4)), L.p((sx * 1.45, -1.65, 0.5 + up))]
        f.add(Tube(Q, [fp(0.32, 0.55), fp(0.36, 0.58), fp(0.3, 0.55)]), k=0.08)
        # pointed ears: the right one torn short, the left one ringed
        tip = (sx * 2.8, 0.95, 0.2)
        f.add(L.cone((sx * 1.6, 0.25, -0.45), tip, 0.74, rf(0.3)), k=0.2)
        if not config.FDM:
            f.sub(L.cone((sx * 1.95, -0.4, -0.35), (sx * 2.45, 0.3, 0.0), 0.3, 0.14), k=0.12)
        # sideburns: stiff locks down the jaw
        for i in range(fp(5, 3)):
            t = i / fp(4, 2)
            a = L.p((sx * (1.72 - 0.1 * t), -0.35 - 0.75 * t, -0.75 - 0.75 * t))
            f.add(Tube([a, L.p((sx * (1.98 - 0.1 * t), -0.75 - 0.75 * t, -1.5 - 0.7 * t)), L.p((sx * (1.85 - 0.12 * t), -1.05 - 0.7 * t, -2.2 - 0.6 * t))],
                       [fp(0.4, 0.55), fp(0.42, 0.55), fp(0.24, 0.5)]), k=0.07)
    f.sub(L.ell((-2.45, 0.6, 0.45), (0.5, 1.0, 0.4), rot_matrix(0, 40, 0)), k=0.05)  # the bite out of the torn ear
    f.add(Torus(L.p((2.35, 0.5, -0.75)), HEAD_R @ A3(0.3, 1, 0), fp(0.5, 0.6), fp(0.3, 0.52)), k=0.05)
    # mouth pushed out in thought, tusks over the upper lip
    f.add(Tube([L.p((x, -2.62 + 0.4 * x * x, -1.72 - 0.1 * x)) for x in np.linspace(-1.0, 1.0, 9)], [fp(0.3, 0.5)] * 9), k=0.1)
    if not config.FDM:
        f.sub(Tube([L.p((x, -2.72 + 0.42 * x * x, -1.42 - 0.1 * x)) for x in np.linspace(-1.0, 1.0, 9)], [0.13] * 9), k=0.05)
    for sx in (-1, 1):
        f.add(Tube([L.p((sx * 0.8, -2.3, -1.8)), L.p((sx * 1.0, -2.5, -1.3)), L.p((sx * 1.08, -2.42, -0.65))], [fp(0.38, 0.5), fp(0.35, 0.52), fp(0.2, 0.5)]), k=0.05)
    # shaved head, a bound topknot falling back
    f.add(L.ell((0, 1.0, 2.0), (0.95, 0.95, 0.5)), k=0.15)
    f.add(Torus(L.p((0, 1.25, 2.6)), HEAD_R @ _n(A3(0, 0.35, 1)), 0.45, fp(0.3, 0.42)), k=0.06)
    for i, (ox, oy) in enumerate(((0, 0), (-0.32, 0.12), (0.32, 0.12), (0, 0.35))):
        Q = spline([L.p((ox * 0.8, 1.15 + oy, 2.1)), L.p((ox, 1.55 + oy, 3.2)), L.p((ox * 1.5, 2.6 + oy, 3.0)), L.p((ox * 1.8, 3.1 + 0.6 * oy, 1.6)), L.p((ox * 1.3, 3.0, 0.3 - 0.35 * i))], 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.38, fp(0.42, 0.52), fp(0.25, 0.48)])), k=fp(0.06, 0.2))
    if not config.FDM:  # wrinkled brow, scar over the scalp
        for z in (1.15, 1.5):
            f.sub(Tube([f.surface_point(L.p((0, 0, z)), HEAD_R @ A3(math.sin(a), -math.cos(a), 0.05), t_max=3.5) for a in np.linspace(-0.55, 0.55, 8)], [0.12] * 8), k=0.05)


# ------------------------------------------------------------------ cell door and prisoner
def stone(f, c, e, seed, tilt=(0, 0, 0)):
    b = Box(c, e, 0.3, rot_matrix(*tilt))
    n = Noise3(1.1, seed)
    f.add(Func(lambda X, Y, Z: b(X, Y, Z) + 0.12 * n(X, Y, Z), *b.bbox()), k=0.03)


def door(f):
    fp = config.fdm_pick
    # jamb: four rough courses, the top one broken off
    f.add(Box(V(-7.6, 6.3, 6.6), (0.95, 0.95, 7.2), 0.2), k=0)
    for i, (z, h_) in enumerate(((1.6, 1.75), (5.2, 1.7), (8.8, 1.7), (12.4, 1.7))):
        stone(f, V(-7.6 + 0.08 * (-1) ** i, 6.35, z), (1.2, 1.2, h_), 30 + i, (0, 0, 3 * (-1) ** i))
    f.add(Box(V(-7.6, 6.4, 13.8), (0.9, 0.95, 1.1), 0.3, rot_matrix(8, -24, 10)), k=0.15)
    r = fp(0.5, 0.6)
    top = 13.4
    for i, x in enumerate(BARS):
        e = i in (0, len(BARS) - 1)
        f.add(Cone(V(x, DOOR_Y, -0.2), V(x, DOOR_Y, top + 0.4), r + (0.14 if e else 0)), k=0.04)
        f.add(Tube([V(x, DOOR_Y, top + 0.6), V(x, DOOR_Y, top + 1.3), V(x, DOOR_Y, top + 2.5)], [r, r + 0.25, fp(0.3, 0.5)]), k=0.05)
    for z in (1.1, 4.3, top):
        f.add(Box(V(-1.5, DOOR_Y, z), (4.9, fp(0.62, 0.7), 0.62), 0.12), k=0.04)
        for x in BARS:
            for g in (-1, 1):
                f.add(Sphere(V(x, DOOR_Y + g * fp(0.62, 0.7), z), fp(0.32, 0.4)), k=0.03)
    for z in (4.3, top - 1.2):  # strap hinges into the jamb
        f.add(Cone(V(-7.2, DOOR_Y - 0.35, z), V(-5.6, DOOR_Y, z), 0.6), k=0.06)
    # lock box with a keyhole
    f.add(Box(V(2.4, DOOR_Y - 0.1, 8.2), (1.35, 0.95, 1.6), 0.2), k=0.05)
    f.add(Sphere(V(2.4, DOOR_Y - 1.0, 8.6), 0.62), k=0.05)
    f.sub(Union([Sphere(V(2.4, DOOR_Y - 1.5, 8.65), 0.36), Cone(V(2.4, DOOR_Y - 1.35, 8.5), V(2.4, DOOR_Y - 1.1, 7.6), 0.2, 0.26)], 0), k=0.03)
    # shackle on two links from a staple in the jamb
    p = V(-8.1, 5.0, 10.8)
    f.add(Torus(p, A3(1, 0, 0), 0.6, fp(0.32, 0.5)), k=0.05)
    m = fp(4, 3)
    for i in range(m):
        c = p - UP * (0.95 + 0.98 * i) + A3(0.0, -0.1, 0)
        f.add(Ellipsoid(c, (fp(0.55, 0.6), fp(0.42, 0.58), 0.72)) if config.FDM else
              Torus(c, A3(0, 1, 0) if i % 2 == 0 else A3(1, 0, 0), 0.46, 0.31), k=0.05)
    f.add(Torus(p - UP * (1.6 + 0.98 * m) + A3(0, -0.1, 0), _n(A3(0.3, 1, 0)), 1.0, fp(0.4, 0.52)), k=0.05)


def prisoner(f):
    """Kneeling behind the door, face between two bars, right arm out through the next gap."""
    fp = config.fdm_pick
    # spare key on a loop at the back of the jailer's belt
    q, n = on_body(f, math.pi + 0.36, BELT)
    k0 = q + n * 0.25 - UP * 0.35
    f.add(Torus(k0, A3(1, 0.2, 0), 0.55, fp(0.31, 0.48)), k=0.06)
    end = THIEF_HAND - UP * 2.2 + A3(0, 0.1, 0)
    d = _n(end - k0)
    key(f, k0 + d * 0.3, d, A3(-1, 0.4, 0), ln=float(np.linalg.norm(end - k0)) - 1.6, s=0.95)
    hand = k0 + d * 2.75
    # body: bony back under a ragged shirt, sitting on his heels
    hip, chest = V(-2.3, 9.7, 2.6), V(-2.3, 9.5, 6.4)
    f.add(Union([Ellipsoid(hip, (1.75, 1.45, 1.4)), Cone(hip + UP * 0.5, chest, 1.3, 1.45), Ellipsoid(chest, (1.95, 1.3, 1.45), rot_matrix(12, 0, 0))], 0.5), k=0.1)
    for g in (-1, 1):
        knee = V(-2.3 + g * 1.6, 8.35, 1.05)
        f.add(Union([Cone(hip + A3(g * 0.7, 0, -0.4), knee, 1.0, 0.78), Cone(knee, V(-2.3 + g * 1.3, 10.6, 0.75), 0.72, 0.5)], 0.2), k=0.1)
        f.add(Ellipsoid(V(-2.3 + g * 1.2, 10.75, 0.55), (0.55, 0.6, 0.5)), k=0.1)
    if not config.FDM:  # spine through the shirt, folds
        for i in range(5):
            z = 3.4 + 0.85 * i
            p = f.surface_point(V(-2.3, 9.4, z), A3(0, 1, 0), t_max=4)
            if p is not None:
                f.add(Sphere(p - A3(0, 0.05, 0), 0.32), k=0.12)
        for g in (-1, 1):
            for z in (4.6, 5.6):
                Q = [f.surface_point(V(-2.3, 9.4, z - 0.6 * a), A3(g * math.sin(a), math.cos(a), 0), t_max=4) for a in np.linspace(0.35, 1.5, 7)]
                f.sub(Tube([p for p in Q if p is not None], [0.15] * sum(p is not None for p in Q)), k=0.08)
    m = fp(13, 8)
    for i in range(m):  # ragged tails of the shirt
        a = 2 * math.pi * i / m
        e = A3(math.sin(a), math.cos(a), 0)
        p = f.surface_point(hip + UP * 0.3, e, t_max=3.0)
        if p is not None and p[1] > DOOR_Y + 1.0:
            f.add(Cone(p + UP * 0.2, p + e * 0.1 - UP * (0.9 + 0.35 * (i % 3)), 0.45, fp(0.3, 0.5)), k=0.1)
    # arms: sleeves torn off at the elbow
    for S, T, pole, ax, out in ((chest + A3(1.7, -0.2, 0.7), hand + A3(0.15, 0.95, 0.0), (0.6, 0.0, -0.8), d, _n(A3(0.45, 1, 0.1))),
                                (chest + A3(-1.7, -0.1, 0.7), V(BARS[0] + 0.15, DOOR_Y + 1.15, 9.3), (-0.8, 0.6, -0.6), UP, _n(A3(0.3, 1, 0)))):
        E, W = two_bone(S, T, 3.0, 3.3, pole)
        f.add(Union([Sphere(S, 0.95), Cone(S, E, 0.85, 0.68)], 0.2), k=0.25)
        f.add(Torus(S + (E - S) * 0.75, _n(E - S), 0.66, fp(0.3, 0.42)), k=0.08)
        f.add(Union([Cone(E, W, 0.6, fp(0.45, 0.55)), Sphere(E, 0.66)], 0.1), k=0.1)
        grip = (hand if T[1] < DOOR_Y else V(BARS[0], DOOR_Y, 9.3))
        f.apply_ops(grip_ops(grip, ax, out, fp(0.4, 0.5) if T[1] < DOOR_Y else fp(0.62, 0.72), s=0.95, nails=False))
    # gaunt face, lank hair, long beard hanging out through the bars
    R = rot_matrix(4, 0, 12)
    L = Local(PHEAD, R, PHS)
    f.add(Cone(chest + UP * 0.8, L.p((0, 0.3, -1.2)), 0.8, 0.8), k=0.25)
    body, det, P = head_ops({"hs": PHS, "head": PHEAD, "Rh": R}, hair="none", jaw=0.85, age=0.0, ears=False)
    for sx in (-1, 1):
        det.append(("sub", L.ell((sx * 1.42, -1.35, -1.2), (0.35, 0.6, 0.55)), 0.25))
    f.apply_ops(body + det)
    f.add(L.cone((0, -2.3, 0.0), (0, -3.0, -0.8), 0.3, 0.4), k=0.1)
    if not config.FDM:
        for sx in (-1, 1):
            f.add(Tube([L.p((sx * 0.2, -2.35, 0.5)), L.p((sx * 0.7, -2.25, 0.62)), L.p((sx * 1.3, -1.8, 0.35))], [0.3] * 3), k=0.06)
    f.add(Tube(spline([L.p((0, -2.1, -1.9)), L.p((0.1, -2.7, -2.7)), L.p((-0.1, -2.75, -4.0)), L.p((0.1, -2.6, -5.0))], 4),
               np.interp(np.linspace(0, 1, 13), [0, 0.4, 1], [0.75, 0.85, fp(0.35, 0.5)])), k=0.12)
    for sx in (-1, 1):
        f.add(Tube(spline([L.p((sx * 0.35, -2.4, -1.3)), L.p((sx * 0.8, -2.45, -1.9)), L.p((sx * 0.55, -2.8, -3.2))], 4), np.linspace(fp(0.32, 0.5), fp(0.28, 0.5), 9)), k=0.08)
    m = fp(13, 7)
    for i, a in enumerate(np.linspace(math.radians(70), math.radians(290), m)):
        o = A3(math.sin(a) * 1.85, -math.cos(a) * 2.1, 0)
        l_ = 3.0 + 0.7 * math.sin(2.1 * i)
        Q = spline([L.p((0, 0.4, 2.25)), L.p(o * 0.85 + [0, 0.3, 1.5]), L.p(o * 1.05 + [0, 0.3, 0]), L.p(o * 1.08 + [0, 0.35, -l_ + 0.9])], 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.4, fp(0.44, 0.6), fp(0.3, 0.5)])), k=fp(0.08, 0.2))


# ------------------------------------------------------------------ base
def rat(f, x, y, z, a, s=1.0):
    fp = config.fdm_pick
    L = Local(V(x, y, z), rot_matrix(0, 0, a), s)
    f.add(Union([L.ell((0, 1.1, 0.85), (0.95, 1.2, 0.95)), L.ell((0, -0.1, 1.15), (0.75, 1.0, 0.75), rot_matrix(18, 0, 0))], 0.3), k=0.08)
    f.add(L.cone((0, -0.95, 1.65), (0, -2.1, 1.3), 0.62, 0.3), k=0.12)
    f.add(L.sphere((0, -2.2, 1.32), 0.3), k=0.04)
    for g in (-1, 1):
        f.add(L.ell((g * 0.55, -0.7, 2.25), (0.42, fp(0.3, 0.45), 0.46)), k=0.05)
        f.add(L.sphere((g * 0.42, -1.4, 1.72), 0.2), k=0.02)
        f.add(L.cone((g * 0.45, -0.5, 0.8), (g * 0.35, -1.6, 0.75), 0.34, fp(0.31, 0.5)), k=0.06)
        f.add(L.ell((g * 0.85, 1.1, 0.5), (0.45, 0.85, 0.6)), k=0.08)
        f.add(L.cone((g * 0.95, 0.9, 0.2), (g * 0.95, -0.1, 0.15), 0.32, 0.36), k=0.06)
    Q = spline([L.p((0, 2.1, 0.5)), L.p((0.4, 3.2, 0.2)), L.p((1.5, 3.7, 0.2)), L.p((2.6, 3.2, 0.2))], 5)
    f.add(Tube(Q, np.linspace(0.42, fp(0.32, 0.5), len(Q))), k=0.08)


class Floor(Func):
    def __init__(self, R):
        super().__init__(self._d, V(-R, -R, -0.6), V(R, R, 1.0))

    def height(self, X, Y):
        r = np.sqrt(X * X + Y * Y)
        fade = np.clip((11.45 - r) / 0.9, 0, 1)
        return (heightfield("flagstone", X, Y, 6) + 0.15) * fade - 0.12

    def _d(self, X, Y, Z):
        return (Z - H - self.height(X, Y)) * 0.8


def base_props(f):
    fp = config.fdm_pick
    f.add(Floor(12.5), k=0)
    # bowl of gruel pushed out for the prisoner, and who got to it first
    b = V(6.6, -6.2, 0.2)
    f.add(Disc(b, b + UP * 1.5, 1.35, 2.15, 0.2), k=0.05)
    f.add(Torus(b + UP * 1.45, UP, 1.95, fp(0.3, 0.45)), k=0.05)
    f.sub(Ellipsoid(b + UP * 1.75, (1.65, 1.65, 0.62)), k=0.06)
    for x, y, r in ((0.5, 0.3, 0.42), (-0.5, -0.3, 0.38), (0.2, -0.7, 0.32)):
        f.add(Sphere(b + A3(x, y, 1.15), r), k=0.1)
    f.add(Cone(b + A3(0.3, 0.6, 1.2), b + A3(1.5, 2.5, 2.7), fp(0.33, 0.52)), k=0.05)  # spoon
    rat(f, 2.4, -7.7, 0.2, 72, 1.05)
    # straw drifting out under the door, a gnawed bone
    rng = np.random.default_rng(8)
    n_ = 0
    while n_ < fp(26, 13):
        x, y = rng.uniform(-6.5, 6.5), rng.uniform(4.2, 10.5)
        a = rng.uniform(0, math.pi)
        e = A3(math.cos(a), math.sin(a), 0) * rng.uniform(0.9, 1.6)
        if max(np.hypot(x + e[0], y + e[1]), np.hypot(x - e[0], y - e[1])) > 10.9:
            continue
        r = fp(0.26, 0.45)
        f.add(Cone(V(x, y, 0.42) - e, V(x, y, 0.62) + e, r), k=0.08)
        n_ += 1
    p, d = V(-6.6, -5.0, 0.55), _n(A3(0.8, -0.6, 0))
    s = np.cross(UP, d)
    f.add(Cone(p - d * 1.4, p + d * 1.4, 0.42), k=0.05)
    for g in (-1, 1):
        for h_ in (-1, 1):
            f.add(Sphere(p + d * g * 1.6 + s * h_ * 0.38, 0.5), k=0.08)


def build():
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(config.fdm_pick(0.135, 0.142))
    lo = V(-R, -R, -0.7)
    f = Field(lo, V(R, R, 25.0), h)
    legs(f)
    clothes(f)
    cudgel(f)
    arms(f)
    head(f)
    key_ring(f)
    lantern(f)
    prisoner(f)
    door(f)
    base_props(f)
    if config.FDM:  # round off the thinnest edges and thicken everything a little
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.6) - 0.05
    X, Y, Z = f.grid()
    r = np.sqrt(X ** 2 + Y ** 2)
    rim = r - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    out = bevel_base(META["diam"]) + f.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the shaved head above the base top."""
    return float((HEAD_C + HEAD_R @ A3(0, 0.3, 2.35) * HS)[2] - H)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jailer.py",
#  "items": [
#   {"id": "detail:jailer", "name": "Jailer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/jailer.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["bowl", "cell door", "leather jerkin", "prisoner", "rat", "shackle", "sideburns", "topknot", "torn ear", "tusks"],
#     "gear": ["cudgel", "key ring", "lantern", "spare key"],
#     "pose": ["lantern raised, choosing a key, while a prisoner takes the spare one off his belt"],
#     "race": ["half-orc"],
#     "role": ["jailer"],
#     "weapons": ["club"]}}
#  ]}
# ///
