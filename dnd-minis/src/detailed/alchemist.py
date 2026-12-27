"""Alchemist (#1727), Small NPC, 25 mm base: a gnome holding a flask at the end of her tongs as it boils over.

She leans away from it on a bent left leg, the right one stretched out toward the flask, her face turned aside behind her
goggles, yelling, the free hand thrown up. The blast has blown her singed hair back; one tuft still smokes.

Clothes: a scorched coat (`Coat`, an elliptical profile swept up a leaning centre line) with a ragged, burnt hem, a vial
bandolier across the chest, long rubber gloves, boots.

Base: cracked tiles, the burner stand the flask was lifted from, the foam running down into a spill that has eaten into the
floor, a broken flask with its shards, and a stack of books with a mortar on top.

Townsfolk NPC; the SRD has no alchemist, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops, open_hand_ops
from detailed.biped import boot_ops, grad
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Alchemist", "diam": 25.0, "size": "S", "height": 20.0, "color": (108, 150, 120)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "alchemist",
        "weapons": ["none"], "gear": ["flask", "tongs", "vial bandolier", "goggles", "burner stand", "mortar", "books"], "armor": "none",
        "features": ["singed hair", "long gloves", "scorched coat", "boiling foam", "broken glass", "cracked tiles"],
        "pose": "leaning away from a flask boiling over in her tongs, face turned aside"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
FLOOR = 0.35  # tile tops above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(2.45, 0.2, 16.1), 1.1
HEAD_R = rot_matrix(4, 9, 24)
FLASK, FLASK_R = V(-7.1, -5.9, 11.7), 1.8
NECK = FLASK + UP * 2.6  # where the tongs hold it
TONG_HAND = V(-4.55, -3.1, 11.5)
TD = _n(NECK - TONG_HAND)
FREE_HAND = V(8.2, -1.2, 15.4)
STAND = V(-7.1, -5.9, 0)
# rows: z, half-width x, half-depth y, centre x, centre y
COAT = np.array([(3.0, 3.9, 3.5, 0.7, 0.8), (5.0, 3.35, 3.0, 0.75, 0.7), (7.2, 2.6, 2.3, 0.95, 0.6), (8.2, 2.35, 2.05, 1.1, 0.6),
                 (10.2, 2.6, 2.2, 1.5, 0.65), (12.0, 2.5, 1.85, 1.85, 0.65), (13.1, 1.7, 1.4, 2.05, 0.6), (14.0, 1.0, 1.0, 2.15, 0.5)])
RX, RY, CX, CY = (PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 5))


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


# ------------------------------------------------------------------ legs and coat
def legs(f):
    for sx, hip, knee, ankle, fwd in ((-1, V(-0.4, 0.4, 6.4), V(-1.75, -0.5, 4.1), V(-2.9, -1.0, FLOOR + 1.3), (-0.5, -1.0)),
                                      (1, V(2.1, 0.6, 6.4), V(3.2, -0.25, 4.2), V(3.0, 1.2, FLOOR + 1.3), (0.45, -1.0))):
        f.add(Union([Cone(hip, knee, 1.45, 1.0), Cone(knee, ankle, 1.0, 0.8)], 0.35), k=0.3)
        f.apply_ops([(o[0], o[1], o[2]) for part in boot_parts(ankle, fwd) for o in part])


def boot_parts(ankle, fwd):
    r = boot_ops(ankle, fwd, s=0.85, ground=H + FLOOR - 0.1)
    return r if isinstance(r, tuple) else (r,)


def hem_z(th):
    """Hem height round the coat: open in front, burnt away in bites on the side of the flask."""
    z = 3.45 + 0.18 * np.sin(5 * th + 1) + 2.4 * np.exp(-(np.abs(th) / 0.33) ** 3)
    for a, w, h in ((-1.15, 0.17, 1.3), (-1.75, 0.13, 0.75), (-0.72, 0.1, 0.6), (1.1, 0.13, 0.7), (2.5, 0.15, 1.0), (-2.6, 0.12, 0.6))[:config.fdm_pick(6, 1)]:
        z = z + h * np.clip(1.25 - np.abs(np.angle(np.exp(1j * (th - a)))) / w * 0.6, 0, 1)
    return z


class Coat(Func):
    def __init__(self):
        super().__init__(self._d, V(-4.8, -4.2, 2.6), V(6.0, 6.0, 14.6))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, COAT[0, 0], COAT[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        low = np.clip((7.8 - z) / 3.4, 0, 1)
        blow = np.clip(np.cos(th - 2.3), 0, 1) ** 2  # tails blown back, away from the flask
        rc = rc + near * low * (0.26 * np.cos(9 * th + 0.8 * np.sin(2 * th)) + 0.1 * np.cos(4 * th + 1) + 0.8 * low * blow)
        # overlapping front edge above the belt
        rc = rc + near * 0.16 * np.clip((th + 0.12 - 0.05 * (z - 8)) / 0.06, 0, 1) * np.clip((0.95 - th) / 0.5, 0, 1) * np.clip((z - 6.2) / 0.5, 0, 1)
        hem = hem_z(th)
        hem = hem + (6.0 - hem) * np.clip((rc - config.fdm_pick(1.0, 2.1) - r) / 0.8, 0, 1)  # hollow under the skirt
        rc = rc + 0.12 * np.clip(1 - np.abs(z - hem - 0.3) / 0.35, 0, 1) * near  # curled, charred edge
        return smax(0.82 * (r - rc), np.maximum(0.6 * (hem + H - Z), Z - H - COAT[-1, 0]), 0.22)


def on_coat(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), np.array([math.sin(a), -math.cos(a), 0]), t_max=5.0)
    return q, grad(f, q)


def clothes(f):
    f.add(Coat(), k=0.1)
    fat = config.fdm_pick(0.0, 0.1)
    # belt and buckle
    ring = [on_coat(f, a, 8.0) for a in np.linspace(0, 360, 49)]
    for dz in (-0.25, 0.0, 0.25):
        f.add(Tube([q + UP * dz for q, _ in ring], [0.34 + fat] * len(ring)), k=0.05)
    q, n = on_coat(f, 12, 8.0)
    B = Local(q, np.stack([np.cross(UP, -n), -n, UP], 1))
    f.add(B.box((0, 0, 0), (0.8, 0.34, 0.7), 0.15, rot_matrix(0, 0, 0)), k=0.04)
    if not config.FDM:
        f.sub(B.box((0, -0.42, 0), (0.48, 0.22, 0.38), 0.06), k=0.03)
        f.add(B.cone((-0.5, -0.2, 0), (0.45, -0.2, 0), 0.15), k=0.02)
    # buttons on the overlap
    for z in (6.9, 9.2, 10.4):
        q, n = on_coat(f, 14, z)
        f.add(Sphere(q + n * 0.02, 0.33 + fat), k=0.04)
    # burnt patches: a ragged dimple with a raised lip
    for deg, z, r in ((-62, 6.0, 0.62), (-95, 10.3, 0.5), (-38, 5.2, 0.4), (150, 6.2, 0.6), (-150, 5.6, 0.55), (172, 10.6, 0.5)):
        q, n = on_coat(f, deg, z)
        u, v, w = frame(n)
        P = [q + (u * math.cos(a) + v * math.sin(a)) * r * (1 + 0.22 * math.sin(3 * a + z)) for a in np.linspace(0, 2 * math.pi, 15)]
        if not config.FDM:
            f.add(Tube(P, [0.2] * 15), k=0.1)
        f.sub(Ellipsoid(q + n * 0.1, (r * 0.85, r * 0.75, config.fdm_pick(0.4, 0.3)), np.stack([u, v, w], 1)), k=0.1)
    # bandolier: from the left shoulder to the right hip, and up the back
    path = [(76, 12.6), (48, 12.0), (24, 11.3), (0, 10.5), (-26, 9.7), (-52, 9.0), (-80, 8.6), (-110, 8.8), (-140, 9.7), (-170, 10.8), (-200, 11.8), (-235, 12.6), (-284, 12.6)]
    P = [on_coat(f, a, z) for a, z in zip(np.interp(np.linspace(0, 12, 49), range(13), [p[0] for p in path]), np.interp(np.linspace(0, 12, 49), range(13), [p[1] for p in path]))]
    for dz in (-0.28, 0.0, 0.28):
        f.add(Tube([q + UP * dz for q, _ in P], [0.32 + fat] * len(P)), k=0.06)
    spots = [(44, 11.9), (22, 11.2), (0, 10.5), (-22, 9.85), (-44, 9.2)]
    spots = spots if not config.FDM else [(38, 11.7), (6, 10.7), (-26, 9.7)]
    rv = config.fdm_pick(0.44, 0.6)
    for i, (a, z) in enumerate(spots):
        a_ = math.radians(a)
        q = f.surface_point(V(float(CX(z)), float(CY(z)), z), np.array([math.sin(a_), -math.cos(a_), 0]), t_max=5.0)
        n = _n((math.sin(a_), -math.cos(a_), 0.1))
        t = _n(UP + np.array([0.22, 0, 0]) + n * 0.1)
        c = q + n * (rv * 0.45)
        f.add(Cone(c - t * 0.75, c + t * 0.35, rv), k=0.04)  # vial
        f.add(Disc(c + t * 0.5, c + t * 1.2, config.fdm_pick(0.31, 0.5)), k=0.03)  # cork
        f.add(Torus(c + t * 0.75, t, config.fdm_pick(0.3, 0.42), config.fdm_pick(0.15, 0.2)), k=0.03)
        f.add(Torus(c - t * 0.15, t, rv - 0.02, config.fdm_pick(0.16, 0.18)), k=0.04)  # leather loop
    # turned-up collar
    N = V(2.15, 0.5, 13.1)
    d = _n((0.1, -0.05, 1))
    L = Local(N, np.stack(frame(d, up=(0, 1.0, 0)), 1))

    def collar(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - N[0] - 0.1 * (Z - N[2]), Y - N[1], Z - N[2]
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        t = config.fdm_pick(0.4, 0.55)
        top = 0.35 + 1.25 * np.clip((np.abs(th) - 0.35) / 1.2, 0, 1)
        return smax((np.abs(r - 1.75 - 0.28 * z) - t) * 0.9, np.maximum((z - top) * 0.8, -0.6 - z), 0.2)
    f.add(Func(collar, N - 3.0, N + 3.0), k=0.12)


# ------------------------------------------------------------------ arms
def arms(f):
    """Coat sleeves pushed into long rubber gloves with rolled, flared cuffs."""
    v = _n(UP - TD * (UP @ TD))
    for sx, S, hand, l1, l2, pole in ((-1, V(-0.35, 0.25, 11.9), TONG_HAND + v * 0.6 - TD * 0.5, 3.1, 3.2, (-0.6, 0.7, -0.9)),
                                      (1, V(4.0, 0.55, 12.0), FREE_HAND, 3.3, 3.6, (0.5, 0.7, -1.0))):
        E, W = two_bone(S, hand, l1, l2, pole)
        d, e = _n(W - E), _n(E - S)
        W = W - d * 0.95
        f.add(Union([Sphere(S, 1.4), Cone(S, E, 1.35, 1.12), Cone(E, W, 1.08, 0.75)], 0.35), k=0.35)
        u = _n(np.cross(e, d))
        for t, r in ((0.5, 0.18), (1.0, 0.16)):  # sleeve creases above the elbow
            f.sub(Torus(S + (E - S) * (1 - 0.22 * t), _n(e + u * 0.2 + d * 0.25), 1.34, r), k=0.2)
        a = E + d * 0.55
        ln = float((W - a) @ d)
        L = Local(a, np.stack(frame(d), 1))

        def glove(X, Y, Z, L=L, ln=ln):
            x, y, z = to_local(L, X, Y, Z)
            r, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
            t = np.clip(z / ln, 0, 1)
            wr = config.fdm_pick(0.07, 0.03) * np.sin(2 * math.pi * z / 0.75 + np.sin(th)) * np.clip((t - 0.25) * 4, 0, 1)  # rubber wrinkles
            return smax((r - (0.82 + 0.55 * (1 - t) ** 1.5 + wr)) * 0.85, np.maximum(-z, z - ln - 0.2), 0.3)
        f.add(Func(glove, a - 3.6, a + 3.6), k=0.05)
        f.add(Torus(a + d * 0.15, d, 1.22, config.fdm_pick(0.32, 0.42)), k=0.06)  # rolled edge
        f.add(Cone(W - d * 0.3, hand - d * 0.2, 0.78, 0.72), k=0.15)
        if sx > 0:
            f.apply_ops(open_hand_ops(hand + d * 0.35, _n(d + np.array([0.15, 0, 0.55])), _n((-0.75, -0.75, 0.1)), s=config.fdm_pick(1.48, 1.25), curl=0.3, spread=config.fdm_pick(0.3, 0.2)))
    f.apply_ops(grip_ops(TONG_HAND, TD, v, 0.72, s=1.1, nails=False))


# ------------------------------------------------------------------ tongs, flask and foam
def tongs(f):
    s = _n(np.cross(TD, UP))
    r = config.r_haft(0.42)
    ln = float((NECK - TONG_HAND) @ TD)
    for sg in (-1, 1):
        p = lambda t, o: TONG_HAND + TD * t + s * (o * sg)
        f.add(Tube(spline([p(-2.3, 0.62), p(-0.8, 0.36), p(0.9, 0.32), p(1.7, 0.0), p(2.5, -0.6), p(ln - 0.5, -1.12), p(ln + 0.55, -0.95)], 5), [r] * 31), k=0.05)
        f.add(Torus(p(-3.0, 0.72), _n(np.cross(TD, s)), 0.68, config.fdm_pick(0.34, 0.5)), k=0.06)  # finger loops
    f.add(Cone(TONG_HAND + TD * 1.7 - UP * 0.45, TONG_HAND + TD * 1.7 + UP * 0.45, 0.5), k=0.04)  # rivet


def flask(f):
    f.add(Sphere(FLASK, FLASK_R), k=0.05)
    f.add(Union([Cone(FLASK + UP * 1.2, FLASK + UP * 2.2, 0.95, 0.72), Cone(FLASK + UP * 2.2, FLASK + UP * 3.7, 0.72, 0.72)], 0.3), k=0.4)
    f.add(Torus(FLASK + UP * 3.75, UP, 0.75, config.fdm_pick(0.27, 0.38)), k=0.05)
    # level of the liquid, bubbles behind the glass
    zc = 0.55
    f.sub(Torus(FLASK + UP * zc, UP, math.sqrt(FLASK_R ** 2 - zc ** 2) + 0.05, config.fdm_pick(0.13, 0.12)), k=0.05)
    rng = np.random.default_rng(3)
    for i in range(config.fdm_pick(16, 7)):
        a, z = rng.uniform(0, 6.28), rng.uniform(-1.1, 0.25)
        q = FLASK + np.array([math.cos(a), math.sin(a), 0]) * math.sqrt(FLASK_R ** 2 - z * z) + UP * z
        f.add(Sphere(q, rng.uniform(0.2, 0.34) + config.fdm_pick(0, 0.12)), k=0.05)


def foam(f):
    """Foam bursting out of the neck, over the shoulder of the flask and down to the burner."""
    rng = np.random.default_rng(1727)
    top = FLASK + UP * 4.0
    jet = spline([top - UP * 0.5, top + V(-0.1, -0.1, 1.0) - UP * H, top + V(-0.7, -0.4, 2.3) - UP * H, top + V(-0.3, -0.8, 3.5) - UP * H], 5)
    o = _n((-0.96, 0.05, 0))
    run = spline([top + o * 0.3, top + o * 1.25 - UP * 0.5, FLASK + o * 1.55 + UP * 1.7, FLASK + o * 1.95, FLASK + o * 1.3 - UP * 1.55, FLASK + o * 0.3 - UP * 2.7, STAND + o * 0.2 + UP * 6.6, STAND + UP * 4.6], 5)
    for P, r0, r1, amp in ((jet, 0.75, 1.0, 0.6), (run, 0.66, 0.6, 0.42)):
        u = np.linspace(0, 1, len(P))
        rr = r0 + (r1 - r0) * u
        f.add(Tube(P, rr * config.fdm_pick(0.85, 1.0)), k=0.1)
        for i in range(0, len(P)):
            for j in range(3):
                n = _n(rng.normal(size=3))
                b = rng.uniform(0.35, 0.72) + config.fdm_pick(0, 0.08)
                f.add(Sphere(P[i] + n * rr[i] * amp * rng.uniform(0.6, 1.25), b), k=config.fdm_pick(0.04, 0.12))
    c = jet[-1]
    for i in range(16):  # head of the plume
        z = 1 - 2 * (i + 0.5) / 16
        n = np.array([math.sqrt(1 - z * z) * math.cos(2.4 * i), math.sqrt(1 - z * z) * math.sin(2.4 * i), z])
        f.add(Sphere(c + n * 1.05, rng.uniform(0.5, 0.85)), k=config.fdm_pick(0.05, 0.12))
    for q, r in ((c + np.array([1.5, 0.5, 0.6]), 0.62), (c + np.array([-0.2, -0.4, 1.9]), 0.6)):  # big bubbles
        f.add(Sphere(q, r), k=0.06)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(2.1, 0.5, 13.3), L.p((0, 0.35, -1.2)), 1.1, 1.05), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.9, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):  # round cheeks, pulled up by the grimace
        f.add(L.ell((sx * 1.05, -1.6, -0.75), (0.62, 0.55, 0.5)), k=0.25)
        # pointed ear
        f.add(L.cone((sx * 1.7, 0.1, -0.35), (sx * 3.0, 0.75, 0.55), 0.62, rf(0.32)), k=0.2)
        if not config.FDM:
            f.sub(L.cone((sx * 2.0, -0.45, -0.25), (sx * 2.65, 0.1, 0.25), 0.26, 0.14), k=0.12)
    # nose
    f.add(L.cone((0, -2.1, 0.0), (0, -2.75, -0.62), 0.32, 0.5), k=0.12)
    for sx in (-1, 1):
        f.add(L.sphere((sx * 0.42, -2.45, -0.72), 0.27), k=0.1)
    # wide, crooked yell with the upper teeth showing
    f.add(L.ell((0.05, -1.75, -1.62), (1.25, 0.62, 0.78), rot_matrix(0, 5, 0)), k=0.2)
    f.sub(L.ell((0.05, -2.3, -1.6), (1.02, 0.8, config.fdm_pick(0.55, 0.42)), rot_matrix(0, 5, 0)), k=config.fdm_pick(0.12, 0.2))
    if not config.FDM:
        f.add(Tube([L.p((0.05 + x, -2.02 + 0.5 * x * x, -1.27 - 0.09 * x)) for x in np.linspace(-0.72, 0.72, 11)], [0.26] * 11), k=0.05)
        for sx in (-1, 1):  # creases beside the mouth
            f.sub(L.cone((sx * 0.75, -2.3, -0.95), (sx * 1.3, -1.85, -1.6), 0.09), k=0.08)
    # goggles
    for sx in (-1, 1):
        c, n = L.p((sx * 0.82, -1.95, 0.2)), L.R @ _n((sx * 0.3, -1, 0.05))
        f.add(Disc(c - n * 0.5, c + n * 0.42, 0.82 * HS), k=0.08)
        f.add(Torus(c + n * 0.42, n, 0.72 * HS, config.fdm_pick(0.25, 0.32)), k=0.04)
        f.sub(Ellipsoid(c + n * 0.62, (0.58, 0.58, config.fdm_pick(0.3, 0.22)), np.stack(frame(n), 1)), k=0.03)
        f.add(Sphere(c + n * -0.15, 0.62), k=0.03)  # lens
        if not config.FDM:  # wide pupil seen through the glass
            f.sub(Sphere(c + n * 0.5 + L.R @ np.array([-0.1, 0, 0.0]), 0.2), k=0.04)
        # raised brow
        Q = spline([L.p((sx * 0.35, -2.3, 1.2)), L.p((sx * 0.9, -2.0, 1.5)), L.p((sx * 1.5, -1.45, 1.15))], 4)
        f.add(Tube(Q, np.linspace(rf(0.32), rf(0.24), len(Q))), k=0.08)
    f.add(L.cone((-0.2, -2.35, 0.25), (0.2, -2.35, 0.25), rf(0.28)), k=0.05)  # bridge
    # hair: a cap of close stubble and tufts blown back from the flask
    f.add(L.ell((0, 0.55, 0.65), (1.98, 2.12, 2.0)), k=0.1)
    wind = L.R.T @ _n((0.7, 0.75, 0.28))
    rng = np.random.default_rng(29)
    n = config.fdm_pick(46, 26)
    longest = (0, None)
    for i in range(n):
        z = 1 - 1.35 * (i + 0.5) / n
        a = 2.39996 * i
        q = np.array([math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z])
        if q[1] < -0.45 and q[2] < 0.72 or (abs(q[0]) > 0.75 and q[2] < 0.1 and q[1] < 0.35):
            continue
        p = np.array([0, 0.55, 0.65]) + q * np.array([1.9, 2.05, 1.95])
        lw = 1.35 + 0.75 * max(0.0, float(q @ wind)) + rng.uniform(-0.25, 0.35)
        d1 = _n(q * 0.75 + wind * 0.6 + rng.normal(size=3) * 0.12)
        d2 = _n(q * 0.35 + wind + rng.normal(size=3) * 0.3)
        Q = spline([L.p(p - q * 0.3), L.p(p + d1 * 0.6 * lw), L.p(p + d1 * 0.6 * lw + d2 * 0.75 * lw)], 4)
        tip = config.fdm_pick(0.3, 0.5)
        f.add(Tube(Q, np.linspace(config.fdm_pick(0.58, 0.72), tip, len(Q))), k=config.fdm_pick(0.06, 0.18))
        if q[2] > 0.75 and Q[-1][2] > longest[0]:
            longest = (Q[-1][2], Q[-1])
    CROWN = float(longest[0] - H)
    # braid blown out behind her, its end frayed and singed
    B = spline([L.p((0.5, 2.1, -0.4)), L.p((0.8, 3.0, -0.5)), L.p((0.8, 3.0, -0.5)) + np.array([1.4, 0.8, 0.5]), L.p((0.8, 3.0, -0.5)) + np.array([2.6, 1.7, 0.2]), L.p((0.8, 3.0, -0.5)) + np.array([3.6, 2.6, 0.9])], 8)
    w = np.linspace(0.95, 0.72, len(B))
    f.add(Tube(B, w * 0.6), k=0.1)
    ph = np.linspace(0, 2 * math.pi * 2.6, len(B))
    for j in range(3):  # three plaited strands
        Q = []
        for i, c in enumerate(B):
            d = _n(B[min(i + 1, len(B) - 1)] - B[max(i - 1, 0)])
            v = _n(UP - d * (UP @ d))
            t = ph[i] + j * 2 * math.pi / 3
            Q.append(c + w[i] * (v * 0.62 * math.sin(t) + np.cross(d, v) * 0.42 * math.sin(2 * t)))
        f.add(Tube(Q, w * config.fdm_pick(0.44, 0.52)), k=config.fdm_pick(0.04, 0.15))
    d = _n(B[-1] - B[-3])
    f.add(Torus(B[-1], d, 0.55, config.fdm_pick(0.34, 0.42)), k=0.05)  # tie
    E = spline([B[-1], B[-1] + d * 0.9 + UP * 0.1, B[-1] + d * 2.0 + UP * 0.7], 5)  # singed brush
    f.add(Tube(E, np.interp(np.linspace(0, 1, len(E)), [0, 0.4, 1], [0.5, 0.85, 0.4])), k=0.1)
    # smoke curling off a tuft
    p = longest[1]
    w = spline([p - UP * 0.25, p + np.array([0.25, 0.1, 0.8]), p + np.array([-0.35, 0.2, 1.7]), p + np.array([0.3, 0.3, 2.6]), p + np.array([1.0, 0.4, 2.7]), p + np.array([0.95, 0.4, 1.95])], 5)
    f.add(Tube(w, np.linspace(config.fdm_pick(0.36, 0.5), config.fdm_pick(0.44, 0.55), len(w))), k=0.12)
    # goggle strap over the hair
    S = []
    for a in np.linspace(math.radians(48), math.radians(312), 34):
        q = f.surface_point(L.p((0, 0.4, 0.25)), L.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=2.35 * HS)
        S.append(L.p((2.02 * math.sin(a), 0.45 - 2.2 * math.cos(a), 0.25)) if q is None else q)
    for dz in (-0.18, 0.18):
        f.add(Tube([s + L.R[:, 2] * dz for s in S], [config.fdm_pick(0.32, 0.42)] * len(S)), k=0.06)


# ------------------------------------------------------------------ base dressing
SPILL = [((-6.6, -6.4), 3.1), ((-3.6, -6.9), 2.1), ((-1.2, -8.2), 1.5), ((-8.4, -2.6), 1.8), ((-1.0, -5.4), 0.9)]


def spill_d(x, y):
    """Signed distance (2D, blended circles) to the edge of the spill."""
    d = np.full(np.broadcast(x, y).shape, 9.0)
    for (a, b), r in SPILL:
        e = np.hypot(x - a, y - b) - r
        h = np.clip(0.5 + 0.5 * (d - e) / 1.3, 0, 1)
        d = d * (1 - h) + e * h - 1.3 * h * (1 - h)
    return d


CRACKS = [[(-4.2, -5.0), (-1.6, -3.3), (0.6, -3.6), (3.0, -2.6), (5.6, -3.4)], [(-1.6, -3.3), (-0.8, 0.0), (-1.9, 3.0), (-1.0, 6.0)], [(-8.0, -1.0), (-6.4, 1.6), (-7.2, 4.4)],
          [(-1.9, 3.0), (-4.8, 4.0)]]


def floor_ops(R_top):
    n1, n2 = Noise2(2.6, 11), Noise2(0.7, 12)
    T, rot = 4.3, math.radians(28)
    rng = np.random.default_rng(5)
    lev = rng.uniform(-0.1, 0.06, (20, 20))
    tilt = rng.uniform(-0.025, 0.025, (20, 20, 2))

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        u, v = x * math.cos(rot) + y * math.sin(rot) + 1.1, -x * math.sin(rot) + y * math.cos(rot) + 0.7
        i, j = np.floor(u / T).astype(int), np.floor(v / T).astype(int)
        uu, vv = u - (i + 0.5) * T, v - (j + 0.5) * T
        e = T / 2 - np.maximum(np.abs(uu), np.abs(vv))
        top = FLOOR + lev[i + 9, j + 9] + tilt[i + 9, j + 9, 0] * uu + tilt[i + 9, j + 9, 1] * vv + 0.03 * n2(x, y)
        # inlaid diamond on every other tile
        dia = np.abs(np.abs(uu) + np.abs(vv) - 1.35)
        top = top - np.where((i + j) % 2 == 0, 0.14 * np.clip(1 - dia / 0.24, 0, 1), 0)
        top = top - 0.32 * np.clip(1 - e / 0.3, 0, 1)
        c = np.full(x.shape, 9.0)
        for P in CRACKS:
            for (ax, ay), (bx, by) in zip(P[:-1], P[1:]):
                dx, dy = bx - ax, by - ay
                t = np.clip(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy), 0, 1)
                c = np.minimum(c, np.hypot(x - ax - t * dx, y - ay - t * dy))
        c = c + 0.12 * n2(x * 1.3, y * 1.3)
        top = top - 0.34 * np.clip(1.2 - c / 0.22, 0, 1)
        s = spill_d(x, y) + 0.25 * n1(x, y)
        pool = 0.55 + 0.05 * np.sin(4.2 * np.hypot(x - STAND[0], y - STAND[1])) * np.clip(-s, 0, 1)
        w = np.clip(-s / 0.7, 0, 1)
        top = top - 0.3 * np.clip(1 - np.abs(s) / 0.4, 0, 1)  # etched line round the spill
        top = top + (pool - top) * w * w * (3 - 2 * w)
        top = top - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    ops = [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.2)), 0.0)]
    r2 = np.random.default_rng(8)  # bubbles on the spill
    pts = [(-4.2, -7.2), (-3.2, -6.0), (-2.2, -7.6), (-4.9, -8.6), (-9.0, -3.2), (-8.0, -2.2), (-1.1, -8.4), (-5.2, -4.6), (-3.6, -8.2), (-6.4, -8.6), (-8.7, -6.8), (-1.2, -5.5), (-4.0, -5.2)]
    for x, y in pts:
        b = r2.uniform(0.4, 0.85)
        ops.append(("add", Sphere(V(x, y, 0.45 + 0.1 * b), b), 0.06))
    return ops


def stand_ops():
    """Iron tripod with a spirit lamp under it, foam settling on the ring."""
    c = STAND
    z = 4.3
    r = config.r_haft(0.42)
    ops = [("add", Torus(c + UP * z, UP, 1.75, r), 0.0)]
    for a in (0.5, 2.6, 4.7):
        o = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", Tube([c + o * 1.75 + UP * z, c + o * 2.1 + UP * 1.6, c + o * 2.35 + UP * 0.45], [r, r, r]), 0.05))
        ops.append(("add", Ellipsoid(c + o * 2.45 + UP * 0.55, (0.62, 0.62, 0.35)), 0.1))
    prof = PchipInterpolator([0, 0.5, 1.3, 1.9, 2.2, 2.7], [1.15, 1.3, 1.2, 0.7, 0.62, 0.62])

    def lamp(X, Y, Z):
        zz = Z - H
        return smax((np.hypot(X - c[0], Y - c[1]) - prof(np.clip(zz, 0, 2.7))) * 0.8, np.maximum(zz - 2.7, -0.3 - zz), 0.12)
    ops.append(("add", Func(lamp, c + np.array([-1.5, -1.5, -0.3]), c + np.array([1.5, 1.5, 2.9])), 0.05))
    ops.append(("add", Torus(c + UP * 2.1, UP, 0.66, config.fdm_pick(0.22, 0.3)), 0.04))
    ops.append(("add", Cone(c + UP * 2.6, c + UP * 4.8, 0.62, 0.55), 0.1))  # flame, drowned in the foam
    rng = np.random.default_rng(4)
    for i in range(22):  # foam heaped on the ring and dripping through it
        a = 2.4 * i
        q = c + np.array([math.cos(a), math.sin(a), 0]) * 1.5 * math.sqrt((i + 0.5) / 22) + UP * (z + 0.75 - 0.9 * (i / 22))
        ops.append(("add", Sphere(q, rng.uniform(0.5, 0.85)), config.fdm_pick(0.05, 0.12)))
    for a, ln in ((3.6, 1.6), (5.6, 2.2), (1.6, 1.3)):
        q = c + np.array([math.cos(a), math.sin(a), 0]) * 1.75 + UP * z
        ops.append(("add", Tube([q, q - UP * ln * 0.6, q - UP * ln], [0.6, config.fdm_pick(0.45, 0.55), 0.62]), 0.1))
    return ops


def glass_ops():
    """The flask that came before: the bottom half with a jagged rim, and shards round it."""
    c = V(5.6, -6.6, FLOOR + 1.25)
    t = config.fdm_pick(0.44, 0.72)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        r, th = np.sqrt(x * x + y * y + z * z), np.arctan2(y, x)
        saw = np.abs(((th * 7 / (2 * math.pi) + 0.15 * np.sin(2 * th)) % 1) - 0.5) * 2
        top = -0.15 + config.fdm_pick(1.1, 0.6) * saw * (0.7 + 0.3 * np.sin(3 * th + 1)) + 0.25 * x
        return smax(np.abs(r - 1.7) - t, (z - top) * 0.6, 0.15)
    ops = [("add", Func(fn, c - 2.4, c + 2.4), 0.0), ("add", Ellipsoid(c - UP * 1.0, (1.4, 1.4, config.fdm_pick(0.55, 1.1))), 0.1)]  # dregs
    big = config.fdm_pick(1.0, 1.3)
    for x, y, a, s in ((2.6, -7.6, 20, 1.0), (8.4, -4.6, 70, 0.9), (3.4, -9.4, 130, 0.8), (7.8, -8.0, 200, 0.75), (2.2, -5.7, 260, 0.75), (8.6, -2.6, 300, 0.75))[:config.fdm_pick(6, 2)]:
        L = Local(V(x, y, FLOOR + 0.2), rot_matrix(config.fdm_pick(14, 4), config.fdm_pick(7, 3), a), s * big)
        h = config.fdm_pick(0.38, 0.65)

        def shard(X, Y, Z, L=L, h=h, s=s * big):  # triangular splinter
            u, v, w = to_local(L, X, Y, Z)
            u, v, w = u / s, v / s, w
            tri = np.maximum(np.maximum(-v - 0.8, 0.88 * u + 0.47 * v - 0.75), -0.8 * u + 0.6 * v - 0.85)
            return smax(tri * s * 0.95, np.abs(w) - h, 0.18)
        ops.append(("add", Func(shard, L.c - 2.2, L.c + 2.2), 0.0))
    return ops


def books_ops():
    """Three books in a crooked stack, a marker hanging out, mortar and pestle on top."""
    ops = []
    z = FLOOR - 0.1
    c = np.array([5.2, 6.2])
    for i, (w, d, h, a, ox, oy) in enumerate(((2.9, 2.2, 0.95, 24, 0, 0), (2.6, 2.0, 0.85, 3, 0.15, -0.1), (2.2, 1.7, 0.85, 38, -0.2, 0.1))):
        k = config.fdm_pick(0.62, 0.92)
        h = config.fdm_pick(h, h + 0.22)
        L = Local(V(c[0] + ox, c[1] + oy, z + h), rot_matrix(0, 0, a))
        for s in (-1, 1):  # boards
            ops.append(("add", L.box((0, 0, s * (h - k / 2)), (w, d, k / 2), 0.1), 0.0))
        ops.append(("add", L.box((-0.12, 0, 0), (w - config.fdm_pick(0.35, 0.27), d - config.fdm_pick(0.3, 0.13), h - 0.1), 0.05), 0.02))
        ops.append(("add", L.box((-w + 0.2, 0, 0), (0.35, d, h), 0.3), 0.05))  # spine
        if not config.FDM:
            for t in (-0.55, 0.0, 0.55):  # raised bands on the spine
                ops.append(("add", L.box((-w + 0.05, t * d, 0), (0.32, 0.17, h * 0.92), 0.12), 0.05))
        z += 2 * h - 0.04
    m = V(c[0] - 0.1, c[1] + 0.1, z)
    prof = PchipInterpolator([0, 0.35, 0.7, 1.5, 2.2], [1.05, 0.95, 0.8, 1.3, 1.5])

    def bowl(X, Y, Z):
        zz = Z - m[2]
        r = np.hypot(X - m[0], Y - m[1])
        out = smax((r - prof(np.clip(zz, 0, 2.2))) * 0.8, np.maximum(zz - 2.2, -0.25 - zz), 0.12)
        return smax(out, -(np.sqrt((r / config.fdm_pick(0.95, 0.65)) ** 2 + ((zz - 2.35) / config.fdm_pick(1.0, 0.45)) ** 2) - 1) * config.fdm_pick(0.95, 0.45), 0.08)
    ops.append(("add", Func(bowl, m + np.array([-1.7, -1.7, -0.3]), m + np.array([1.7, 1.7, 2.4])), 0.03))
    ops.append(("add", Torus(m + UP * 2.12, UP, config.fdm_pick(1.32, 1.2), config.fdm_pick(0.27, 0.4)), 0.05))
    ops.append(("add", Tube([m + np.array([-0.2, 0, 1.5]), m + np.array([0.9, 0.2, 2.9]), m + np.array([1.6, 0.35, 3.75])], [0.62, config.fdm_pick(0.45, 0.52), 0.6]), 0.05))
    return ops


def build(seed=1727):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 25.5), config.vox(0.115))
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    tongs(f)
    flask(f)
    foam(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(floor_ops(R_top) + stand_ops() + glass_ops() + books_ops(), config.vox(0.115), pad=0.6)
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
# {"path": "dnd-minis/src/detailed/alchemist.py",
#  "items": [
#   {"id": "detail:alchemist", "name": "Alchemist", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/alchemist.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["boiling foam", "broken glass", "cracked tiles", "long gloves", "scorched coat", "singed hair"],
#     "gear": ["books", "burner stand", "flask", "goggles", "mortar", "tongs", "vial bandolier"],
#     "pose": ["leaning away from a flask boiling over in her tongs, face turned aside"],
#     "race": ["gnome"],
#     "role": ["alchemist"]}}
#  ]}
# ///
