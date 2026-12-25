"""Likho, Medium, 25 mm base: the one-eyed bringer of misfortune of Slavic folklore ("Likho Odnoglazoye",
One-eyed Likho), evil fate in the shape of a tall, gaunt old woman in black with a single great eye, who lives
in the depths of the forest. In the East Slavic tale a man who has never known sorrow goes looking for it and
finds her hut; he gets away by a trick, but on the forest path he sees an axe with a golden haft standing in a
tree. He grasps it, his hand sticks fast, and he has to cut it off to escape her. Here she comes stooping up
behind that lure, one long arm stretched out over it to seize the next traveller, the other crooked back with
its fingers spread.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details) with
lengthened arms, the back bowed and the head thrust forward.
- Face: one great staring eye in the middle, with a ringed iris, heavy lids and a furrowed brow; no trace of a
  second eye. A long drooping nose, hollow cheeks, a wide lipless mouth with a few crooked teeth, a bony chin.
- Hair: long, lank strands parted over the crown, hanging past the shoulders and down the bowed back.
- Dress: a heavy black gown falling in folds to the ground, its hem in rags; a torn shawl over the shoulders;
  wide sleeves slit into tatters, bare bony forearms and long clawed hands (`ghoul._hand`).

Base (earth): the tree stump with roots and growth rings, the axe sunk in it with the traveller's severed hand
still gripping the haft; a dead, thorny briar behind her; a snapped horseshoe, for the luck that ran out.

FDM: thicker fingers, hair, teeth, rags, thorns and horseshoe; growth rings and the horseshoe's nail holes left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Dress, Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Likho", "diam": 25.0, "size": "M", "height": 29.0, "color": (92, 88, 96)}
TAGS = {"category": "monster", "race": "likho", "creature_type": "fey", "role": "bringer of misfortune",
        "weapons": ["claws"], "gear": ["gown", "shawl"], "armor": "none",
        "features": ["one eye", "gaunt", "long arms", "lank hair", "crooked teeth", "tattered gown", "tree stump",
                     "axe", "severed hand", "briar", "broken horseshoe"],
        "pose": "stooping forward, one long arm reaching out over a baited axe, the other crooked back"}
HEAD_TOP = None

STUMP = np.array([-4.9, -5.6])      # the stump with the axe, under her reaching right arm
SHOE = np.array([5.6, -6.6])        # the snapped horseshoe
BRIAR = np.array([6.6, 5.6])


def build(seed=1313):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf, rh = config.fdm_pick, config.r_feature, config.r_haft
    h = config.vox(fp(0.1, 0.11))
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    pose = dict(scale=1.0, pelvis=(0.8, 1.9, Z(14.6)), pelvis_rot=(8, 0, -6), chest_rot=(26, 0, -4),
                head_rot=(-32, 0, 8), head_scale=1.2, span_mul=0.9, arm_mul=1.16,
                ankle={-1: (-0.6, 1.0, Z(1.3)), 1: (2.2, 2.4, Z(1.3))},
                hand={-1: (-3.9, -9.3, Z(17.6)), 1: (7.4, -3.4, Z(20.6))},
                elbow_pole={-1: (-1.0, 0.2, -0.5), 1: (0.7, 0.6, -1.0)})
    J = solve_pose(pose)
    s, Rc, Rp, Rh, hs = J["s"], J["Rc"], J["Rp"], J["Rh"], J["hs"]
    f = Field((-R - 1.5, -R - 2.5, H - 0.7), (R + 1.5, R, Z(31.5)), h)
    ops = torso_ops(J, belly=0.0, chest_mul=0.84)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.76, bare_forearm=True)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.76)  # her own face below
    ops += hb
    f.apply_ops(ops)
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    cloth = lambda X, Y, Z: 0.05 * nz(X * 1.6, Y * 1.6, Z * 1.6)  # noqa: E731

    # ---- face: the one great eye in the middle
    ez = 0.3
    f.add(E((0, -1.55, ez), (1.55, 0.8, 1.35)), k=0.35)  # the swelling round the socket
    f.sub(E((0, -2.45, ez), (1.24, 0.66, 0.98)), k=0.12)
    f.add(Sphere(P((0, -1.5, ez)), 1.02 * hs), k=0.02)  # the eyeball
    ic = P((0, -2.41, ez - 0.04))
    f.add(Torus(ic, fwd_h, 0.47 * hs, fp(0.1, 0.15) * hs), k=0.03)  # iris ring
    f.sub(Sphere(P((0, -2.56, ez - 0.04)), 0.27 * hs), k=0.03)  # pupil
    for sgn, drop in ((1, 0.8), (-1, 0.78)):  # heavy upper and lower lids
        for j, rr in ((0, 0.2), (1, 0.15)):
            Q = [P((x, -2.28 + 0.36 * x * x + 0.12 * j, ez + sgn * (drop + 0.26 * j) * (1 - 0.5 * x * x)))
                 for x in np.linspace(-1.2, 1.2, 9)]
            f.add(Tube(Q, [max(rr * hs, fp(0.14, 0.24))] * 9), k=0.07)
    for j in range(3):  # furrows over the eye
        zz = ez + 1.42 + 0.4 * j
        Q = [f.surface_point(P((0, 0, 0)), Rh @ np.array([x, -2.0, zz - 0.2 * x * x])) for x in np.linspace(-0.85, 0.85, 7)]
        f.add(Tube(Q, [fp(0.13, 0.2) * hs] * 7), k=0.05)
    nose = spline([P((0, -2.05, -0.6)), P((0, -2.7, -0.85)), P((0.03, -3.0, -1.12)), P((0.03, -2.9, -1.45))], 3)
    f.add(Tube(nose, np.linspace(0.36 * hs, rf(0.24), len(nose)).tolist()), k=0.12)  # long drooping nose
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.32, -2.38, -1.2)), 0.23 * hs), k=0.1)  # nostril wings
        f.add(E((sx * 1.12, -1.7, -0.62), (0.45, 0.42, 0.28)), k=0.12)  # cheekbones
        f.sub(Sphere(P((sx * 1.3, -1.62, -1.35)), 0.42 * hs), k=0.3)  # hollow cheeks
        f.sub(Tube([P((sx * 0.62, -2.1, -1.15)), P((sx * 0.95, -1.95, -1.55)), P((sx * 1.02, -1.7, -2.1))],
                   [0.13 * hs] * 3), k=0.1)  # creases from nose to mouth
    f.add(E((0, -1.75, -1.95), (0.95, 0.42, 0.55)), k=0.25)  # the muzzle round the mouth
    f.sub(E((0, -2.25, -2.0), (0.86, 0.5, 0.3)), k=0.07)  # wide lipless mouth
    for x, l, dn in ((-0.46, 0.3, 1), (-0.12, 0.36, 1), (0.34, 0.3, 1), (-0.28, 0.28, -1), (0.12, 0.3, -1), (0.5, 0.24, -1)):
        b = P((x, -2.0 + 0.25 * x * x, -2.0 + dn * 0.3))
        f.add(Cone(b, b - up_h * dn * l * hs, rf(0.15 * hs) * fp(1, 0.8), rf(0.1) * 0.8), k=0.03)  # crooked teeth
    f.add(Tube([P((0, -1.75, -2.5)), P((0, -2.25, -2.8))], [0.55 * hs, 0.34 * hs]), k=0.2)  # bony chin

    # ---- shawl and gown
    f.add(Displace(Ellipsoid(Pc((0, 0.75, 1.3)), np.array([3.75, 2.5, 2.3]) * s, Rc), cloth, 0.07), k=0.7)
    f.add(Ellipsoid(Pc((0, 0.7, -0.6)), np.array([3.1, 2.0, 3.4]) * s, Rc), k=0.7)
    pel = J["pelvis"]
    f.add(Dress((pel[0], pel[1] + 0.25, 0), 2.75, 2.3, pel[2] + 1.9, G + 0.3, flare=0.17, folds=(0.36, 13), hem_amp=0.25,
                bead=fp(0.32, 0.45), ragged=fp(0.45, 0.2), seed=seed, back_bulge=0.6), k=0.7)
    f.add(Cone((pel[0], pel[1] + 0.3, G - 0.4), (pel[0], pel[1] + 0.3, Z(4)), 3.6, 3.2), k=0.3)  # solid down to the ground
    zt, zb = pel[2] + 1.9, G + 0.3
    for j in range(15):  # rags of the hem trailing over the ground
        a = 2 * math.pi * j / 15 + rng.uniform(-0.1, 0.1)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        rr = (2.75 * abs(d[0]) + 2.3 * abs(d[1])) * 0.9 + 0.17 * (zt - zb)
        q = np.array([pel[0], pel[1] + 0.25, 0]) + d * rr
        ln = rng.uniform(1.1, 1.9)
        tilt = _n(d - np.array([0, 0, 0.45]))
        sd = np.array([-d[1], d[0], 0.0])
        Mr = np.stack([sd, tilt, np.cross(sd, tilt)], 1)
        f.add(Displace(Ellipsoid(q + np.array([0, 0, G + 0.45]), (rng.uniform(0.75, 1.15), ln, 0.42), Mr), cloth, 0.07), k=0.35)
    # shawl points: a deep one down the back, tatters round the sides
    for j in range(13):
        a = math.radians(-120 + 240 * j / 12)
        d = Rc @ np.array([math.sin(a), math.cos(a), 0.0])
        top = J["neck"] + d * 1.5 * s
        drop = 1.6 + 2.6 * max(0.0, math.cos(a)) ** 2 + rng.uniform(-0.3, 0.6)
        end = J["chest"] + np.array([d[0] * 3.35, d[1] * 2.75, d[2] * 2.7]) * s - Rc @ np.array([0, 0, drop])
        f.add(Displace(Cone(top, end, 0.75, fp(0.42, 0.55)), cloth, 0.07), k=0.4)
    # the shawl's front edges crossed on the breast
    for sx in (-1, 1):
        Q = spline([Pc((sx * 2.1, -0.9, 2.9)), Pc((sx * 1.3, -2.1, 1.2)), Pc((-sx * 0.5, -2.45, -0.6)), Pp((-sx * 1.6, -2.1, 2.2))], 4)
        f.add(Tube(Q, np.linspace(0.62, 0.5, len(Q)).tolist()), k=0.22)
    f.add(Torus(Pp((0, 0.15, 2.2)), Rp @ np.array([0, 0.1, 1.0]), 2.55, fp(0.34, 0.45)), k=0.2)  # cord at the waist

    # ---- sleeves slit into tatters, bony forearms, long clawed hands
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        mid = el + (wr - el) * 0.28
        f.add(Displace(Cone(sh, el, 1.25 * s, 1.15 * s), cloth, 0.07), k=0.4)
        f.add(Displace(Cone(el, mid, 1.12 * s, 1.35 * s), cloth, 0.07), k=0.3)
        ax = _n(wr - el)
        e1 = _n(np.cross(ax, (0, 0, 1.0)))
        e2 = np.cross(e1, ax)  # points up, so the longest tatters hang from the under side
        for j in range(8):
            a = 2 * math.pi * j / 8 + 0.3
            u = e1 * math.cos(a) + e2 * math.sin(a)
            under = max(0.0, -u[2])
            q = mid + u * 0.95 * s
            tip = q + ax * (0.9 - 0.4 * under) + np.array([0, 0, -0.5 - 3.2 * under - rng.uniform(0, 0.6) * under])
            f.add(Tube(spline([q - ax * 0.6, q + ax * 0.35, tip], 3), np.linspace(0.62, fp(0.32, 0.52), 7).tolist()), k=0.2)
        f.add(Cone(mid, wr, 0.62 * s, fp(0.46, 0.55) * s), k=0.15)
        f.add(Sphere(wr, fp(0.52, 0.6) * s), k=0.12)  # wrist bone
        for t in (-1, 1):  # tendons down the forearm
            f.add(Cone(mid + e1 * t * 0.35, wr + e1 * t * 0.2, fp(0.24, 0.32), fp(0.22, 0.3)), k=0.1)
    hops = OpList()
    fw = _n(J[("hand", -1)] - J[("elbow", -1)])
    _hand(hops, J[("wrist", -1)], _n(fw + np.array([0, 0, -0.1])), np.array([0.25, 0.0, -1.0]), s=1.25, spread=17.0,
          curl=20.0, talon=fp(0.7, 0.6), thumb_curl=12.0)
    _hand(hops, J[("wrist", 1)], _n(np.array([0.25, -0.35, 1.0])), np.array([-0.4, -1.0, 0.0]), s=1.25, spread=17.0,
          curl=20.0, talon=fp(0.7, 0.6), thumb_curl=12.0)
    for op, q, k in hops.ops:
        f.apply(q, op, k)

    # ---- hair: a parted cap over the crown, long lank strands past the shoulders and down the back
    strand = lambda X, Y, Z: 0.09 * nz(X * 2.6, Y * 2.6, Z * 0.5)  # noqa: E731
    f.add(Displace(E((0, 0.6, 0.55), (1.98, 2.06, 2.08)), strand, 0.12), k=0.15)
    n_h = 15
    for layer in range(2):
        for j in range(n_h):
            a = math.radians(-128 + 256 * (j + 0.5 * layer) / (n_h - 1))
            if abs(a) > math.radians(130):
                continue
            c, sn = math.cos(a), math.sin(a)
            r0 = P((0.35 * sn, 0.25 + 0.75 * c, 2.52))  # at the parting
            r1 = P((1.72 * sn, 0.4 + 1.85 * c, 1.55))
            r2 = P((2.12 * sn, 0.4 + 2.2 * c, 0.0))
            side = 1.0 - abs(c)
            out = _n(np.array([r2[0] - J["head"][0], r2[1] - J["head"][1], 0.0]))
            lift = 0.16 * ((j + layer) % 2) + rng.uniform(-0.05, 0.08)  # locks lie over and under each other
            r1, r2 = r1 + out * lift * 0.7, r2 + out * lift
            ln = 3.4 + 2.2 * max(0.0, c) + rng.uniform(-0.9, 1.6) + 0.7 * layer
            r3 = r2 + out * (0.25 + 0.2 * side) - np.array([0, 0, ln * 0.5])
            r4 = r2 + out * (0.55 + 0.6 * max(0.0, c)) - np.array([0, 0, ln]) + rng.uniform(-0.25, 0.25, 3) * [1, 1, 0]
            Q = spline([r0, r1, r2, r3, r4], 4)
            w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.45, 1], [fp(0.24, 0.34), fp(0.4, 0.5), fp(0.2, 0.48)])
            f.add(Displace(Tube(Q, w.tolist()), strand, 0.12), k=0.05)
    HEAD_TOP = float(P((0, 0.4, 2.75))[2] - H)

    # ---- the stump: flared roots, bark, a sloping cut with growth rings
    sc = np.array([STUMP[0], STUMP[1], 0.0])
    st = Z(5.0)
    bark = lambda X, Y, Z: 0.14 * nz(X * 1.8, Y * 1.8, Z * 0.35)  # noqa: E731
    f.add(Displace(Cone(sc + [0, 0, G - 0.5], sc + [0, 0, st - 0.6], 2.75, 2.2), bark, 0.2), k=0.15)
    for a in (20, 95, 165, 235, 300):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        lim = 3.9 if np.hypot(*(sc + d * 4.6)[:2]) < R_top - 0.8 else 2.6
        Q = spline([sc + d * 1.6 + [0, 0, Z(1.9)], sc + d * 2.7 + [0, 0, G + 0.6], sc + d * lim + [0, 0, G - 0.1]], 3)
        f.add(Displace(Tube(Q, np.linspace(0.85, 0.45, len(Q)).tolist()), bark, 0.2), k=0.4)
    cutn = _n(np.array([0.08, -0.16, 1.0]))
    ct = sc + [0, 0, st]
    M = np.stack([_n(np.cross((0, 1.0, 0), cutn)), _n(np.cross(cutn, np.cross((0, 1.0, 0), cutn))), cutn], 1)
    f.sub(Box(ct + cutn * 2.0, (4.0, 4.0, 2.0), 0.0, M), k=0.08)
    if not config.FDM:
        for r in (0.5, 1.0, 1.5):
            f.sub(Torus(ct, cutn, r, 0.09), k=0.03)
    f.sub(Cone(ct + M @ [0.2, 0, 0], ct + M @ [2.6, 0.5, -0.2], 0.08, 0.24), k=0.03)  # drying crack

    # ---- the axe, its bit sunk in the cut, the haft slanting up and out; the severed hand on it
    hx = _n(np.array([-0.62, -0.18, 0.62]))        # haft direction, from the head outward
    bit = _n(np.array([0.62, 0.1, -0.78]))
    bit = _n(bit - hx * (bit @ hx))                # edge direction, square to the haft
    fl = np.cross(hx, bit)
    head = ct - bit * 1.75 + np.array([0.1, 0.1, 0.0])
    Ma = np.stack([bit, hx, fl], 1)
    f.add(Box(head - bit * 0.35, (0.75, 0.75, 0.6), 0.2, Ma), k=0.06)  # eye and poll
    for t in np.linspace(-1, 1, 15):  # the bit: one wedge, fanning out to the edge
        f.add(Cone(head + bit * 0.2 + hx * 0.4 * t, head + bit * (2.3 - 0.35 * t * t) + hx * 1.35 * t, 0.5, fp(0.33, 0.5)), k=0.0)
    he = head + hx * 6.4
    f.add(Cone(head - hx * 1.0, he, rh(0.46), rh(0.46)), k=0.05)
    f.add(Sphere(he, rh(0.64)), k=0.12)  # swell at the end of the haft
    for t in (1.5, 5.6):  # gilded bands
        f.add(Torus(head + hx * t, hx, rh(0.48), fp(0.16, 0.2)), k=0.04)
    hc = head + hx * 3.7
    bk = _n(np.array([-0.2, -1.0, 0.35]))
    body, det = fist_ops(hc, hx, bk, s=0.98, rh=0.46)
    f.apply_ops(body + det)
    bk = _n(bk - hx * (bk @ hx))
    wd = _n(-np.cross(hx, bk) * 0.9 + bk * 0.5)     # the wrist, cut off short
    w0, w1 = hc + bk * 0.35, hc + bk * 0.35 + wd * 2.0
    f.add(Cone(w0, w1, 0.62, 0.66), k=0.2)
    f.sub(Box(w1 + wd * 0.9, (1.2, 1.2, 0.9), 0.0, np.stack([hx, _n(np.cross(wd, hx)), wd], 1)), k=0.04)
    if not config.FDM:
        f.sub(Torus(w1, wd, 0.42, 0.09), k=0.03)

    # ---- the dead briar behind her
    bc = np.array([BRIAR[0], BRIAR[1], G - 0.3])
    f.add(Displace(Ellipsoid(bc, (1.7, 1.5, 0.9)), bark, 0.2), k=0.3)
    for (dx, dy, hh, bx, by) in ((1.5, 0.9, 7.6, -0.6, 0.7), (-2.6, 2.2, 5.8, 0.4, 0.8), (0.9, -3.2, 4.6, 0.9, -0.3)):
        Q = spline([bc, bc + [bx, by, hh * 0.45], bc + [dx * 0.6, dy * 0.6, hh * 0.9], bc + [dx, dy, hh]], 5)
        w = np.linspace(fp(0.62, 0.74), fp(0.44, 0.64), len(Q))
        f.add(Tube(Q, w.tolist()), k=0.12)
        for i in range(2, len(Q) - 1, 2):  # thorns
            t = _n(Q[i + 1] - Q[i - 1])
            d = _n(np.cross(t, rng.normal(size=3)) + np.array([0, 0, 0.3]))
            f.add(Cone(Q[i], Q[i] + d * fp(1.15, 1.2), fp(0.44, 0.62), fp(0.27, 0.52)), k=0.06)

    # ---- the snapped horseshoe, half sunk, and a few stones
    hz = G + 0.1
    for a0, a1, off, yaw in ((-20, 95, (0.0, 0.0), 0), (105, 205, (-0.75, 0.35), 14)):
        o = np.array([SHOE[0] + off[0], SHOE[1] + off[1], hz])
        Q = [o + rot_matrix(0, 0, yaw) @ np.array([1.75 * math.cos(math.radians(a)), 2.0 * math.sin(math.radians(a)), 0.0])
             for a in np.linspace(a0, a1, 9)]
        f.add(Tube(Q, [0.52] * 9), k=0.05)
        if not config.FDM:
            for i in (2, 4, 6):
                f.sub(Sphere(Q[i] + [0, 0, 0.5], 0.17), k=0.03)
    crag = lambda X, Y, Z: 0.16 * nz(X * 1.4, Y * 1.4, Z * 1.4)  # noqa: E731
    for (x, y, r) in ((1.6, -9.4, 0.9), (-9.3, 1.6, 1.2), (-7.6, 5.6, 0.8), (-2.2, 9.6, 1.0), (9.8, -1.4, 0.8)):
        f.add(Displace(Ellipsoid((x, y, G), (r, r * 0.8, r * 0.7)), crag, 0.2), k=0.15)

    # ---- clip: nothing below the base top, nothing on the ground past the rim
    X, Y, Zg = f.grid()
    rr = np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep = [q for q in parts if q.volume() > 0.5 and q.bounding_box()[2] < H]  # stones and horseshoe stand on the base
        print("dropped", [(round(q.volume(), 2), [round(v, 1) for v in q.bounding_box()]) for q in parts if q not in keep])
        m = keep[0]
        for q in keep[1:]:
            m = m + q
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/likho.py",
#  "items": [
#   {"id": "detail:likho", "name": "Likho", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/likho.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "shadowfell"],
#     "features": ["axe", "briar", "broken horseshoe", "crooked teeth", "gaunt", "lank hair", "long arms", "one eye", "severed hand", "tattered gown", "tree stump"],
#     "gear": ["gown", "shawl"],
#     "origin": ["slavic"],
#     "pose": ["stooping forward, one long arm reaching out over a baited axe, the other crooked back"],
#     "race": ["likho"],
#     "role": ["bringer of misfortune"],
#     "weapons": ["claws"]}}
#  ]}
# ///
