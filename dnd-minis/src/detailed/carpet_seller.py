"""Carpet Seller (#1747), Medium NPC, 25 mm base: a bazaar carpet seller flinging a rug open in mid-air.

He leans back into the throw, both fists on the hem of the rug; it bellies out in front of him, and its fringe lands on the
paving at the customer's feet. The other half of him stays in view: waxed moustache, sales grin, embroidered vest.

`Rug` is a cloth of even thickness round a surface P(u, v); its pattern is relief worked out in the (u, v) of the cloth.
Clothes use `Swept` of the Ferryman (#1703): a long shirt, and a vest over it that is open in front.

Townsfolk NPC; the SRD has no carpet seller, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.canine import _n
from detailed.ferryman import D, H, UP, V, Swept
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish, local
from detailed.undead import Tube, spline

META = {"name": "Carpet Seller", "diam": 25.0, "size": "M", "height": 28.5, "color": (164, 96, 78)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "merchant", "armor": "none",
        "weapons": [], "gear": ["patterned rug", "yardstick", "rolled carpets", "tea glass", "teapot", "tray"],
        "features": ["waxed mustache", "turban", "embroidered vest", "sash", "baggy trousers", "curled slippers", "fringe", "bazaar paving"],
        "pose": "leaning back, flinging a patterned rug open in front of him with both hands"}
FLOOR = 0.45
CROWN = None

# ------------------------------------------------------------------ rug
A, B = V(-1.9, -3.2, 15.2), V(7.6, -1.0, 20.4)                  # his right and left fist on the hem
RW, RL = 11.0, 20.0                                            # nominal size of the pattern, mm


def rug_point(u, v):
    """Surface of the rug: u from his right to his left, v from the held hem down to the fringe."""
    u, v = np.asarray(u, float)[..., None], np.asarray(v, float)[..., None]
    e = B - A
    top = A - e * 0.08 + e * 1.13 * u - UP * 1.3 * np.sin(np.pi * np.clip((u - 0.07) / 0.86, 0, 1))       # sags between the fists
    c0, c1 = V(-3.4, -8.3, FLOOR + 0.35), V(8.2, -6.0, FLOOR + 0.35)
    bot = c0 + (c1 - c0) * u
    s = v ** 1.15
    p = top * (1 - s) + bot * s
    out = _n(D(0.12, -1, 0.35))
    p = p + out * (2.7 * np.sin(np.pi * v ** 0.8) * (0.55 + 0.45 * np.sin(np.pi * u)))                    # belly of the throw
    w = np.sin(2 * np.pi * (1.45 * u + 0.35 * v) + 0.6)
    return p + out * (1.5 * w * v * (1.3 - v)) + UP * (0.5 * np.clip(v - 0.86, 0, 1) / 0.14 * (0.5 + 0.5 * w))


def motif(x, y):
    """Relief (0-1) of the rug pattern at x across (from the middle) and y down (from the middle), mm."""
    ax, ay = np.abs(x), np.abs(y)
    e = np.minimum(RW / 2 - ax, RL / 2 - ay)                   # distance from the edge
    lw = config.fdm_pick(0.32, 0.55)
    m = (e < lw * 1.6) | (np.abs(e - config.fdm_pick(2.05, 2.5)) < lw / 2)
    if not config.FDM:                                          # border: a row of lozenges between two lines
        t = np.where(RW / 2 - ax < RL / 2 - ay, y, x)
        m |= (np.abs((t / 1.25) % 1 - 0.5) * 1.25 + np.abs(e - 1.25)) < 0.42
        st = lambda a: np.round(a / 0.36) * 0.36               # stepped edges, as woven
    else:
        st = lambda a: a
    field = e > config.fdm_pick(2.35, 2.9)
    d = st(ax) + 0.62 * st(ay)                                  # three stepped medallions down the middle
    big = np.abs(d - 2.75) < lw * 0.6
    big |= d < 0.95
    if not config.FDM:
        big |= np.abs(d - 1.75) < 0.2
    for s in (-1, 1):
        q = st(ax) + 0.75 * st(np.abs(y - s * 6.05))
        big |= (np.abs(q - 1.35) < lw * 0.55) | (q < 0.45)
        if not config.FDM:                                      # corner flowers
            r = np.hypot(ax - 2.35, y - s * 3.95)
            big |= (r < 0.3) | (np.abs(r - 0.66) < 0.13)
    return (m | (big & field)).astype(float)


class Rug(Func):
    def __init__(self):
        n, m = 260, 460
        U, W = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, m), indexing="ij")
        P = rug_point(U, W)
        N = np.cross(np.gradient(P, axis=0), np.gradient(P, axis=1))
        N /= np.linalg.norm(N, axis=2, keepdims=True)
        if N[n // 2, m // 2, 1] > 0:
            N = -N                                              # toward the customer
        self.P, self.N = P.reshape(-1, 3), N.reshape(-1, 3)
        self.rel = motif((U.ravel() - 0.5) * RW, (W.ravel() - 0.5) * RL)
        self.tree = cKDTree(self.P)
        super().__init__(self._d, self.P.min(0) - 0.9, self.P.max(0) + 0.9)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X, Y, Z], -1).reshape(-1, 3)
        r, i = self.tree.query(q, workers=2, distance_upper_bound=1.6)
        hit = np.isfinite(r)
        d = np.full(len(q), 1.2)
        j = i[hit]
        side = np.einsum("ij,ij->i", q[hit] - self.P[j], self.N[j])
        rel = self.rel[j] * np.clip(side / 0.25, -1, 1)
        half = config.fdm_pick(0.44, 0.6)
        d[hit] = r[hit] - half - config.fdm_pick(0.17, 0.2) * np.abs(rel)      # woven through: relief on both faces
        return d.reshape(X.shape)


def rug(f):
    f.add(Rug(), k=0.0)
    r = config.fdm_pick(0.36, 0.5)
    e = [rug_point(u, 0.0) for u in np.linspace(0, 1, 24)]       # bound hem
    f.add(Tube(e, [config.fdm_pick(0.52, 0.66)] * 24), k=0.08)
    n = config.fdm_pick(17, 10)
    for i in range(n):                                          # fringe on the paving
        u = (i + 0.5) / n
        p = rug_point(u, 1.0)
        d = D(-0.18, -1, 0)
        q = p + d * (1.9 + 0.3 * math.sin(1.9 * i)) + D(0.25 * math.sin(2.7 * i), 0, 0)
        f.add(Tube([p, (p + q) / 2 * D(1, 1, 0) + D(0, 0, H + FLOOR + 0.2), q * D(1, 1, 0) + D(0, 0, H + FLOOR + 0.1)], [r, r, r * 0.95]), k=0.05)


# ------------------------------------------------------------------ man
HEAD_C, HEAD_R, HS = V(-1.3, 2.7, 24.4), rot_matrix(-4, 7, 10), 0.98
SHIRT = Swept([(8.0, 3.3, 2.7, -0.3, 3.0), (10.0, 3.0, 2.4, -0.4, 3.0), (12.6, 2.5, 2.05, -0.55, 3.1), (15.5, 2.6, 2.05, -0.8, 3.4), (18.4, 2.95, 2.0, -1.0, 3.7),
               (20.2, 2.6, 1.65, -1.1, 3.7), (21.4, 1.5, 1.3, -1.15, 3.5), (22.6, 1.0, 1.0, -1.2, 3.2)], lambda th: 8.0 + 0.25 * np.sin(5 * th),
              lambda th, z: np.clip((12.5 - z) / 4, 0, 1) * 0.28 * np.cos(10 * th + 0.6 * np.sin(2 * th)))
VEST = Swept([(10.2, 3.55, 2.95, -0.4, 3.0), (12.6, 3.05, 2.6, -0.55, 3.1), (15.5, 3.1, 2.5, -0.8, 3.4), (18.4, 3.35, 2.4, -1.0, 3.7), (20.3, 2.9, 2.0, -1.1, 3.7),
              (21.5, 1.75, 1.5, -1.15, 3.5)], lambda th: 10.4 + 0.12 * np.sin(4 * th), lambda th, z: np.clip((15 - z) / 5, 0, 1) * 0.16 * np.cos(6 * th + 0.5),
             slit=lambda z: 0.52 + 0.012 * (z - 10), sink=1.6)


def legs(f):
    for sx, hip, ankle, fwd in ((1, V(1.1, 3.3, 9.6), V(3.3, 5.0, FLOOR + 1.35), D(0.55, -1, 0)), (-1, V(-1.7, 3.0, 9.6), V(-4.0, 0.9, FLOOR + 1.35), D(-0.35, -1, 0))):
        K, An = two_bone(hip, ankle, 4.35, 4.4, (0.35 * sx, -1, 0.1))
        s = _n(An - K)
        c = An + UP * 1.5
        # baggy trousers gathered above the ankle
        f.add(Union([Cone(hip, K, 1.95, 1.65), Cone(K, c, 1.65, 1.3), Ellipsoid(c + UP * 0.7, (1.6, 1.6, 1.1))], 0.6), k=0.5)
        for t, r in ((0.15, 0.24), (0.42, 0.26), (0.68, 0.24)):
            f.sub(Torus(K + (c - K) * t, _n(-s + D(0.35 * sx, 0.3, 0)), 1.98 - 0.25 * t, r), k=0.3)
        f.add(Torus(c - UP * 0.35, UP, 0.85, 0.42), k=0.1)
        f.add(Cone(c, An, 0.8, 0.72), k=0.1)
        d = _n(fwd)
        g = H + FLOOR
        heel, toe = An * D(1, 1, 0) + D(0, 0, g + 0.62) - d * 0.55, An * D(1, 1, 0) + D(0, 0, g + 0.55) + d * 2.0
        f.add(Union([Sphere(heel, 0.9), Cone(heel, toe, 0.88, 0.95), Cone(toe, toe + d * 0.7, 0.85, 0.65)], 0.3), k=0.1)
        P = spline([toe + d * 0.6, toe + d * 1.5 + UP * 0.15, toe + d * 1.95 + UP * 0.9, toe + d * 1.45 + UP * 1.35], 5)     # curled toe
        f.add(Tube(P, np.linspace(0.62, config.fdm_pick(0.36, 0.56), len(P))), k=0.1)
        f.add(Sphere(P[-1], config.fdm_pick(0.42, 0.55)), k=0.04)


def fists(f):
    e = _n(B - A)
    out = _n(D(-0.1, 0.75, 0.9))
    out = _n(out - e * (out @ e))
    for sx, S, G, pole in ((-1, V(-3.7, 3.4, 20.0), A, (-1.0, 0.1, -0.9)), (1, V(1.7, 3.3, 20.0), B, (0.9, 0.5, -0.8))):
        W = G + out * 1.35
        E, W = two_bone(S, W, 4.7, 4.5, pole)
        d = _n(W - E)
        f.add(Union([Sphere(S, 1.5), Cone(S, E, 1.4, 1.1), Cone(E, E + d * 2.6, 1.1, 1.3)], 0.4), k=0.5)      # full sleeve
        c = E + d * 2.9
        f.add(Torus(c, d, 0.95, config.fdm_pick(0.42, 0.5)), k=0.12)                                                         # cuff
        f.add(Cone(E, W, 0.8, 0.6), k=0.12)
        f.add(Cone(W, G + out * 0.9, 0.6, 0.6), k=0.15)
        for t in (0.4, 0.75):
            f.sub(Torus(S + (E - S) * t, _n(_n(E - S) + d * 0.4), 1.38, 0.15), k=0.2)
        for t in (0.35, 0.8):
            f.sub(Torus(E + d * 2.6 * t, _n(d + D(0.2, 0.2, 0.2)), 1.3, 0.15), k=0.2)
        f.apply_ops(grip_ops(G, e, out, 0.6, s=1.0, thumb_end=-sx))


def on(f, G, deg, z, t_max=6.5):
    return G.on(f, deg, z, t_max)


def clothes(f):
    fd, fp = config.FDM, config.fdm_pick
    f.add(VEST, k=0.05)
    # braid along the edges of the vest, embroidery beside it
    for s in (-1, 1):
        L = []
        for z in np.linspace(11.0, 20.6, 15):
            a = math.degrees(0.52 + 0.012 * (z - 10)) * 0.93
            L.append(on(f, VEST, s * a, z)[0])
        f.add(Tube(L, [fp(0.28, 0.42)] * len(L)), k=0.05)
        if not fd:
            for i, z in enumerate(np.linspace(11.8, 19.4, 7)):
                q, n = on(f, VEST, s * (44 + 3 * (i % 2)), z)
                u, w, _ = frame(n)
                for k in range(4):
                    a = k * math.pi / 2 + 0.6
                    f.add(Sphere(q + (u * math.cos(a) + w * math.sin(a)) * 0.3, 0.2), k=0.03)
    if not fd:                                                  # sun and scrolls on the back
        q, n = on(f, VEST, 180, 17.0)
        u, w, _ = frame(n)
        f.add(Torus(q, n, 0.75, 0.2), k=0.04)
        for k in range(8):
            a = k * math.pi / 4
            o = u * math.cos(a) + w * math.sin(a)
            p0, p1 = (f.surface_point(q - n * 1.2 + o * r, n, t_max=3) for r in (1.15, 1.75))
            if p0 is not None and p1 is not None:
                f.add(Cone(p0, p1, 0.21, 0.17), k=0.04)
        for s in (-1, 1):
            T = [on(f, VEST, 180 + s * (16 + 13 * math.sin(3.4 * t)), 11.3 + 3.0 * t)[0] for t in np.linspace(0, 1, 9)]
            f.add(Tube(T, [0.19] * 9), k=0.04)
        R = [on(f, VEST, a, 11.0)[0] for a in np.linspace(34, 326, 40)]
        f.add(Tube(R, [0.24] * 40), k=0.04)
    # shirt: standing collar, placket and buttons
    C = [SHIRT.on(f, a, 21.6, 3.5)[0] for a in np.linspace(-150, 150, 25)]
    f.add(Tube(C, [fp(0.34, 0.5)] * 25), k=0.08)
    for z in (20.2, 18.7, 17.2, 15.7):
        f.add(Sphere(on(f, SHIRT, -1, z)[0], fp(0.36, 0.5)), k=0.03)
    if not fd:
        f.sub(Tube([on(f, SHIRT, 9, z)[0] for z in np.linspace(14.6, 21.0, 9)], [0.11] * 9), k=0.05)
    # sash: three rolls of cloth and a hanging end on his right
    for z, r in ((13.4, 0.5), (12.8, 0.55), (12.2, 0.5)):
        P = [SHIRT.on(f, a, z + 0.15 * math.sin(math.radians(3 * a)), 4.4)[0] for a in np.linspace(0, 360, 41)]
        f.add(Tube(P, [r] * 41), k=0.1)
    q, n = on(f, SHIRT, -24, 12.8, 5)
    f.add(Ellipsoid(q + n * 0.1, (0.8, 0.7, 0.75)), k=0.12)
    for dx, L in ((-0.35, 4.0), (0.45, 3.2)):
        P = spline([q, q + n * 0.45 + D(dx, 0, -1.4), q + n * 0.35 + D(dx * 1.6, 0, -L)], 5)
        for o in (-0.28, 0.28):
            f.add(Tube([p + D(o, 0, 0) for p in P], np.linspace(0.42, fp(0.46, 0.52), len(P))), k=0.1)
    # yardstick through the sash at the back
    a, b = V(-4.6, 6.6, 8.2), V(0.9, 6.0, 21.2)
    M = np.stack(frame(b - a, up=(0, 1, 0)), 1)
    Y = Local((a + b) / 2, M)
    hl = float(np.linalg.norm(b - a)) / 2
    f.add(Y.box((0, 0, 0), (fp(0.6, 0.7), fp(0.36, 0.52), hl), 0.08), k=0.03)
    if not fd:
        for i in range(13):
            z = -hl + 0.9 + i * (2 * hl - 1.8) / 12
            for s in (-1, 1):
                f.sub(Y.cone((-0.62, s * 0.4, z), (0.62 if i % 3 == 0 else 0.0, s * 0.4, z), 0.09), k=0.02)
    f.add(Cone(V(-1.0, 4.6, 14.6), (a + b) / 2, 0.9, 0.5), k=0.2)


def head(f):
    global CROWN
    fp = config.fdm_pick
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(-1.2, 3.4, 21.2), L.p((0, 0.35, -1.2)), 1.05, 0.95), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.05, age=0.4)
    f.apply_ops(body)
    f.apply_ops(det)
    f.add(L.cone((0, -2.2, 0.1), (0, -2.75, -0.7), 0.27, 0.38), k=0.1)
    # open sales grin with a row of teeth
    f.sub(L.ell((0, -2.35, -1.5), (0.62, 0.42, 0.27)), k=0.06)
    if not config.FDM:
        f.add(L.ell((0, -2.0, -1.4), (0.52, 0.2, 0.14)), k=0.02)
    for s in (-1, 1):
        f.add(L.sphere((s * 1.05, -1.75, -0.85), 0.42), k=0.2)   # cheeks pushed up
        f.add(Tube([L.p((s * 0.25, -2.35, 0.55)), L.p((s * 0.8, -2.2, 0.82)), L.p((s * 1.35, -1.75, 0.55))], [fp(0.27, 0.5)] * 3), k=0.08)
        # waxed moustache: thick at the nose, tips turned up
        P = spline([L.p((s * 0.05, -2.6, -1.1)), L.p((s * 0.75, -2.55, -1.3)), L.p((s * 1.55, -2.35, -1.15)), L.p((s * 2.15, -2.15, -0.6)), L.p((s * 2.05, -2.15, -0.05))], 5)
        f.add(Tube(P, np.interp(np.linspace(0, 1, len(P)), [0, 0.3, 1], [fp(0.36, 0.5), fp(0.43, 0.56), fp(0.33, 0.54)])), k=0.06)
    f.add(L.ell((0, -2.05, -2.25), (fp(0.42, 0.55), 0.45, 0.6)), k=0.12)      # small pointed beard
    f.add(L.ell((0, 1.2, -0.7), (1.6, 1.2, 1.4)), k=0.3)
    # turban: wound cloth over a cap, a jewel in front
    f.add(L.ell((0, 0.35, 1.7), (2.1, 2.4, 1.75)), k=0.1)
    for i, (z, r, t, tw) in enumerate(((1.0, 2.05, 0.72, 10), (1.65, 2.15, 0.78, -12), (2.35, 1.95, 0.75, 9), (3.0, 1.4, 0.7, -8))):
        n = L.R @ _n(rot_matrix(tw * 0.7, tw, 0) @ D(0, 0.12, 1))
        u, w, _ = frame(n)
        c = L.p((0, 0.3, z))
        A_ = np.linspace(0, 2 * math.pi, 37)
        f.add(Tube([c + (u * math.cos(a) + w * math.sin(a)) * r * HS * (1 + 0.06 * abs(w[1] * math.sin(a))) for a in A_], [t] * 37), k=0.06)
        if not config.FDM:
            f.sub(Torus(c + n * 0.12, n, r + t + 0.02, 0.1), k=0.08)
    f.add(L.sphere((0, 0.3, 3.7), 0.75), k=0.15)
    f.add(L.ell((0, -2.65, 1.75), (0.5, 0.35, 0.62)), k=0.04)
    f.add(Tube([L.p((0, -2.6, 2.2)), L.p((0.1, -2.75, 3.4)), L.p((0.3, -2.3, 4.7))], [fp(0.38, 0.58), fp(0.5, 0.64), fp(0.34, 0.56)]), k=0.06)   # plume
    P = spline([L.p((0.7, 2.6, 1.2)), L.p((1.0, 3.2, -0.6)), L.p((0.8, 2.9, -2.4)), L.p((1.1, 3.4, -4.0))], 5)     # loose end down the back
    for o in (-0.35, 0.35):
        f.add(Tube([p + L.R @ D(o, 0, 0) for p in P], np.linspace(0.55, 0.45, len(P))), k=0.12)
    CROWN = float(L.p((0, 0.3, 4.45))[2] - H)


# ------------------------------------------------------------------ bazaar
def roll(f, a, b, r):
    """Rolled carpet from a to b: spiral on both ends, two cords, a lengthwise lip, bands of pattern."""
    f.add(Disc(a, b, r, ease=0.2), k=0.05)
    d = _n(b - a)
    u, w, _ = frame(d)
    for e, s in ((a, -1), (b, 1)):
        if not config.FDM:
            T = np.linspace(0.5, 4.6 * math.pi, 50)
            f.sub(Tube([e + (u * math.cos(t) + w * math.sin(t)) * (r - 0.25) * t / T[-1] for t in T], [0.12] * 50), k=0.03)
    f.add(Cone(a + d * 0.3 + u * (r - 0.05), b - d * 0.3 + u * (r - 0.05), config.fdm_pick(0.3, 0.42)), k=0.06)
    L = float(np.linalg.norm(b - a))
    for t in (0.22, 0.78):
        f.add(Torus(a + d * L * t, d, r, config.fdm_pick(0.28, 0.4)), k=0.04)
    if not config.FDM:
        n = 9
        for t in (0.42, 0.58):
            for i in range(n):
                q = 2 * math.pi * i / n
                p = a + d * L * t + (u * math.cos(q) + w * math.sin(q)) * r
                f.add(Ellipsoid(p, (0.24, 0.42, 0.42), np.stack(frame(d, up=u * math.cos(q) + w * math.sin(q)), 1)), k=0.03)


def bazaar(f, R_top):
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1] * 0.94 + Y[..., :1] * 0.34, Y[..., :1] * 0.94 - X[..., :1] * 0.34
        row = np.floor(y / 3.6)
        x = x + 1.9 * (row % 2)
        col = np.floor(x / 4.4)
        e = np.minimum(2.2 - np.abs((x / 4.4) % 1 - 0.5) * 4.4, 1.8 - np.abs((y / 3.6) % 1 - 0.5) * 3.6)
        top = FLOOR + 0.07 * np.sin(12.9 * col + 78.2 * row) + 0.03 * np.sin(1.9 * x + row) * np.sin(2.3 * y + col)
        top = top - 0.34 * np.clip(1 - e / 0.3, 0, 1)
        r = np.hypot(X[..., :1], Y[..., :1])
        top = top - 0.4 * np.clip((r - R_top + 0.9) / 0.8, 0, 1)
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.0)))
    roll(f, V(-7.2, 7.0, FLOOR + 1.1), V(1.9, 9.9, FLOOR + 1.2), 1.5)
    roll(f, V(7.9, 6.6, FLOOR - 0.1), V(7.2, 6.9, 13.2), 1.75)
    roll(f, V(9.6, 3.1, FLOOR - 0.1), V(8.7, 4.6, 10.4), 1.4)
    # tray with a teapot and a glass
    fp = config.fdm_pick
    c = V(-7.9, -5.0, FLOOR)
    f.add(Disc(c - UP * 0.2, c + UP * 0.75, 2.6, 2.9), k=0.03)
    f.add(Torus(c + UP * 0.72, UP, 2.68, fp(0.38, 0.54)), k=0.08)
    t = c + D(-0.75, 0.75, 0.7)
    f.add(Union([Ellipsoid(t + UP * 1.15, (1.25, 1.25, 1.2)), Cone(t + UP * 2.0, t + UP * 2.8, 0.75, 0.5)], 0.3), k=0.05)
    f.add(Sphere(t + UP * 3.35, fp(0.36, 0.5)), k=0.08)
    s = _n(D(0.8, -0.6, 0))
    f.add(Tube(spline([t + s * 0.9 + UP * 0.8, t + s * 1.7 + UP * 1.2, t + s * 1.9 + UP * 2.2, t + s * 2.4 + UP * 2.6], 4), np.linspace(fp(0.48, 0.6), fp(0.35, 0.55), 13)), k=0.1)
    f.add(Tube(spline([t - s * 0.8 + UP * 2.0, t - s * 1.7 + UP * 1.9, t - s * 1.7 + UP * 0.9, t - s * 1.0 + UP * 0.6], 4), [fp(0.36, 0.55)] * 13), k=0.08)
    g = c + D(1.05, -1.35, 0.7)
    for z0, z1, r0, r1 in ((0, 0.5, 0.72, 0.62), (0.5, 1.0, 0.62, 0.52), (1.0, 1.9, 0.52, 0.76)):          # waisted glass
        f.add(Disc(g + UP * z0, g + UP * z1, r0 + fp(0, 0.16), r1 + fp(0, 0.16)), k=0.05)
    f.sub(Ellipsoid(g + UP * 1.95, (0.48, 0.48, 0.28)), k=0.05)


def build(seed=1747):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 31.5), config.vox(0.128))
    bazaar(f, R_top)
    legs(f)
    f.add(SHIRT, k=0.1)
    clothes(f)
    head(f)
    fists(f)
    rug(f)
    f.d -= config.fdm_pick(0.025, 0.04)                         # a hair fuller, for the wall-thickness limit
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the turban above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/carpet_seller.py",
#  "items": [
#   {"id": "detail:carpet_seller", "name": "Carpet Seller", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.5, "preview": "dnd-minis/previews/detail/carpet_seller.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["baggy trousers", "bazaar paving", "curled slippers", "embroidered vest", "fringe", "sash", "turban", "waxed mustache"],
#     "gear": ["patterned rug", "rolled carpets", "tea glass", "teapot", "tray", "yardstick"],
#     "pose": ["leaning back, flinging a patterned rug open in front of him with both hands"],
#     "race": ["human"],
#     "role": ["merchant"]}}
#  ]}
# ///
