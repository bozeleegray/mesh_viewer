"""Futakuchi-onna, Medium, 25 mm base: the two-mouthed woman of Japanese folklore, a wife who seems to eat
almost nothing but has a second, ravenous mouth hidden under the hair at the back of her skull; her hair
moves like serpents to feed it. She stands demurely in a kimono with her hands folded and her eyes lowered,
while behind her the hair has parted over a gaping, toothed mouth at the back of her head and three locks
reach back like tentacles to a low tray of rice balls, one lock lifting a rice ball up to the mouth.

Built directly as one signed-distance field in the 25 mm frame: a kimono (Dress) with a wide obi and a bow, a
white under-collar and a fuller hem band; long sleeves with draped folds and hands folded in front; a slight
S-curve through the chest and a larger head tilted chin-down to her left, with a demure half-smile, lowered lids,
a centre part, a bun with loops, a comb and two pins. Eight flowing locks part round the back mouth (thick lips,
two rows of fangs, a tongue, drool and rice grains) and fall to the obi; three sleek braided locks (a core with
three plaited strands) reach back like tentacles, two curling round rice balls on the tray and one lifting a
rice ball to the mouth. A low board-legged table with a tray of rice balls, a hooped rice tub (ohitsu) with a
paddle, and a dropped pair of chopsticks.

FDM: every surface grows by 0.2 mm.

Base (flagstone): the stone floor of a kitchen.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Futakuchi-onna", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 60, 70)}
TAGS = {"category": "monster", "race": "futakuchi-onna", "creature_type": "monstrosity", "role": "devourer",
        "weapons": [], "gear": ["kimono", "rice balls"], "armor": "none",
        "features": ["second mouth at the back of the head", "hair tentacles", "demure face"],
        "pose": "standing with hands folded while her hair feeds the mouth behind"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _frames(Q):
    """Parallel-transport frames (u, v) along the polyline Q."""
    T = [_n(Q[min(i + 1, len(Q) - 1)] - Q[max(i - 1, 0)]) for i in range(len(Q))]
    a = np.array([0.0, 0.0, 1.0]) if abs(T[0][2]) < 0.9 else np.array([1.0, 0.0, 0.0])
    u = _n(np.cross(T[0], a))
    U = []
    for t in T:
        u = _n(u - np.dot(u, t) * t)
        U.append(u)
    V = [np.cross(t, u) for t, u in zip(T, U)]
    return U, V


def _braid(f, Q, r0, r1, rf, twist=2.6, k=0.12):
    """A sleek lock of hair: a core with three strands plaited round it, tapering from r0 to r1."""
    n = len(Q)
    U, V = _frames(Q)
    rr = [r0 + (r1 - r0) * i / (n - 1) for i in range(n)]
    f.add(Tube(Q, [max(rf(0.0), 0.62 * r) for r in rr]), k=k)  # core
    L = np.concatenate([[0.0], np.cumsum([np.linalg.norm(Q[i + 1] - Q[i]) for i in range(n - 1)])])
    for j in range(3):
        P = [Q[i] + 0.5 * rr[i] * (math.cos(twist * L[i] + 2.094 * j) * U[i] + math.sin(twist * L[i] + 2.094 * j) * V[i])
             for i in range(n)]
        f.add(Tube(P, [0.5 * r for r in rr]), k=0.04)


def _curl(t0, d, up, r=0.7, turns=0.8, n=7):
    """Points of a tip curling from t0 (heading d) round toward `up`."""
    d, up = _n(d), _n(up)
    up = _n(up - np.dot(up, d) * d)
    pts = []
    for i in range(1, n + 1):
        a = turns * 2 * math.pi * i / n
        rad = r * (1 - 0.45 * i / n)
        pts.append(t0 + rad * (math.sin(a) * d + (1 - math.cos(a)) * up))
    return pts


def build(seed=8807):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.07))
    nz = Noise3(0.6, seed)
    G = H + 0.2
    cx, cy = 0.0, -1.6
    sx_chest = 0.28  # S-curve: hips at 0, chest to her left, head back over the hips and tilted
    # ---- kimono, obi and bow
    f.add(Dress((cx, cy), 2.0, 1.75, G + 9.0, G + 0.0, flare=0.13, folds=(0.16, 14), hem_amp=0.1, bead=0.3, seed=seed), k=0.2)
    # hem band: a slightly fuller copy of the skirt's lowest 1.3 mm (the contrasting lining at the hem)
    f.add(Dress((cx, cy), 2.0 + 0.13 * 7.7 + 0.09, 1.75 + 0.13 * 7.7 + 0.09, G + 1.3, G + 0.0, flare=0.13, folds=(0.16, 14),
                hem_amp=0.1, bead=0.3, seed=seed), k=0.03)
    f.add(Ellipsoid(np.array([cx + sx_chest, cy, G + 10.6]), (2.05, 1.6, 2.3)), k=0.6)  # chest
    f.add(Cone(np.array([cx + 0.1, cy, G + 8.6]), np.array([cx + 0.2, cy, G + 10.0]), 2.2, 2.1), k=0.2)  # wide obi
    f.add(Torus(np.array([cx + 0.2, cy, G + 10.05]), (0, 0, 1.0), 2.05, 0.18), k=0.05)  # obi cord
    f.add(Torus(np.array([cx + 0.1, cy, G + 8.75]), (0, 0, 1.0), 2.18, 0.16), k=0.05)  # lower obi edge
    bw = np.array([cx + 0.1, cy + 2.1, G + 9.4])
    for sx in (-1, 1):
        f.add(Ellipsoid(bw + np.array([sx * 1.1, 0.2, 0.25]), (1.15, 0.45, 0.7), rot_matrix(0, sx * 15, 0)), k=0.12)  # bow wings
        f.sub(Ellipsoid(bw + np.array([sx * 1.2, 0.62, 0.25]), (0.7, 0.1, 0.08), rot_matrix(0, sx * 15, 0)), k=0.03)  # bow pleat
    f.add(Box(bw + np.array([0, 0.25, -1.0]), np.array([0.7, 0.2, 1.0]), 0.15), k=0.1)  # bow tail
    f.add(Sphere(bw + np.array([0, 0.3, 0.2]), 0.5), k=0.08)
    nk = np.array([cx + 0.15, cy, G + 12.6])
    for sx in (-1, 1):  # crossed collar, left over right, with the white under-collar showing inside it
        f.add(Tube([nk + np.array([sx * 0.95, -0.6, 0.0]), np.array([cx + sx_chest - sx * 0.35, cy - 1.6, G + 10.2])], [0.26, 0.26]), k=0.1)
        f.add(Tube([nk + np.array([sx * 0.62, -0.75, 0.1]), np.array([cx + sx_chest - sx * 0.05, cy - 1.75, G + 10.9])], [0.2, 0.2]), k=0.06)
    f.add(Torus(nk + np.array([0, 0.35, 0.05]), (0, 0.35, 1.0), 0.95, 0.22), k=0.08)  # collar band round the nape
    # ---- long sleeves with hands folded in front, draped folds
    for sx in (-1, 1):
        sh = np.array([cx + sx_chest + sx * 1.9, cy + 0.1, G + 11.9])
        el = np.array([cx + sx_chest + sx * 2.3, cy - 0.4, G + 9.9])
        wr = np.array([cx + 0.15 + sx * 0.45, cy - 2.1, G + 9.6])
        f.add(Tube([sh, el, wr], [0.75, 0.72, 0.6]), k=0.35)
        sl = el + np.array([sx * 0.1, -0.6, -1.4])
        f.add(Displace(Ellipsoid(sl, (0.72, 1.35, 1.75), rot_matrix(10, 0, sx * 20)),
                       lambda X, Y, Z: 0.04 * nz(X, Y, Z), 0.05), k=0.3)  # hanging sleeve
        for j, dz in enumerate((0.55, -0.15, -0.85)):  # folds draping down the sleeve's outer face
            f.sub(Ellipsoid(sl + np.array([sx * 0.7, -0.1 + 0.25 * j, dz]), (0.1, 0.95, 0.13), rot_matrix(25 + 8 * j, 0, sx * 20)), k=0.05)
    f.add(Ellipsoid(np.array([cx + 0.15, cy - 2.35, G + 9.7]), (0.75, 0.4, 0.42)), k=0.15)  # folded hands
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([cx + 0.15 + sx * 0.32, cy - 2.7, G + 9.72]), (0.3, 0.15, 0.22)), k=0.05)  # fingers over the hand
    # ---- neck and head: larger, tilted, a demure face in front
    s_h = 1.15
    hc = np.array([cx + 0.05, cy - 0.1, G + 14.6])
    Rh = rot_matrix(-7, 9, 4)  # chin down, head tilted to her left
    P = lambda v: hc + Rh @ (np.asarray(v, float) * s_h)
    Rl = lambda rx=0, ry=0, rz=0: Rh @ rot_matrix(rx, ry, rz)
    f.add(Cone(nk + np.array([0, 0.1, -0.2]), P((0, 0.2, -1.2)), 0.6, 0.55), k=0.25)  # slim neck
    f.add(Ellipsoid(hc, np.array([1.45, 1.55, 1.8]) * s_h, Rh), k=0.2)
    f.add(Ellipsoid(P((0, -0.5, -0.9)), np.array([1.1, 1.05, 0.9]) * s_h, Rh), k=0.4)  # chin
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.6, -0.95, -0.45)), np.array([0.5, 0.3, 0.4]) * s_h, Rh), k=0.3)  # cheeks
    fy = -1.5
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.55, fy + 0.12, 0.12)), np.array([0.42, 0.14, 0.11]) * s_h, Rl(0, sx * -12, 0)), k=0.06)  # lowered lids
        f.sub(Ellipsoid(P((sx * 0.55, fy + 0.02, 0.02)), np.array([0.36, 0.06, 0.05]) * s_h, Rl(0, sx * -12, 0)), k=0.02)  # lash line
        f.add(Ellipsoid(P((sx * 0.5, fy + 0.25, 0.72)), np.array([0.3, 0.1, 0.09]) * s_h, Rl(0, sx * 6, 0)), k=0.06)  # high, soft brows
    f.add(Cone(P((0, fy + 0.1, 0.0)), P((0, fy - 0.15, -0.5)), 0.16 * s_h, 0.24 * s_h), k=0.1)  # small nose
    # a demure half-smile: thin lips, the corner on her left raised
    m0 = (0, fy + 0.27, -0.95)
    f.add(Ellipsoid(P(m0), np.array([0.34, 0.14, 0.1]) * s_h, Rl(0, -6, 0)), k=0.05)
    f.add(Ellipsoid(P((0.33, fy + 0.3, -0.86)), np.array([0.12, 0.08, 0.08]) * s_h, Rh), k=0.05)  # raised corner
    f.sub(Tube([P((-0.3, fy + 0.13, -0.97)), P((0.0, fy + 0.12, -0.96)), P((0.36, fy + 0.15, -0.84))], [0.05, 0.05, 0.05]), k=0.02)
    # hair: crown with a centre part, side wings, a bun with a comb and two pins
    hair = lambda X, Y, Z: 0.04 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Ellipsoid(P((0, 0.35, 0.45)), np.array([1.6, 1.55, 1.6]) * s_h, Rh), hair, 0.05), k=0.15)
    f.sub(Tube([P((0, -1.4, 1.2)), P((0, -0.6, 1.95)), P((0, 0.4, 2.0))], [0.08, 0.08, 0.08]), k=0.04)  # centre part
    for sx in (-1, 1):
        f.add(Displace(Ellipsoid(P((sx * 1.35, 0.1, 0.2)), np.array([0.55, 1.2, 1.2]) * s_h, Rh), hair, 0.05), k=0.3)
        for j in range(4):  # swept strands over the wings
            a = P((sx * 1.55, -0.9 + 0.35 * j, 0.95 - 0.1 * j))
            b = P((sx * 1.75, 0.2 + 0.35 * j, -0.2 - 0.1 * j))
            f.add(Tube([a, (a + b) / 2 + Rh @ np.array([sx * 0.18, 0, 0]), b], [0.14, 0.16, 0.12]), k=0.05)
    bun = P((0, 0.6, 2.0))
    f.add(Displace(Ellipsoid(bun, np.array([1.5, 1.0, 0.85]) * s_h, Rh), hair, 0.05), k=0.3)
    for sx in (-1, 1):
        f.sub(Torus(bun + Rh @ np.array([sx * 0.8, 0, 0]), Rh @ np.array([1.0, 0, 0]), 0.7, 0.06), k=0.03)  # bun loops
    f.add(Box(bun + Rh @ np.array([0, -0.95, 0.15]), np.array([1.05, 0.18, 0.42]), 0.12, Rl(-15, 0, 0)), k=0.05)  # comb
    for sx in (-1, 1):
        a = bun + Rh @ np.array([sx * 0.6, 0.2, 0.1])
        b = bun + Rh @ np.array([sx * 2.2, 0.6, 0.6])
        f.add(Cone(a, b, rf(0.22), rf(0.2)), k=0.04)  # pins
        f.add(Sphere(b, 0.32), k=0.03)
    HEAD_TOP = float(bun[2] + 0.95 - H)
    # ---- the mouth at the back of the skull: bigger, framed by the parted hair
    bm = P((0, 1.45, -0.35))
    bax = _n(Rh @ np.array([0, 1.0, 0.0]))
    f.sub(Ellipsoid(bm + bax * 0.25, np.array([1.55, 1.1, 1.15]), Rh), k=0.12)
    for row, dz in ((1, 0.62), (-1, -0.6)):
        for i, x in enumerate(np.linspace(-1.1, 1.1, 6)):
            h = 0.55 if i in (0, 5) else 0.42  # longer canine-like fangs at the ends
            base_ = bm + Rh @ np.array([x, 0.45 - 0.25 * abs(x), dz])
            f.add(Cone(base_, base_ + Rh @ np.array([0, 0.08, -row * h]), 0.28, rf(0.14)), k=0.03)  # fangs
    for sz in (-1, 1):  # thick lips: a ring round the opening
        f.add(Ellipsoid(bm + Rh @ np.array([0, 0.85, sz * 1.05]), (1.7, 0.42, 0.36), Rh), k=0.08)
    for sx in (-1, 1):
        f.add(Ellipsoid(bm + Rh @ np.array([sx * 1.55, 0.75, 0]), (0.35, 0.4, 1.0), Rh), k=0.1)  # lip corners
    f.add(Ellipsoid(bm + Rh @ np.array([0.1, 0.35, -0.45]), (0.65, 0.65, 0.24), Rl(-15, 0, 0)), k=0.06)  # tongue
    lowlip = bm + Rh @ np.array([0, 1.05, -1.2])
    Qd = spline([lowlip + Rh @ np.array([0.3, 0, 0]), lowlip + Rh @ np.array([0.38, 0.15, -0.7]),
                 lowlip + Rh @ np.array([0.33, 0.1, -1.5])], 4)
    f.add(Tube(Qd, list(np.linspace(0.3, rf(0.24), len(Qd)))), k=0.12)  # drool strand
    f.add(Sphere(lowlip + Rh @ np.array([0.33, 0.1, -1.65]), rf(0.32)), k=0.06)  # drool drop
    for (x, y, z, a) in ((-0.6, 0.15, 0.1, 30), (0.2, 0.2, 0.05, -20), (-0.9, 1.2, 1.95, 70)):  # rice grains on the lips
        f.add(Ellipsoid(lowlip + Rh @ np.array([x, y, z]) if z < 1 else bm + Rh @ np.array([x, y, 1.35]),
                        (0.32, 0.17, 0.17), Rl(0, 0, a)), k=0.03)
    # ---- long hair: flowing locks from the crown, parting round the mouth and falling down the back
    rng = np.random.default_rng(seed)
    for side in (-1, 1):
        for j in range(4):
            spread = 0.55 + 0.38 * j
            top = P((side * (0.25 + 0.3 * j), 0.6 - 0.05 * j, 1.55 - 0.15 * j))
            ear = bm + Rh @ np.array([side * (1.85 + 0.15 * j), 0.45 - 0.12 * j, 0.6 - 0.4 * j])
            under = bm + Rh @ np.array([side * (1.5 + 0.1 * j), 0.6, -1.6 - 0.25 * j])
            end = np.array([cx + 0.1 + side * spread * 0.95, cy + 1.95 + 0.1 * rng.random(), G + 9.7 - 0.5 * j])
            mid = (under + end) / 2 + np.array([side * 0.15 * rng.random(), 0.45, 0.0])
            Q = spline([top, ear, under, mid, end], 4)
            n = len(Q)
            rr = [0.42 - 0.12 * i / (n - 1) for i in range(n)]
            f.add(Tube(Q, rr), k=0.14)
            U, V = _frames(Q)
            for q in (-1, 1):  # two finer strands riding on each lock
                Pq = [Q[i] + 0.32 * rr[i] * (q * U[i] + 0.6 * V[i] * math.sin(1.7 * i)) for i in range(n)]
                f.add(Tube(Pq, [0.55 * r for r in rr]), k=0.03)
    # ---- three sleek braided tentacles of hair: two reach to the tray, one lifts a rice ball to the mouth
    tray = np.array([0.4, 6.0, G + 2.5])
    rbt = [tray + np.array([-0.9, -0.4, 0.62]), tray + np.array([1.0, -0.5, 0.62])]  # rice balls being grasped
    feed = bm + Rh @ np.array([0.15, 1.75, -0.15])  # rice ball at the lips
    roots = [P((-1.15, 0.95, 0.75)), P((1.2, 0.95, 0.65)), P((1.35, 0.6, -0.35))]
    tips = [rbt[0] + np.array([-0.95, 0.1, 0.25]), rbt[1] + np.array([0.95, 0.1, 0.25]), feed + np.array([0.95, 0.35, -0.2])]
    for j, (r0, t0) in enumerate(zip(roots, tips)):
        if j < 2:
            mid = (r0 + t0) / 2 + np.array([(j - 0.5) * 3.2, 1.2, 2.6])
            Q = spline([r0, mid, t0 + np.array([0, -0.1, 1.2]), t0], 4)
            curl = _curl(t0, t0 - (t0 + np.array([0, -0.1, 1.2])), rbt[j] - t0, r=0.85, turns=0.6, n=6)
        else:
            mid = (r0 + t0) / 2 + np.array([1.4, 1.0, -0.8])
            Q = spline([r0, mid, t0 + np.array([0.3, 0.7, -0.6]), t0], 4)
            curl = _curl(t0, t0 - (t0 + np.array([0.3, 0.7, -0.6])), feed - t0, r=0.6, turns=0.55, n=5)
        Q = list(Q) + curl
        _braid(f, Q, 0.62, 0.36, rf, k=0.2)
    # the rice ball being fed into the back mouth
    f.add(Ellipsoid(feed, (0.72, 0.6, 0.66), Rh), k=0.08)
    f.add(Box(feed + Rh @ np.array([0, 0.05, -0.38]), np.array([0.62, 0.62, 0.24]), 0.08, Rh), k=0.05)  # nori wrap
    # ---- low table with a tray of rice balls; a rice tub (ohitsu) with its paddle on the floor
    f.add(Box(tray + np.array([0, 0, -0.4]), np.array([3.4, 2.0, 0.3]), 0.12), k=0.1)  # table top
    for sx in (-1, 1):
        f.add(Box(tray + np.array([sx * 2.8, 0, -1.55]), np.array([0.5, 1.75, 0.95]), 0.12), k=0.05)  # board legs
        f.sub(Box(tray + np.array([sx * 2.8, 0, -1.95]), np.array([0.7, 1.15, 0.6]), 0.35), k=0.05)  # cut-out arch
    f.add(Box(tray + np.array([0, 0, -0.02]), np.array([2.6, 1.5, 0.14]), 0.08), k=0.05)  # tray
    f.add(Box(tray + np.array([0, 0, 0.2]), np.array([2.6, 1.5, 0.12]), 0.06), k=0.0)
    f.sub(Box(tray + np.array([0, 0, 0.32]), np.array([2.3, 1.2, 0.2]), 0.05), k=0.02)  # tray rim
    for c in rbt + [tray + np.array([-0.1, 0.6, 0.62]), tray + np.array([1.5, 0.55, 0.62])]:
        f.add(Cone(c + np.array([0, 0, -0.35]), c + np.array([0, 0, 0.4]), 0.62, 0.32), k=0.15)  # rice balls
    oc = np.array([-4.8, 3.4, G])
    f.add(Cone(oc + np.array([0, 0, -0.2]), oc + np.array([0, 0, 1.9]), 1.55, 1.45), k=0.1)  # ohitsu tub
    for z in (0.45, 1.5):
        f.add(Torus(oc + np.array([0, 0, z]), (0, 0, 1.0), 1.52 - 0.05 * z, 0.13), k=0.03)  # hoops
    for i in range(12):  # stave joints
        a = 2 * math.pi * i / 12
        f.sub(Box(oc + np.array([1.55 * math.cos(a), 1.55 * math.sin(a), 0.95]), np.array([0.09, 0.09, 0.4]), 0.03, rot_matrix(0, 0, math.degrees(a) + 45)), k=0.02)
    f.add(Torus(oc + np.array([0, 0, 1.9]), (0, 0, 1.0), 1.2, 0.32), k=0.08)  # rounded rim
    f.add(Displace(Ellipsoid(oc + np.array([0, 0, 1.95]), (1.0, 1.0, 0.5)), lambda X, Y, Z: 0.05 * nz(X * 6, Y * 6, Z * 6), 0.06), k=0.05)  # heaped rice
    pa = oc + np.array([0.2, -0.3, 1.75])
    f.add(Box(pa + np.array([-0.9, 0.25, 0.25]), np.array([0.95, 0.32, 0.32]), 0.12, rot_matrix(0, -14, -20)), k=0.04)  # paddle handle
    f.add(Ellipsoid(pa + np.array([0.6, -0.3, -0.05]), (0.75, 0.55, 0.34), rot_matrix(0, -10, -20)), k=0.05)  # paddle blade
    for j, (x, y, a) in enumerate(((4.4, -2.6, 20), (4.2, -3.0, 32))):
        f.add(Box(np.array([x, y, G + 0.3]), np.array([1.9, 0.2, 0.2]), 0.08, rot_matrix(0, 0, a)), k=0.05)  # chopsticks
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the hair bun above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/futakuchi_onna.py",
#  "items": [
#   {"id": "detail:futakuchi_onna", "name": "Futakuchi-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/futakuchi_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["demure face", "hair tentacles", "second mouth at the back of the head"],
#     "gear": ["kimono", "rice balls"],
#     "origin": ["japanese"],
#     "pose": ["standing with hands folded while her hair feeds the mouth behind"],
#     "race": ["futakuchi-onna"],
#     "role": ["devourer"]}}
#  ]}
# ///
