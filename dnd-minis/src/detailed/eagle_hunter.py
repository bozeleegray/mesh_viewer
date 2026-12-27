"""Eagle Hunter (#1845), Medium NPC, 25 mm base: an old steppe hunter launching a golden eagle from the fist.

He has run up on a rock, left boot on top, and throws the right arm up and forward; the eagle is just going, still gripping the
glove, wings half open and raised, screaming. In his left hand, swung back, is the hood he has just pulled off its head.

Hunter: `Coat` is one distance function in the torso frame, from the collar to the flared hem, with the diamond quilting in it.
Fur (hat, collar, cuffs, hem) is a coat of short tufts laid along the surface (`fur`). Eagle: built in its own frame `E` with
the feathers of the Thunderbird kit.

Base: rocky grass, a block perch bound with leather, a fox pelt thrown over a low rock.

Townsfolk NPC; the SRD has no eagle hunter, so the base carries the Scout stand-in (HP 16).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.thunderbird import _feather, _shard
from detailed.undead import Tube, spline

META = {"name": "Eagle Hunter", "diam": 25.0, "size": "M", "height": 28.0, "color": (150, 122, 84)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "eagle hunter", "armor": "none",
        "weapons": ["knife"], "gear": ["falconry glove", "arm rest", "eagle hood", "jesses", "perch"],
        "features": ["golden eagle", "fox-fur hat", "quilted coat", "beard", "fox pelt", "rocks", "grass"],
        "pose": "foot up on a rock, launching an eagle from the raised fist"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(2.7, 2.9, 11.2), rot_matrix(9, -5, 12))  # torso frame: origin between the hips
HEAD_R = rot_matrix(-14, 4, -20)  # looking up after the eagle
HEAD_C = T.p((0.1, -1.0, 12.3))
HS = 1.05
FIST = V(-4.0, -4.5, 21.4)  # right, gloved
HAND = V(9.0, -1.6, 13.4)  # left, with the hood
BOOT_TOP = 3.5  # top of the rock under the left boot

# rows: z, half-width x, half-depth y, centre y
COAT = np.array([(-6.4, 4.6, 4.3, 0.5), (-4.0, 3.95, 3.6, 0.4), (-1.8, 3.35, 2.95, 0.2), (0.2, 2.85, 2.4, 0.1), (1.4, 2.75, 2.3, 0.0),
                 (4.0, 3.05, 2.45, -0.1), (6.0, 3.4, 2.5, -0.1), (7.5, 3.25, 2.15, 0.05), (8.7, 2.2, 1.75, 0.1), (9.6, 1.6, 1.5, 0.1)])


def world_to(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return [L.R[0, i] * d[0] + L.R[1, i] * d[1] + L.R[2, i] * d[2] for i in range(3)]


class Coat(Func):
    """Long quilted coat, belted at z = 1, the skirt split in front over the raised thigh."""

    def __init__(self):
        self.f = [PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 1.6)) - 9.6, T.p((0, 0, 1.6)) + 9.6)

    def _d(self, X, Y, Z):
        x, y, z0 = world_to(T, X, Y, Z)
        z = np.clip(z0, COAT[0, 0], COAT[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        yy = y - cy
        th, r = np.arctan2(x, -yy), np.sqrt(x * x + yy * yy)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((-0.5 - z0) / 5.0, 0, 1)
        rc = rc + low * (0.5 * np.sin(6 * th + 0.7) + 0.2 * np.sin(11 * th))  # hanging folds
        n, m = 6, math.pi / config.fdm_pick(1.9, 2.3)
        puff = np.minimum(np.abs(np.sin(n * th + m * z0 * 0.5)), np.abs(np.sin(n * th - m * z0 * 0.5)))
        rc = rc + config.fdm_pick(0.3, 0.26) * (np.sqrt(puff + 0.01) - 0.75)
        d = smax(0.75 * (r - rc), np.maximum(COAT[0, 0] + 0.35 * np.sin(3 * th) - z0, z0 - COAT[-1, 0]), 0.25)
        slit = 0.35 + 0.34 * np.clip(-0.2 - z0, 0, 9)  # half-width of the opening below the belt
        cut = np.maximum(np.maximum(np.abs(x - 1.5) - slit, y + 0.4), z0 + 0.2) * 0.8
        return smax(d, -cut, 0.35)


def on_coat(f, deg, z, t_max=6.5):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0.1, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, (None if q is None else grad(f, q))


def fur(f, pts, flow, L=1.2, r=0.36, seed=1, lift=0.3, k=0.07):
    """Tufts on the surface points [(q, n)], combed along flow (a vector, or a function of the point)."""
    rng = np.random.default_rng(seed)
    r, tip = config.fdm_pick(r * 1.06, r * 1.55), config.fdm_pick(0.31, 0.55)
    cones = []
    for q, n in pts:
        d = np.asarray(flow(q) if callable(flow) else flow, float) + rng.normal(0, 0.22, 3)
        d = _n(d - n * float(d @ n))
        l_ = L * rng.uniform(0.8, 1.25)
        m = q + d * l_ * 0.55 + n * (lift * 0.75)
        cones += [Cone(q - n * 0.1, m, r, r * 0.9), Cone(m, q + d * l_ + n * lift * 0.55, r * 0.9, tip)]
    for i in range(0, len(cones), 24):
        f.add(Union(cones[i:i + 24], 0.0), k=k)


def shell(f, c, R, radii, n, seed=0, keep=None):
    """About n evenly spread surface points hit by rays from c through an ellipsoid of the given radii."""
    out = []
    for i in range(n):
        z = 1 - 2 * (i + 0.5) / n
        a = i * 2.399963 + seed
        u = np.array([math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z])
        if keep is not None and not keep(u):
            continue
        q = f.surface_point(c, R @ (u * np.asarray(radii)), t_max=max(radii) * 1.5)
        if q is not None:
            out.append((q, grad(f, q)))
    return out


# ------------------------------------------------------------------ legs
LEGS = {-1: (T.p((-1.5, 0.1, -0.3)), V(-0.2, 1.7, 6.2), V(-0.9, 6.9, 2.75), rot_matrix(6, 0, -10)),
        1: (T.p((1.5, -0.3, -0.2)), V(5.9, -4.4, 11.9), V(5.5, -4.5, BOOT_TOP + 2.0), rot_matrix(0, 0, 8))}


def legs(f):
    """Baggy trousers stuffed into high felt boots with turned-up toes."""
    for sx, (hip, knee, ankle, R) in LEGS.items():
        L = Local(ankle, R)  # ankle at the origin, sole at z = -2.1, toe along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -_n(_n(hip - knee) + _n(ankle - knee))
        ln = float(np.linalg.norm(ankle - knee))
        f.add(Union([Cone(hip, knee, 2.0, 1.6), Ellipsoid(knee, (1.55,) * 3), Cone(knee, knee + sh * ln * 0.4, 1.6, 1.7),
                     Ellipsoid(hip + th * 2.2 - fr * 0.3, (1.9, 1.9, 2.4), np.stack(frame(th), 1))], 0.6), k=0.5)
        u = _n(np.cross(fr, sh))
        for c, ax, t0, sg, rr in ((knee, sh, 0.6, -1, 0.42), (knee, th, -0.9, -1, 0.42), (knee, th, -2.0, -1, 0.34),
                                  (knee, th, -1.3, 1, 0.32), (knee, th, -2.4, 1, 0.3), (knee, sh, 1.1, 1, 0.32)):
            m = _n(fr * sg - ax * ((fr * sg) @ ax))
            aa = np.linspace(-1.35, 1.35, 11)
            fold_path(f, [c + ax * (t0 + 0.3 * a * a * (1 if t0 > 0 else -1)) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa],
                      rr, rr * 0.6, 0.22, t_max=3.2)
        # leather patch sewn over the knee
        if sx == 1:
            kn = _n(fr + UP * 0.35)
            K = Local(f.surface_point(knee, kn, t_max=3), np.stack(frame(kn), 1))
            f.add(Ellipsoid(K.c - kn * 0.75, (1.32, 1.42, 1.05), K.R), k=0.03)
            if not config.FDM:
                for a in np.linspace(0, 2 * math.pi, 12, endpoint=False):
                    q = f.surface_point(K.c - kn * 1.1, kn * 0.75 + (K.R[:, 0] * math.cos(a) + K.R[:, 1] * math.sin(a)) * 0.82, t_max=2.5)
                    if q is not None:
                        f.sub(Sphere(q + grad(f, q) * 0.04, 0.16), k=0.04)
        top = knee + sh * ln * 0.42
        f.add(Union([Cone(top, L.p((0, 0.05, -0.7)), 1.5, 1.22), L.ell((0, -1.15, -1.1), (1.15, 1.95, 1.0)),
                     L.ell((0, -2.35, -1.1), (1.0, 1.15, 0.85)), L.cone((0, -2.9, -1.1), (0, -3.6, -0.55), 0.68, config.r_haft(0.42)),
                     L.ell((0, 0.45, -1.15), (1.05, 1.1, 0.98))], 0.4), k=0.08)
        f.add(Disc(top - sh * 0.3, top + sh * 0.75, 1.82, 1.76, 0.3), k=0.08)
        e = config.fdm_pick(0.28, 0.45)
        f.add(Union([Disc(L.p((0, y, -1.85 - e)), L.p((0, y, -1.85 + e)), q, None, 0.12)
                     for y, q in ((-2.3, 1.1), (-1.8, 1.24), (-1.35, 1.22), (-0.8, 1.12), (-0.2, 1.08), (0.45, 1.1))], 0.15), k=0.05)
        if not config.FDM:  # applique scroll on the shaft and the band over the instep
            f.add(Tube([L.p((1.25 * math.sin(a), -0.75 - 0.6 * math.cos(a), -0.5 - 0.6 * abs(math.sin(a)))) for a in np.linspace(-1.5, 1.5, 11)], [0.28] * 11), k=0.06)
            for a in np.linspace(0, 2 * math.pi, 14, endpoint=False):
                f.sub(Sphere(top + sh * 0.22 + (fr * math.cos(a) + u * math.sin(a)) * 1.86, 0.17), k=0.05)
        for t0, rr in ((0.45, 0.28), (0.62, 0.24)):
            aa = np.linspace(-1.3, 1.3, 11)
            fold_path(f, [knee + sh * (ln * (t0 + 0.2) + 0.2 * a * a) for a in aa], [fr * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.18, t_max=2.6)


# ------------------------------------------------------------------ coat
def coat(f):
    f.add(Coat(), k=0.25)
    # overlap of the coat front and its fur edge
    if not config.FDM:
        Q = [on_coat(f, a, z, 3.6) for a, z in ((2, 8.4), (16, 7.0), (26, 5.6), (30, 4.0), (30, 2.4))]
        f.add(Tube(spline([q + n * 0.02 for q, n in Q if q is not None], 5), [0.26] * 21), k=0.08)
        for q, n in Q[1:-1]:
            f.add(Ellipsoid(q + n * 0.2 + T.R[:, 0] * -0.35, (0.42, 0.28, 0.28), T.R), k=0.04)
    # hem: a band of fur all round except over the slit
    hem = []
    for i, deg in enumerate(np.arange(48, 372, config.fdm_pick(7.5, 12))):
        for z in (-5.9, -5.2):
            q, n = on_coat(f, deg + (4 if z > -5.5 else 0), z, 7.5)
            if q is not None:
                hem.append((q, n))
    fur(f, hem, -T.R[:, 2], L=1.25, r=0.42, seed=3)
    # broad belt with metal plaques
    pts = [on_coat(f, a, 1.05) for a in np.linspace(0, 360, 31)]
    pts = [(q + n * 0.1, n) for q, n in pts if q is not None]
    strap(f, pts, 1.35, config.fdm_pick(0.4, 0.5), k=0.05)
    for i, deg in enumerate((0, 32, 64, 96, 128, 160, 200, 232, 264, 296, 328)):
        q, n = on_coat(f, deg, 1.05)
        if q is None:
            continue
        s = 1.35 if i == 0 else 1.0
        f.add(Ellipsoid(q + n * 0.02, np.array([0.55, 0.55, 0.3]) * s, np.stack(frame(n), 1)), k=0.05)
        if not config.FDM:
            f.sub(Sphere(q + n * 0.36 * s, 0.2 * s), k=0.04)
    # knife on the left hip
    q, n = on_coat(f, 82, 0.6)
    K = Local(q + n * 0.4, np.stack(frame(_n(T.R @ np.array([0.1, -0.35, -1.0])), up=n), 1))
    f.add(K.box((0, 0, 1.5), (0.7, config.fdm_pick(0.42, 0.58), 1.9), 0.3), k=0.08)
    f.add(K.cone((0, 0, -0.3), (0, 0, -2.0), 0.44, 0.55), k=0.05)
    # arm rest (baldak): a forked stick pushed through the back of the belt
    a, b = T.p((-3.0, 3.2, -4.0)), T.p((1.9, 2.95, 5.4))
    d = _n(b - a)
    r = config.r_haft(0.55)
    sd = _n(np.cross(d, T.R[:, 1]))
    f.add(Tube([a, b], [r, r]), k=0.12)
    for g in (-1, 1):
        f.add(Tube(spline([b - d * 0.4, b + d * 0.9 + sd * g * 0.95, b + d * 2.3 + sd * g * 1.35], 5), np.linspace(r, r * 0.92, 11)), k=0.2)
        f.add(Sphere(b + d * 2.3 + sd * g * 1.35, r * 1.3), k=0.08)
    for z in (0.0, 0.35, 0.7) if not config.FDM else (0.3,):
        f.add(Torus(b - d * (0.5 + z), d, r * 0.95, 0.24), k=0.05)
    for t in (0.42, 0.6, 0.8):  # rests on the coat
        p = a + (b - a) * t
        f.add(Cone(p, p - T.R[:, 1] * 1.5, 0.5, 0.75), k=0.2)


# ------------------------------------------------------------------ arms
def arms(f):
    ARM = {}
    for sx, hand, pole in ((-1, FIST, (-0.8, 0.5, -0.7)), (1, HAND, (0.9, 0.6, -0.1))):
        S = T.p((sx * 3.25, 0.1, 7.3))
        E, W = two_bone(S, hand, 4.7, 5.0, pole)
        d, b = _n(hand - E), _n(E - S)
        W = hand - d * 1.15
        inn = _n(_n(S - E) + d)
        f.add(Union([Ellipsoid(S + b * 0.4, (1.65, 1.65, 1.9), np.stack(frame(b), 1)), Cone(S, E, 1.55, 1.3), Sphere(E - inn * 0.1, 1.28),
                     Cone(E, W, 1.3, 1.1)], 0.35), k=0.45)
        # sleeve creases, deepest inside the elbow, and quilting rings
        u = _n(np.cross(inn, b))
        for c, ax, t0, sg, rr in ((E, b, -0.8, 1, 0.4), (E, d, 0.7, 1, 0.4), (E, b, -1.8, 1, 0.32), (E, b, -2.8, -1, 0.28), (E, b, -1.4, -1, 0.3), (E, d, 1.4, -1, 0.26)):
            m = _n(inn * sg - ax * ((inn * sg) @ ax))
            aa = np.linspace(-1.5, 1.5, 11)
            fold_path(f, [c + ax * (t0 + 0.18 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.2, t_max=2.6)
        ARM[sx] = (S, E, W, d)
    # ---- heavy glove: gauntlet over the sleeve with a wide, scalloped mouth
    S, E, W, d = ARM[-1]
    ln = float(np.linalg.norm(FIST - E))
    m0 = FIST - d * (ln - 1.0)
    f.add(Disc(m0, FIST - d * 0.7, 1.95, 1.25, 0.25), k=0.05)
    f.add(Torus(m0 + d * 0.25, d, 1.82, config.fdm_pick(0.32, 0.5)), k=0.08)
    v, w, _ = frame(d)
    if not config.FDM:
        for t in (1.0, 2.7):
            rr = 1.95 - 0.7 * t / (ln - 1.7)
            for a in np.linspace(0, 2 * math.pi, 15, endpoint=False):
                f.sub(Sphere(m0 + d * t + (v * math.cos(a) + w * math.sin(a)) * (rr + 0.05), 0.15), k=0.04)
    ax = _n(np.cross(d, UP))  # fist closed on the jesses, knuckles forward, thumb side up
    f.apply_ops(grip_ops(FIST, _n(np.cross(ax, d) * 0.8 + ax * 0.6), _n(-d), 0.62, s=1.5, nails=False))
    f.add(Sphere(FIST, 1.25), k=0.3)
    # ---- left hand, with the eagle's hood held by its topknot
    S, E, W, d = ARM[1]
    ring = [(W - d * 0.5 + (p * math.cos(a) + q * math.sin(a)) * 1.2, p * math.cos(a) + q * math.sin(a))
            for p, q in [frame(d)[:2]] for a in np.linspace(0, 2 * math.pi, config.fdm_pick(13, 8), endpoint=False)]
    f.add(Torus(W - d * 0.5, d, 0.95, 0.5), k=0.1)
    fur(f, ring, d, L=0.95, r=0.38, seed=5)
    f.add(Cone(W, HAND - d * 0.3, 0.72, 0.75), k=0.12)
    f.apply_ops(grip_ops(HAND, UP + np.array([0.15, -0.25, 0]), _n(W - HAND), 0.5, s=1.2))
    K = Local(HAND + np.array([0.1, -0.35, -2.7]), rot_matrix(12, 6, 20))
    f.add(Tube([K.p((0, 0, 0.8)), HAND, HAND + np.array([0.1, -0.3, 1.5])], [0.42, 0.48, config.r_haft(0.45)]), k=0.08)
    f.add(Union([K.ell((0, 0, 0), (1.22, 1.45, 1.35)), K.cone((0, -0.7, -0.2), (0, -1.75, -0.45), 0.8, 0.55)], 0.3), k=0.08)
    f.sub(K.ell((0, 0.05, -1.5), (0.6, 0.75, 0.75)), k=0.12)
    if not config.FDM:
        f.add(Tube([K.p((0, 1.45 * math.cos(a), 1.36 * math.sin(a))) for a in np.linspace(0.1, 2.6, 13)], [0.24] * 13), k=0.05)
        for g in (-1, 1):  # eye panels
            f.add(Torus(K.p((g * 1.02, -0.45, 0.1)), K.R @ np.array([g * 1.0, -0.35, 0.1]), 0.48, 0.17), k=0.05)
    for g in config.fdm_pick((-0.5, 0, 0.5), (0,)):  # plume on the topknot
        p = HAND + np.array([0.1, -0.3, 1.3])
        f.add(Tube(spline([p, p + np.array([g, -0.2, 0.9]), p + np.array([g * 2.2, -0.2, 1.6])], 4), np.linspace(config.fdm_pick(0.42, 0.7), config.fdm_pick(0.31, 0.6), 9)), k=0.1)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(T.p((0, 0.1, 8.6)), L.p((0, 0.35, -1.2)), 1.5, 1.4), k=0.4)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.0, age=1.0, ears=False)
    f.apply_ops(body + det)
    f.add(L.ell((0, -2.72, -0.75), (0.36, 0.32, 0.32)), k=0.12)
    # shouting: open mouth under the moustache
    f.sub(L.ell((0, -2.25, -1.62), (0.48, 0.5, 0.36)), k=0.08)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.05, -1.62, -0.5), (0.5, 0.42, 0.38)), k=0.15)  # high cheekbones
        Q = spline([L.p((sx * 0.2, -2.3, 0.5)), L.p((sx * 0.75, -2.22, 0.72)), L.p((sx * 1.4, -1.75, 0.45))], 4)
        f.add(Tube(Q, np.linspace(rf(0.24), rf(0.3), len(Q))), k=0.07)  # bushy brows
        if not config.FDM:
            f.sub(L.sphere((sx * 0.62, -2.3, 0.02), 0.13), k=0.03)
            for dz in (-0.1, 0.16):  # squint lines
                f.sub(L.cone((sx * 1.1, -1.95, dz), (sx * 1.5, -1.6, dz * 2.2), 0.09), k=0.04)
        # long thin moustache
        Q = spline([L.p((sx * 0.08, -2.5, -1.1)), L.p((sx * 0.7, -2.4, -1.15)), L.p((sx * 1.1, -2.1, -1.75)), L.p((sx * 1.2, -2.15, -2.7))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 1], [0.27, 0.36, 0.33, rf(0.2)])), k=0.07)
    # wispy beard, blown to his left
    for i, x in enumerate(np.linspace(-0.62, 0.62, config.fdm_pick(5, 3))):
        Q = spline([L.p((x, -1.95 - 0.2 * math.cos(2 * x), -2.05)), L.p((x * 0.9 + 0.15, -2.35, -3.0)), L.p((x * 0.55 + 0.55, -2.25, -4.1 - 0.35 * (i % 2)))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.42, 0.42, rf(0.2)])), k=config.fdm_pick(0.07, 0.2))
    # fox-fur hat: cloth crown, deep fur brim, ear flaps and neck flap
    f.add(L.ell((0, 0.35, 1.55), (2.25, 2.5, 2.3)), k=0.1)
    f.add(L.cone((0, 0.4, 3.3), (0, 0.4, 4.0), 0.6, 0.42), k=0.35)
    if not config.FDM:  # seams of the crown
        for a in np.linspace(0, math.pi, 4, endpoint=False):
            f.sub(Tube([L.p((2.3 * math.cos(a) * math.sin(b), 0.35 + 2.55 * math.sin(a) * math.sin(b), 1.55 + 2.35 * math.cos(b))) for b in np.linspace(-1.2, 1.2, 19)], [0.13] * 19), k=0.08)
        f.add(L.sphere((0, 0.4, 4.05), 0.5), k=0.08)
    brim = [L.p((2.35 * math.sin(a), 0.3 - 2.55 * math.cos(a), 1.45 + 0.45 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 33)]
    f.add(Tube(brim, [0.85] * 33), k=0.2)
    for sx in (-1, 1):
        f.add(Union([L.ell((sx * 2.1, 0.75, -0.6), (0.7, 1.15, 1.7)), L.ell((sx * 2.3, 0.75, -2.0), (0.7, 1.0, 1.2))], 0.4), k=0.25)
    f.add(L.ell((0, 2.3, -0.7), (1.75, 0.85, 2.3)), k=0.3)
    ctr = L.p((0, 0.3, 1.3))
    step = config.fdm_pick(17, 11)
    pts = []
    for i in range(33):
        b = brim[i]
        o = _n(b - ctr)
        for e in np.linspace(-0.9, 1.2, config.fdm_pick(4, 3)):
            n = _n(o * math.cos(e) + HEAD_R[:, 2] * math.sin(e))
            pts.append((b + n * 0.8, n))
    if config.FDM:
        pts = pts[::2]
    fur(f, pts, lambda q: 0.9 * np.cross(HEAD_R[:, 2], _n(q - ctr)) * (1 if (q - HEAD_C) @ HEAD_R[:, 0] > 0 else -1) - 0.3 * HEAD_R[:, 2], L=1.2, r=0.36, seed=7)
    for sx in (-1, 1):
        c = L.p((sx * 2.0, 0.75, -1.2))
        fur(f, shell(f, c, HEAD_R, (0.9, 1.3, 2.4), config.fdm_pick(70, 40), keep=lambda u, s=sx: u[0] * s > 0.1 and u[1] > -0.8), -HEAD_R[:, 2], L=1.1, r=0.36, seed=8 + sx)
    fur(f, shell(f, L.p((0, 2.1, -0.9)), HEAD_R, (1.8, 0.9, 2.4), config.fdm_pick(90, 46), keep=lambda u: u[1] > 0), -HEAD_R[:, 2], L=1.4, r=0.38, seed=12)
    # fur collar
    col = [T.p((2.0 * math.sin(a), 0.1 - 1.9 * math.cos(a), 8.5 - 0.7 * math.cos(a))) for a in np.linspace(0.7, 2 * math.pi - 0.7, 25)]
    f.add(Tube(col, [0.85] * 25), k=0.2)
    pts = []
    for q in col[::config.fdm_pick(1, 2)]:
        o = _n(q - T.p((0, 0.1, 8.7)))
        for e in (-0.5, 0.35, 1.0):
            n = _n(o * math.cos(e) + T.R[:, 2] * math.sin(e))
            pts.append((q + n * 0.8, n))
    fur(f, pts, -T.R[:, 2] * 0.8 + np.array([0.3, 0, 0]), L=1.1, r=0.36, seed=15)
    CROWN = float(L.p((0, 0.4, 4.5))[2] - H)


# ------------------------------------------------------------------ eagle
E = Local(FIST + np.array([-0.1, 0.5, 5.7]), rot_matrix(-30, 0, -16))  # x to its left, facing -y, nose up
WING = np.array([(1.3, -0.6, 0.9), (3.5, 0.9, 2.4), (5.0, -0.6, 5.0), (5.7, -0.2, 7.4)])
DS = np.array([0.0, 0.2, 0.45, 0.66, 0.8, 0.92, 1.0])
DV = np.array([(0.1, 0.95, -0.45), (0.3, 0.8, -0.5), (0.55, 0.75, -0.2), (0.72, 0.6, 0.2), (0.68, 0.4, 0.6), (0.45, 0.25, 0.9), (0.22, 0.1, 1.0)])
DL = np.array([4.3, 4.6, 5.0, 5.4, 6.0, 6.2, 5.8])


def eagle(f, seed=1845):
    rng = np.random.default_rng(seed)
    fp, rf = config.fdm_pick, config.r_feature
    R = E.R
    # ---- body, neck, thighs
    f.add(Union([E.ell((0, 0.3, 0), (1.85, 3.3, 1.9)), E.ell((0, -1.4, 0.05), (1.9, 1.9, 2.0)), E.cone((0, -2.0, 0.7), (0, -3.5, 1.95), 1.5, 1.15),
                 E.cone((0, 2.4, 0.0), (0, 4.0, 0.1), 1.35, 0.9)], 0.7), k=0.0)
    feet = {}
    for sx in (-1, 1):
        hip, knee = E.p((sx * 1.1, 0.6, -0.9)), E.p((sx * 1.35, -0.7, -2.5))
        foot = FIST + R[:, 0] * sx * 0.95 * np.array([1, 1, 0]) + np.array([-0.1, -0.1, 1.75])
        ank = foot + np.array([0, 0.45, 1.1])
        feet[sx] = foot
        f.add(Union([Cone(hip, knee, 1.25, 0.88), Cone(knee, ank, 0.88, 0.7), Cone(ank, foot, 0.7, 0.62)], 0.3), k=0.4)
        for t in np.linspace(0, 0.8, 5):  # trouser feathers
            p = hip + (knee - hip) * t if t < 0.6 else knee + (ank - knee) * (t - 0.6) / 0.6
            ad = _n(ank - hip)
            u, v, _ = frame(ad)
            for a in np.linspace(0, 2 * math.pi, 6, endpoint=False) + 0.5 * t * 5:
                n = u * math.cos(a) + v * math.sin(a)
                q = f.surface_point(p, n, t_max=1.8)
                if q is not None:
                    f.add(_feather(q - n * 0.18, ad + n * 0.08, n, 1.25, 0.5, fp(0.3, 0.55), lift=0.1, point=2.8), k=0.05)
        # toes over the fist, talons sunk in the leather
        fw = _n(-R[:, 1] * np.array([1, 1, 0]))
        lt = np.cross(fw, UP)
        for a in (-38, 0, 38, 180):
            d = fw * math.cos(math.radians(a)) + lt * math.sin(math.radians(a))
            Q = spline([foot, foot + d * 0.8 + UP * 0.18, foot + d * 1.45 - UP * 0.35, foot + d * 1.75 - UP * 1.15], 4)
            f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.48, 0.42, rf(0.24)])), k=0.08)
        # jess: a strap from the leg down into the fist, its end hanging
        j = [ank - UP * 0.4, foot + np.array([sx * 0.2, 1.3, -0.6]), FIST + np.array([sx * 0.5 - 0.3, 1.7, -1.2]), FIST + np.array([sx * 0.7 - 0.5, 1.3, -3.4]), FIST + np.array([sx * 0.9 - 0.5, 0.9, -5.0])]
        f.add(Tube(spline(j, 5), [config.r_haft(0.45)] * 21), k=0.08)
        f.add(Torus(ank - UP * 0.35, UP, 0.62, 0.3), k=0.05)
    # ---- wings
    for sx in (-1, 1):
        M = np.array([sx, 1.0, 1.0])
        line = np.array(spline(list(WING), 10))
        ls = np.linspace(0, 1, len(line))

        def at(s, M=M, line=line, ls=ls, sx=sx):
            p = np.array([np.interp(s, ls, line[:, i]) for i in range(3)])
            N = _n(np.array([-0.45, -0.75, 0.1 - 0.5 * (1 - s)]))  # ventral face
            d = np.array([np.interp(s, DS, DV[:, i]) for i in range(3)])
            d = _n(d - N * float(d @ N))
            return E.p(p * M), R @ (d * M), R @ (N * M), float(np.interp(s, DS, DL))
        rad = lambda s: float(np.interp(s, [0, 0.15, 0.35, 0.66, 1.0], [1.25, 1.1, 0.85, 0.72, 0.45]))
        ss = np.linspace(0, 1, 40)
        f.add(Tube([at(s)[0] for s in ss], [rad(s) for s in ss]), k=0.5)
        t = fp(0.38, 0.7)
        for i, s in enumerate(list(np.linspace(0.04, 0.64, 13)) + list(np.linspace(0.68, 1.0, 8))):
            p, d, N, L = at(s)
            prim = i >= 13
            side = np.cross(d, N) * sx
            while np.hypot(*(p + d * L)[:2]) > 11.9 and L > 2:  # keep the tips inside the base's footprint
                L -= 0.1
            f.add(_feather(p, d, N + side * 0.16, L * rng.uniform(0.97, 1.03), 0.8 if prim else 0.92, t, lift=0.55 if prim else 0.3,
                           sweep=(-0.35 if prim else 0.15) * sx, barbs=fp(0.09, 0), point=3.0 if prim else 6.0), k=0.03)
        for face in (1, -1):
            for frac, off, n in ((0.5, 0.34, 14), (0.29, 0.58, 16)):
                for j in range(n):
                    p, d, N, L = at(0.03 + 0.94 * (j + 0.25) / n)
                    f.add(_feather(p + N * face * off * 0.9, d - N * face * 0.05, N * face, L * frac * rng.uniform(0.93, 1.07), 0.62,
                                   fp(0.3, 0.55), lift=0.08, barbs=fp(0.06, 0), point=4.0), k=0.04)
            for j in range(15):  # marginal coverts
                s = 0.05 + 0.92 * j / 15
                p, d, N, L = at(s)
                o = _n(N * face * 0.8 - d * 0.35)
                f.add(_feather(p + o * (rad(s) - 0.12), d + o * 0.05, o, 1.35, 0.52, fp(0.28, 0.45), lift=0.05), k=0.05)
    # ---- tail, fanned
    for j in (-4, 4, -3, 3, -2, 2, -1, 1, 0):
        a = math.radians(9.5 * j)
        d = np.array([math.sin(a), math.cos(a), 0.02])
        f.add(_feather(E.p((0.22 * j, 2.9, 0.15 - 0.06 * abs(j))), R @ d, R @ np.array([0.1 * np.sign(j), 0, 1.0]), 6.0 - 0.1 * abs(j), 0.8, fp(0.38, 0.7), lift=0.4, barbs=fp(0.09, 0), point=7.0), k=0.03)
    for face in (1, -1):
        for j in np.linspace(-2.5, 2.5, 5):
            a = math.radians(9 * j)
            f.add(_feather(E.p((0.3 * j, 2.6, 0.15 + face * 0.5)), R @ np.array([math.sin(a), math.cos(a), 0]), R[:, 2] * face, 3.0, 0.62, fp(0.3, 0.55), barbs=fp(0.06, 0)), k=0.05)
    # ---- contour feathers: rows shingled from the tail forward; long gold hackles on the neck
    axis = [(3.0, 0.05), (2.1, 0.05), (1.2, 0), (0.3, 0), (-0.6, 0), (-1.5, 0.2), (-2.2, 0.75), (-2.75, 1.25), (-3.2, 1.7)]
    for i, (y, z) in enumerate(axis):
        neck = i > 5
        n_ = 11 if neck else 13
        for j in range(n_):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n_
            n = R @ np.array([math.sin(a), 0, math.cos(a)])
            q = f.surface_point(E.p((0, y, z)), n, t_max=2.5)
            if q is None or abs((R.T @ (q - E.c))[0]) > 1.75:
                continue
            g = grad(f, q)
            fl = R @ (np.array([0, 1.0, -0.75]) if neck else np.array([0, 1.0, 0]))
            fl = fl - g * (fl @ g)
            if np.linalg.norm(fl) > 0.25:
                f.add(_feather(q - g * 0.16, _n(fl) + g * 0.08, g, 1.9 if neck else 1.7, 0.42 if neck else 0.6, fp(0.28, 0.45), lift=0.16, point=2.4), k=0.05)
    # ---- head: flat crown, hooked beak open in a scream
    K = Local(E.p((0, -3.95, 2.35)), R @ rot_matrix(20, 0, 8), 0.72)
    h = [("add", K.ell((0, 0, 0), (1.75, 2.3, 1.65)), 0.4), ("add", K.ell((0, -1.4, -0.1), (1.3, 1.5, 1.2)), 0.35),
         ("add", Tube(spline([K.p(q) for q in ((0, -1.6, 0.2), (0, -3.1, 0.4), (0, -4.3, -0.1), (0, -4.85, -1.2), (0, -4.8, -2.1))], 5),
                      np.interp(np.linspace(0, 1, 21), [0, 0.25, 0.5, 0.75, 1], [0.85, 0.82, 0.68, 0.48, fp(0.28, 0.48)])), 0.15),
         ("add", Tube(spline([K.p(q) for q in ((0, -0.9, -1.0), (0, -2.3, -2.1), (0, -3.6, -2.7))], 5), np.linspace(0.75, fp(0.34, 0.5), 11)), 0.15),
         ("sub", K.cone((0, -2.2, -0.95), (0, -4.0, -1.55), 0.32, 0.5), 0.08)]
    for sx in (-1, 1):
        h += [("sub", K.ell((sx * 1.45, -1.35, 0.3), (0.5, 0.75, 0.5)), 0.12), ("add", K.sphere((sx * 1.08, -1.35, 0.3), 0.55), 0.03),
              ("add", Tube([K.p((sx * 0.7, -2.4, 0.75)), K.p((sx * 1.3, -1.5, 1.0)), K.p((sx * 1.5, -0.3, 0.9))], [0.26, 0.34, 0.3]), 0.08)]
    f.apply_ops(h)
    for y, m in ((0.3, 7), (1.3, 7)):
        for j in range(m):
            a = math.radians(-120 + 240 * j / (m - 1))
            n = K.R @ np.array([math.sin(a), 0, math.cos(a)])
            q = f.surface_point(K.p((0, y, 0)), n, t_max=1.9)
            if q is not None:
                f.add(_feather(q - n * 0.12, K.R @ np.array([0, 1.0, -0.35]) + n * 0.2, n, 1.7, 0.4, fp(0.28, 0.45), lift=0.22, point=2.3), k=0.05)


# ------------------------------------------------------------------ base
PERCH = np.array([-6.9, 6.0])


def drape(f, x, y, up=0.0):
    q = f.surface_point(V(x, y, -0.4), UP, t_max=8.0)
    return (q if q is not None else V(x, y, 0)) + UP * up


def rocks(f):
    f.add(_shard((5.4, -5.6), H - 0.2, 3.1, BOOT_TOP + 0.25, (0, 0), 41, sides=6, slope=0.04), k=0.08)
    f.add(_shard((8.4, -3.0), H - 0.2, 1.9, 2.1, (0, 8), 43, sides=5), k=0.08)
    f.add(_shard((2.0, -7.6), H - 0.2, 1.7, 1.6, (8, 0), 44, sides=5), k=0.08)
    f.add(_shard((-5.6, -4.0), H - 0.2, 3.2, 2.4, (3, -4), 47, sides=7, slope=0.12), k=0.08)
    f.add(_shard((7.6, 5.6), H - 0.2, 1.8, 1.7, (-6, 6), 49, sides=5), k=0.08)
    rng = np.random.default_rng(6)
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5, 10.4)
        s = rng.uniform(0.35, 0.7)
        f.add(Ellipsoid(V(r * math.cos(a), r * math.sin(a), 0.15), (s * 1.3, s, s * 0.8), rot_matrix(0, 0, math.degrees(a))), k=0.1)


def pelt(f):
    """A fox skin thrown over the low rock: head hanging to the front, legs spread, brush trailing behind."""
    spine = [(-7.2, 0.6), (-6.7, -1.4), (-6.0, -3.6), (-5.3, -5.8), (-4.6, -7.8)]
    S = [drape(f, x, y, 0.2) for x, y in spline([np.array(q) for q in spine], 5)]
    hw = np.interp(np.linspace(0, 1, len(S)), [0, 0.2, 0.55, 0.8, 1], [1.0, 1.75, 1.6, 1.75, 0.95])
    side = _n(np.array([2.6, 0.75, 0]))
    prims = []
    for p, w in zip(S, hw):
        a, b = drape(f, *(p - side * w)[:2], 0.12), drape(f, *(p + side * w)[:2], 0.12)
        prims.append(Tube([a, (a + p) / 2 + UP * 0.05, p, (b + p) / 2 + UP * 0.05, b], [0.42, 0.5, 0.55, 0.5, 0.42]))
    for i, g, e in ((4, -1, (-1.5, 0.9)), (4, 1, (1.6, 0.9)), (16, -1, (-1.7, -0.9)), (16, 1, (1.6, -0.6))):
        a = S[i] + side * g * hw[i] * 0.8
        q = [drape(f, a[0] + e[0] * t, a[1] + e[1] * t, 0.15) for t in (0, 0.35, 0.7, 1.0)]
        prims.append(Tube(q, [0.62, 0.55, 0.48, 0.5]))
    f.add(Union(prims, 0.25), k=0.05)
    pts = []
    for p, w in zip(S[1:], hw[1:]):
        for t in np.linspace(-0.95, 0.95, config.fdm_pick(7, 4)):
            x, y = (p + side * w * t)[:2]
            q = drape(f, x, y)
            pts.append((q, grad(f, q)))
    fur(f, pts, np.array([-0.3, 1.0, 0]), L=1.25, r=0.34, seed=21, lift=0.22)
    # brush
    B = spline([drape(f, -7.3, 0.4, 0.3), drape(f, -8.4, 1.6, 0.8), drape(f, -9.3, 3.0, 0.9), drape(f, -9.8, 4.3, 0.6)], 6)
    f.add(Tube(B, np.interp(np.linspace(0, 1, len(B)), [0, 0.25, 0.7, 1], [0.55, 0.95, 1.05, 0.45])), k=0.15)
    pts = []
    for i in range(1, len(B) - 1):
        ax = _n(B[i + 1] - B[i - 1])
        u, v, _ = frame(ax)
        for a in np.linspace(-1.4, 1.4, config.fdm_pick(5, 3)):
            n = v * math.cos(a) + u * math.sin(a)
            q = f.surface_point(B[i], n, t_max=2)
            if q is not None:
                pts.append((q, n))
    fur(f, pts, _n(B[-1] - B[0]), L=1.4, r=0.36, seed=22)
    # head, flat on the rock's front edge, chin down
    c = drape(f, -4.4, -8.0, 0.55)
    L = Local(c, rot_matrix(16, 0, 14))
    f.add(Union([L.ell((0, 0, 0), (1.3, 1.25, 0.85)), L.cone((0, -0.8, -0.1), (0, -2.3, -0.3), 0.72, 0.42)], 0.3), k=0.12)
    f.add(L.sphere((0, -2.55, -0.2), 0.36), k=0.05)
    for g in (-1, 1):
        f.add(L.cone((g * 0.8, 0.45, 0.45), (g * 1.2, 0.95, 1.7), 0.62, config.fdm_pick(0.3, 0.48)), k=0.1)
        f.sub(L.ell((g * 0.95, 0.15, 1.05), (0.24, 0.3, 0.5)), k=0.08)
        f.sub(L.cone((g * 0.42, -0.95, 0.52), (g * 0.85, -0.5, 0.5), 0.16), k=0.05)
        f.add(L.ell((g * 1.15, -0.1, -0.25), (0.55, 0.85, 0.5)), k=0.15)


def perch(f):
    x, y = PERCH
    a = V(x, y, -0.3)
    b = V(x + 0.15, y - 0.1, 8.0)
    f.add(Disc(a, b, 0.95, 0.8, 0.15), k=0.15)
    d = _n(np.array([0.72, 0.70, 0]))
    f.add(Tube([b - d * 2.9, b + d * 2.9], [0.95, 0.95]), k=0.15)
    for g in (-1, 1):
        f.add(Disc(b + d * g * 2.7, b + d * g * 3.5, 0.72, 0.72, 0.12), k=0.05)
        f.add(Cone(b - UP * 2.4, b + d * g * 1.9, config.r_haft(0.48)), k=0.12)
    if not config.FDM:
        for t in np.arange(-2.4, 2.5, 0.6):  # leather winding
            f.sub(Torus(b + d * t, _n(d + UP * 0.25), 1.05, 0.15), k=0.08)
        for z in (1.5, 3.0, 4.2):
            f.sub(Cone(V(x - 0.9, y - 0.4, z), V(x - 0.6, y - 0.85, z + 1.3), 0.14), k=0.05)
    # leash, tied round the post
    f.add(Torus(V(x, y, 4.4), UP + np.array([0.15, 0, 0]), 0.92, config.fdm_pick(0.34, 0.45)), k=0.06)
    Q = spline([V(x + 0.8, y - 0.5, 4.3), V(x + 1.2, y - 0.9, 2.6), V(x + 1.0, y - 1.3, 0.9), V(x + 1.9, y - 1.9, 0.45), V(x + 3.2, y - 1.4, 0.4)], 5)
    f.add(Tube(Q, [config.r_haft(0.45)] * len(Q)), k=0.1)


def grass(f):
    rng = np.random.default_rng(31)
    for x, y, n, h in ((9.4, 0.6, 6, 3.4), (2.6, 9.3, 7, 3.6), (-1.2, -9.4, 6, 2.6), (9.0, -6.2, 5, 2.6), (-10.0, -2.2, 5, 3.0), (5.6, 8.0, 6, 3.0),
                       (-3.4, 9.6, 6, 3.2), (-0.9, -5.6, 5, 2.4), (1.6, -10.2, 4, 2.2), (10.0, 3.2, 5, 2.8)):
        for i in range(config.fdm_pick(n, 3)):
            a = 2 * math.pi * i / n + rng.uniform(-0.4, 0.4)
            o = np.array([math.cos(a), math.sin(a)])
            l_ = h * rng.uniform(0.75, 1.15)
            p = np.array([x, y]) + o * 0.35
            Q = spline([V(*p, -0.2), V(*(p + o * 0.3), l_ * 0.55), V(*(p + o * (0.8 + 0.25 * l_)), l_)], 5)
            f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], config.fdm_pick((0.54, 0.5, 0.37), (0.75, 0.66, 0.58)))), k=0.1)


def build(seed=1845):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(config.fdm_pick(0.139, 0.142))
    lo = V(-R, -R, -0.7)
    f = Field(lo, V(R, R, 32.0), h)  # hunter
    legs(f)
    coat(f)
    arms(f)
    head(f)
    e = Field(V(-R, -R, 15.0), V(R, R, 43.0), h)
    eagle(e)
    b = Field(lo, V(R, R, 11.0), h)
    rocks(b)
    pelt(b)
    perch(b)
    grass(b)
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base
    for g in (b, f, e):
        if config.FDM:  # round off the thinnest edges and thicken everything a little
            g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.9 if g is e else 0.6) - (0.12 if g is e else 0.05)
        X, Y, Z = g.grid()
        rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
        g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
        g.fill_voids()
        out = out + g.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/eagle_hunter.py",
#  "items": [
#   {"id": "detail:eagle_hunter", "name": "Eagle Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/eagle_hunter.jpg", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland"],
#     "features": ["beard", "fox pelt", "fox-fur hat", "golden eagle", "grass", "quilted coat", "rocks"],
#     "gear": ["arm rest", "eagle hood", "falconry glove", "jesses", "perch"],
#     "pose": ["foot up on a rock, launching an eagle from the raised fist"],
#     "race": ["human"],
#     "role": ["eagle hunter"],
#     "weapons": ["knife"]}}
#  ]}
# ///
