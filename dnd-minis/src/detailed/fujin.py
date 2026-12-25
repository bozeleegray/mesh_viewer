"""Fujin, Medium, 25 mm base: the wind god of Japanese myth, a wild, demon-like green deity who carries the winds in a
great bag slung over his shoulders and lets them loose across the world, the partner of the thunder god Raijin
(`raijin`). He lunges forward on a billowing cloud, grinning fiercely, his right fist flung high and his left held
out low, each gripping a tied end of his huge, taut wind bag which arcs behind and over his head; the wind streams
his hair, scarf and tiger-skin loincloth out behind him. He is turned 12 degrees toward the viewer's right, so set
beside Raijin (turned toward the viewer's left) with Fujin on the left the pair face each other.

Built directly as one signed-distance field in the 25 mm frame: a low cloud of smooth, lobed billows ringed by curling
cloud scrolls (spiral coils raised on round backing lobes, as in Japanese painting); a muscular demon body in a
forward lunge (front knee bent over the foot, back leg driving off the toes, torso leaning in); a tiger-skin kilt
with wavy, tapering stripes cut into it and ragged flaps lifting in the wind; a scarf looped behind the neck with
both ends flying (flat ribbons that ripple and twist, with fold ridges along them); the wind bag, a smooth sack
swelling to its middle, gathered into pleats at each end, tied off with a double cord and flaring into a frill of
fluttering cloth past each fist, with a gust curling out of the left mouth; a head with wind-blown hair, two small
horns, a heavy brow, bulging eyes, a broad nose and a fanged grin.

Base (rocky): a stormy peak.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y (before the 12-degree turn), x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Sphere, frame, rot_matrix
from detailed.folk import Torus
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube, spline

META = {"name": "Fujin", "diam": 25.0, "size": "M", "height": 20.0, "color": (90, 140, 100)}
TAGS = {"category": "monster", "race": "fujin", "creature_type": "celestial", "role": "wind god",
        "weapons": [], "gear": ["wind bag", "scarf", "tiger-skin loincloth"], "armor": "none",
        "features": ["wind bag", "demon-like god", "cloud", "cloud scrolls", "flying scarf", "tiger stripes",
                     "wind-blown hair"],
        "pose": "lunging forward on a cloud, wind bag arcing overhead, one fist high and one low"}
HEAD_TOP = None
TURN = 12.0  # degrees about Z, toward the viewer's right (Raijin turns toward the viewer's left)
WIND = np.array([0.62, 0.72, 0.30]) / np.linalg.norm([0.62, 0.72, 0.30])  # the gale streams to his left-rear


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _R(d, up=(0, 0, 1)):
    """Local-to-world rotation with local x along d (local z as near `up` as it can be)."""
    u, v, w = frame(d, up)
    return np.column_stack([w, u, v])


def _scarf(f, pts, up, w0, w1, t, phase, n=5):
    """A streaming scarf end: a ribbon that ripples (the centre line waves along its normal) and twists a little,
    narrowing toward the tip, with two soft fold ridges running along it."""
    C = spline(pts, n)
    m = len(C)
    Cs, Ws, ws = [], [], []
    for i, c in enumerate(C):
        u = i / (m - 1)
        T = _n(C[min(i + 1, m - 1)] - C[max(i - 1, 0)])
        Wd = _n(np.cross(T, np.cross(up, T)))
        N = np.cross(T, Wd)
        tw = 0.5 * math.sin(phase + 4.0 * u)
        Wd = Wd * math.cos(tw) + N * math.sin(tw)
        N = np.cross(T, Wd)
        Cs.append(c + N * 0.35 * math.sin(phase + 9.0 * u) * min(1.0, 3 * u))
        Ws.append(Wd)
        ws.append(w0 + (w1 - w0) * u)
    A = polyline([c - w_ * ws[i] for i, (c, w_) in enumerate(zip(Cs, Ws))])
    B = polyline([c + w_ * ws[i] for i, (c, w_) in enumerate(zip(Cs, Ws))])
    for _op, prim, k in membrane_ops(A, B, t, nu=2 * m, nv=2, hint=up, k=0.04):
        f.add(prim, k=k)
    for s in (-0.45, 0.4):  # fold ridges along the cloth
        Q = [Cs[i] + Ws[i] * s * ws[i] + np.cross(_n(Cs[i + 1] - Cs[i - 1]), Ws[i]) * t * 0.25
             for i in range(1, m - 1)]
        f.add(Tube(Q, [config.fdm_pick(0.26, 0.34)] * len(Q)), k=0.1)


def _scroll(f, c, u, r0, turns, ra, rb, hand=1):
    """A Japanese cloud scroll: a tapering coil curling inward in the plane of u and Z (seen face on from outside),
    raised on a round backing lobe, the outer end starting at the bottom, in the cloud."""
    u = _n(u)
    v = np.array([0.0, 0.0, 1.0])
    o = np.cross(v, u)  # out of the scroll's face
    th = np.linspace(-0.5 * math.pi, -0.5 * math.pi + hand * turns * 2 * math.pi, int(28 * turns))
    span = abs(th[-1] - th[0])
    P = [c + r0 * (1.0 - 0.68 * abs(a - th[0]) / span) * (math.cos(a) * u + math.sin(a) * v) for a in th]
    f.add(Ellipsoid(c - o * 0.35, (r0 * 1.02, r0 * 1.02, 0.75), R=np.column_stack([u, v, o])), k=0.3)
    f.add(Tube([p + o * 0.25 for p in P], np.linspace(ra, rb, len(P)).tolist()), k=0.08)


def build(seed=9999):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.5), config.vox(config.fdm_pick(0.08, 0.086)))
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- a low cloud of smooth, lobed billows
    f.add(Ellipsoid(np.array([0.0, 0.6, G + 0.9]), (7.6, 6.6, 2.0)), k=0.5)
    for j in range(11):
        a = j * 2 * math.pi / 11 + rng.uniform(-0.15, 0.15)
        r = rng.uniform(4.6, 6.2)
        p = np.array([r * math.cos(a), 0.6 + r * math.sin(a) * 0.85, G + rng.uniform(1.1, 1.8)])
        f.add(Sphere(p, rng.uniform(1.6, 2.0)), k=0.5)
    for p, r in (((0.0, 0.0, G + 2.0), 2.6), ((-2.4, -2.4, G + 1.8), 2.1), ((2.6, 3.2, G + 1.8), 2.1),
                 ((2.6, -1.0, G + 1.6), 1.9), ((-2.8, 2.0, G + 1.7), 2.0)):
        f.add(Sphere(np.array(p), r), k=0.6)
    # curling cloud scrolls round the rim, alternating curl direction
    for j, (a, s) in enumerate(((-100, 1), (-30, -1), (40, 1), (120, -1), (200, 1), (260, -1))):
        a = math.radians(a)
        d = np.array([math.cos(a), math.sin(a) * 0.85, 0.0])
        c = np.array([0.0, 0.6, 0.0]) + d * (6.9 + 0.3 * (j % 2)) + np.array([0, 0, G + 1.75])
        tng = np.array([math.sin(a), -math.cos(a), 0.0])  # so the scroll's face looks outward
        _scroll(f, c, tng, 1.6, 1.6, config.fdm_pick(0.55, 0.6), config.fdm_pick(0.36, 0.5), hand=s)
    # two smaller scrolls curling up out of the cloud top, either side of him
    for (x, y, s) in ((-4.6, 0.6, -1), (4.4, -1.6, 1)):
        _scroll(f, np.array([x, y, G + 3.5]), np.array([1.0, -0.3 * s, 0.0]), 1.1, 1.4, config.fdm_pick(0.45, 0.55),
                config.fdm_pick(0.32, 0.5), hand=s)
    Zf = G + 3.0  # cloud top under his feet
    # ---- muscular body in a forward lunge
    P = np.array([0.1, 0.5, Zf + 5.4])  # pelvis
    legs = (  # hip, knee, ankle, toe direction
        (P + np.array([-1.0, -0.2, -0.2]), np.array([-2.1, -2.6, Zf + 3.6]), np.array([-2.3, -2.9, Zf + 0.75]), _n((-0.2, -1, 0))),
        (P + np.array([1.0, 0.2, -0.2]), np.array([1.9, 2.4, Zf + 2.7]), np.array([2.3, 4.4, Zf + 1.0]), _n((0.1, -0.5, -0.6))),
    )
    for hp, kn, an, td in legs:
        f.add(Tube([hp, (hp + kn) / 2 + np.array([0, 0, 0.1]), kn], [1.35, 1.2, 0.85]), k=0.35)  # thigh
        f.add(Ellipsoid((hp + kn) / 2 + np.array([0, -0.45, 0.25]), (1.3, 0.95, 0.8), R=_R(kn - hp)), k=0.3)  # quadriceps
        calf = kn + (an - kn) * 0.33
        f.add(Tube([kn, calf, an], [0.85, 0.9, 0.5]), k=0.25)  # shin
        f.add(Ellipsoid(calf + np.array([0, 0.45, 0.1]), (1.0, 0.75, 0.6), R=_R(an - kn)), k=0.25)  # calf
        f.add(Sphere(kn + np.array([0, -0.35, 0]), 0.72), k=0.25)  # kneecap
        f.add(Torus(an + _n(kn - an) * 0.35, _n(kn - an), 0.55, rf(0.18)), k=0.06)  # anklet
        if td[2] > -0.2:  # front foot planted flat
            ft = an + np.array([0, 0, -0.35]) + td * 0.9
            f.add(Ellipsoid(ft, (1.35, 0.7, 0.45), R=_R(td)), k=0.2)
            for t in (-0.42, 0.0, 0.42):  # toes
                f.add(Sphere(ft + td * 1.15 + np.array([t, 0, -0.05]), 0.3), k=0.12)
        else:  # back foot pushing off the toes
            f.add(Tube([an, an + td * 1.2, an + td * 1.2 + np.array([0, -0.6, -0.5])], [0.55, 0.45, 0.4]), k=0.2)
    T = np.array([-0.3, -0.5, Zf + 8.6])  # chest, leaning forward
    f.add(Tube([P + np.array([0, 0, 0.3]), T + np.array([0, 0.3, -1.0])], [1.65, 1.6]), k=0.6)  # waist
    f.add(Ellipsoid(T, (2.35, 1.6, 1.9), R=rot_matrix(rx=math.radians(12))), k=0.6)
    for sx in (-1, 1):
        f.add(Ellipsoid(T + np.array([sx * 0.95, -1.3, 0.45]), (1.0, 0.45, 0.75)), k=0.3)  # pecs
        f.add(Ellipsoid(T + np.array([sx * 1.4, 0.9, 0.6]), (0.9, 0.5, 1.1)), k=0.4)  # lats
    for z in (-0.6, -1.3, -2.0):
        for sx in (-1, 1):
            f.add(Ellipsoid(T + np.array([sx * 0.42, -1.35 - 0.06 * z, z]), (0.42, 0.3, 0.28)), k=0.15)  # abs
    f.add(Ellipsoid(T + np.array([0.0, 0.2, 1.5]), (1.6, 1.0, 0.6)), k=0.5)  # trapezius
    # ---- tiger-skin kilt: a flared wrap with wavy tapering stripes and ragged flaps lifting in the wind
    ka, kb = P + np.array([0, 0, 1.0]), P + np.array([0, -0.2, -0.9])
    kilt = Cone(ka, kb, 1.75, 2.05)
    f.add(kilt, k=0.15)
    f.add(Torus(ka + np.array([0, 0, -0.05]), np.array([0, 0, 1.0]), 1.75, rf(0.3)), k=0.1)  # belt cord

    def stripes(X, Y, Z):
        dx, dy, dz = X - P[0], Y - P[1], Z - P[2]
        phi = np.arctan2(dy, dx)
        zz = np.clip((dz + 0.9) / 1.9, 0.0, 1.0)  # 0 at the hem, 1 at the belt
        s = np.sin(7.0 * phi + 1.6 * np.sin(3.0 * dz) + 0.8 * dz)
        width = 0.55 + 0.4 * np.abs(2 * zz - 1)  # stripes taper toward hem and belt
        band = (width - s) * 0.45
        shell = np.abs(kilt(X, Y, Z)) - 0.22
        lim = np.maximum(-0.85 - dz, dz - 0.75)
        return np.maximum(np.maximum(band, shell), lim)
    klo, khi = kilt.bbox()
    f.sub(Func(stripes, klo - 0.1, khi + 0.1), k=0.05)
    for a in (-0.9, -0.2, 0.5, 1.6, 2.6):  # ragged flaps lifting in the gale
        d = np.array([math.cos(a), math.sin(a), 0.0])
        b0 = P + d * 1.7 + np.array([0, 0, -0.6])
        L = 1.6 if d @ WIND > 0.3 else 1.1
        tip = b0 + _n(d * 0.6 + WIND * 0.9 + np.array([0, 0, -0.9])) * L
        f.add(Ellipsoid((b0 + tip) / 2, (L / 2 + 0.2, 0.7, config.fdm_pick(0.34, 0.45)), R=_R(tip - b0, up=d)), k=0.15)
    # ---- arms: the right fist flung high, the left held out low, each gripping a tied end of the bag
    Hc = np.array([-0.45, -1.4, Zf + 11.5])
    shR, shL = T + np.array([-2.4, 0.15, 1.15]), T + np.array([2.35, 0.2, 1.0])
    fR, fL = np.array([-4.5, -0.2, Zf + 14.0]), np.array([5.4, -0.2, Zf + 10.6])
    for sh, el, fs in ((shR, np.array([-4.6, -0.9, Zf + 11.4]), fR), (shL, np.array([4.6, -0.6, Zf + 8.6]), fL)):
        f.add(Sphere(sh, 1.05), k=0.4)  # deltoid
        f.add(Tube([sh, el], [1.0, 0.75]), k=0.3)
        f.add(Ellipsoid(sh + (el - sh) * 0.5 + np.array([0, -0.35, 0]), (1.05, 0.62, 0.62), R=_R(el - sh)), k=0.25)  # biceps
        f.add(Tube([el, el + (fs - el) * 0.4, fs], [0.75, 0.78, 0.55]), k=0.25)  # forearm
        f.add(Torus(fs + _n(el - fs) * 0.75, _n(el - fs), 0.55, rf(0.18)), k=0.06)  # bracelet
    # ---- the wind bag: a smooth, taut sack arcing behind and over his head between the two fists
    bag = spline([fR + np.array([0.0, 0.3, 0.2]), np.array([-4.3, 2.3, Zf + 15.5]), np.array([-0.6, 3.6, Zf + 16.1]),
                  np.array([3.4, 3.2, Zf + 15.0]), np.array([5.6, 1.4, Zf + 12.0]), fL + np.array([0.1, 0.2, 0.0])], 14)
    nb = len(bag)
    cum = np.concatenate([[0], np.cumsum([np.linalg.norm(bag[i + 1] - bag[i]) for i in range(nb - 1)])])
    uu = cum / cum[-1]
    rad = [0.6 + 2.0 * math.sin(math.pi * min(max((x - 0.06) / 0.88, 0.0), 1.0)) ** 0.45 for x in uu]
    f.add(Tube(bag, rad, exact=True), k=0.3)
    for end, sgn in ((0, 1), (nb - 1, -1)):
        e = bag[end]
        ax = _n(bag[end] - bag[end + sgn * 3])  # out of the mouth
        Fr = _R(ax)
        f.add(Sphere(e - ax * 0.15, 0.95), k=0.2)  # fist round the gathered neck
        for o in (0.32, 0.0, -0.32):
            f.add(Ellipsoid(e - ax * 0.15 + Fr[:, 1] * o - Fr[:, 2] * 0.8, (0.3, 0.22, 0.25), R=Fr), k=0.08)  # knuckles
        f.add(Tube([e, e + ax * 1.0], [0.55, 0.5]), k=0.12)  # neck past the fist
        for o in (0.55, 0.85):
            f.add(Torus(e + ax * o, ax, 0.55, rf(0.16)), k=0.04)  # double tie cord
        mo = e + ax * 1.15
        for j in range(8):  # flared frill of fluttering cloth past the tie
            a = j * 2 * math.pi / 8 + 0.2
            rd = Fr[:, 1] * math.cos(a) + Fr[:, 2] * math.sin(a)
            dj = _n(ax * (1.0 + 0.25 * math.sin(3 * a)) + rd * 0.9 + WIND * 0.35)
            L = 1.0 + 0.25 * math.sin(2 * a + 1)
            f.add(Ellipsoid(mo + dj * L * 0.5, (L * 0.55, config.fdm_pick(0.33, 0.45), 0.42),
                            R=_R(dj, up=np.cross(dj, rd))), k=0.12)
        for j in range(7):  # gathered pleats fanning from the tie into the swelling sack
            a = j * 2 * math.pi / 7
            rd = Fr[:, 1] * math.cos(a) + Fr[:, 2] * math.sin(a)
            Q = [bag[end + sgn * i] + rd * (rad[end + sgn * i] * 0.93) for i in range(2, 24, 2)]
            f.add(Tube(Q, np.linspace(0.3, 0.12, len(Q)).tolist()), k=0.18)
    # a gust curling out of the left mouth
    ax = _n(bag[-1] - bag[-4])
    g0 = bag[-1] + ax * 1.4
    gp = [g0, g0 + np.array([0.7, -0.4, -0.6]), g0 + np.array([0.9, -0.2, -1.8]), g0 + np.array([0.3, 0.5, -2.4]),
          g0 + np.array([-0.2, 0.5, -1.8]), g0 + np.array([0.15, 0.2, -1.4])]
    G2 = spline(gp, 5)
    f.add(Tube(G2, np.linspace(config.fdm_pick(0.6, 0.65), config.fdm_pick(0.36, 0.5), len(G2)).tolist()), k=0.15)
    # ---- the scarf: looped behind his neck, both ends streaming in the gale
    nk = T + np.array([0.0, 0.0, 1.9])
    f.add(Torus(nk, _n((0.05, 0.25, 1)), 1.35, 0.42), k=0.25)
    _scarf(f, [nk + np.array([1.1, 0.6, 0.0]), nk + np.array([2.6, 2.0, -0.5]), nk + np.array([4.0, 3.6, 0.3]),
               nk + np.array([5.6, 4.8, -0.6]), nk + np.array([7.0, 5.4, 0.2])], np.array([0, 0, 1.0]),
           0.95, 0.6, config.fdm_pick(0.75, 0.95), 0.4)
    _scarf(f, [nk + np.array([-0.9, 0.9, -0.3]), nk + np.array([0.0, 2.6, -1.6]), nk + np.array([1.6, 4.2, -2.6]),
               nk + np.array([3.2, 5.6, -2.2]), nk + np.array([4.4, 6.6, -3.0])], np.array([0, 0, 1.0]),
           0.9, 0.55, config.fdm_pick(0.75, 0.95), 2.0)
    # ---- the head: wind-blown hair, small horns, heavy brow, bulging eyes, broad nose, fanged grin
    f.add(Tube([nk + np.array([0, 0.1, -0.2]), Hc + np.array([0, 0.4, -0.9])], [0.95, 0.85]), k=0.4)
    f.add(Ellipsoid(Hc, (1.45, 1.4, 1.55)), k=0.3)
    f.add(Ellipsoid(Hc + np.array([0, -0.55, -0.95]), (1.15, 0.9, 0.6)), k=0.35)  # heavy jaw
    f.add(Ellipsoid(Hc + np.array([0, -1.2, 0.55]), (1.25, 0.45, 0.32)), k=0.15)  # brow ridge
    for sx in (-1, 1):
        e = Hc + np.array([sx * 0.55, -1.3, 0.15])
        f.add(Sphere(e, 0.38), k=0.03)  # bulging eyes
        f.sub(Sphere(e + np.array([0, -0.31, 0]), 0.17), k=0.02)  # pupils
        f.add(Cone(Hc + np.array([sx * 0.55, -0.4, 1.25]), Hc + np.array([sx * 0.8, -0.15, 2.1]), 0.33, rf(0.15)), k=0.03)  # horns
        f.add(Cone(Hc + np.array([sx * 0.55, -1.38, -0.8]), Hc + np.array([sx * 0.6, -1.42, -0.25]),
                   config.fdm_pick(0.22, 0.26), rf(0.12)), k=0.02)  # fangs
        f.add(Ellipsoid(Hc + np.array([sx * 1.35, -0.2, 0.15]), (0.25, 0.4, 0.55)), k=0.1)  # ears
    f.add(Cone(Hc + np.array([0, -1.35, 0.15]), Hc + np.array([0, -1.75, -0.3]), 0.38, 0.5), k=0.12)  # broad nose
    f.sub(Ellipsoid(Hc + np.array([0, -1.3, -0.68]), (0.85, 0.35, 0.24)), k=0.04)  # grin
    for j in range(15):  # wild hair blown back in the gale
        a = math.radians(-150 + 300 * j / 14)
        d = np.array([math.sin(a), math.cos(a), 0.0])
        p = Hc + d * 1.0 + np.array([0, 0.25, 0.75 + 0.15 * math.cos(a)])
        L = 1.9 + 0.5 * math.cos(2.3 * j)
        tip = p + _n(WIND * 1.0 + d * 0.35 + np.array([0, 0, 0.15 * math.sin(j)])) * L
        mid = (p + tip) / 2 + np.array([0, 0, 0.25 * math.sin(1.7 * j)])
        f.add(Tube([p, mid, tip], [0.48, 0.36, rf(0.22)]), k=0.12)
    HEAD_TOP = float(max(q[2] + r for q, r in zip(bag, rad)) - H)
    # ---- FDM: grow everything so thin cloth and coils hold two lines; then clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    m = m.rotate([0.0, 0.0, TURN])  # face toward the viewer's right, toward Raijin
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the wind bag above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fujin.py",
#  "items": [
#   {"id": "detail:fujin", "name": "Fujin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/fujin.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain", "plane-of-air"],
#     "features": ["cloud", "cloud scrolls", "demon-like god", "flying scarf", "tiger stripes", "wind bag", "wind-blown hair"],
#     "gear": ["scarf", "tiger-skin loincloth", "wind bag"],
#     "origin": ["japanese"],
#     "pose": ["lunging forward on a cloud, wind bag arcing overhead, one fist high and one low"],
#     "race": ["fujin"],
#     "role": ["wind god"]}}
#  ]}
# ///
