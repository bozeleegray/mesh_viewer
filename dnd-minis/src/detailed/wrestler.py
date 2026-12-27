"""Wrestler (#1846), Medium NPC, 25 mm base: a steppe champion dancing the eagle dance after his win.

He balances on the right leg with the left knee hauled up, banking like a bird: right wing high, left wing low, fingers
spread as pinions. The prize scarf hangs across his back from forearm to forearm; the prize ram, lying beside him,
has the loose end in its mouth and is eating it.

Wrestler: an elliptical torso profile in a leaning frame (`Torso`), once for the bare chest and belly and once, grown and
cut open in front, for the wrestling jacket, which is only back and sleeves, tied over the belly with a cord. The scarf is
one `Ribbon` (a flat strip along a spline whose width direction turns with it).

Base: trampled grass, the corner post of the ring with its rope let down.

Townsfolk NPC; the SRD has no wrestler, so the base carries the Tribal Warrior stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import head_ops
from detailed.biped import grad, rope_ops, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Wrestler", "diam": 25.0, "size": "M", "height": 29.6, "color": (150, 108, 84)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "wrestler", "armor": "none",
        "weapons": ["unarmed"], "gear": ["prize belt", "prize scarf", "ring rope"],
        "features": ["pointed hat", "open wrestling jacket", "tall boots", "moustache", "prize ram", "grass"],
        "pose": "eagle dance on one leg, arms spread like wings, the prize ram eating his scarf"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(-0.9, 1.0, 10.6), rot_matrix(-7, -9, 6))  # torso frame: origin between the hips
HEAD_R = rot_matrix(2, -3, 15)
HEAD_C = T.p((0.1, -0.7, 12.3))
HS = 1.08

# rows: z, half-width x, half-depth y, centre y
TORSO = np.array([(-2.3, 2.6, 2.3, 0.2), (-0.5, 3.15, 2.7, 0.1), (1.6, 3.35, 3.0, -0.35), (3.4, 3.4, 3.0, -0.45), (5.4, 3.5, 2.6, -0.15),
                  (7.3, 3.6, 2.25, 0.1), (8.7, 2.5, 1.8, 0.25), (9.7, 1.6, 1.5, 0.15)])


class Torso(Func):
    """Torso in the frame T. grow offsets it; jacket=True keeps only the back, flanks and shoulders of it."""

    def __init__(self, grow=0.0, jacket=False):
        self.g, self.jacket = grow, jacket
        self.f = [PchipInterpolator(TORSO[:, 0], TORSO[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 3.7)) - 8.0, T.p((0, 0, 3.7)) + 8.0)

    def _d(self, X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), T.c)]
        x, y, z0 = (T.R[0, i] * d[0] + T.R[1, i] * d[1] + T.R[2, i] * d[2] for i in range(3))
        z = np.clip(z0, TORSO[0, 0], TORSO[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        yy = y - cy
        th, r = np.arctan2(x, -yy), np.sqrt(x * x + yy * yy)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        if not self.jacket:
            return smax(0.85 * (r - rc - self.g), np.maximum(TORSO[0, 0] - z0, z0 - TORSO[-1, 0]), 0.2)
        edge = 1.9 + 0.17 * np.abs(z0 - 8.5) ** 1.15  # half-width of the open front, wider toward the hem
        front = np.where(y < 0.4, edge - np.abs(x), -5.0)
        hem = 3.2 + 0.12 * np.sin(6 * th) - z0
        return smax(smax(0.85 * (r - rc - self.g), np.maximum(hem, z0 - 9.0), 0.15), front, 0.15)


class Ribbon(Func):
    """Flat strip through the points Q: half-width W (scalar or per point), half-thickness t, width along the vectors S."""

    def __init__(self, Q, S, W, t):
        self.Q, self.t = np.asarray(Q, float), t
        T_ = np.gradient(self.Q, axis=0)
        T_ /= np.linalg.norm(T_, axis=1)[:, None]
        S = np.asarray(S, float)
        S = S - T_ * (S * T_).sum(1)[:, None]
        self.S = S / np.linalg.norm(S, axis=1)[:, None]
        self.W = np.broadcast_to(np.asarray(W, float), (len(self.Q),))
        m = self.W.max() + t
        super().__init__(self._d, self.Q.min(0) - m, self.Q.max(0) + m)

    def _d(self, X, Y, Z):
        out = None
        for a, b, sa, sb, wa, wb in zip(self.Q[:-1], self.Q[1:], self.S[:-1], self.S[1:], self.W[:-1], self.W[1:]):
            e = b - a
            dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
            u = np.clip((dx * e[0] + dy * e[1] + dz * e[2]) / (e @ e), 0, 1)
            s = [sa[k] + (sb[k] - sa[k]) * u for k in range(3)]
            p = [dx - e[0] * u, dy - e[1] * u, dz - e[2] * u]
            w = s[0] * p[0] + s[1] * p[1] + s[2] * p[2]
            rest = np.sqrt(np.maximum(p[0] ** 2 + p[1] ** 2 + p[2] ** 2 - w * w, 0))
            q = np.maximum(np.abs(w) - (wa + (wb - wa) * u) + self.t, 0)
            v = np.sqrt(q * q + rest * rest) - self.t
            out = v if out is None else np.minimum(out, v)
        return out


def on_torso(f, deg, z, t_max=5.6):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, (None if q is None else grad(f, q))


# ------------------------------------------------------------------ legs
LEGS = {-1: (T.p((-1.65, 0, -0.3)), V(-2.9, -0.7, 6.3), V(-2.2, 1.1, 2.1), rot_matrix(0, 0, -22)),
        1: (T.p((1.7, -0.3, 0.0)), V(2.9, -5.0, 12.0), V(2.5, -5.0, 6.9), rot_matrix(-14, 0, 6))}


def legs(f):
    """Bare, heavy thighs; tall boots with upturned toes."""
    for sx, (hip, knee, ankle, R) in LEGS.items():
        L = Local(ankle, R)  # boot frame: ankle at the origin, sole at z = -2.1, toe along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -_n(_n(hip - knee) + _n(ankle - knee))  # front of the knee
        ft = _n(fr - th * (fr @ th))
        out = _n(np.cross(ft, th)) * (1 if np.cross(ft, th)[0] * sx > 0 else -1)
        lt = float(np.linalg.norm(knee - hip))
        ln = float(np.linalg.norm(ankle - knee))
        E = lambda q, r, d=th: Ellipsoid(q, r, np.stack(frame(d, up=ft), 1))
        f.add(Union([Cone(hip, knee, 2.15, 1.35), E(hip + th * lt * 0.42 + ft * 0.45 + out * 0.45, (1.5, 1.4, 2.5)),
                     E(hip + th * lt * 0.5 - ft * 0.6, (1.5, 1.35, 2.3)), E(hip + th * lt * 0.72 + ft * 0.5 - out * 0.75, (0.85, 0.85, 1.15)),
                     Ellipsoid(knee + fr * 0.2, (1.42, 1.42, 1.42)), Cone(knee, knee + sh * ln * 0.4, 1.35, 1.4)], 0.35), k=0.5)
        f.add(Ellipsoid(knee + fr * 1.15, (0.78, 0.78, 0.78)), k=0.35)  # kneecap
        # boot: shaft with a stiff rolled top, calf, foot, thick felt sole, toe turned up to a point
        top = knee + sh * ln * 0.36
        f.add(Union([Cone(top, L.p((0, 0.05, -0.6)), 1.55, 1.2), Ellipsoid(top + sh * 0.9 - fr * 0.35, (1.55, 1.55, 1.7)),
                     L.ell((0, -1.1, -1.1), (1.18, 1.9, 0.98)), L.ell((0, 0.45, -1.15), (1.05, 1.08, 0.98))], 0.4), k=0.06)
        f.add(Disc(top - sh * 0.3, top + sh * 0.5, 1.88, 1.8, 0.2), k=0.05)
        Q = spline([L.p((0, -1.6, -1.25)), L.p((0, -2.75, -1.15)), L.p((0, -3.55, -0.55)), L.p((0, -3.75, 0.3))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.45, 1], [0.95, 0.75, config.r_feature(0.33)])), k=0.2)
        e = config.fdm_pick(0.32, 0.45)
        f.add(Union([Disc(L.p((0, y, -1.88 - e)), L.p((0, y, -1.88 + e)), q, None, 0.12) for y, q in
                     ((-2.5, 0.98), (-2.1, 1.16), (-1.6, 1.25), (-1.0, 1.18), (-0.4, 1.1), (0.2, 1.1), (0.55, 1.1))], 0.15), k=0.05)
        u = _n(np.cross(fr, sh))
        for t0, rr in ((-0.4, 0.3), (-1.0, 0.27), (-1.6, 0.24)):  # creases over the instep
            m = _n(fr - sh * (fr @ sh))
            aa = np.linspace(-1.3, 1.3, 11)
            fold_path(f, [ankle + sh * (t0 + 0.2 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.18, t_max=2.8)
        if not config.FDM:  # applique scroll on the outside of the shaft and a seam up the front
            c = (top + sh * 0.5 + ankle) / 2 + sh * 0.1
            for g in (-1, 1):
                o = _n(u * g)
                pts = []
                for a in np.linspace(0, 1.55 * math.pi, 14):
                    r = 0.85 - 0.11 * a
                    q = f.surface_point(c + sh * (r * math.cos(a)), _n(o + m * (0.62 * r * math.sin(a))), t_max=3)
                    if q is not None:
                        pts.append(q)
                if len(pts) > 3:
                    f.add(Tube(pts, [0.2] * len(pts)), k=0.05)
            pts = [f.surface_point(top + (ankle - top) * s, m, t_max=3) for s in np.linspace(0.2, 0.85, 8)]
            pts = [p for p in pts if p is not None]
            f.add(Tube(pts, [0.2] * len(pts)), k=0.05)


# ------------------------------------------------------------------ torso and clothes
def clothes(f):
    fd = config.FDM
    f.add(Torso(), k=0.5)
    for sx in (-1, 1):  # heavy chest over the belly
        f.add(Ellipsoid(T.p((sx * 1.55, -1.75, 6.25)), (1.75, 0.95, 1.2), T.R), k=0.3)
        if not fd:
            f.add(Sphere(T.p((sx * 1.85, -2.68, 5.85)), 0.17), k=0.06)
    f.add(Ellipsoid(T.p((0, -1.35, 2.9)), (2.6, 2.25, 2.2), T.R), k=0.5)
    f.sub(Cone(T.p((0, -2.95, 7.2)), T.p((0, -2.9, 5.6)), 0.22), k=0.2)
    q, n = on_torso(f, 0, 3.35)
    f.sub(Sphere(q + n * 0.02, 0.24), k=0.12)  # navel
    # collarbones
    for sx in (-1, 1):
        f.add(Tube([T.p((sx * 0.4, -1.75, 8.1)), T.p((sx * 1.6, -1.75, 8.35)), T.p((sx * 2.7, -1.2, 8.3))], [0.28] * 3), k=0.25)
    # briefs: a band round the hips cut high over the thighs
    for a in np.linspace(-32, 32, 7):
        q, n = on_torso(f, a, -1.0)
        if q is not None:
            f.add(Ellipsoid(q - n * 0.35, (0.8, 0.7, 1.25), T.R), k=0.3)
    f.add(Ellipsoid(T.p((0, -1.0, -2.1)), (1.3, 1.35, 1.1), T.R), k=0.5)
    for sx in (-1, 1):  # seat and the cut of the leg
        f.add(Ellipsoid(T.p((sx * 1.35, 1.7, -0.9)), (1.6, 1.35, 1.6), T.R), k=0.35)
        hip, knee = LEGS[sx][:2]
        d = _n(_n(knee - hip) + 0.25 * sx * T.R[:, 0])
        u, w, _ = frame(d)
        c = hip + d * 1.15
        ring = []
        for a in np.linspace(0, 2 * math.pi, 31):
            q = f.surface_point(c, u * math.cos(a) + w * math.sin(a), t_max=4.2)
            if q is None:
                continue
            x, _, z = T.R.T @ (q - T.c)
            if z < -1.2 or (x * sx > 0.6 and (sx > 0 or z < -0.2)):  # not on the pelvis below the belt
                ring.append(q)
        for a, b in zip(ring[:-1], ring[1:]):
            if np.linalg.norm(b - a) < 1.5:
                f.add(Cone(a, b, config.fdm_pick(0.3, 0.42)), k=0.06)
    # jacket: back, flanks and shoulders
    f.add(Torso(config.fdm_pick(0.42, 0.58), jacket=True), k=0.03)
    for sx in (-1, 1):  # piping along the open edge
        pts = []
        for z in np.linspace(3.5, 8.6, 13):
            x = sx * (2.05 + 0.17 * abs(z - 8.5) ** 1.15)
            q = f.surface_point(T.p((x, 0.6, z)), -T.R[:, 1], t_max=5)
            if q is not None:
                pts.append(q)
        f.add(Tube(pts, [config.fdm_pick(0.27, 0.42)] * len(pts)), k=0.06)
    # cord tied across the belly, holding the jacket
    pts = [on_torso(f, a, 4.35 - 0.3 * math.cos(math.radians(a))) for a in np.linspace(-78, 78, 23)]
    C = [q + n * 0.12 for q, n in pts if q is not None]
    r = config.fdm_pick(0.3, 0.5)
    f.add(Tube(C, [r] * len(C)), k=0.05)
    if not fd:
        f.apply_ops(rope_ops(C, 0.34))
    q, n = on_torso(f, 0, 4.05)
    f.add(Ellipsoid(q, (0.62, 0.5, 0.52), T.R), k=0.06)
    for sx, l in ((-1, 1.1), (1, 1.35)) if not fd else ():
        e = f.surface_point(T.p((sx * 0.75, 0, 4.05 - l)), -T.R[:, 1], t_max=6)
        f.add(Tube([q, e + n * 0.1], [r, r]), k=0.05)
        f.add(Sphere(e + n * 0.05, r * 1.4), k=0.05)
    # stitched panel seam and drape across the back
    fold_path(f, [T.p((0, 0, z)) for z in np.linspace(3.7, 8.0, 14)], [T.R[:, 1]] * 14, 0.17, 0.17, 0.08, t_max=5)
    for sx in (-1, 1):
        for x0, x1, z0, z1 in ((2.9, 1.0, 7.4, 4.9), (3.0, 1.6, 6.4, 3.9)):
            fold_path(f, [T.p((0, 0, z0 + (z1 - z0) * u)) for u in np.linspace(0, 1, 10)],
                      [T.R @ _n(np.array([sx * (x0 + (x1 - x0) * u), 2.4, 0])) for u in np.linspace(0, 1, 10)], 0.36, 0.15, 0.2, t_max=5.5)
    # prize belt: broad strap, square plaques, a great round boss in front
    B0 = Field(T.c - 9, T.c + 9, 0.2)  # the bare torso, so that the belt does not climb the raised thigh
    B0.add(Torso(0.12))
    B0.add(Ellipsoid(T.p((0, -1.35, 2.9)), (2.6, 2.25, 2.2), T.R), k=0.5)
    pts = [on_torso(B0, a, 1.55) for a in np.linspace(0, 360, 33)]
    pts = [(q, n) for q, n in pts if q is not None]
    strap(f, pts, 1.75, config.fdm_pick(0.4, 0.55), k=0.05)
    for a in (-128, -88, -48, 48, 88, 128, 180):
        q, n = on_torso(B0, a, 1.55)
        if q is None:
            continue
        M = np.stack([_n(np.cross(n, T.R[:, 2])), n, _n(T.R[:, 2] - n * (n @ T.R[:, 2]))], 1)
        B = Local(q, M)
        f.add(B.box((0, 0, 0), (0.78, config.fdm_pick(0.36, 0.95), 0.78), 0.14), k=0.05)
        f.add(B.sphere((0, config.fdm_pick(0.3, 0.85), 0), config.fdm_pick(0.36, 0.5)), k=0.05)
    q, n = on_torso(B0, 0, 1.55)
    q = q + n * config.fdm_pick(0.0, 0.65)  # the FDM strap is thicker
    f.add(Disc(q - n * 1.1, q + n * 0.38, 1.6, 1.5, 0.12), k=0.05)
    f.add(Torus(q + n * 0.36, n, 1.25, config.fdm_pick(0.22, 0.32)), k=0.05)
    f.add(Ellipsoid(q + n * 0.35, (0.6, 0.6, 0.6)), k=0.06)
    if not fd:
        u, w, _ = frame(n)
        for i in range(8):
            a = 2 * math.pi * i / 8
            f.add(Sphere(q + n * 0.4 + (u * math.cos(a) + w * math.sin(a)) * 0.86, 0.19), k=0.04)


# ------------------------------------------------------------------ arms
HANDS = {-1: V(-9.2, -0.6, 25.0), 1: V(9.3, -2.2, 20.6)}
FWD = {-1: (-0.42, -0.1, 0.9), 1: (0.62, -0.3, 0.45)}
ARMS = {}


def _hand(f, wr, c, fwd, palm, thumb, s):
    """Open hand, fingers fanned like pinions and bent slightly back."""
    fwd = _n(fwd)
    pn = _n(np.asarray(palm, float) - fwd * (np.asarray(palm, float) @ fwd))
    sd = np.cross(pn, fwd) * thumb  # toward the thumb
    rf = config.fdm_pick(0.35, 0.52)
    nf = config.fdm_pick(4, 3)
    f.add(Cone(wr, c, 0.72, 0.75), k=0.2)
    f.add(Ellipsoid(c + fwd * 0.1, np.array([1.12, 0.6, 1.1]) * s, np.stack([sd, pn, fwd], 1)), k=0.2)
    for i in range(nf):
        u = 1 - 2 * i / (nf - 1)
        a = c + (sd * u * 0.82 + fwd * 0.75) * s
        d = _n(fwd + sd * u * config.fdm_pick(0.42, 0.62))
        l = (0.98 - 0.16 * abs(u + 0.15)) * s
        b = a + d * l
        e = b + _n(d - pn * 0.22) * l * 0.75
        g = e + _n(d - pn * 0.38) * l * 0.5
        f.add(Union([Cone(a, b, rf * 1.08, rf), Cone(b, e, rf, rf * 0.96), Cone(e, g, rf * 0.96, rf * 0.86)], 0.03), k=0.07)
        f.add(Sphere(a - pn * 0.2, rf * 1.1), k=0.08)
    a = c + (sd * 0.75 - fwd * 0.35) * s
    b = a + _n(sd + fwd * 0.45) * 0.85 * s
    f.add(Union([Cone(a, b, rf * 1.35, rf * 1.1), Cone(b, b + _n(sd * 0.5 + fwd) * 0.75 * s, rf * 1.1, rf * 0.9)], 0.05), k=0.12)


def arms(f):
    """Thick arms in tight jacket sleeves, bunched at the elbow, a cuff at the wrist."""
    for sx, pole in ((-1, (-0.7, 0.35, -0.7)), (1, (0.5, 0.45, -0.4))):
        hand = HANDS[sx] - np.array([sx * config.fdm_pick(0.0, 0.7), 0, 0])  # thicker fingers, same base
        S = T.p((sx * 3.55, 0.15, 7.6))
        fw = _n(FWD[sx])
        E, W = two_bone(S, hand - fw * 1.3, 4.5, 4.3, pole)
        b, d = _n(E - S), _n(W - E)
        ARMS[sx] = (S, E, W)
        inn = _n(_n(S - E) + d)
        f.add(Union([Ellipsoid(S + b * 0.5, (2.0, 1.9, 2.15), np.stack(frame(b), 1)), Cone(S, E, 1.65, 1.3),
                     Ellipsoid(S + b * 2.5 + inn * 0.4, (1.25, 1.25, 1.6), np.stack(frame(b), 1)),
                     Ellipsoid(S + b * 2.4 - inn * 0.5, (1.25, 1.25, 1.7), np.stack(frame(b), 1)),
                     Cone(E, W, 1.32, 0.95), Ellipsoid(E + d * 1.3, (1.42, 1.35, 1.6), np.stack(frame(d), 1))], 0.3), k=0.35)
        # sleeve creases across the inside of the elbow and at the armpit
        sd = _n(np.cross(inn, b))
        for c, ax, t0, rr in ((E, b, -0.55, 0.34), (E, b, -1.2, 0.3), (E, d, 0.55, 0.34), (E, d, 1.25, 0.28), (E, d, 2.1, 0.24), (S, b, 1.3, 0.3)):
            m = _n(inn - ax * (inn @ ax))
            aa = np.linspace(-1.5, 1.5, 13)
            fold_path(f, [c + ax * (t0 + 0.22 * a * a * np.sign(t0)) for a in aa], [m * math.cos(a) + sd * math.sin(a) for a in aa], rr, rr * 0.55, 0.2, t_max=3.2)
        f.add(Disc(W - d * 0.75, W + d * 0.1, 1.2, 1.24, 0.15), k=0.05)
        if not config.FDM:  # shoulder seam
            u, w, _ = frame(b)
            ring = [f.surface_point(S + b * 1.2, u * math.cos(a) + w * math.sin(a), t_max=2.6) for a in np.linspace(0, 2 * math.pi, 31)]
            for a, c in zip(ring[:-1], ring[1:]):
                if a is not None and c is not None and np.linalg.norm(c - a) < 0.8:
                    f.add(Cone(a, c, 0.18), k=0.05)
        _hand(f, W, hand, fw, (sx * 0.3, -0.5, -0.8), sx, config.fdm_pick(1.0, 1.08))


# ------------------------------------------------------------------ head and hat
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(T.p((0, 0.1, 8.6)), L.p((0, 0.35, -1.1)), 2.0, 1.75), k=0.6)  # bull neck
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.35, age=0.0)
    f.apply_ops(body)
    for sx in (-1, 1):  # full cheeks and a second chin
        f.add(L.ell((sx * 1.15, -1.25, -1.05), (0.85, 0.85, 0.85)), k=0.3)
    f.add(L.ell((0, -1.05, -2.25), (1.45, 1.05, 0.7)), k=0.35)
    f.apply_ops(det)
    # shout of triumph: open mouth, upper teeth, tongue
    f.add(L.ell((0, -1.75, -1.65), (1.05, 0.62, 0.85)), k=0.2)
    f.sub(L.ell((0, -2.45, -1.72), (0.82, 0.85, 0.62)), k=0.05)
    for sx in (-1, 1):  # corners of the mouth pulled up
        f.sub(L.ell((sx * 0.66, -2.3, -1.45), (0.45, 0.7, 0.3), rot_matrix(0, -sx * 32, 0)), k=0.06)
    f.add(L.ell((0, -1.95, -1.36), (0.74, 0.36, 0.22)), k=0.03)
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.38, -2.22, 0.78)), L.p((sx * 0.85, -2.12, 1.0)), L.p((sx * 1.42, -1.7, 0.5))], 4)
        f.add(Tube(Q, np.linspace(rf(0.3), rf(0.2), len(Q))), k=0.07)
        f.add(L.ell((sx * 0.66, -1.9, 0.0), (0.44, 0.33, 0.34)), k=0.02)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.62, -2.27, 0.0), 0.13), k=0.03)
        Q = spline([L.p((sx * 0.1, -2.52, -1.02)), L.p((sx * 0.75, -2.45, -0.92)), L.p((sx * 1.35, -2.1, -0.95)), L.p((sx * 1.85, -1.85, -0.5))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [0.3, 0.38, rf(0.2)])), k=0.07)
    f.add(L.ell((0, 0.5, -0.2), (1.85, 2.0, 1.7)), k=0.15)  # cropped hair at the back
    # hat: four stiff brim flaps turned up round a quilted dome that runs to a point with a knot
    K = Local(L.p((0, 0.15, 1.0)), HEAD_R @ rot_matrix(-5, 0, 0), HS)
    t = config.fdm_pick(0.36, 0.52)

    def brim(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), K.c)]
        x, y, z = ((K.R[0, i] * d[0] + K.R[1, i] * d[1] + K.R[2, i] * d[2]) / HS for i in range(3))
        a, r = np.arctan2(x, -y), np.sqrt(x * x + (y / 1.08) ** 2)
        rc = 2.2 + 0.32 * np.clip(z, 0, 2.2)  # flares outward
        top = 1.05 + 0.75 * np.abs(np.cos(2 * a)) ** 0.8
        return smax((np.abs(r - rc) - t) * 0.9, np.maximum(-0.15 - z, (z - top) * 0.8), 0.25) * HS
    f.add(Func(brim, K.c - 4.0, K.c + 4.0), k=0.06)
    prof = PchipInterpolator([-0.2, 0.8, 1.8, 2.8, 3.7, 4.5], [2.15, 2.1, 1.75, 1.1, 0.6, 0.42])

    def dome(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), K.c)]
        x, y, z = ((K.R[0, i] * d[0] + K.R[1, i] * d[1] + K.R[2, i] * d[2]) / HS for i in range(3))
        a, r = np.arctan2(x, -y), np.sqrt(x * x + (y / 1.06) ** 2)
        R = prof(np.clip(z, -0.2, 4.5)) * (1 - 0.055 * np.abs(np.cos(4 * a)) ** 6)
        return smax((r - R) * 0.8, np.maximum(-0.2 - z, z - 4.5), 0.2) * HS
    f.add(Func(dome, K.c - 5.4, K.c + 5.4), k=0.06)
    f.add(Torus(K.p((0, 0, 4.05)), K.R[:, 2], 0.5 * HS, 0.26), k=0.05)
    f.add(K.sphere((0, 0, 4.75), 0.62), k=0.06)
    CROWN = float(K.p((0, 0, 5.37))[2] - H)
    # two silk tails from the back of the hat, blown to his right
    for sx, l in ((-1, 1.0), (1, 0.82)):
        Q = np.array(spline([K.p((sx * 0.55, 2.3, 0.8)), K.p((sx * 0.7 - 0.1, 3.05, -0.4)), K.p((sx * 0.85 - 0.5, 3.1, -2.2 * l)), K.p((sx * 0.95 - 1.1, 3.5, -4.2 * l))], 5))
        f.add(Ribbon(Q, [K.R[:, 0] + 0.25 * K.R[:, 1]] * len(Q), config.fdm_pick(0.62, 0.72), config.fdm_pick(0.34, 0.52)), k=0.06)


# ------------------------------------------------------------------ ram
RH = Local(V(7.3, -5.0, 6.3), rot_matrix(-6, 5, -6), 1.08)  # ram's head: muzzle along -y
SPINE = [V(*p) for p in ((3.9, 8.0, 2.2), (6.2, 5.9, 2.7), (7.4, 3.0, 2.9), (7.7, 0.0, 2.9), (7.4, -2.4, 3.1))]


def scarf(f):
    """The prize scarf: a tail off the right forearm, a swag across the back, over the left forearm, down to the ram."""
    lo = {}
    for sx in (-1, 1):
        S, E, W = ARMS[sx]
        lo[sx] = E + (W - E) * 0.55
    t = config.fdm_pick(0.36, 0.54)
    r, l = lo[-1], lo[1]
    o = 1.35 + t * 0.4  # over the sleeve
    A = [r + np.array([-0.7, -2.0, -6.6]), r + np.array([-0.25, -1.75, -4.2]), r + np.array([0.15, -1.6, -1.6]), r + np.array([0.2, -0.95, 0.75]), r + np.array([0.3, 0.5, o]),
         r + np.array([1.2, 2.0, -0.6]), T.p((-3.4, 3.1, 7.8)), T.p((0, 3.15, 5.9)), T.p((3.4, 3.1, 7.2)),
         l + np.array([-1.0, 1.9, -0.2]), l + np.array([-0.2, 0.4, o]), l + np.array([0.1, -1.2, 0.7]), l + np.array([0.3, -1.9, -2.0]),
         np.array([l[0] + 1.7, -4.2, H + 13.4]), np.array([10.2, -5.3, H + 9.4]), np.array([9.6, -6.9, H + 6.7]), RH.p((0.95, -2.0, -0.85)), RH.p((-0.2, -1.8, -0.8))]
    x, z = np.array([1.0, 0, 0]), UP
    S = [x, x - 0.3 * UP, x, x, x, x + z * 0.8, z + 0.2 * x, z, z - 0.2 * x, -x + z * 0.8, -x, -x, -x, -0.7 * x + np.array([0, 0.7, 0]), np.array([-0.15, 1.0, 0]), np.array([0, 0.8, 0.6]), np.array([0, 0.3, 1.0]), np.array([0, 0.2, 1.0])]
    for i in range(1, len(S)):  # keep the width vectors on one side
        if S[i] @ S[i - 1] < 0:
            S[i] = -S[i]
    n = 7
    Q = np.array(spline(A, n))
    u = np.linspace(0, len(A) - 1, len(Q))
    Sv = np.stack([np.interp(u, range(len(A)), [v[k] for v in S]) for k in range(3)], 1)
    w = np.full(len(A), 1.25)
    w[-3:] = (1.05, 0.75, 0.5)
    Wd = np.interp(u, range(len(A)), w)
    f.add(Ribbon(Q, Sv, Wd, t), k=0.08)
    Sn = Sv / np.linalg.norm(Sv, axis=1)[:, None]
    # hemmed long edges; a knotted fringe on the free tail
    if not config.FDM:
        for g in (-1, 1):
            f.add(Tube(Q[:-9] + Sn[:-9] * (Wd[:-9, None] - 0.25) * g, [0.42] * (len(Q) - 9)), k=0.06)
    for i in np.linspace(-0.85, 0.85, config.fdm_pick(4, 3)):
        p = Q[0] + Sn[0] * i
        f.add(Cone(p + UP * 0.3, p - UP * 1.1 + Sn[0] * i * 0.25, config.fdm_pick(0.32, 0.5)), k=0.06)


def ram(f):
    fd = config.FDM
    Q = np.array(spline(SPINE, 6))
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.25, 0.7, 1], [2.1, 2.55, 2.55, 2.25])), k=0.0)
    # neck
    nb, nt = SPINE[-1] + np.array([0, -0.4, 0.6]), RH.p((0, 0.7, -0.5))
    f.add(Cone(nb, nt, 2.0, 1.35), k=0.6)
    f.add(Sphere(V(4.2, 9.0, 1.7), 1.25), k=0.3)  # fat tail
    # fleece: tight curls all over body and neck
    pr = config.fdm_pick(0.98, 1.5)
    ax = spline(SPINE, 12) + [nb + (nt - nb) * s for s in np.linspace(0.3, 0.72, 3)]
    rng = np.random.default_rng(46)
    got = []
    cand = []
    for i, c in enumerate(ax):
        d = _n(ax[min(i + 1, len(ax) - 1)] - ax[max(i - 1, 0)])
        u, w, _ = frame(d)
        for a in np.linspace(0, 2 * math.pi, 40, endpoint=False) + rng.uniform(0, 0.2):
            q = f.surface_point(c, u * math.cos(a) + w * math.sin(a), t_max=3.8)
            if q is not None and q[2] > H + 0.4:
                cand.append(q)
    for v in rng.normal(size=(160, 3)):  # the tail
        q = f.surface_point(V(4.2, 9.0, 1.7), v, t_max=2.0)
        if q is not None and q[2] > H + 0.4:
            cand.append(q)
    for i in rng.permutation(len(cand)):  # locks of mixed size, no rows
        q, r = cand[i], rng.uniform(0.44, 0.78) * pr
        if all(np.linalg.norm(q - g) > 0.8 * (r + s) for g, _, s in got):
            got.append((q, grad(f, q), r))
    for q, n, r in got:
        f.add(Ellipsoid(q + n * 0.08, (r, r, r)), k=0.07)
        if not fd:
            f.sub(Sphere(q + n * (r + 0.12), 0.36 * r + 0.05), k=0.1)  # the hollow in the curl
    # folded hind leg on the inner side, folded forelegs in front
    for pts, r0, r1 in (((V(4.9, 4.2, 2.0), V(3.6, 1.8, 1.7), V(4.4, 4.6, 0.65)), 1.25, 0.6), ((V(6.0, -2.6, 1.9), V(5.3, -5.4, 1.4), V(5.7, -2.6, 0.65)), 1.05, 0.62),
                        ((V(8.3, -2.8, 1.9), V(8.0, -5.9, 1.4), V(8.4, -3.4, 0.65)), 1.05, 0.62)):
        f.add(Union([Cone(pts[0], pts[1], r0, 0.8), Cone(pts[1], pts[2], 0.72, r1)], 0.12), k=0.2)
    for x, y in ((5.75, -6.2), (8.0, -6.7)):  # cloven hooves of the folded forelegs, pointing forward
        for g in (-1, 1):
            f.add(Cone(V(x + 0.3 * g, y + 0.5, 0.75), V(x + 0.36 * g, y - 0.55, 0.55), 0.5, 0.4), k=0.03)
    # head: long Roman nose, jaw working on the scarf
    L = RH
    f.add(Union([L.ell((0, 0.2, 0.1), (1.3, 1.5, 1.35)), L.cone((0, -0.3, 0.1), (0, -2.2, -0.3), 1.05, 0.72), L.ell((0, -2.45, -0.35), (0.76, 0.66, 0.62)),
                 L.ell((0, -1.3, 0.35), (0.62, 1.3, 0.62))], 0.3), k=0.25)
    f.add(Union([L.cone((0, 0.1, -0.9), (0, -2.1, -1.35), 0.72, 0.46)], 0), k=0.15)  # lower jaw
    for x in (-1, 1):
        if not fd:
            f.sub(L.ell((x * 0.32, -3.0, -0.2), (0.12, 0.2, 0.17), rot_matrix(0, x * 30, 0)), k=0.05)
        f.add(L.sphere((x * 0.98, -0.72, 0.42), 0.36), k=0.04)
        if not fd:
            f.add(Tube([L.p((x * 0.9, -1.15, 0.6)), L.p((x * 1.14, -0.72, 0.82)), L.p((x * 1.2, -0.25, 0.6))], [0.16] * 3), k=0.06)  # heavy lid
            f.sub(L.ell((x * 1.33, -0.78, 0.38), (0.1, 0.22, 0.09)), k=0.03)
        f.add(Tube([L.p((x * 1.2, 0.3, -0.1)), L.p((x * 1.9, -0.1, -0.35)), L.p((x * 2.25, -0.65, -0.75))], [0.42, 0.46, config.r_feature(0.3)]), k=0.08)  # ear
        # horn: ridged spiral from the brow back, down and forward round the ear
        a = np.linspace(0, 1, 34)
        ang = np.radians(100 - 395 * a)
        rad = 1.62 - 0.62 * a
        H_ = [L.p((x * (0.75 + 1.75 * s ** 0.8), 1.0 - rr * math.cos(g) * 1.0, -0.15 + rr * math.sin(g))) for s, g, rr in zip(a, np.pi - ang, rad)]
        rh = 0.84 - 0.42 * a
        if not fd:
            rh = rh * (1 + 0.1 * np.cos(np.arange(34) * math.pi))
        f.add(Tube(H_, np.maximum(rh, config.r_feature(0.3))), k=0.05)
    f.add(L.ell((0, 0.1, 1.2), (0.8, 0.8, 0.55)), k=0.1)  # poll wool
    # winner's collar with a bell
    c = nb + (nt - nb) * 0.62
    d = _n(nt - nb)
    u, w, _ = frame(d)
    ring = []
    for a in np.linspace(0, 2 * math.pi, 25):
        q = f.surface_point(c, u * math.cos(a) + w * math.sin(a), t_max=2.6)
        if q is not None:
            ring.append(q)
    f.add(Tube(ring, [config.fdm_pick(0.4, 0.5)] * len(ring)), k=0.05)
    q = f.surface_point(c, _n(np.array([-0.15, -1.0, -0.5])), t_max=3.5)
    if q is not None:
        f.add(Union([Sphere(q + np.array([0, -0.25, -0.55]), 0.66), Cone(q + np.array([0, -0.25, -0.5]), q + np.array([0, -0.3, -1.1]), 0.5, 0.78)], 0.1), k=0.05)


# ------------------------------------------------------------------ base dressing
POST = V(-7.4, 5.4, 0)


def post_ops():
    """Corner post of the ring with its rope let down along the edge."""
    fd = config.FDM
    ops = [("add", Cone(POST - UP * 0.5, POST + np.array([-0.4, 0.3, 8.2]), 1.0, 0.86), 0.0),
           ("add", Sphere(POST + np.array([-0.42, 0.32, 9.0]), 1.12), 0.1),
           ("add", Torus(POST + np.array([-0.4, 0.3, 7.75]), UP, 0.88, 0.3), 0.05)]
    r = config.fdm_pick(0.46, 0.56)
    t = POST + np.array([-0.3, 0.22, 5.9])
    lines = []
    for dz in (-0.75, 0.0, 0.75):
        lines.append([t + np.array([1.05 * math.cos(a), 1.05 * math.sin(a), dz + 0.12 * math.sin(a)]) for a in np.linspace(0, 2 * math.pi, 19)])
    lines.append(spline([t + np.array([-0.7, -0.8, 0]), t + np.array([-1.2, -2.3, -2.2]), V(-9.3, 1.0, 1.2), V(-9.6, -1.8, 0.5), V(-8.6, -4.6, 0.5), V(-6.6, -7.2, 0.5), V(-4.4, -7.6, 0.55), V(-4.6, -5.9, 0.6), V(-6.2, -5.2, 0.6)], 6))
    lines.append(spline([t + np.array([0.6, 0.85, 0]), t + np.array([1.7, 2.0, -2.4]), V(-4.0, 8.3, 1.0), V(-1.6, 9.5, 0.5), V(0.8, 9.6, 0.45), V(2.2, 8.7, 0.45)], 6))
    for Q in lines:
        ops.append(("add", Tube(Q, [r * 0.95] * len(Q)), 0.05))
        if not fd:
            ops += rope_ops(Q, r)
    ops.append(("add", Sphere(lines[3][-1], r * 1.4), 0.06))
    if not fd:  # grain of the wood
        for a in np.linspace(0, 2 * math.pi, 9, endpoint=False):
            d = np.array([math.cos(a), math.sin(a), 0])
            ops.append(("sub", Cone(POST + d * 1.03 + UP * (0.8 + 0.5 * math.sin(3 * a)), POST + d * 0.97 + UP * (3.6 + math.sin(5 * a)), 0.13), 0.05))
    return ops


def grass_ops(seed):
    """Tufts round the edge, flattened blades where he has danced."""
    rng = np.random.default_rng(seed)
    ops = []
    tip = config.fdm_pick(0.3, 0.5)
    for x, y, n, h in ((-3.4, -9.0, 5, 2.2), (0.6, -9.3, 6, 2.6), (-9.6, 2.9, 4, 2.4), (-5.6, 7.9, 5, 2.8), (-1.4, 6.0, 5, 2.0), (-5.9, 1.4, 4, 1.7), (1.8, 4.4, 4, 1.8), (3.6, -9.0, 5, 2.4)):
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.4, 0.4)
            d = np.array([math.cos(a), math.sin(a), 0])
            hh = h * rng.uniform(0.7, 1.35)
            p = V(x, y, -0.1) + d * config.fdm_pick(0.45, 0.6)
            Q = spline([p, p + d * 0.3 + UP * hh * 0.6, p + d * rng.uniform(0.5, 1.2) + UP * hh], 3)
            ops.append(("add", Tube(Q, np.linspace(config.fdm_pick(0.36, 0.5), tip, len(Q))), 0.08))
    for _ in range(46):  # trampled flat, lying in a swirl round the standing foot
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(2.6, 9.2)
        p = V(-2.2 + r * math.cos(a), r * math.sin(a), 0.22)
        if math.hypot(p[0], p[1]) > 10.4:
            continue
        g = a + math.pi / 2 + rng.uniform(-0.5, 0.5)
        d = np.array([math.cos(g), math.sin(g), 0])
        ops.append(("add", Cone(p, p + d * rng.uniform(1.0, 1.9), 0.38, 0.26), 0.08))
    return ops


def build(seed=1846):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(config.fdm_pick(0.124, 0.127))

    def finish(g, low):
        X, Y, Z = g.grid()
        rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, low, R - 0.1)
        g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
        g.fill_voids()
        return g.to_manifold()
    f = Field(V(-R, -R, -0.7), V(R, R, 32.5), h)
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    scarf(f)
    m = finish(f, R_top - 0.1)
    c = Field(V(-R, -R, -0.7), V(R, R, 11.0), h)
    ram(c)
    r = finish(c, R_top - 0.1)
    g = finish(field_from_ops(post_ops() + grass_ops(seed), h, pad=0.6), R_top - 0.1)
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    out = base + g + r + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat's knot above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wrestler.py",
#  "items": [
#   {"id": "detail:wrestler", "name": "Wrestler", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.6, "preview": "dnd-minis/previews/detail/wrestler.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland"],
#     "features": ["grass", "moustache", "open wrestling jacket", "pointed hat", "prize ram", "tall boots"],
#     "gear": ["prize belt", "prize scarf", "ring rope"],
#     "pose": ["eagle dance on one leg, arms spread like wings, the prize ram eating his scarf"],
#     "race": ["human"],
#     "role": ["wrestler"],
#     "weapons": ["unarmed"]}}
#  ]}
# ///
