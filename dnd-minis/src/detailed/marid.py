"""Marid, Large, 50 mm base: a proud genie of the elemental plane of water, standing in a twisting waterspout
in front of a great breaking wave, the right fist planting a trident and the left palm holding up a globe of water.

Body on the human kit (the Djinni's frame, scale 1.75), bare-chested. Below the waist: overlapping fish scales over
the hips, then a fluted waterspout (`elemental.Vortex`) flaring into the sea, with spray. Behind: a wave
(`elemental.CurlSheet`) that rises from the back of the base and curls toward the shoulders, with flow lines and foam
claws along its lip. Head: heavy brows, a spined fin crest from brow to nape, fin ears, a coral circlet with a pearl,
a beard of curling water locks and long barbels. Fins on the forearms, a necklace of pearls with a scallop shell.

Base: a ringed sea surface with a wrecked ship's wheel, two starfish and a half-drowned chest.

No SRD stat block, so the base is engraved with the name only.

Conventions: millimetres, Z up, the marid faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.elemental import CurlSheet, Vortex, catmull, tube_ops
from detailed.human import arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.imp import Panel
from detailed.membrane import polyline

META = {"name": "Marid", "diam": 50.0, "size": "L", "height": 46.0, "color": (78, 128, 150)}
TAGS = {"category": "monster", "race": "marid", "creature_type": "elemental", "role": "noble",
        "weapons": ["trident", "water globe"], "gear": ["trident", "circlet", "pearl necklace", "ship's wheel", "chest"],
        "armor": "none", "features": ["waterspout tail", "breaking wave", "head fin", "fin ears", "scales", "beard"],
        "pose": "trident planted, holding up a globe of water"}
HEAD_TOP = None


def build(seed=1142):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, Z(64.0)), config.vox(0.15))
    pose = {"scale": 1.75, "pelvis": (0.0, -1.0, Z(19.0)), "pelvis_rot": (0, 0, 6), "chest_rot": (-6, 0, 5),
            "head_rot": (0, 0, -12), "span_mul": 1.1, "head_scale": 1.08,
            "ankle": {-1: (-2.0, 0.0, Z(6.0)), 1: (2.0, 0.0, Z(6.0))},
            "hand": {-1: (-13.0, -6.0, Z(29.0)), 1: (13.5, -5.5, Z(34.0))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.6), 1: (0.8, 0.4, -1.0)}}
    J = solve_pose(pose)
    s, hs, Rh, Rc = J["s"], J["hs"], J["Rh"], J["Rc"]
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731

    # ---- the sea: a disc with ripple rings
    sea_r, sea_z = R_top - 0.3, Z(0.9)

    def sea(X, Y, Z_):
        r = np.sqrt(X * X + Y * Y)
        a = np.arctan2(Y, X)
        top = sea_z + 0.3 * np.sin(r * 1.3 + 1.2 * np.sin(3 * a)) * np.clip(1.2 - r / sea_r, 0, 1)
        return np.maximum(np.maximum(Z_ - top, r - sea_r), (H - 0.6) - Z_)
    f.add(Func(sea, (-sea_r, -sea_r, H - 0.6), (sea_r, sea_r, Z(1.5))), 0.0)

    # ---- waterspout from the sea up into the hips
    top = Pp((0, 0, -0.3))
    z0, z1 = Z(0.4), float(top[2])

    def radius(z):
        t = np.clip((z - z0) / (z1 - z0), 0, 1)
        return 2.6 * s * t ** 1.5 + 2.7 * (1 - t) + 4.8 * np.exp(-t * 9) 

    def axis(z):
        t = np.clip((z - z0) / (z1 - z0), 0, 1)
        return (float(top[0]) * t + 1.6 * np.sin(t * math.pi), float(top[1]) * t)
    f.add(Vortex(z0, z1 + 0.5, radius, axis, lobes=5, amp=0.17, twist=0.3, noise=Noise3(2.2, seed), namp=0.18, rmax=13.0), 1.0)
    for i in range(12):  # spray thrown up round the foot
        a = 2 * math.pi * i / 12 + rng.uniform(-0.15, 0.15)
        b = np.array([6.2 * math.cos(a), -1.0 + 6.2 * math.sin(a), Z(0.7)])
        d = _n([math.cos(a + 0.7), math.sin(a + 0.7), 0.9])
        m = b + d * rng.uniform(1.8, 3.2)
        t = m + _n(d + [math.cos(a) * 0.8, math.sin(a) * 0.8, -0.5]) * 1.3
        f.add(Cone(b, m, 1.0, 0.6), 0.6)
        f.add(Cone(m, t, 0.6, rf(0.45)), 0.2)

    # ---- the great wave behind: up the back of the base and curling forward
    prof = [(13.5, Z(0.0)), (16.5, Z(10.0)), (16.4, Z(23.0)), (14.4, Z(34.0)), (11.2, Z(40.0)), (7.8, Z(40.6)),
            (6.0, Z(37.6)), (7.2, Z(35.2))]
    th = [3.6, 2.4, 1.8, 1.5, 1.25, 1.0, 0.8, 0.7]
    sm = catmull([np.array(q) for q in prof], 6)
    th_s = np.interp(np.linspace(0, 1, len(sm)), np.linspace(0, 1, len(th)), th)
    halfw = lambda u: 12.6 - 3.6 * u - 2.0 * u ** 4 + 0.65 * np.sin(u * 24.0)  # noqa: E731  (ragged, surging edges)
    sag = 0.04
    f.add(CurlSheet([tuple(q) for q in sm], th_s, halfw, sag=sag, R=1.0), 1.2)
    P = catmull([np.array([0.0, y, z]) for y, z in prof[:7]], 7)
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(np.array(sm), axis=0), axis=1))]

    def on_wave(x, i, lift):
        """Point on the wave at sideways position x, sample i of its profile, lifted along its front/back normal."""
        tg = _n(P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)])
        nout = np.array([0.0, tg[2], -tg[1]])
        return P[i] + np.array([x, 0, -sag * x * x]) + nout * lift

    for xo, i0, drift in ((-8.0, 2, 1.2), (-5.0, 9, -0.8), (-2.0, 3, 1.0), (1.2, 8, -1.1), (4.4, 2, 0.9), (7.6, 7, -1.2)):
        for face in (-1, 1):  # flow lines, grooved into both faces
            gp = []
            for i in range(i0, len(P) - 3, 2):
                q = f.surface_point(on_wave(xo + drift * math.sin(5.0 * i / len(P)), i, 0.0), on_wave(0, i, face) - on_wave(0, i, 0), t_max=6.0)
                if q is not None:
                    gp.append(q)
            if len(gp) >= 3:
                for _op, p, k in tube_ops(gp, 0.55, 0.45, n=5, op="sub", k=0.25):
                    f.sub(p, k)
    for sx in (-1, 1):  # foam hooks curling off both edges
        for j, i in enumerate(range(9, len(P) - 8, 6)):
            u = float(np.interp(P[i][2], [q[1] for q in sm[:len(sm) * 2 // 3]], (L / L[-1])[:len(sm) * 2 // 3]))
            x = sx * (float(halfw(u)) - 0.9)
            a = on_wave(x, i, 0.0)
            b = a + np.array([sx * 2.0, -0.4, 1.1])
            c = b + np.array([sx * 0.8, -0.6, -1.1])
            d_ = c + np.array([-sx * 0.7, -0.3, -0.6])
            for r0, r1, q0, q1 in ((1.1, 0.75, a, b), (0.75, 0.6, b, c), (0.6, rf(0.45), c, d_)):
                f.add(Cone(q0, q1, r0, r1), 0.3)
    for j in range(26):  # flecks of foam riding the upper curl
        i = int(rng.integers(len(P) // 2, len(P) - 2))
        x = rng.uniform(-6.5, 6.5)
        q = f.surface_point(on_wave(x, i, 0.0), on_wave(0, i, 1.0) - on_wave(0, i, 0), t_max=6.0)
        if q is not None:
            f.add(Sphere(q, rng.uniform(0.5, 0.95)), 0.3)
    ly, lz = prof[-2]
    for i, x in enumerate(np.linspace(-7.0, 7.0, 9)):  # foam claws along the lip
        q = np.array([x, ly + 0.2, lz - sag * x * x])
        ln = 2.2 + 0.9 * (i % 2)
        m = q + _n([x * 0.05, -0.8, -0.35]) * ln
        f.add(Cone(q, m, 0.9, 0.65), 0.3)
        f.add(Cone(m, m + _n([x * 0.05, -0.1, -1.0]) * ln * 0.7, 0.65, rf(0.45)), 0.12)

    # ---- body
    ops = torso_ops(J, belly=-0.15, chest_mul=1.16)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.1)
        ops.append(("add", Ellipsoid(Pc((sx * 1.5, -1.5, 0.75)), np.array([1.45, 0.75, 1.0]) * s, Rc @ rot_matrix(0, sx * 8, 0)), 0.4))
        for r_ in range(2):
            ops.append(("add", Ellipsoid(Pc((sx * 0.62, -1.7, -1.2 - 0.9 * r_)), np.array([0.55, 0.35, 0.4]) * s, Rc), 0.25))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.08)
    ops += hb
    f.apply_ops(ops)
    for op, p, k in hd:
        f.apply(p, op, k)

    # ---- scales over the hips: four overlapping rows, each a scallop standing proud
    for row in range(4):
        z = 1.3 - 0.85 * row
        n = 17
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (row % 2)) / n
            d = J["Rp"] @ np.array([math.cos(a), math.sin(a), 0.0])
            q = f.surface_point(Pp((0, 0, z)), d, t_max=12.0)
            if q is not None:
                side = np.cross((0, 0, 1.0), d)
                f.add(Ellipsoid(q + d * 0.05, (1.05, 0.5, 1.1), np.stack([side, d, (0, 0, 1.0)], 1)), 0.05)
    f.add(Torus(Pp((0, 0, 1.75)), J["Rp"] @ np.array([0, 0, 1.0]), 2.75 * s, rf(0.6)), 0.15)

    # ---- trident in the right fist, butt planted in the sea
    hR = J[("hand", -1)]
    butt = np.array([-12.0, -8.5, Z(0.6)])
    ax = _n(hR - butt)
    neck = hR + ax * 19.0
    fb, fd = fist_ops(hR, ax, _n(hR - J[("elbow", -1)]), s=1.6, rh=config.r_haft(0.75))
    f.apply_ops(fb)
    for op, p, k in fd:
        f.apply(p, op, k)
    f.add(Cone(butt - ax * 0.5, neck, 0.75, 0.75), 0.1)
    for d_ in (6.0, 8.0, 17.0):
        f.add(Torus(butt + ax * d_ if d_ < 10 else hR + ax * d_, ax, 0.8, 0.32), 0.08)
    side = _n(np.array([1.0, 0, 0]) - ax * ax[0])
    f.add(Cone(neck - side * 2.9, neck + side * 2.9, 0.8, 0.8), 0.4)
    for g, ln in ((-1, 6.0), (0, 8.0), (1, 6.0)):
        b = neck + side * g * 2.9
        e = b + ax * ln
        f.add(Cone(b, e, 0.75, rf(0.4)), 0.2)
        for h_ in ((-1, 1) if g == 0 else (-g,)):  # barbs
            f.add(Cone(e - ax * 0.3, e - ax * 2.2 + side * h_ * 1.1, rf(0.45), rf(0.35)), 0.1)

    # ---- left palm holding up a globe of water with two bands of current
    hL = J[("hand", 1)]
    f.apply_ops(open_hand_ops(hL, _n(np.array([0.5, -0.8, 0.1])), np.array([0, 0, 1.0]), s=1.6, spread=1.5))
    f.add(Cone(J[("wrist", 1)], hL, 1.2, 1.0), 0.3)
    oc = hL + np.array([0.2, -0.2, 3.6])
    f.add(Sphere(oc, 2.7), 0.35)
    f.add(Cone(hL, oc, 0.9, 1.2), 0.5)
    for rot in (rot_matrix(28, 12, 0), rot_matrix(-35, -25, 0)):
        f.add(Torus(oc, rot @ np.array([0, 0, 1.0]), 2.85, rf(0.35)), 0.15)
    for a, z, r in ((0.3, 3.4, 0.6), (2.4, 2.2, 0.55), (4.3, 3.0, 0.5)):  # drops leaping off it, on stems
        e = oc + np.array([2.4 * math.cos(a), 2.4 * math.sin(a), z])
        f.add(Cone(oc + (e - oc) * 0.4, e, 0.55, rf(0.4)), 0.2)
        f.add(Sphere(e, r + 0.1), 0.1)

    # ---- fins on the forearms
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        d = _n(wr - el)
        o = np.array([sx * 0.5, 0.8, -0.3])
        o = _n(o - d * (o @ d))
        a0, a1 = el + d * 0.5 + o * 0.8, el + (wr - el) * 0.75 + o * 0.5
        rays = [a0 + _n(o - d * 0.9) * 4.2, el + (wr - el) * 0.45 + o * 3.3, a1 + o * 0.9]
        for i in range(2):
            pan = Panel(polyline([a0, rays[i]]), polyline([a0, rays[i + 1]]), config.fdm_pick(0.7, 1.0), 6, 4, 0.18, 0.0, np.cross(d, o))
            for _op, p, k in pan.ops():
                f.add(p, k)
        f.add(Cone(a0, a1, 0.6, 0.5), 0.3)
        for t in rays[:2]:
            f.add(Cone(a0, t, 0.55, rf(0.4)), 0.15)
        f.add(Torus(el + (wr - el) * 0.8, d, 1.45, rf(0.4)), 0.08)  # wrist cuff
        sh = J[("sh", sx)]
        f.add(Torus(sh + (el - sh) * 0.55, el - sh, 1.95, rf(0.4)), 0.08)  # arm band

    # ---- necklace of pearls with a scallop shell
    for i in range(19):
        t = -1 + 2 * i / 18
        o = Pc((t * 2.3, 0.0, 2.45 - 1.9 * (1 - t * t)))
        q = f.surface_point(o, Rc @ np.array([0, -1.0, 0]), t_max=10.0)
        if q is not None:
            f.add(Sphere(q + Rc @ np.array([0, -0.15, 0]), 0.52), 0.04)
    q = f.surface_point(Pc((0, 0, 0.0)), Rc @ np.array([0, -1.0, 0]), t_max=10.0)
    for j in range(7):
        a = math.radians(-66 + 22 * j)
        e = q + Rc @ np.array([2.1 * math.sin(a), -0.35, -2.1 * math.cos(a) + 0.6])
        f.add(Cone(q + Rc @ np.array([0, -0.1, 0.6]), e, 0.4, 0.55), 0.15)

    # ---- face: heavy brows, barbels, a beard of curling water locks
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.15, -2.15, 0.45)), P((sx * 1.45, -1.75, 0.95)), rf(0.3 * hs), rf(0.2 * hs)), 0.15)
        bl = [P((sx * 0.3, -2.4, -1.3)), P((sx * 1.3, -2.45, -1.6)), P((sx * 2.3, -2.1, -1.65)), P((sx * 2.9, -1.7, -1.1)), P((sx * 3.1, -1.6, -1.65))]
        f.apply_ops(tube_ops(bl, 0.55, rf(0.4), n=6, k=0.15))
    f.add(E((0, -1.25, -2.0), (1.4, 1.0, 1.0)), 0.5)
    for x, ln, curl in ((-1.1, 2.6, -1), (-0.55, 3.6, -1), (0.0, 4.3, 1), (0.55, 3.6, 1), (1.1, 2.6, 1)):
        pts = [P((x, -1.6, -2.1)), P((x * 1.15, -2.0, -2.1 - ln * 0.5)), P((x * 1.2, -1.8, -2.1 - ln * 0.85)),
               P((x * 1.2 + curl * 0.45, -1.9, -2.1 - ln)), P((x * 1.2 + curl * 0.75, -2.1, -1.6 - ln))]
        f.apply_ops(tube_ops(pts, 0.85, rf(0.42), n=5, k=0.12))
    f.sub(Cone(P((-0.65, -2.35, -1.55)), P((0.65, -2.35, -1.55)), 0.22), 0.08)  # mouth
    # fin ears
    for sx in (-1, 1):
        r0 = P((sx * 1.75, -0.1, -0.2))
        tips = [P((sx * 3.7, 0.5, 1.6)), P((sx * 3.8, 0.9, 0.1)), P((sx * 3.0, 0.8, -1.3))]
        for i in range(2):
            pan = Panel(polyline([r0, tips[i]]), polyline([r0, tips[i + 1]]), config.fdm_pick(0.7, 1.0), 6, 4, 0.2, 0.0, (0, -1, 0))
            for _op, p, k in pan.ops():
                f.add(p, k)
        for t in tips:
            f.add(Cone(r0, t, 0.55, rf(0.4)), 0.15)
    # spined fin crest from brow to nape
    root = [P((0, -1.55, 1.9)), P((0, -0.4, 2.3)), P((0, 0.9, 2.1)), P((0, 2.0, 1.1)), P((0, 2.3, -0.4))]
    tips = [P((0, -1.6, 3.8)), P((0, 0.1, 4.8)), P((0, 2.0, 4.3)), P((0, 3.6, 2.5)), P((0, 3.7, 0.3))]
    for i in range(4):
        pan = Panel(polyline([root[i], tips[i]]), polyline([root[i + 1], tips[i + 1]]), config.fdm_pick(0.75, 1.05), 5, 4, 0.0, 0.0, (1, 0, 0))
        for _op, p, k in pan.ops(hem=False):
            f.add(p, k)
    for a, b in zip(root, tips):
        f.add(Cone(a, b + _n(b - a) * 0.7, 0.62, rf(0.4)), 0.2)
    # coral circlet with a pearl over the brow
    cn = Rh @ _n(np.array([0, -0.22, 1.0]))
    f.add(Torus(P((0, 0.0, 1.15)), cn, 2.05 * hs, rf(0.45)), 0.1)
    for sx in (-1, 1):
        b = P((sx * 1.35, -1.55, 1.45))
        m = b + Rh @ np.array([sx * 0.9, -0.4, 1.7])
        f.add(Cone(b, m, 0.62, 0.55), 0.15)
        f.add(Cone(m, m + Rh @ np.array([sx * 1.4, 0, 1.0]), 0.55, rf(0.42)), 0.12)
        f.add(Cone(m, m + Rh @ np.array([-sx * 0.1, 0, 1.6]), 0.55, rf(0.42)), 0.12)
    f.add(Sphere(P((0, -2.2, 1.35)), 0.85), 0.05)

    # ---- wreckage in the sea: a ship's wheel, two starfish, a chest
    wc, wn = np.array([11.5, -10.0, Z(2.0)]), _n([0.25, -0.35, 1.0])
    u = _n(np.cross(wn, (0, 1.0, 0)))
    v = np.cross(wn, u)
    f.add(Torus(wc, wn, 4.2, 0.65), 0.1)
    f.add(Sphere(wc, 1.3), 0.1)
    for j in range(8):
        a = 2 * math.pi * j / 8 + 0.2
        d = u * math.cos(a) + v * math.sin(a)
        f.add(Cone(wc, wc + d * 5.8, 0.55, 0.5), 0.1)
        f.add(Sphere(wc + d * 5.8, 0.65), 0.05)
    for cx, cy, a0, ln in ((-3.5, -17.5, 0.3, 3.4), (-18.0, 4.0, 1.0, 2.8)):
        c = np.array([cx, cy, Z(1.25)])
        f.add(Sphere(c, 0.9), 0.2)
        for j in range(5):
            a = a0 + 2 * math.pi * j / 5
            e = c + np.array([ln * math.cos(a), ln * math.sin(a), -0.15])
            f.add(Cone(c, e, 0.95, rf(0.42)), 0.35)
    Rk = rot_matrix(14, -18, -35)
    kc = np.array([17.0, 4.5, Z(1.9)])
    f.add(Box(kc, (2.9, 2.0, 1.6), 0.3, Rk), 0.1)
    lid = kc + Rk @ np.array([0, 0, 1.6])
    def barrel(X, Y, Z_):  # the lid: a half drum with flat ends
        d = X - lid[0], Y - lid[1], Z_ - lid[2]
        x, y, z = (Rk[0, i] * d[0] + Rk[1, i] * d[1] + Rk[2, i] * d[2] for i in range(3))
        return np.maximum(np.sqrt(y * y + z * z) - 1.95, np.abs(x) - 2.85)
    f.add(Func(barrel, lid - 4.0, lid + 4.0), 0.1)
    for x in (-1.9, 1.9):
        f.add(Torus(lid + Rk @ np.array([x, 0, 0]), Rk @ np.array([1.0, 0, 0]), 1.95, 0.35), 0.05)
        f.add(Box(kc + Rk @ np.array([x, 0, 0]), (0.45, 2.25, 1.6), 0.15, Rk), 0.05)
    f.add(Box(kc + Rk @ np.array([0, -2.1, 0.9]), (0.7, 0.35, 0.8), 0.15, Rk), 0.05)

    # ---- trim to the base
    X, Y, Zg = f.grid()
    Zf = np.broadcast_to(Zg, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_top - 0.3)).astype(np.float32)
    HEAD_TOP = float(P((0, 0, 2.3))[2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the fin, circlet or trident, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/marid.py",
#  "items": [
#   {"id": "detail:marid", "name": "Marid", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/marid.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["coast", "plane-of-water", "water"],
#     "features": ["beard", "breaking wave", "fin ears", "head fin", "scales", "waterspout tail"],
#     "gear": ["chest", "circlet", "pearl necklace", "ship's wheel", "trident"],
#     "pose": ["trident planted, holding up a globe of water"],
#     "race": ["marid"],
#     "role": ["noble"],
#     "weapons": ["trident", "water globe"]}}
#  ]}
# ///
