"""Dao, Large, 50 mm base: a greedy genie of the elemental plane of earth, bursting out of the floor of a mine and
winding up a stone maul in both fists.

Body: a heavy, big-bellied torso with fissured stone skin, broad shoulders set with crystals. Below the belt there are
no legs but a leaning column of tumbling, faceted boulders that widens into the hole it broke.
Head: a scowling, heavy-browed face with tusks, a crest of crystals growing from the bald scalp, hoop earrings, a gem
in the forehead and a square beard in three braids held by metal rings.
Jewelry: a jeweled collar, arm rings and bracers, and a plated belt with a great cut gem.
Maul: a squared block of dressed stone, banded with iron, a gem set in each striking face.

Base (earth): heaved-up slabs round the hole, crystals bursting up behind, and what the miners left: a tipped ore cart
spilling cut gems, and a pickaxe.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the dao faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.elemental import HexCrystal, Octa
from detailed.folk import Torus
from detailed.galeb_duhr import _crack
from detailed.human import arm_ops, fist_ops, solve_pose, torso_ops
from detailed.imp import _Cyl
from detailed.stone_giant import _rock
from detailed.undead import Tube, spline

META = {"name": "Dao", "diam": 50.0, "size": "L", "height": 45.0, "color": (168, 128, 84)}
TAGS = {"category": "monster", "race": "dao", "creature_type": "elemental", "role": "slaver noble",
        "weapons": ["maul"], "gear": ["maul", "jeweled collar", "gem belt", "earrings", "ore cart", "pickaxe"],
        "armor": "none", "features": ["boulder column body", "crystal crest", "fissured skin", "tusks", "braided beard", "crystals"],
        "pose": "bursting from the ground, maul drawn back in both fists"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _basis(ax, hint):
    """Right-handed frame whose third column is ax and whose second leans toward hint."""
    w = _n(ax)
    v = _n(np.asarray(hint, float) - w * (np.asarray(hint, float) @ w))
    return np.stack([np.cross(v, w), v, w], 1)


def _gem(f, c, r, seed, k=0.03):
    """A cut gem lying at c, randomly turned."""
    g = np.random.default_rng(seed)
    f.add(Octa(c, r, rot_matrix(*g.uniform(-40, 40, 3))), k)


def build(seed=1117):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, Z(60.0)), config.vox(0.158))
    nz = Noise3(1.0, seed)
    crag = lambda X, Y, Q: 0.17 * nz(X * 0.7, Y * 0.7, Q * 0.7) + 0.06 * nz(X * 2.2, Y * 2.2, Q * 2.2)  # noqa: E731

    pose = {"scale": 1.75, "pelvis": (0.8, 0.6, Z(18.5)), "pelvis_rot": (0, 3, 4), "chest_rot": (4, -3, -14),
            "head_rot": (6, 0, 16), "span_mul": 1.24, "arm_mul": 1.1, "head_scale": 1.12,
            "ankle": {-1: (-2.0, 0.0, Z(6.0)), 1: (2.0, 0.0, Z(6.0))},
            "hand": {-1: (-10.2, -9.4, Z(36.0)), 1: (4.2, -12.4, Z(22.5))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.5), 1: (1.0, 0.1, -0.5)}}
    J = solve_pose(pose)
    s, hs, Rh, Rc, Rp = J["s"], J["hs"], J["Rh"], J["Rc"], J["Rp"]
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    Ec = lambda q, r, M=None: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc if M is None else Rc @ M)  # noqa: E731

    # ---- body
    o = OpList()
    o.ops += torso_ops(J, belly=0.75, chest_mul=1.2)
    o.add(Ellipsoid(Pp((0, -0.9, 2.5)), np.array([2.7, 2.2, 2.0]) * s, Rp), 0.8)  # paunch
    for sx in (-1, 1):
        o.add(Ec((sx * 1.7, -1.75, 1.0), (1.75, 0.95, 1.2), rot_matrix(0, sx * 12, 0)), 0.35)  # pectorals
        o.add(Ec((sx * 2.0, 1.7, 1.2), (1.5, 0.8, 1.5), rot_matrix(0, -sx * 18, 0)), 0.4)  # shoulder blades
        o.add(Tube([Pc((sx * 0.6, 2.0, 1.6)), Pp((sx * 0.7, 2.0, 2.8)), Pp((sx * 0.8, 1.9, 0.8))], [0.9, 1.0, 0.8]), 0.4)
        o.add(Cone(P((sx * 1.1, 0.5, -1.6)), J[("sh", sx)] + UP * 0.8, 1.5, 1.7), 1.2)  # bull neck
        o.ops += arm_ops(J, sx, sleeve=1.24, bare_forearm=False)
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        bend = _n((sh + wr) / 2 - el)
        M = _basis(el - sh, bend)
        ln = float(np.linalg.norm(el - sh))
        o.add(Ellipsoid(sh + (el - sh) * 0.55 + M[:, 1] * 0.9, (1.8, 1.6, 0.33 * ln), M), 0.2)  # biceps
        for w in (-0.7, 0.7):
            o.add(Ellipsoid(sh + (el - sh) * 0.5 - M[:, 1] * 0.95 + M[:, 0] * w, (1.4, 1.4, 0.34 * ln), M), 0.2)
        for w in (-1.2, 0.0, 1.2):  # deltoid
            o.add(Ellipsoid(sh + M[:, 2] * 0.9 + M[:, 0] * w - M[:, 1] * 0.2, (1.45, 2.3, 3.1), M), 0.2)
        Mf = _basis(wr - el, bend)
        for w in (-0.8, 0.8):
            o.add(Ellipsoid(el + (wr - el) * 0.36 + Mf[:, 0] * w, (1.4, 1.75, 3.0), Mf), 0.25)
    # head masses
    o.add(E((0, 0.2, 0.1), (2.0, 2.2, 2.15)), 0.3)
    o.add(E((0, -0.75, -1.15), (1.85, 1.6, 1.5)), 0.6)
    o.add(E((0, -1.5, -2.0), (1.3, 0.9, 0.75)), 0.4)
    f.apply_ops(o.ops)

    # ---- fissured skin
    cc = Pc((0, 0, 0.2))
    for dirs in (((-0.9, -1, 0.75), (-0.55, -1, 0.35), (-0.75, -1, -0.1), (-0.4, -1, -0.45)),
                 ((0.95, -0.9, 0.6), (0.6, -1, 0.15), (0.75, -1, -0.35)),
                 ((-0.8, 1, 0.6), (-0.3, 1, 0.3), (-0.5, 1, -0.2), (0.1, 1, -0.6)),
                 ((0.9, 1, 0.5), (0.45, 1, 0.1), (0.7, 1, -0.4)), ((-1, 0.2, -0.1), (-1, -0.15, -0.6)), ((1, 0.2, -0.1), (1, -0.1, -0.7))):
        _crack(f, cc, [Rc @ np.array(d, float) for d in dirs], 0.34)
    pc = Pp((0, 0, 2.6))
    for dirs in (((-0.8, -1, 0.3), (-0.4, -1, 0.05), (-0.5, -1, -0.25)), ((0.7, -1, 0.35), (0.35, -1, 0.1), (0.5, -1, -0.2))):
        _crack(f, pc, [Rp @ np.array(d, float) for d in dirs], 0.32)

    # ---- the maul: haft through both fists, block behind the right shoulder
    hR, hL = J[("hand", -1)], J[("hand", 1)]
    ax = _n(hR - hL)
    f.add(Cone(hL - ax * 4.6, hR + ax * 9.0, 0.95, 0.95), 0.05)
    f.add(Octa(hL - ax * 5.2, 2.0, _basis(ax, UP)), 0.1)  # gem pommel
    f.add(Torus(hL - ax * 3.6, ax, 0.95, 0.4), 0.08)
    for i in range(9):  # leather wrap between the fists
        f.add(Torus(hL + (hR - hL) * (0.2 + 0.075 * i), _n(ax + 0.25 * np.cross(ax, UP)), 0.92, 0.34), 0.1)
    for c, sx in ((hR, -1), (hL, 1)):
        fb, fd = fist_ops(c, ax, _n(c - J[("elbow", sx)]), s=1.95, rh=0.95)
        f.apply_ops(fb)
        for op, p, k in fd:
            f.apply(p, op, k)
        f.add(Cone(J[("wrist", sx)], c, 1.45, 1.35), 0.4)
    mc = hR + ax * 9.4
    Mm = _basis(ax, (0.35, -1.0, 0.3))  # columns: side, striking axis, haft
    f.add(Displace(Box(mc, (3.5, 5.7, 3.5), 0.45, Mm), crag, 0.25), 0.05)
    for y in (-3.4, 3.4):  # iron bands with rivets
        f.add(Box(mc + Mm[:, 1] * y, (3.85, 0.7, 3.85), 0.3, Mm), 0.05)
        for u, v in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            for w in (-1.7, 1.7):
                f.add(Sphere(mc + Mm @ np.array([u * 3.9 + (0 if u else w), y, v * 3.9 + (0 if v else w)]), 0.45), 0.04)
    for g in (-1, 1):
        f.add(Octa(mc + Mm[:, 1] * g * 5.4, 2.5, Mm), 0.05)
        q = mc + Mm[:, 0] * g * 3.55
        f.sub(Torus(q, Mm[:, 0], 1.25, 0.26), 0.05)  # carved ring
        f.sub(Sphere(q, 0.5), 0.05)
    f.add(_Cyl(mc + ax * 4.0, ax, 1.5, 0.7, 0.2), 0.08)  # cap over the haft end

    # ---- column of boulders below the belt
    top = Pp((0, 0, -0.5))
    foot = np.array([-1.0, 2.6, Z(0.4)])
    core = spline([foot, (foot + top) / 2 + np.array([-1.6, 1.0, 0]), top], 8)
    f.add(Tube(core, np.interp(np.linspace(0, 1, len(core)), [0, 0.35, 0.7, 1], [6.6, 3.7, 3.4, 4.6])), 0.6)
    for lev, (t, rr, n, r0) in enumerate(((0.05, 7.6, 9, 3.2), (0.24, 5.2, 7, 3.0), (0.44, 3.7, 6, 2.7), (0.64, 3.4, 6, 2.5), (0.8, 3.7, 7, 2.3), (0.97, 4.3, 9, 2.1))):
        c = core[int(round(t * (len(core) - 1)))]
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (lev % 2)) / n + rng.uniform(-0.12, 0.12)
            r = r0 * rng.uniform(0.85, 1.15)
            q = c + np.array([rr * math.cos(a), rr * math.sin(a), rng.uniform(-0.7, 0.7)])
            f.add(Displace(_rock(q, (r, r, r * rng.uniform(0.85, 1.05)), rng, 13), crag, 0.25), 0.1)
    for j, (a, t, L, r) in enumerate(((-1.9, 0.33, 4.6, 0.95), (-0.5, 0.52, 4.0, 0.85), (2.6, 0.5, 4.4, 0.9), (1.2, 0.35, 5.0, 1.0), (-2.5, 0.72, 3.2, 0.8))):
        c = core[int(round(t * (len(core) - 1)))]  # crystals in the joints of the column
        d = _n([math.cos(a), math.sin(a), 0.75])
        for g in (-1, 0, 1):
            e = _n(d + 0.35 * g * np.array([-math.sin(a), math.cos(a), 0.3]))
            f.add(HexCrystal(c + d * 3.4, e, L + (1.6 if g == 0 else 0), r, 0.35, 20 * j), 0.08)

    # ---- belt: linked plates round the hips and a great gem
    bc = Pp((0, 0, 1.0))
    for j in range(16):
        a = 2 * math.pi * j / 16
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(bc, d, t_max=8.2)
        if q is None:
            continue
        M = np.stack([_n(np.cross(d, UP)), d, UP], 1)
        big = j == 0
        f.add(Box(q + d * 0.1, (1.5, 0.75, 2.1 if big else 1.25), 0.25, M), 0.08)
        if big:
            f.add(Torus(q + d * 0.8, d, 1.75, 0.45), 0.08)
            f.add(Octa(q + d * 1.0, 2.5, M), 0.03)
        elif j % 2:
            f.add(Sphere(q + d * 0.85, 0.62), 0.04)
        else:
            f.add(Octa(q + d * 0.75, 1.0, M), 0.03)

    # ---- arm rings and bracers
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        d = _n(el - sh)
        for t in (0.62, 0.74):
            f.add(Torus(sh + (el - sh) * t, d, 2.35, 0.55), 0.08)
        d = _n(wr - el)
        a, b = el + (wr - el) * 0.62, el + (wr - el) * 1.0
        f.add(_Cyl((a + b) / 2, d, 1.95, float(np.linalg.norm(b - a)) / 2, 0.25), 0.05)
        for q in (a, b):
            f.add(Torus(q, d, 1.95, 0.48), 0.05)
        out = _n((a + b) / 2 - (sh + wr) / 2)
        out = _n(out - d * (out @ d))
        f.add(Octa((a + b) / 2 + out * 1.9, 1.15, _basis(d, out)), 0.03)

    # ---- jeweled collar on the chest: two rows, parted by the beard
    for row, (n, drop, r) in enumerate(((15, 0.0, 0.72), (13, 0.62, 0.85))):
        for j in range(n):
            u = -1 + 2 * j / (n - 1)
            if abs(u) < 0.42:  # under the beard
                continue
            q0 = Pc((u * (2.1 + 0.5 * row), 0.0, 2.35 - (1.0 + drop) * (1 - u * u)))
            d = Rc @ np.array([0.25 * u, -1.0, 0.15])
            q = f.surface_point(q0, d, t_max=6.5)
            if q is None or np.linalg.norm(q - q0) > 6.0:
                continue
            f.add(Sphere(q, r), 0.05) if (j + row) % 2 else f.add(Octa(q + _n(d) * 0.2, r * 1.5, Rc), 0.05)

    # ---- crystals growing from the shoulders
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for dx, dy, L, r in ((0.15, 0.25, 6.6, 1.2), (0.75, -0.15, 4.8, 0.95), (0.6, 0.85, 5.0, 1.0), (-0.35, 0.8, 4.4, 0.9)):
            d = _n([sx * dx, dy, 1.0])
            f.add(HexCrystal(sh + d * 1.1, d, L, r, 0.35, 30 * dx * 3), 0.12)

    # ---- face
    for sx in (-1, 1):
        f.add(E((sx * 1.12, -1.55, -0.6), (0.62, 0.6, 0.45)), 0.25)  # cheekbones
        f.sub(E((sx * 0.72, -2.2, -0.02), (0.5, 0.55, 0.34)), 0.12)
        f.add(Sphere(P((sx * 0.7, -1.78, -0.05)), 0.36 * hs), 0.03)
        f.add(E((sx * 0.7, -1.98, -0.36), (0.5, 0.22, 0.13)), 0.07)  # bags under the eyes
        f.add(Tube(spline([P((sx * 0.12, -2.3, 0.22)), P((sx * 0.85, -2.3, 0.62)), P((sx * 1.7, -1.65, 1.05))], 4), np.linspace(0.62, 0.45, 9)), 0.2)
        f.add(Sphere(P((sx * 0.44, -2.38, -0.85)), 0.33 * hs), 0.1)  # nostrils
        f.add(E((sx * 2.05, 0.2, -0.3), (0.34, 0.62, 0.9), rot_matrix(-12, 0, -sx * 20)), 0.12)  # ears
        f.add(Cone(P((sx * 2.0, 0.4, 0.3)), P((sx * 2.75, 0.9, 1.3)), 0.6, rf(0.35)), 0.15)
        f.add(Torus(P((sx * 2.2, 0.1, -1.75)), Rh @ np.array([0.25, 1.0, 0]), 1.25, rf(0.42)), 0.05)  # earrings
    f.add(Cone(P((0, -2.05, 0.3)), P((0, -2.7, -0.7)), 0.36 * hs, 0.5 * hs), 0.15)
    f.sub(E((0, -2.35, -1.68), (0.95, 0.6, 0.3)), 0.08)  # snarl
    f.add(E((0, -1.8, -1.68), (0.88, 0.4, 0.42)), 0.03)  # teeth
    if not config.FDM:
        for i in range(-2, 3):
            f.sub(Cone(P((0.3 * i, -2.25, -1.35)), P((0.3 * i, -2.25, -2.0)), 0.1), 0.03)
    for sx in (-1, 1):  # moustache and tusks
        f.add(Tube(spline([P((sx * 0.1, -2.5, -1.25)), P((sx * 0.95, -2.4, -1.4)), P((sx * 1.6, -1.95, -2.1)), P((sx * 1.8, -1.8, -3.1))], 5), np.linspace(0.62, rf(0.36), 16)), 0.1)
        f.add(Tube([P((sx * 0.62, -2.15, -2.05)), P((sx * 0.7, -2.55, -1.6)), P((sx * 0.72, -2.6, -1.05))], [0.5, 0.45, rf(0.3)]), 0.06)
    f.add(Octa(P((0, -2.05, 1.15)), 1.35, Rh), 0.04)
    f.add(Torus(P((0, -1.95, 1.15)), Rh @ np.array([0, -1.0, 0.45]), 1.05, 0.36), 0.06)
    # beard: a square mass and three ringed braids lying down over the chest
    f.add(E((0, -1.85, -2.5), (1.35, 0.75, 0.75)), 0.3)
    skin = f.d.copy()  # so that one braid is not laid on top of another

    def lay(q):
        """q, brought forward to lie on the chest where it would sink into it."""
        now, f.d = f.d, skin
        hit = f.surface_point([q[0], J["chest"][1], q[2]], (0, -1.0, 0), t_max=8.5)
        f.d = now
        return q if hit is None else np.array([q[0], min(q[1], hit[1] - 0.45), q[2]])

    for x in (-0.95, 0.0, 0.95):
        ln = 3.1 if x == 0 else 2.4
        for i in range(6):
            t = i / 5
            q = lay(P((x * (1 + 0.15 * t), -2.05 - 0.35 * t, -2.55 - ln * t)))
            for g in (-1, 1):
                f.add(Ellipsoid(q + Rh @ np.array([g * 0.33, 0, 0]), (0.72, 0.8, 0.8), Rh @ rot_matrix(0, g * 38, 0)), 0.06)
        e = lay(P((x * 1.17, -2.42, -2.6 - ln - 0.22)))
        f.add(_Cyl(e, Rh @ UP, 1.0, 0.6, 0.2), 0.05)
        f.add(Cone(e, e - Rh @ UP * 1.9, 0.8, rf(0.36)), 0.05)
    # crest of crystals from brow to nape
    for x, y, z, dx, dy, L, r in ((0, -0.6, 1.75, 0, -0.12, 6.6, 1.15), (0, 0.7, 1.75, 0, 0.35, 7.4, 1.25), (0, 1.6, 1.0, 0, 1.0, 5.6, 1.05),
                                  (0.85, -0.2, 1.5, 0.55, -0.05, 4.4, 0.9), (-0.85, -0.2, 1.5, -0.55, -0.05, 4.4, 0.9),
                                  (0.95, 1.0, 1.2, 0.7, 0.6, 4.6, 0.9), (-0.95, 1.0, 1.2, -0.7, 0.6, 4.6, 0.9)):
        d = Rh @ _n([dx, dy, 1.0 if y < 1.5 else 0.7])
        f.add(HexCrystal(P((x, y, z)) - d * 1.0, d, L, r, 0.36, 15), 0.12)

    # ---- slabs heaved up round the hole
    for j in range(11):
        a = 2 * math.pi * j / 11 + rng.uniform(-0.12, 0.12)
        rr = 12.4 + rng.uniform(-0.6, 0.8)
        u = np.array([math.cos(a), math.sin(a), 0])
        q = foot + u * rr
        q[2] = Z(1.3)
        if np.hypot(*q[:2]) > R_top - 2.5:
            q[:2] *= (R_top - 2.5) / np.hypot(*q[:2])
        M = _basis(_n(UP - u * rng.uniform(0.5, 0.85)), u)
        f.add(Displace(Box(q, (rng.uniform(2.2, 3.2), 2.7, 0.75), 0.2, M @ rot_matrix(0, 0, rng.uniform(-18, 18))), crag, 0.25), 0.1)
    # ---- crystals bursting up behind
    for x, y, dx, dy, L, r in ((11.5, 14.0, 0.25, 0.2, 17.0, 2.1), (14.6, 11.4, 0.5, 0.05, 12.5, 1.8), (8.4, 17.0, 0.0, 0.32, 12.0, 1.7),
                               (15.6, 15.2, 0.55, 0.45, 8.5, 1.5), (12.6, 9.0, 0.35, -0.35, 7.5, 1.4), (-13.5, 14.2, -0.35, 0.3, 11.0, 1.7),
                               (-16.6, 11.2, -0.6, 0.1, 7.5, 1.35), (-10.6, 17.0, -0.05, 0.4, 7.8, 1.4)):
        d = _n([dx, dy, 1.0])
        f.add(HexCrystal(np.array([x, y, Z(-0.4)]), d, L, r, 0.28, x * 13), 0.1)
    # ---- tipped ore cart spilling gems
    Mk = rot_matrix(0, 0, 28) @ rot_matrix(0, 38, 0)
    k0 = np.array([14.4, -10.2, Z(4.3)])
    K = lambda q: k0 + Mk @ np.asarray(q, float)  # noqa: E731
    w = fp(0.5, 0.62)
    f.add(Box(K((0, 0, 0)), (3.9, 2.9, 2.3), 0.2, Mk), 0.0)
    f.sub(Box(K((0, 0, 1.6)), (3.9 - 2 * w, 2.9 - 2 * w, 2.6), 0.1, Mk), 0.0)
    for z in (-1.9, 2.1):
        for g in (-1, 1):
            f.add(Box(K((0, g * 2.9, z)), (4.1, 0.4, 0.4), 0.12, Mk), 0.04)
            f.add(Box(K((g * 3.9, 0, z)), (0.4, 3.1, 0.4), 0.12, Mk), 0.04)
    for x in (-2.2, 2.2):
        for g in (-1, 1):
            f.add(Box(K((x, g * 2.95, 0)), (0.45, 0.35, 2.2), 0.12, Mk), 0.04)
            c = K((x, g * 3.0, -2.7))
            f.add(_Cyl(c, Mk[:, 1], 1.55, 0.55, 0.15), 0.05)
            f.add(Torus(c - Mk[:, 1] * g * 0.35, Mk[:, 1], 1.55, 0.36), 0.05)
            f.add(Sphere(c + Mk[:, 1] * g * 0.55, 0.55), 0.05)
    f.add(Displace(_rock(np.array([12.4, -11.2, Z(0.8)]), (3.4, 3.0, 2.2), rng, 13), crag, 0.25), 0.1)  # the stone it hit
    f.add(Displace(Ellipsoid(K((0.6, 0, 0.3)), (3.0, 2.3, 1.7), Mk), crag, 0.25), 0.05)
    for j in range(16):  # gems heaped in the cart
        q = K((rng.uniform(-1.6, 3.0), rng.uniform(-1.7, 1.7), 1.75 + rng.uniform(-0.2, 0.3)))
        _gem(f, q, rng.uniform(1.0, 1.5), seed + j)
    lip = K((4.2, 0, 1.6))
    f.add(Displace(Ellipsoid(np.array([lip[0] + 0.6, lip[1], Z(0.3)]), (2.6, 3.0, 1.5)), crag, 0.25), 0.1)
    for j in range(22):  # and spilled over its lip
        a, r = rng.uniform(0, 6.28), 3.4 * math.sqrt(rng.uniform(0, 1))
        x, y = lip[0] + 0.4 + r * math.cos(a), lip[1] + 1.15 * r * math.sin(a)
        if math.hypot(x, y) < R_top - 1.4:
            _gem(f, np.array([x, y, Z(0.65 + 1.1 * max(0.0, 1 - r / 3.0))]), rng.uniform(0.95, 1.4), seed + 50 + j)
    # ---- pickaxe on the ground
    a, b = np.array([-15.6, -12.0, Z(0.8)]), np.array([-5.0, -17.2, Z(0.8)])
    d = _n(b - a)
    sd = np.cross(UP, d)
    f.add(Cone(a, b, 0.8, 0.7), 0.05)
    hd = a + d * 1.3
    f.add(Box(hd, (1.0, 0.95, 0.85), 0.2, np.stack([d, sd, UP], 1)), 0.05)
    for g in (-1, 1):
        f.add(Tube(spline([hd, hd + sd * g * 2.6 + d * 0.3, hd + sd * g * 5.0 + d * 1.4], 5), np.linspace(0.95, rf(0.42), 11)), 0.05)
    for x, y, r in ((-18.6, 0.5, 1.6), (-19.6, -5.2, 1.1), (3.4, -18.6, 1.3), (0.6, -20.2, 0.9), (20.0, 2.4, 1.5), (18.6, 6.0, 1.0), (-2.0, 20.0, 1.3)):
        f.add(Displace(_rock((x, y, Z(0.35 * r)), (r * 1.15, r, r * 0.85), rng, 12), crag, 0.25), 0.1)

    if config.FDM:
        f.d -= 0.12
    # ---- trim to the base
    X, Y, Zg = f.grid()
    Zf = np.broadcast_to(Zg, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(P((0, 0.2, 2.25))[2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the crystal crest or the maul, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dao.py",
#  "items": [
#   {"id": "detail:dao", "name": "Dao", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "preview": "dnd-minis/previews/detail/dao.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["caves", "mountain", "plane-of-earth", "underdark"],
#     "features": ["boulder column body", "braided beard", "crystal crest", "crystals", "fissured skin", "tusks"],
#     "gear": ["earrings", "gem belt", "jeweled collar", "maul", "ore cart", "pickaxe"],
#     "pose": ["bursting from the ground, maul drawn back in both fists"],
#     "race": ["dao"],
#     "role": ["slaver noble"],
#     "weapons": ["maul"]}}
#  ]}
# ///
