"""Merfolk Wavebender (Crest), an alternate pose (#1143), Medium, 25 mm base: a merfolk mage conducting the sea with open hands.

The tail comes down in front, coils once round on the water and lifts its fluke at the back. A stream of water
leaves the sea by the right hand, climbs behind the back and breaks in a foaming crest over the raised left palm;
a second, twisted spout rises from the sea to meet the lowered right palm. Hair in long locks drifts with the
current under a coral circlet; fin ears, forearm fins, a scallop-shell breastplate and a pearl necklace.

`Sweep` is a solid along a curve given by its cross-section in curve coordinates; the scaled tail and the
grooved streams of water are both made with it.

HP 97 is engraved under the base, as on the Breaker pose (2024 Monster Manual, by way of aidedd.org).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise2, Prim, Sphere, rot_matrix
from detailed.canine import _n
from detailed.elemental import catmull, tube_ops
from detailed.folk import Torus
from detailed.human import arm_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.imp import Panel
from detailed.membrane import polyline

META = {"name": "Merfolk Wavebender (Crest)", "diam": 25.0, "size": "M", "height": 27.6, "color": (74, 140, 146)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "mage",
        "weapons": ["water magic"], "gear": ["coral circlet", "pearl necklace"], "armor": "mixed",
        "features": ["fish tail", "scales", "fin ears", "forearm fins", "long hair", "conjured wave"],
        "pose": "coiled on the sea, bending a wave overhead"}
HEAD_TOP = None


class Sweep(Prim):
    """Solid along a curve. section(u, a, b) is the distance to the cross-section at the fraction u of the length,
    a along the width axis and b along the thickness axis; hint(u) is the wanted width axis; reach bounds the
    section's size."""

    def __init__(self, ctrl, section, hint, reach):
        c = np.array(catmull(ctrl, 40))
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]
        n = int(L[-1] / 0.08)
        s = np.linspace(0, L[-1], n)
        self.c = np.stack([np.interp(s, L, c[:, i]) for i in range(3)], 1)
        T = np.gradient(self.c, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        W = np.array([hint(u) for u in np.linspace(0, 1, n)], float)
        W -= self.T * np.sum(W * self.T, 1)[:, None]
        self.W = W / np.linalg.norm(W, axis=1)[:, None]
        self.N = np.cross(self.T, self.W)
        self.L, self.s, self.section, self.reach = L[-1], s, section, float(reach)
        self.tree = cKDTree(self.c)

    def at(self, u, a=0.0, b=0.0):
        i = int(round(np.clip(u, 0, 1) * (len(self.c) - 1)))
        return self.c[i] + self.W[i] * a + self.N[i] * b

    def bbox(self):
        return self.c.min(0) - self.reach, self.c.max(0) + self.reach

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = self.tree.query(P, distance_upper_bound=self.reach + 1.5, workers=-1)
        out = np.full(len(P), 50.0)
        ok = np.nonzero(np.isfinite(dist))[0]
        i = i[ok]
        q = P[ok] - self.c[i]
        t = np.sum(q * self.T[i], 1)
        d = self.section((self.s[i] + t) / self.L, np.sum(q * self.W[i], 1), np.sum(q * self.N[i], 1))
        over = np.where(i == 0, -t, np.where(i == len(self.c) - 1, t, -9.0))  # flat ends
        out[ok] = np.maximum(d, over)
        return out.reshape(X.shape)


def scale_relief(row, th, n):
    """Height (0..1) of overlapping round-tipped scales, n round the body, `row` counting rows toward the tail."""
    best = np.zeros_like(row)
    for back in range(3):
        j = np.floor(row) - back
        v = row - j  # 0 at the root of this scale's row
        c = th / (2 * math.pi) * n + 0.5 * np.mod(j, 2)
        x = (c - np.round(c)) * 2.0 / 1.12
        tip = 0.9 + 1.0 * np.sqrt(np.clip(1 - x * x, 0, 1))
        h = np.where((v < tip) & (np.abs(x) < 1), 0.25 + 0.75 * v / 1.9 - 0.18 * x * x, 0.0)
        best = np.maximum(best, h)
    return best


def tail_sweep(pts):
    us = np.linspace(0, 1, 400)
    r_of = lambda u: np.interp(u, (0, 0.1, 0.25, 0.5, 0.8, 0.95, 1), (2.35, 2.55, 2.4, 2.0, 1.25, 0.85, 0.85))  # noqa: E731
    asp = lambda u: np.interp(u, (0, 0.3, 1), (1.22, 1.08, 1.0))  # noqa: E731
    length = float(np.sum(np.linalg.norm(np.diff(np.array(catmull(pts, 40)), axis=0), axis=1)))
    rows = np.r_[0, np.cumsum(np.diff(us) * length / (0.5 * r_of(us[1:])))]

    def section(u, a, b):
        r, k = r_of(u), asp(u)
        rho = np.sqrt((a / k) ** 2 + (b * k) ** 2) + 1e-9
        rel = scale_relief(np.interp(u, us, rows), np.arctan2(b * k, a / k), 12)
        fade = np.clip((u - 0.03) / 0.05, 0, 1) * np.clip((0.97 - u) / 0.05, 0, 1)
        return (rho - r) * 0.85 - fade * np.clip(0.13 * r, 0.16, 0.32) * (rel - 0.35)
    return Sweep(pts, section, lambda u: (1.0 - u, 0.0, 0.65 * u), 4.2)


def stream(pts, half_w, half_t, hint, grooves, reach):
    """A sheet of running water: rounded edges, flow grooves along both faces that wander across it."""
    def section(u, a, b):
        w = np.interp(u, np.linspace(0, 1, len(half_w)), half_w)
        w = w + 0.22 * np.sin(u * 31.0 + 2.0 * np.sign(a))  # surging edges
        t = np.interp(u, np.linspace(0, 1, len(half_t)), half_t)
        g = np.cos(math.pi * grooves * a / w + 1.6 * np.sin(5.0 * u))
        t = t + config.fdm_pick(0.17, 0.12) * g * np.clip((w - np.abs(a)) / 0.8, 0, 1)
        rr = 0.95 * np.minimum(t, w)
        qa, qb = np.abs(a) - w + rr, np.abs(b) - t + rr
        return (np.sqrt(np.maximum(qa, 0) ** 2 + np.maximum(qb, 0) ** 2) + np.minimum(np.maximum(qa, qb), 0) - rr) * 0.85
    return Sweep(pts, section, hint, reach)


def fin_ops(root0, root1, tips, t, scallop=0.18):
    """Webbed fin: rays from the edge root0-root1 to tips, membrane between them scalloped at the free edge."""
    rf = config.r_feature
    root0, root1 = np.asarray(root0, float), np.asarray(root1, float)
    rt = [root0 + (root1 - root0) * i / (len(tips) - 1) for i in range(len(tips))]
    ops = []
    for i in range(len(tips) - 1):
        n = np.cross(tips[i] - rt[i], tips[i + 1] - rt[i])
        pan = Panel(polyline([rt[i], tips[i]]), polyline([rt[i + 1], tips[i + 1]]), t, 7, 4, scallop, 0.0, n)
        ops += pan.ops(hem=False)
    for a, b in zip(rt, tips):
        ops.append(("add", Cone(a, b, rf(0.42), rf(0.3)), 0.12))
    return ops


def sea_field(H, foam):
    """Water over the whole base top: rings round the figure, cross chop, foam where the streams leave it."""
    _, _, R_top = base_dims(META["diam"])
    rp = R_top - 0.15
    f = Field((-rp - 0.3, -rp - 0.3, H - 0.6), (rp + 0.3, rp + 0.3, H + 1.6), config.vox(0.13))
    X, Y, Z = f.grid()
    r = np.sqrt(X ** 2 + Y ** 2)
    a = np.arctan2(Y, X)
    top = 0.42 + 0.2 * np.sin(2.6 * r + 0.8 * np.sin(3 * a) + 0.6 * np.sin(5 * a + 1)) + 0.12 * Noise2(1.7, 5)(X, Y)
    for x, y, h, w in foam:
        q = np.sqrt((X - x) ** 2 + (Y - y) ** 2)
        top = top + h * np.exp(-(q / w) ** 2) + 0.16 * np.cos(4.2 * (q - w)) * np.exp(-((q - w) / 1.4) ** 2)
    fade = np.clip((rp - r) / 1.3, 0, 1)
    top = H - 0.15 + (np.maximum(top, 0.05) + 0.15) * fade * (2 - fade)
    f.d = np.maximum(np.maximum(Z - top, (H - 0.5) - Z), r - rp).astype(np.float32)
    return f.to_manifold()


def build(seed=1143):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rf = config.r_feature
    ft = config.fdm_pick(0.7, 1.05)
    rng = np.random.default_rng(seed)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 42.0), config.vox(config.fdm_pick(0.131, 0.137)))

    pose = {"scale": 0.98, "pelvis": tuple(V(0.2, -1.0, 13.4)), "pelvis_rot": (6, 4, -8), "chest_rot": (-10, -9, 14),
            "head_rot": (4, 2, 4), "span_mul": 0.9, "head_scale": 1.08, "arm_mul": 1.03,
            "ankle": {-1: tuple(V(-1, -1, 3)), 1: tuple(V(1, -1, 3))},
            "hand": {-1: tuple(V(-7.2, -6.6, 15.8)), 1: tuple(V(7.6, -3.0, 28.4))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.3), 1: (0.9, 0.3, -0.7)}}
    J = solve_pose(pose)
    s, hs, Rh, Rc, Rp = J["s"], J["hs"], J["Rh"], J["Rc"], J["Rp"]
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731

    # ---- body
    ops = torso_ops(J, belly=-0.35, chest_mul=0.88)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
    f.apply_ops(ops)
    # navel and the line down the belly
    for z0, z1, r in ((4.6, 2.2, 0.2), (1.75, 1.6, 0.3)):
        a, b = (f.surface_point(Pp((0, 0, z)), Rp @ np.array([0, -1.0, 0]), t_max=6) for z in (z0, z1))
        f.sub(Cone(a, b, r * 0.8), 0.25)

    # ---- tail: down in front, once round on the sea, fluke lifted at the back left
    tail_pts = [Pp((0, 0.05, 1.0)), Pp((0, -0.1, -1.6)), V(-0.4, -2.4, 7.6), V(-2.4, -3.6, 3.7), V(-6.0, -1.6, 1.9),
                V(-7.2, 3.0, 1.7), V(-3.6, 7.0, 1.7), V(2.2, 7.6, 2.6), V(6.4, 5.6, 5.9), V(8.2, 3.6, 9.2)]
    tail = tail_sweep(tail_pts)
    f.add(tail, 0.5)
    end, d = tail.at(1.0), tail.T[-1]
    side = _n(np.cross(d, _n([end[0], end[1], 0])))  # fluke spreads across the radius, so it shows from the front
    for sg in (-1, 1):
        tips = [end + _n(d * math.cos(math.radians(q)) + side * sg * math.sin(math.radians(q))) * ln
                for q, ln in ((6, 3.4), (24, 5.0), (43, 6.2), (62, 6.3))]
        f.apply_ops(fin_ops(end - d * 0.2, end - d * 1.0 + side * sg * 0.4, tips, ft))
    # hip fins where skin meets scales, and a girdle of pearls
    for sx in (-1, 1):
        r0, r1 = Pp((sx * 2.6, 0.3, 0.2)), Pp((sx * 2.4, 0.3, -1.6))
        f.apply_ops(fin_ops(r0, r1, [Pp((sx * 4.4, 1.6, -0.3)), Pp((sx * 4.7, 1.7, -2.0)), Pp((sx * 3.8, 1.4, -3.6))], ft))
    for i in range(24):
        a = 2 * math.pi * i / 24
        dv = Rp @ np.array([math.cos(a), math.sin(a), 0])
        q = f.surface_point(Pp((0, 0.05, 1.15 - 0.55 * max(0.0, -math.sin(a)) ** 2)), dv, t_max=4.5)
        if q is not None:
            f.add(Sphere(q, 0.44), 0.06)

    # ---- the great stream: out of the sea at the right, behind the back, breaking over the left palm
    main = stream([V(-7.4, -5.2, -0.6), V(-9.6, -1.6, 4.8), V(-8.4, 4.4, 10.8), V(-2.8, 8.4, 16.8), V(3.6, 8.0, 23.0),
                   V(7.4, 4.6, 29.2), V(7.6, -0.2, 34.6), V(5.4, -4.6, 36.4), V(3.4, -7.0, 34.0)],
                  (2.0, 2.0, 2.2, 2.5, 2.7, 2.7, 2.5, 2.2, 1.5), (1.1, 0.95, 0.9, 0.9, 0.9, 0.9, 0.85, 0.7, 0.5),
                  lambda u: [np.interp(u, (0, 0.6, 0.78, 1), q) for q in ((0, 0.33, 0.6, 0.8), (0, 0, -0.2, -0.35), (1, 1, 0.8, 0.4))], 2.5, 3.6)
    f.add(main, 0.5)
    for j, u in enumerate(np.linspace(0.3, 0.95, 11)):  # foam hooks along the upper edge of the breaking part
        i = int(u * (len(main.c) - 1))
        for sg in ((1,) if u < 0.62 else (1, -1)):
            w = float(np.interp(u, np.linspace(0, 1, 9), (2.0, 2.0, 2.2, 2.5, 2.7, 2.7, 2.5, 2.2, 1.5)))
            T, W = main.T[i], main.W[i] * sg
            a = main.c[i] + W * (w - 0.5)
            ln = 1.0 + 0.5 * (j % 2) + 0.4 * u
            f.apply_ops(tube_ops([a, a + W * ln + T * 0.4, a + W * ln * 1.15 + T * 1.3, a + W * ln * 0.7 + T * 1.8],
                                 0.72, rf(0.33), n=4, k=0.25))
    e, T, W = main.c[-1], main.T[-1], main.W[-1]
    for j, x in enumerate((-1.3, -0.45, 0.45, 1.3)):  # claws of the crest
        a = e + W * x - T * 0.6
        ln = 1.9 + 0.7 * (j % 2)
        f.apply_ops(tube_ops([a, a + T * ln + W * x * 0.3, a + T * (ln + 0.7) + W * x * 0.4 + np.array([0.3, 1.0, 0.1])],
                             0.62, rf(0.33), n=4, k=0.25))

    # ---- the spout under the right palm: three twisted strands
    hR, hL = J[("hand", -1)], J[("hand", 1)]
    foot = V(-4.4, -7.4, 0.0)
    for j in range(3):
        pts = []
        for u in np.linspace(0, 1, 9):
            a = 2 * math.pi * (j / 3 + 1.1 * u)
            r = 1.1 * (1 - u) ** 2 + 0.55 + 0.35 * u
            pts.append(foot + (hR + np.array([0, -0.3, -0.7]) - foot) * u + np.array([r * math.cos(a), r * math.sin(a), 0]))
        f.apply_ops(tube_ops(pts, 0.95, 0.62, n=9, k=0.2))

    # ---- hands: the right presses down on the spout, the left lifts the wave
    f.apply_ops(open_hand_ops(hR, _n([-0.25, -1.0, 0.15]), (0, 0, -1.0), s=1.0, spread=2.2))
    up = _n([0.15, -0.35, 1.0])
    f.apply_ops(open_hand_ops(hL, up, (-0.35, -1.0, 0.2), s=1.0, spread=2.4))
    for sx, h in ((-1, hR), (1, hL)):
        f.add(Cone(J[("wrist", sx)], h, 0.58, 0.55), 0.25)
    aim = main.at(0.83)
    f.apply_ops(tube_ops([hL + up * 0.6 + [-0.2, -0.35, 0], hL + up * 2.2 + [-0.7, -0.7, 0], hL * 0.4 + aim * 0.6 + [0.3, -0.3, 0.4], aim], 0.55, 0.8, n=10, k=0.3))

    # ---- forearm fins and bracelets
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        dv = _n(wr - el)
        o = np.array([sx * 0.6, 0.8, -0.35])
        o = _n(o - dv * (o @ dv))
        L = float(np.linalg.norm(wr - el))
        r0, r1 = el + o * 0.45 + dv * 0.2, el + dv * L * 0.72 + o * 0.4
        f.apply_ops(fin_ops(r0, r1, [r0 + _n(o - dv * 0.7) * 2.7, el + dv * L * 0.32 + _n(o - dv * 0.35) * 2.5, r1 + _n(o - dv * 0.4) * 1.3], ft))
        f.add(Torus(el + dv * L * 0.9, dv, 0.68 * s, rf(0.32)), 0.06)

    # ---- breastplate: two scallop shells, a strap round the back, pearls at the neck
    for sx in (-1, 1):
        c0 = Pc((sx * 1.4, 0, 0.35))
        out = Rc @ _n([sx * 0.28, -1.0, 0.0])
        q = f.surface_point(c0, out, t_max=6)
        ru = Rc @ np.array([-sx * 0.25, 0, 1.0])
        ru = _n(ru - out * (ru @ out))
        rs = np.cross(out, ru)
        f.add(Ellipsoid(q - out * 0.25, (1.42, 1.38, 0.75), np.stack([rs, ru, out], 1)), 0.08)
        hinge = q - ru * 1.2 + out * 0.05
        for j in range(7):  # ribs fan up from the hinge
            a = math.radians(-63 + 21 * j)
            pts = []
            for t in np.linspace(0.25, 2.55 * math.cos(a * 0.55), 6):
                p = hinge + (rs * math.sin(a) + ru * math.cos(a)) * t
                z = f.surface_point(p - out * 1.6, out, t_max=3.6)
                if z is not None:
                    pts.append(z)
            for p0, p1 in zip(pts[:-1], pts[1:]):
                f.add(Cone(p0, p1, config.fdm_pick(0.17, 0.24)), 0.05)
        f.add(Sphere(hinge + out * 0.35, 0.42), 0.12)
    for i in range(40):  # strap
        a = 2 * math.pi * i / 40
        dv = Rc @ np.array([math.cos(a), math.sin(a), 0])
        dn = Rc @ np.array([math.cos(a + 0.157), math.sin(a + 0.157), 0])
        if math.sin(a) < -0.55:
            continue
        p0, p1 = (f.surface_point(Pc((0, 0.1, -0.25)), q, t_max=3.4) for q in (dv, dn))
        if p0 is not None and p1 is not None and np.linalg.norm(p1 - p0) < 1.5:
            f.add(Cone(p0, p1, rf(0.3)), 0.06)
    for i in range(13):
        t = -1 + 2 * i / 12
        q = f.surface_point(Pc((t * 1.75, 0.0, 3.0 - 1.15 * (1 - t * t))), Rc @ np.array([0, -1.0, 0.1]), t_max=5)
        if q is not None:
            f.add(Sphere(q, 0.36 if i != 6 else 0.6), 0.05)

    # ---- head
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.86)
    f.apply_ops(hb)
    for op, p, k in hd:
        f.apply(p, op, k)
    for sx in (-1, 1):  # fin ears
        r0, r1 = P((sx * 1.7, 0.0, 0.35)), P((sx * 1.6, 0.0, -0.75))
        f.apply_ops(fin_ops(r0, r1, [P((sx * 3.3, 1.1, 1.9)), P((sx * 3.9, 1.3, 0.5)), P((sx * 3.0, 0.9, -1.0))], ft))
    # hair: a cap of locks from the parting, long ends drifting to the figure's right with the current
    f.add(Ellipsoid(P((0, 0.55, 0.6)), np.array([2.1, 2.1, 2.05]) * hs, Rh), 0.15)
    drift = np.array([-1.0, 0.45, 0.0])
    for i in range(13):
        a = math.radians(-100 + 200 * i / 12)  # round the back of the head
        dx, dy = math.sin(a), math.cos(a)
        back = 0.5 + 0.5 * dy
        ln = (3.2 + 4.2 * back) * rng.uniform(0.9, 1.1)
        p0 = P((dx * 0.35, -0.75 + 0.5 * back, 2.72))
        p1 = P((dx * 1.9, 0.5 + dy * 1.85, 1.6))
        p2 = P((dx * 2.2, 0.5 + dy * 2.15, -0.3))
        w = 0.35 + 0.65 * back
        p3 = p2 + Rh @ np.array([dx * 0.25, 0.5 * back, -0.42 * ln]) + drift * 0.9 * w
        p4 = p3 + np.array([0, 0.3 * back, -0.3 * ln]) + drift * (1.7 + 0.5 * (i % 3)) * w
        p5 = p4 + np.array([0, 0, 0.1 * ln]) + drift * 1.2 * w
        f.apply_ops(tube_ops([p0, p1, p2, p3, p4, p5], 0.5, rf(0.34), n=12, k=0.06, ease=0.6))
    # coral circlet
    cn = Rh @ _n([0, -0.3, 1.0])
    f.add(Torus(P((0, 0.25, 1.15)), cn, 2.12 * hs, rf(0.33)), 0.08)
    for x, y, ln in ((-1.5, -1.3, 1.5), (-0.75, -1.8, 2.1), (0.0, -1.95, 2.8), (0.75, -1.8, 2.1), (1.5, -1.3, 1.5)):
        b = P((x, y, 1.75 - 0.12 * abs(y)))
        m = b + Rh @ np.array([x * 0.25, -0.1, ln * 0.55])
        f.add(Cone(b, m, 0.42, rf(0.36)), 0.12)
        f.add(Cone(m, m + Rh @ np.array([x * 0.3 + 0.35, 0, ln * 0.45]), rf(0.36), rf(0.3)), 0.08)
        f.add(Cone(m, m + Rh @ np.array([x * 0.3 - 0.4, 0, ln * 0.35]), rf(0.36), rf(0.3)), 0.08)

    # ---- on the water: spray crown round the streams, a starfish, a scallop shell
    for cx, cy, r, n in ((-7.4, -4.8, 2.6, 7), (foot[0], foot[1], 2.2, 6)):
        for i in range(n):
            a = 2 * math.pi * i / n + 0.3
            b = V(cx + r * math.cos(a), cy + r * math.sin(a), 0.3)
            if math.hypot(b[0], b[1]) > R_top - 1.3:
                continue
            f.add(Cone(b, b + np.array([0.7 * math.cos(a), 0.7 * math.sin(a), rng.uniform(1.2, 1.9)]), 0.62, rf(0.32)), 0.3)
    c = V(5.2, -7.0, 0.85)
    f.add(Sphere(c, 0.75), 0.2)
    for j in range(5):
        a = 0.4 + 2 * math.pi * j / 5
        f.add(Cone(c, c + np.array([2.2 * math.cos(a), 2.2 * math.sin(a), -0.15]), 0.68, rf(0.35)), 0.3)
    hinge, n_ = V(8.6, -2.4, 0.5), _n([0.3, -0.4, 0.9])
    u_ = _n(np.array([0.2, 1.0, 0.4]) - n_ * (np.array([0.2, 1.0, 0.4]) @ n_))
    v_ = np.cross(n_, u_)
    f.add(Ellipsoid(hinge + u_ * 1.3, (1.55, 1.5, 0.75), np.stack([v_, u_, n_], 1)), 0.1)
    for j in range(7):
        a = math.radians(-60 + 20 * j)
        dv = u_ * math.cos(a) + v_ * math.sin(a)
        f.add(Cone(hinge + n_ * 0.35, hinge + dv * 1.3 + n_ * 0.68, 0.24), 0.08)
        f.add(Cone(hinge + dv * 1.3 + n_ * 0.68, hinge + dv * 2.7 * math.cos(a * 0.4) + n_ * 0.15, 0.24, 0.3), 0.08)

    if config.FDM:
        f.d = f.d - np.float32(0.1)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.45) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(np.broadcast_to(Zg, f.d.shape) < H + 1.0, rad - (R_top - 0.3), rad - (R_b - 0.1))).astype(np.float32)
    voids = f.fill_voids()
    if voids:
        print("filled voids:", voids)
    HEAD_TOP = float(P((0, 0, 2.65))[2] - H)
    m = bevel_base(D) + sea_field(H, ((-7.4, -4.8, 0.5, 2.6), (foot[0], foot[1], 0.4, 2.0), (-7.0, 2.5, 0.2, 3.0))) + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the hair, without the circlet or the wave, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender_crest.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender_crest", "name": "Merfolk Wavebender (Crest)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.6, "preview": "dnd-minis/previews/detail/merfolk_wavebender_crest.jpg", "hp": 97, "armor_class": 14, "challenge": 6.0, "stat_block": "Merfolk Wavebender (Monster Manual 2024)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["elemental"],
#     "damage": ["cold"],
#     "environment": ["coast", "plane-of-water", "water"],
#     "features": ["conjured wave", "fin ears", "fish tail", "forearm fins", "long hair", "scales"],
#     "gear": ["coral circlet", "pearl necklace"],
#     "pose": ["coiled on the sea, bending a wave overhead"],
#     "race": ["merfolk"],
#     "resistance": ["cold"],
#     "role": ["mage"],
#     "weapons": ["water magic"]}}
#  ]}
# ///
