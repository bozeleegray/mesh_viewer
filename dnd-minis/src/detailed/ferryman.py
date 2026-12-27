"""Ferryman (#1703), Medium NPC, 25 mm base: a gaunt ferryman leaning on his punt pole, the other hand out for the fare.

His weight hangs on the pole and the back foot; the left foot is set forward on the raft. A wide, ragged reed hat shades a hollow
face with a thin beard. The lantern burns on a bent stick at the front of the raft, and a frog has come aboard without paying.

Clothes: `Swept`, an elliptical profile carried up a leaning centre line, is used twice: a long ragged robe, and a patched cape
over it that is open in front. Raft: planks on two cross logs, lashed with rope, on still water with reeds.

Townsfolk NPC; the SRD has no ferryman, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops, open_hand_ops
from detailed.biped import grad, rope_ops
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish, local
from detailed.undead import Tube, spline

META = {"name": "Ferryman", "diam": 25.0, "size": "M", "height": 28.0, "color": (112, 122, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "ferryman", "armor": "none",
        "weapons": ["hook knife"], "gear": ["punt pole", "coin pouch", "lantern", "raft"],
        "features": ["reed hat", "patched cloak", "bare feet", "thin beard", "frog", "reeds", "still water"],
        "pose": "leaning on a punt pole on his raft, weight on the back foot, open hand held out for the fare"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
WATER, DECK = 0.35, 2.35
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


class Swept(Func):
    """Solid garment. rows: (z, half width x, half depth y, centre x, centre y) above the base top; hem(th) is the height of its lower
    edge, th = 0 in front and growing toward the wearer's left; folds(th, z) is added to the radius; slit(z) is the half angle of an
    opening in front, where the garment sinks by `sink`; hollow leaves the underside open this deep."""

    def __init__(self, rows, hem, folds, slit=None, sink=0.8, hollow=0.0, wall=0.9):
        r = self.rows = np.array(rows, float)
        self.f = [PchipInterpolator(r[:, 0], r[:, i]) for i in range(1, 5)]
        self.hem, self.folds, self.slit, self.sink, self.hollow, self.wall = hem, folds, slit, sink, hollow, wall
        self.mean = float(np.mean(hem(np.linspace(-math.pi, math.pi, 90))))
        m = np.array([r[:, 1].max() + 1.6, r[:, 2].max() + 1.6])
        lo, hi = r[:, 3:5].min(0) - m, r[:, 3:5].max(0) + m
        super().__init__(self._d, V(lo[0], lo[1], r[0, 0] - 1.5), V(hi[0], hi[1], r[-1, 0] + 0.4))

    def axis(self, z):
        return V(float(self.f[2](z)), float(self.f[3](z)), z)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z0 = Z - H
        z = np.clip(z0, self.rows[0, 0], self.rows[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        rc = rc + near * self.folds(th, z)
        if self.slit is not None:
            e = np.clip((self.slit(z) - np.abs(th)) / 0.38, 0, 1)
            rc = rc - near * self.sink * e * e * (3 - 2 * e)
        hem = self.mean + (self.hem(th) - self.mean) * np.clip((r - rc + 1.9) / 1.0, 0, 1)  # level inside, ragged along the rim
        if self.hollow:
            hem = hem + self.hollow * np.clip((rc - self.wall - r) / 0.7, 0, 1)
        return smax(0.8 * (r - rc), np.maximum(0.65 * (hem - z0), z0 - self.rows[-1, 0]), 0.2)

    def on(self, f, deg, z, t_max=6.5):
        """Point of the surface of field f at height z, deg from the front toward the wearer's left, and its normal."""
        a = math.radians(deg)
        q = f.surface_point(self.axis(z), D(math.sin(a), -math.cos(a), 0), t_max=t_max)
        return q, grad(f, q)


def ragged(z0, seed, amp=0.5, n=9, tears=()):
    """Hem height with a ragged edge and tears [(angle, half width, depth)]."""
    rng = np.random.default_rng(seed)
    ph, am = rng.uniform(0, 6.28, 4), rng.uniform(0.5, 1, 4)

    def hem(th):
        z = z0 + amp * sum(a * np.sin(k * th + p) for a, p, k in zip(am, ph, (2, 5, n, n + 4))) / 2.4
        for a, w, h in () if config.FDM else tears:
            z = z + h * np.clip(1.3 - np.abs(np.angle(np.exp(1j * (th - a)))) / w, 0, 1)
        return z
    return hem


def patch(f, G, deg, z, w, h, turn, k=0.05):
    """Sewn patch: a raised piece of cloth with big stitches over its edge."""
    q, n = G.on(f, deg, z)
    P = Local(q, np.stack(frame(n), 1) @ rot_matrix(0, 0, turn))

    def fn(X, Y, Z):
        x, y, d = local(P, *np.broadcast_arrays(X, Y, Z))
        return np.maximum(np.maximum(np.abs(x) - w, np.abs(y) - h), np.abs(d) - 1.4)
    lo = Func(fn, q - 2.6, q + 2.6)
    i0 = np.clip(((q - 2.6 - f.lo) / f.h).astype(int), 0, None)
    i1 = np.minimum(((q + 2.6 - f.lo) / f.h).astype(int), f.d.shape)
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    X, Y, Z = f.grid(i0, i1)
    f.d[sl] = np.minimum(f.d[sl], smax(f.d[sl] - config.fdm_pick(0.2, 0.28), lo.fn(X, Y, Z), 0.08)).astype(np.float32)
    if config.FDM:
        return
    for t in np.arange(-0.8, 0.81, 0.4):
        for a, b in (((t * w, h - 0.25), (t * w, h + 0.28)), ((t * w, -h + 0.25), (t * w, -h - 0.28)), ((w - 0.25, t * h), (w + 0.28, t * h)), ((-w + 0.25, t * h), (-w - 0.28, t * h))):
            p = [f.surface_point(P.p((u, v, -1.0)), n, t_max=2.6) for u, v in (a, b)]
            if all(v is not None for v in p):
                f.add(Cone(p[0], p[1], 0.13), k=0.05)


# ------------------------------------------------------------------ frames
POLE_A, POLE_B = V(-9.3, 1.6, WATER - 0.6), V(-7.9, -4.4, 30.4)
PD = _n(POLE_B - POLE_A)


def on_pole(z):
    return POLE_A + PD * ((H + z - POLE_A[2]) / PD[2])


GRIP = on_pole(19.8)
PALM = V(4.3, -8.6, 16.2)
HS = 0.98
HEAD_C, HEAD_R = V(-1.3, -2.5, 24.7), rot_matrix(4, -7, 12)

ROBE = Swept([(5.4, 3.9, 3.6, 0.1, 1.2), (8.5, 3.35, 3.0, 0.1, 1.35), (12.0, 2.8, 2.35, 0.0, 1.45), (14.4, 2.45, 1.95, -0.15, 1.35), (17.5, 2.7, 1.95, -0.5, 0.7),
              (20.2, 2.75, 1.75, -0.8, -0.2), (21.6, 1.75, 1.4, -0.95, -0.8), (22.8, 1.05, 1.05, -1.05, -1.3)],
             ragged(6.1, 3, 0.55, 9, ((0.5, 0.22, 1.7), (-2.2, 0.2, 1.4), (2.0, 0.18, 1.0))),
             lambda th, z: np.clip((13.5 - z) / 6, 0, 1) * (0.32 * np.cos(9 * th + 0.9 * np.sin(2 * th)) + 0.14 * np.cos(4 * th + 1)))
CAPE = Swept([(9.6, 4.3, 3.6, -0.1, 1.9), (12.5, 4.0, 3.3, -0.2, 1.8), (15.5, 3.75, 2.9, -0.4, 1.4), (18.3, 3.55, 2.5, -0.65, 0.6), (20.3, 3.15, 2.15, -0.85, -0.15),
              (21.7, 2.05, 1.7, -0.95, -0.75), (22.7, 1.45, 1.4, -1.05, -1.15)],
             ragged(10.6, 8, 0.7, 8, ((2.7, 0.2, 1.8), (-2.4, 0.16, 1.2), (1.5, 0.16, 1.0))),
             lambda th, z: np.clip((20.5 - z) / 8, 0, 1) * (0.36 * np.cos(8 * th + 0.7 * np.sin(3 * th) + 0.5) + 0.15 * np.cos(3 * th)),
             slit=lambda z: 0.35 + 0.75 * np.clip((21.5 - z) / 9, 0, 1), sink=2.0)


# ------------------------------------------------------------------ man
def legs(f):
    fr = []
    for sx, hip, ankle, fwd in ((1, V(1.4, 0.9, 10.5), V(2.2, -2.6, DECK + 1.0), (0.25, -1)), (-1, V(-1.3, 1.6, 10.5), V(-1.9, 3.4, DECK + 1.0), (-0.75, -1))):
        K, A = two_bone(hip, ankle, 4.2, 4.3, (0.15 * sx, -1, 0.1))
        s = _n(A - K)
        f.add(Union([Cone(hip, K, 1.35, 0.95), Sphere(K, 1.0), Cone(K, A, 0.92, 0.62), Ellipsoid(K + s * 1.5 + D(0, 0.35, 0), (0.85, 0.85, 1.3), np.stack(frame(s), 1))], 0.35), k=0.3)
        body, det = bare_foot_ops(A, fwd, H + DECK - 0.12, s=0.92)
        f.apply_ops(body)
        fr += det
    return fr


def arms(f):
    """Wide sleeves slipping back from thin forearms."""
    v = _n(D(-1.0, 0.75, 0.0))
    v = _n(v - PD * (v @ PD))
    for sx, S, hand, l1, l2, pole in ((-1, V(-3.1, -0.1, 20.0), GRIP + v * 0.75, 3.9, 4.2, (-1.0, 0.2, -1.2)), (1, V(1.6, -0.5, 20.0), PALM + D(-0.1, 1.0, -0.1), 4.6, 4.8, (0.7, 0.4, -1.1))):
        E, W = two_bone(S, hand, l1, l2, pole)
        d = _n(W - E)
        f.add(Union([Sphere(S, 1.45), Cone(S, E, 1.35, 1.15)], 0.3), k=0.5)
        f.add(Cone(E, W, 0.85, 0.6), k=0.2)  # forearm
        # sleeve: flared, hanging below the arm, hollow at the cuff
        c = E + d * 1.9
        dn = _n(-UP + d * (UP @ d))
        f.add(Union([Sphere(E, 1.2), Cone(E, c, 1.15, 1.45), Cone(E + dn * 0.2, c + dn * 1.1, 1.0, 0.95)], 0.4), k=0.25)
        f.sub(Union([Cone(c + d * 2.0, c + d * 1.25, 0.95, 0.8), Cone(c + d * 2.1 + dn * 1.0, c + d * 1.25 + dn * 0.7, 0.5, 0.4)], 0.4), k=0.12)
        f.add(Cone(E, W, 0.74, 0.58), k=0.12)
        for t, r in ((0.35, 0.22), (0.62, 0.2), (0.86, 0.2)):
            p = S + (E - S) * t
            f.sub(Torus(p, _n(_n(E - S) + d * 0.35), 1.42, r), k=0.2)
        if sx < 0:
            f.add(Cone(W, GRIP + v * 0.9, 0.6, 0.55), k=0.15)
            f.apply_ops(grip_ops(GRIP, PD, v, 0.55, s=1.0))
        else:
            f.apply_ops(open_hand_ops(PALM, _n((0.08, -1, 0.12)), (0.12, 0.1, 1), s=config.fdm_pick(1.6, 1.45), curl=0.22, spread=0.22))


def clothes(f):
    fd = config.FDM
    f.add(CAPE, k=0.06)
    # rolled collar and the cord that closes the cape
    N = [CAPE.on(f, a, 21.5)[0] for a in np.linspace(28, 332, 22)]
    f.add(Tube(spline([p + D(0, 0, 0.25 * math.sin(3 * i)) for i, p in enumerate(N)], 3), [0.62] * 64), k=0.15)
    f.add(Tube(spline([N[0], (N[0] + N[-1]) / 2 + D(0, -0.35, -0.35), N[-1]], 5), [config.fdm_pick(0.34, 0.5)] * 11), k=0.06)
    # belt: a rope, on the robe where the cape is open
    pts = [ROBE.on(f, a, 13.9, 3.6)[0] for a in np.linspace(-50, 50, 17)]
    r = config.fdm_pick(0.42, 0.58)
    f.add(Tube(pts, [r] * 17), k=0.05)
    if not fd:
        f.apply_ops(rope_ops(pts, r))
    q, n = ROBE.on(f, 4, 13.9, 4)
    f.add(Sphere(q + n * 0.05, 0.75), k=0.08)
    for x, L in ((-0.55, 3.2), (0.35, 2.5)):
        e = f.surface_point(ROBE.axis(13.9 - L), D(x * 0.3, -1, 0), t_max=6)
        f.add(Tube(spline([q, q + n * 0.3 + D(x * 0.6, 0, -1.0), e + D(x, -0.15, 0)], 5), [r * 0.95] * 11), k=0.08)
        f.add(Sphere(e + D(x, -0.15, 0), r * 1.35), k=0.06)
    # coin pouch by his left hip
    q, n = ROBE.on(f, 42, 13.3, 4)
    c = q + n * 0.75 - UP * 1.3
    f.add(Union([Ellipsoid(c, (1.15, 1.0, 1.3)), Cone(c + UP * 0.9, c + UP * 1.7, 0.6, 0.75)], 0.35), k=0.12)
    f.add(Torus(c + UP * 1.2, UP, 0.62, config.fdm_pick(0.25, 0.4)), k=0.05)
    if not fd:
        for a in range(6):
            t = a * math.pi / 3
            f.sub(Cone(c + D(math.cos(t) * 0.75, math.sin(t) * 0.75, 1.0), c + D(math.cos(t) * 1.2, math.sin(t) * 1.05, 0.0), 0.14, 0.06), k=0.1)
    # hook knife on his right hip: handle up, blade curling forward
    q, n = ROBE.on(f, -40, 13.5, 4)
    a = q + n * 0.45
    t = _n(np.cross(n, UP))
    f.add(Cone(a + UP * 1.3, a - UP * 0.7, config.fdm_pick(0.42, 0.56), config.fdm_pick(0.36, 0.52)), k=0.06)
    A = np.linspace(0, 1, 9)
    B = [a - UP * (0.8 + 2.6 * math.sin(1.9 * s)) + t * 1.5 * (1 - math.cos(2.3 * s)) + n * 0.05 for s in A]
    f.add(Tube(B, np.linspace(config.fdm_pick(0.5, 0.6), config.fdm_pick(0.34, 0.5), 9)), k=0.1)
    # patches
    patch(f, CAPE, 150, 16.3, 1.35, 1.15, 12)
    patch(f, CAPE, 208, 13.6, 1.15, 1.4, -18)
    patch(f, CAPE, 100, 13.8, 1.05, 1.2, 25)
    patch(f, ROBE, 14, 9.6, 1.0, 1.1, -10)


def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(-1.05, -1.0, 21.6), L.p((0, 0.35, -1.2)), 0.95, 0.85), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.82, age=1.0)
    f.apply_ops(body)
    for sx in (-1, 1):  # hollow cheeks and sunk eyes
        f.sub(L.ell((sx * 1.3, -1.5, -1.15), (0.42, 0.5, 0.62)), k=0.35)
        f.sub(L.ell((sx * 0.65, -2.15, -0.35), (0.42, 0.25, 0.14)), k=0.15)
    f.apply_ops(det)
    f.add(L.cone((0, -2.2, 0.15), (0, -2.85, -0.65), 0.27, 0.36), k=0.1)  # beaked nose
    f.add(L.sphere((0, -2.72, -0.85), 0.3), k=0.08)
    for sx in (-1, 1):  # bushy brows
        f.add(Tube([L.p((sx * 0.25, -2.35, 0.42)), L.p((sx * 0.8, -2.2, 0.62)), L.p((sx * 1.35, -1.75, 0.38))], [config.fdm_pick(0.24, 0.4)] * 3), k=0.1)
    # thin beard: a few long strands from the chin, moustache ends hanging beside the mouth
    r0, r1 = config.fdm_pick((0.42, 0.34), (0.6, 0.52))
    for x, y, ln in config.fdm_pick(((-0.5, -1.7, 2.5), (-0.2, -2.0, 3.6), (0.15, -2.05, 4.1), (0.5, -1.75, 2.9), (0.0, -1.7, 3.3)), ((-0.3, -1.85, 2.9), (0.25, -1.9, 3.6))):
        a = L.p((x, y, -2.0))
        f.add(Tube(spline([a + UP * 0.3, a + D(x * 0.2, -0.45, -ln * 0.4), a + D(-x * 0.5 - 0.1, -0.35, -ln * 0.75), a + D(-x * 0.2 + 0.25, -0.6, -ln)], 5), np.linspace(r0, r1, 16)), k=0.1)
    for sx in (-1, 1):
        f.add(Tube(spline([L.p((sx * 0.1, -2.45, -1.15)), L.p((sx * 0.65, -2.3, -1.4)), L.p((sx * 0.95, -2.05, -2.2)), L.p((sx * 0.85, -2.1, -3.0))], 5), np.linspace(r1, r1 * 0.95, 16)), k=0.08)
        # lank hair from under the hat
        for y, x, ln in ((0.6, 1.75, 3.4), (1.3, 1.6, 4.0), (-0.1, 1.85, 2.6))[:config.fdm_pick(3, 1)]:
            a = L.p((sx * x, y, 0.2))
            f.add(Tube(spline([a, a + D(sx * 0.35, 0.05, -ln * 0.5), a + D(sx * 0.1, 0.25, -ln)], 5), np.linspace(0.55, config.fdm_pick(0.5, 0.66), 11)), k=0.35)
    for x in config.fdm_pick((-1.0, -0.2, 0.7), ()):
        a = L.p((x, 2.0, 0.0))
        f.add(Tube(spline([a, a + D(x * 0.1, 0.35, -1.6), a + D(x * 0.25, 0.1, -3.2)], 5), np.linspace(0.7, 0.55, 11)), k=0.3)
    f.add(L.ell((0, 1.05, -0.7), config.fdm_pick((1.75, 1.5, 2.3), (2.0, 1.75, 2.5))), k=0.3)  # hair matted on the neck
    # reed hat: a shallow cone of radial reeds held by hoops, its rim frayed
    G = Local(L.p((0, 0.1, 0.7)), HEAD_R @ rot_matrix(-20, 6, 0))
    n_r = config.fdm_pick(38, 22)
    rng = np.random.default_rng(17)
    fray = rng.uniform(-0.3, 0.2, n_r + 1) * config.fdm_pick(1.0, 0.0)
    for i in (6, 7, 19):
        fray[i] -= config.fdm_pick(0.9, 0.0)
    t = config.fdm_pick(0.6, 0.86)

    def hat(X, Y, Z):
        x, y, z = local(G, *np.broadcast_arrays(X, Y, Z))
        r, a = np.hypot(x, y), (np.arctan2(y, x) / (2 * math.pi) + 0.5) * n_r
        i = np.clip(np.floor(a).astype(int), 0, n_r)
        s = np.abs(np.sin(math.pi * a))
        mid = 3.05 - 0.62 * r + 0.012 * r * r - 0.9 * np.exp(-r / 0.5) * 0.4
        mid = mid + config.fdm_pick(0.14, 0.1) * (s - 0.6) * np.clip(r / 2.5, 0, 1)
        sag = 0.35 * np.cos(np.arctan2(y, x) * 2 + 0.7) * np.clip((r - 3) / 2, 0, 1)
        return smax(0.78 * (np.abs(z - mid - sag) - t), 0.85 * (r - 0.5 * (z - mid - sag) - 5.0 - fray[i] + config.fdm_pick(0.25, 0.1) * (1 - s)), 0.3)
    c = G.p((0, 0, 0.8))
    f.add(Func(hat, c - 6.6, c + 6.6), k=0.0)
    f.add(G.cone((0, 0, 0.3), (0, 0, 1.9), 2.3, 1.5), k=0.3)  # filled under the crown
    f.add(G.cone((0, 0, 1.4), (0, 0, 3.35), 1.2, 0.55), k=0.3)
    f.add(G.sphere((0, 0, 3.45), 0.62), k=0.08)
    for r in (2.3, 4.2):  # hoops
        A = np.linspace(0, 2 * math.pi, 41)
        z = lambda a: 3.05 - 0.62 * r + 0.012 * r * r + 0.35 * math.cos(2 * a + 0.7) * min(max((r - 3) / 2, 0), 1) + t
        f.add(Tube([G.p((r * math.cos(a), r * math.sin(a), z(a))) for a in A], [config.fdm_pick(0.27, 0.36)] * 41), k=0.05)
    CROWN = float(G.p((0, 0, 4.05))[2] - H)
    # chin cord
    f.add(Tube(spline([L.p((-1.75, -0.6, 0.6)), L.p((-1.45, -0.95, -1.2)), L.p((-0.55, -1.5, -2.5)), L.p((0.55, -1.5, -2.5)), L.p((1.45, -0.95, -1.2)), L.p((1.75, -0.6, 0.6))], 5), [config.fdm_pick(0.27, 0.4)] * 26), k=0.05)


def pole(f):
    n = 18
    P = [POLE_A + (POLE_B - POLE_A) * i / n + D(0.1 * math.sin(i * 1.3), 0.1 * math.cos(i * 0.9), 0) * (0 < i < n) for i in range(n + 1)]
    f.add(Tube(P, [config.r_haft(0.55)] * (n + 1)), k=0.04)
    for z in (4.6, 9.7, 14.6, 24.3, 27.8):  # knots in the wood
        c = on_pole(z)
        f.add(Ellipsoid(c, (0.72, 0.72, 0.45), np.stack(frame(PD), 1)), k=0.2)
    f.add(Sphere(POLE_B, 0.72), k=0.15)
    for i in range(4):  # rag binding above the hand
        f.add(Torus(on_pole(22.1 + 0.5 * i), _n(PD + D(0.18, 0.1, 0)), 0.6, 0.34), k=0.06)
    e = on_pole(22.2)
    f.add(Tube(spline([e + D(0, -0.5, 0), e + D(-0.5, -0.9, -0.7), e + D(-0.35, -0.8, -1.7)], 5), [0.42] * 11), k=0.08)


# ------------------------------------------------------------------ raft and river
def lantern(f):
    """Lantern hanging from a bent stick at the front right corner of the raft."""
    a = V(-3.4, -8.9, DECK - 0.4)
    r = config.fdm_pick(0.5, 0.62)
    P = spline([a, a + D(-0.5, 0.2, 3.0), a + D(-1.3, 0.3, 6.3), a + D(-2.9, 0.3, 8.6), a + D(-4.6, 0.7, 8.5), a + D(-5.1, 0.9, 7.6)], 6)
    f.add(Tube(P, np.linspace(r * 1.25, r, len(P))), k=0.08)
    f.add(Tube([a + D(-0.35, 0.1, 2.2), a + D(0.4, -0.2, 3.3)], [0.42, 0.42]), k=0.1)  # stub of a twig
    for i in range(3):
        f.add(Torus(a + UP * (0.75 + 0.45 * i), _n((0.15 * (-1) ** i, 0.1, 1)), 0.68, 0.32), k=0.06)
    c = P[-1] - UP * 2.75
    rr = config.fdm_pick(0.37, 0.52)
    f.add(Torus(c + UP * 2.4, _n((0.3, 1, 0)), 0.62, rr), k=0.05)
    f.add(Disc(c + UP * 1.2, c + UP * 1.95, 1.35, 0.45), k=0.05)
    f.add(Disc(c + UP * 1.05, c + UP * 1.35, 1.5), k=0.05)
    f.add(Disc(c - UP * 1.75, c - UP * 1.2, 1.5, 1.35), k=0.05)
    f.add(Cone(c - UP * 1.2, c + UP * 1.1, 1.12), k=0.05)  # glass
    for i in range(4):
        t = math.pi / 4 + i * math.pi / 2
        o = D(math.cos(t), math.sin(t), 0) * 1.15
        f.add(Cone(c + o - UP * 1.4, c + o + UP * 1.2, rr), k=0.05)
    if not config.FDM:  # flame drawn on the glass
        for i in range(4):
            t = i * math.pi / 2
            o = D(math.cos(t), math.sin(t), 0) * 1.12
            f.add(Tube([c + o - UP * 0.75, c + o - UP * 0.2, c + o * 0.95 + UP * 0.65], [0.32, 0.36, 0.1]), k=0.06)


def frog_ops(L, eyes=2, warts=0, puff=0.0, seed=5):
    """Sitting frog or toad in the frame L (faces -y, sits on z = 0), about 3 mm long at scale 1."""
    rf = config.r_feature
    ops = [("add", L.ell((0, 0.55, 0.95), (1.15, 1.5, 0.95), rot_matrix(-24, 0, 0)), 0.0), ("add", L.ell((0, -0.75, 1.5), (1.05, 1.0, 0.72)), 0.3),
           ("add", L.ell((0, -0.85, 0.95), (0.8 + puff, 0.75 + puff, 0.6 + puff)), 0.25)]
    for sx in (-1, 1):
        ops += [("add", L.ell((sx * 1.15, 1.05, 0.65), (0.55, 1.05, 0.62), rot_matrix(0, 0, -sx * 24)), 0.2),
                ("add", L.cone((sx * 1.45, 0.35, 0.3), (sx * 1.75, -0.45, 0.2), rf(0.3)), 0.12),
                ("add", L.cone((sx * 0.85, -0.45, 0.95), (sx * 1.15, -0.95, 0.2), rf(0.32)), 0.15),
                ("add", L.ell((sx * 1.2, -1.2, 0.18), (rf(0.4), rf(0.45), rf(0.25))), 0.1)]
    spots = {2: ((-0.65, -0.6, 2.05), (0.65, -0.6, 2.05)), 1: ((0.0, -1.05, 2.2),)}[eyes]
    re = 0.42 if eyes == 2 else 0.68
    for q in spots:
        ops += [("add", L.sphere(q, max(re, rf(0.3) / L.s)), 0.1)]
        if not config.FDM:
            d = _n(D(q[0] * 1.2, -1, 0.35))
            t = D(1, 0, 0) - d * d[0]
            ops.append(("sub", L.cone(np.array(q) + d * (re + 0.03) - t * 0.2 * re / 0.42, np.array(q) + d * (re + 0.03) + t * 0.2 * re / 0.42, 0.13), 0.03))
    if not config.FDM:  # wide mouth
        A = np.linspace(-1.25, 1.25, 11)
        ops.append(("sub", Tube([L.p((1.08 * math.sin(a), -0.75 - 1.03 * math.cos(a), 1.32 + 0.12 * abs(math.sin(a)))) for a in A], [0.11 * L.s] * 11), 0.05))
        rng = np.random.default_rng(seed)
        for _ in range(warts):
            a, y = rng.uniform(-1.1, 1.1), rng.uniform(-0.1, 1.7)
            ops.append(("add", L.sphere((math.sin(a) * 1.1, y, 1.05 + 0.8 * math.cos(a) - 0.33 * (y - 0.5)), rng.uniform(0.14, 0.27)), 0.08))
    return ops


def raft(f, R_top):
    n1, n2 = Noise2(4.0, 21), Noise2(1.6, 6)
    drops = [(POLE_A[0] + 0.3, POLE_A[1] - 0.4), (8.6, 7.6)]

    def water(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        top = WATER + 0.07 * n1(x, y) + 0.03 * n2(x, y)
        for a, b in drops:
            e = np.hypot(x - a, y - b)
            top = top + 0.17 * np.cos(e * 4.2) * np.exp(-e / 2.6)
        top = top - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    f.add(Func(water, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.2)))
    for y in (-6.6, 5.8):  # cross logs under the planks
        f.add(Cone(V(-7.6, y, 0.75), V(7.6, y + 0.3, 0.75), 0.85), k=0.1)
        for sx in (-1, 1):
            f.sub(Torus(V(sx * 8.42, y + (0.3 if sx > 0 else 0), 0.75), (1, 0, 0), 0.45, 0.1), k=0.03)
    rng = np.random.default_rng(44)
    ends = [(-7.4, 6.6), (-9.0, 8.3), (-10.2, 9.0), (-9.6, 9.6), (-8.8, 8.2), (-7.2, 7.4)]
    w = 2.35
    for i, (y0, y1) in enumerate(ends):  # planks with grain, worn ends and nail heads
        x = (i - 2.5) * w + 0.1
        P = Local(V(x, (y0 + y1) / 2, DECK - 0.5 + rng.uniform(-0.07, 0.07)), rot_matrix(rng.uniform(-0.5, 0.5), rng.uniform(-2.0, 2.0), rng.uniform(-1.2, 1.2)))
        ln, ph, nk = (y1 - y0) / 2, rng.uniform(0, 6), rng.uniform(-ln_(y0, y1), ln_(y0, y1))

        def plank(X, Y, Z, P=P, ln=ln, ph=ph, nk=nk):
            u, v, h = local(P, *np.broadcast_arrays(X, Y, Z))
            ring = np.hypot(u - 0.3, (v - nk) * 0.35)  # grain flowing round a knot
            g = 0.0 if config.FDM else 0.07 * np.sin(8.5 * u + 0.8 * np.sin(0.7 * v + ph) + 2.2 * np.exp(-ring / 0.5))
            edge = np.abs(v) - ln + 0.25 * np.sin(3.1 * u + ph) + 0.12 * np.sin(7 * u + 2 * ph)
            return smax(smax(np.abs(u) - w / 2 + 0.11, edge, 0.2), np.abs(h) - 0.52 + g, 0.12)
        f.add(Func(plank, P.c - D(1.8, ln + 1, 1.4), P.c + D(1.8, ln + 1, 1.4)), k=0.03)
    r = config.fdm_pick(0.4, 0.55)
    for y in (-6.6, 5.9):  # lashings: rope over every joint, crossed, down round the logs
        for i in range(5):
            x = (i - 2) * w + 0.1
            for s in (-1, 1):
                Q = spline([V(x - 0.75 * s, y - 1.25, DECK - 0.35), V(x - 0.55 * s, y - 0.8, DECK + 0.12), V(x + 0.55 * s, y + 0.8, DECK + 0.12), V(x + 0.75 * s, y + 1.25, DECK - 0.35)], 4)
                f.add(Tube(Q, [r] * len(Q)), k=0.04)
    # reeds and cattails behind the raft
    rr = config.fdm_pick(0.46, 0.6)
    for x, y, h, lx, ly, cat in ((8.3, 5.9, 15.5, 1.1, -0.2, 1), (7.1, 7.7, 19.0, -0.9, 0.6, 1), (9.4, 4.0, 10.5, 0.7, -0.9, 0), (5.9, 9.2, 13.0, 0.9, 0.5, 0), (8.6, 7.0, 8.0, 0.6, 1.0, 0))[:config.fdm_pick(5, 4)]:
        a = V(x, y, 0)
        P = spline([a, a + D(0, 0, h * 0.4), a + D(lx * 0.35, ly * 0.35, h * 0.75), a + D(lx, ly, h)], 5)
        f.add(Tube(P, np.linspace(rr * 1.25, rr, len(P))), k=0.1)
        if cat:
            d = _n(P[-1] - P[-3])
            f.add(Cone(P[-1] - d * 2.9, P[-1] - d * 0.7, 0.9), k=0.05)
            f.add(Cone(P[-1], P[-1] + d * 0.8, rr, config.fdm_pick(0.32, 0.5)), k=0.05)
        for s, t0, lf in ((1, 0.1, 0.5), (-1, 0.25, 0.42)):  # blades
            b = P[int(t0 * (len(P) - 1))]
            o = _n(D(s * 0.9, -0.4 * s, 0)) if x < 9 else _n(D(-0.6, s * 0.8, 0))
            Q = np.array(spline([b, b + o * 0.9 + UP * h * lf * 0.6, b + o * 1.7 + UP * h * lf], 6))
            for e in (-0.3, 0, 0.3):
                f.add(Tube(Q + np.cross(o, UP) * e, np.linspace(config.fdm_pick(0.36, 0.55), config.fdm_pick(0.3, 0.5), len(Q))), k=0.08)
    # lily pads, one of them on the open water in front
    for x, y, a, q in ((6.9, -8.0, 0.6, 1.35), (9.7, -2.6, 2.4, 1.2), (-10.0, -3.9, 4.0, 1.05), (-7.3, 7.9, 1.3, 1.35)):
        c = V(x, y, WATER + 0.12)

        f.add(Ellipsoid(c, (q, q, 0.42)), k=0.0)
        f.sub(Cone(c + D(math.cos(a), math.sin(a), 0) * 0.35 + UP * 0.2, c + D(math.cos(a), math.sin(a), 0) * q * 1.1 + UP * 0.2, 0.12, 0.35), k=0.06)
    f.apply_ops(frog_ops(Local(V(4.9, -4.9, DECK - 0.05), rot_matrix(0, 0, -38), 0.92)))


def ln_(a, b):
    return 0.35 * (b - a)


def build(seed=1703):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 32.0), config.vox(0.125))
    raft(f, R_top)
    toes = legs(f)
    f.add(ROBE, k=0.05)
    arms(f)
    clothes(f)
    f.apply_ops(toes)
    head(f)
    pole(f)
    lantern(f)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ferryman.py",
#  "items": [
#   {"id": "detail:ferryman", "name": "Ferryman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/ferryman.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp", "water"],
#     "features": ["bare feet", "frog", "patched cloak", "reed hat", "reeds", "still water", "thin beard"],
#     "gear": ["coin pouch", "lantern", "punt pole", "raft"],
#     "pose": ["leaning on a punt pole on his raft, weight on the back foot, open hand held out for the fare"],
#     "race": ["human"],
#     "role": ["ferryman"],
#     "weapons": ["hook knife"]}}
#  ]}
# ///
