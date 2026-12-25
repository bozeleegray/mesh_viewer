"""Mind Flayer, Medium, 25 mm base: a tall, gaunt aberration in layered robes stands over the remains of an
Underdark adventurer, its left hand thrust up and forward, long fingers splayed, loosing a coiling psionic
vortex from the palm, its right hand cradling the skull of its last meal, the crown sawn away; the four tentacles of its
face writhe over its chest.

Body on the human kit (`human.solve_pose`, `arm_ops`): a long, lean frame, slightly stooped, the head pitched
forward toward its target. Head: a swollen, bulbous cranium elongated up and back, veined with raised,
branching vessels and furrowed over the crown and occiput with brain-like sulci (resin); a narrow face with
no nose, a median forehead ridge, two large, pupil-less almond eyes set wide in deep sockets under heavy brow
ridges with lower-lid folds; a lamprey mouth (a lipped ring of inward-hooked teeth) in the hub of four
tentacles: the inner pair hanging down over the chest and curling at the tips, the outer pair flaring out and
coiling, one reaching toward the raised hand; each tentacle is one seamless tapering tube with a row of
suckers on its concave face (resin). A thin neck with throat tendons.

Hands: long, three-fingered with an opposed thumb, swollen knuckles and short pointed nails. Garments: a tall
flared collar of eleven curved ribs standing behind the head, webbed between and edged with a rolled hem, the
rib tips running on as spikes; layered, chitin-like shoulder lames (three overlapping plates a side); a
fitted bodice with a high neckline and drape folds; a girdle with a round brooch bearing an eye-and-tentacle
sigil; a long robe in pipe folds pooling on the ground, with a front tabard panel bordered by a raised band and
an embroidered band of glyphs round the skirt; bell sleeves ending in a cuff band over bare forearms. The
forward foot's three long toes show under the hem. A cloak falls from under the collar down the back in
nine deep pipe folds to a trailing hem. The psionic blast: a double helix coiling out of the
palm and widening forward, with sparks at its front.

Base (rocky): an Underdark cave floor with three dripstone stalagmites with growth rings, a cluster of cave
mushrooms, a cluster of angular crystals, and a fallen adventurer's remains: a skull with its crown broken
away over a shallow, emptied brain pan, the broken skull cap beside it, scattered long bones and a dropped shortsword.

Engraved name only: no Mind Flayer stat block exists in SRD 5.1 or SRD 5.2 (5e-bits/5e-database,
src/2014/en/5e-SRD-Monsters.json and src/2024/en/5e-SRD-Monsters.json, checked 2026-12-23).

Conventions: millimetres, Z up, the mind flayer faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus, mushroom_ops
from detailed.ghoul import _digit
from detailed.human import arm_ops, solve_pose
from detailed.imp import _perp
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops
from detailed.undead import Tube, spline

META = {"name": "Mind Flayer", "diam": 25.0, "size": "M", "height": 27.0, "color": (150, 120, 160)}
TAGS = {"category": "monster", "race": "mind flayer", "creature_type": "aberration", "role": "spellcaster",
        "weapons": ["psionics", "tentacles"], "gear": ["robes", "collar", "brooch", "skull"], "armor": "none",
        "features": ["face tentacles", "bulbous cranium", "pupil-less eyes", "veined skin", "high collar",
                     "three-fingered hands", "psionic blast", "victim remains"],
        "pose": "standing, psionic blast from the raised hand, skull cradled in the other"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _hand(ops, wrist, fwd, palm_n, s=1.0, spread=14.0, curl=18.0):
    """Long alien hand: a narrow palm, three long knuckled fingers and an opposed thumb with short nails."""
    f = _n(fwd)
    pn = _perp(palm_n, f)
    sd = _n(np.cross(pn, f))
    bk = -pn
    M = np.stack([sd, pn, f], 1)
    pc = wrist + f * 0.8 * s
    ops.add(Ellipsoid(pc, np.array([0.62, config.fdm_pick(0.32, 0.5), 0.95]) * s, M), 0.22)
    r = config.fdm_pick(0.31, 0.5) * s
    tr = config.fdm_pick(0.12, 0.42)
    for a in (-1.0, 0.0, 1.0):
        ca, sa = math.cos(math.radians(a * spread)), math.sin(math.radians(a * spread))
        d = _n(f * ca + sd * sa)
        knk = pc + f * 0.8 * s + sd * a * 0.38 * s
        ops.add(Cone(wrist + f * 0.15 * s + sd * a * 0.14 * s + bk * 0.2 * s, knk + bk * 0.2 * s, tr, tr), 0.1)  # tendon
        ops.add(Ellipsoid(knk + bk * 0.1 * s, np.array([0.24, 0.22, 0.26]) * s, M), 0.08)  # knuckle
        ln = (1.2 - (0.12 if a else 0.0)) * s
        _digit(ops, knk, d, -sd, [ln, ln * 0.8, ln * 0.62], r, curl, 0.28 * s, t_curl=20.0, dorsal=bk)
    tb = pc - sd * 0.55 * s - f * 0.3 * s + pn * 0.12 * s
    td = _n(f * 0.55 - sd * 0.7 + pn * 0.45)
    _digit(ops, tb, td, -sd, [0.75 * s, 0.6 * s], r * 1.05, curl * 0.8, 0.22 * s, t_curl=20.0,
           dorsal=_perp(bk - sd * 0.5, td))


def build(seed=4096):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.106))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rr = lambda r: max(rf(r), config.fdm_pick(0.0, 0.56))  # noqa: E731  FDM: clear of the 1 mm wall
    pose = {"scale": 0.95, "pelvis": (0.0, 0.9, Z(15.2)), "pelvis_rot": (0, 0, 4), "chest_rot": (7, 0, 6),
            "head_rot": (4, 0, -6), "span_mul": 0.9, "head_scale": 1.0, "torso_mul": 1.05, "leg_mul": 1.04,
            "arm_mul": 1.08,
            "ankle": {-1: (-1.9, 1.6, Z(1.5)), 1: (1.9, -0.6, Z(1.5))},
            "hand": {-1: (-3.9, -3.4, Z(14.6)), 1: (4.9, -4.4, Z(20.6))},
            "elbow_pole": {-1: (-1.0, 0.6, -0.4), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    Ec = lambda q, r, k: ("add", Ellipsoid(Pc(q), np.asarray(r, float) * s, J["Rc"]), k)  # noqa: E731
    # ---- gaunt torso under a fitted bodice, layered shoulder lames
    ops = [Ec((0, 0.1, 0.0), (2.7, 1.9, 3.0), 0.0), Ec((0, 0.3, 1.9), (3.5, 1.8, 1.45), 1.0),
           Ec((0, 0.05, 0.4), (2.95, 2.1, 3.2), 0.6),  # the bodice
           Ec((0, 0.55, 0.5), (2.9, 2.0, 2.8), 0.8),  # the back
           ("add", Cone(Pp((0, 0, 2.8)), Pp((0, 0, 0.6)), 2.35 * s, 2.45 * s), 0.6),  # waist into the skirt
           ("add", Ellipsoid(Pp((0, 0.0, 1.4)), np.array([2.3, 1.8, 2.6]) * s, J["Rp"]), 1.0),
           ("add", Cone(Pc((0, 0.3, 2.4)), J["neck"] + J["Rh"] @ np.array([0, 0.1, 1.0]), 0.8 * s, 0.62 * s), 0.4)]
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
    # ---- long robe in pipe folds, pooling on the ground
    for j in range(18):
        a = 2 * math.pi * j / 18
        top = Pp((2.2 * math.cos(a), 1.7 * math.sin(a), 1.0))
        bot = np.array([4.2 * math.cos(a), 0.8 + 4.0 * math.sin(a), Z(1.0)])
        ops.append(("add", Cone(top, bot, 0.62 * s, 0.98), 0.3))
    ops.append(("add", Cone(Pp((0, 0, 1.4)), np.array([0.0, 0.8, Z(1.2)]), 2.3 * s, 3.8), 0.5))
    ops.append(("add", Ellipsoid(np.array([0.0, 0.9, Z(0.6)]), np.array([4.8, 4.6, 0.85])), 0.6))  # pooled hem
    for j in range(9):  # a cloak from under the collar falling down the back in deep pipe folds to a trailing hem
        t = j / 8 - 0.5
        top = Pc((5.4 * t, 1.75 - 1.2 * t * t, 2.1))
        bot = np.array([9.6 * t, 4.9 - 3.4 * t * t + (0.35 if j % 2 else 0.0), Z(0.75)])
        ops.append(("add", Cone(top, bot, 0.55 * s, 0.95 if j % 2 else 0.75), 0.35))
    hops = OpList()
    # left hand thrust up and forward, palm out, fingers splayed; right hand palm-up, cupped under the skull
    wl, wr_ = J[("wrist", 1)], J[("wrist", -1)]
    fl = _n(J[("hand", 1)] - wl + np.array([0, 0, 0.6]))
    _hand(hops, wl, fl, np.array([0.25, -1.0, -0.1]), s=1.05, spread=20.0, curl=10.0)
    fr = _n(J[("hand", -1)] - wr_ + np.array([0, -0.2, 0.1]))
    _hand(hops, wr_, fr, np.array([0.0, 0.0, 1.0]), s=1.05, spread=16.0, curl=32.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(33.0)), h)
    f.apply_ops(ops)
    for op, p, k in hops.ops:
        f.apply(p, op, k)
    # ---- shoulder lames: three overlapping chitin-like plates a side, the lowest the widest
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        out = _n(J["Rc"] @ np.array([sx * 1.0, 0.0, 0.0]))
        for i in range(3):
            c = sh + out * (0.25 + 0.35 * i) + np.array([0, 0.1, 0.55 - 0.62 * i])
            Rl = J["Rc"] @ rot_matrix(0, -sx * (18 + 14 * i), 0)
            f.add(Ellipsoid(c, np.array([1.45 + 0.12 * i, 1.6 + 0.1 * i, config.fdm_pick(0.42, 0.6)]) * s, Rl), k=0.12)
            f.add(Torus(c - Rl @ np.array([0, 0, 0.12]), Rl @ np.array([0, 0, 1.0]), (1.45 + 0.12 * i) * s * 0.92, rr(0.2)), k=0.05)  # rolled lame edge
    # ---- bell sleeves with a cuff band, open over the bare forearms
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        cuff = wr - (wr - el) * 0.35
        f.add(Cone(el, cuff + np.array([0, 0, -0.35]), 1.0 * s, 1.55), k=0.4)
        f.add(Ellipsoid(el + (cuff - el) * 0.6 + np.array([0, 0, -0.8]), (1.05, 1.05, 1.15)), k=0.6)
        fa_ = _n(wr - el)
        for o_ in (0.0, 2.1, 4.2):  # folds down the sleeve
            rd = _n(np.cross(fa_, np.array([math.cos(o_), math.sin(o_), 0.4])))
            f.add(Cone(el + rd * 0.9 * s, cuff + rd * 1.25 + np.array([0, 0, -0.3]), rf(0.3), rf(0.34)), k=0.25)
        f.add(Torus(cuff + np.array([0, 0, -0.35]) - fa_ * 0.05, fa_, 1.42, rr(0.24)), k=0.06)  # the cuff band
        f.add(Cone(el + (wr - el) * 0.2, wr, rf(0.48), rf(0.4)), k=0.2)  # lean forearm in the cuff
    # ---- the head: a bulbous, veined cranium, a noseless face, wide pupil-less eyes, a lamprey mouth
    hc, Rh, hs = J["head"], J["Rh"], J["hs"]
    Ph = lambda q: hc + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    Eh = lambda q, r, k, Rx=None: f.add(Ellipsoid(Ph(q), np.asarray(r, float) * hs, Rh if Rx is None else Rh @ Rx), k=k)  # noqa: E731
    Eh((0, 0.6, 0.7), (2.05, 2.45, 2.15), 0.0)  # cranium
    Eh((0, 1.95, 1.35), (1.8, 1.95, 1.75), 0.8)  # the bulge swelling up and back
    Eh((0, -1.1, -0.35), (1.5, 1.3, 1.75), 0.8)  # temples and face
    Eh((0, -1.55, -1.7), (1.0, 0.95, 1.0), 0.6)  # the jaw narrowing to the tentacle hub
    f.add(Cone(Ph((0, -1.95, 1.7)), Ph((0, -2.3, 0.45)), rf(0.38), rf(0.3)), k=0.45)  # median forehead ridge
    for sx in (-1, 1):  # eyes: deep sockets, large smooth almond globes, heavy brows, lower-lid folds
        ec = (sx * 1.0, -1.85, 0.0)
        Ry = rot_matrix(0, sx * 14, -sx * 28)
        f.sub(Ellipsoid(Ph(ec), np.array([0.75, 0.55, 0.5]) * hs, Rh @ Ry), k=0.12)
        f.add(Ellipsoid(Ph((ec[0], ec[1] + 0.12, ec[2])), np.array([0.64, 0.42, 0.4]) * hs, Rh @ Ry), k=0.04)
        Eh((sx * 0.95, -1.98, 0.56), (0.88, 0.36, 0.3), 0.18, rot_matrix(0, sx * 12, -sx * 24))  # brow ridge
        f.add(Cone(Ph((sx * 0.45, -2.12, -0.42)), Ph((sx * 1.55, -1.6, -0.3)), rf(0.28), rf(0.3)), k=0.12)  # lower lid fold
        f.add(Cone(Ph((sx * 1.6, -1.0, -0.9)), Ph((sx * 0.95, -1.95, -1.4)), rf(0.3), rf(0.3)), k=0.35)  # cheek ridge
    # throat tendons
    for sx in (-1, 1):
        f.add(Cone(Ph((sx * 0.9, -0.6, -1.9)), Pc((sx * 0.9, -1.3, 2.7)), rf(0.3), rf(0.34)), k=0.25)
    # veins over the cranium and brain-like furrows (surface points first, before the relief moves the surface)
    cc = Ph((0, 0.9, 0.9))
    vein_paths, groove_paths = [], []

    def trace(dirs):
        pts = []
        for d in dirs:
            tp = f.surface_point(cc, Rh @ _n(d), t_max=6.0)
            if tp is not None:
                pts.append((tp, Rh @ _n(d)))
        return pts
    for j in range(5):  # veins from the brow and temples sweeping up and back over the crown, branching
        x0 = -0.7 + 0.35 * j + rng.uniform(-0.05, 0.05)
        dirs = []
        for t in np.linspace(0, 1, 9):
            el_ = math.radians(5 + 150 * t)
            wig = 0.12 * math.sin(7 * t + j * 1.7)
            dirs.append((math.copysign(1.0, x0) * (abs(x0) + 0.35 * t) * 0.9 + wig, -math.cos(el_), math.sin(el_) * 0.95))
        vein_paths.append(trace(dirs))
    for sx in (-1, 1):  # temple veins round the sides
        dirs = [(sx * 1.0, -0.6 + 0.2 * t, 0.1 + 0.6 * t + 0.08 * math.sin(9 * t)) for t in np.linspace(0, 1, 7)]
        vein_paths.append(trace(dirs))
    if not config.FDM:
        dirs = [(0.0, -0.5 + 1.4 * t, 1.0 - 0.7 * t * t) for t in np.linspace(0, 1, 10)]
        groove_paths.append(trace(dirs))  # median sulcus
        for sx in (-1, 1):
            for j in range(5):  # meandering sulci over the crown and occiput
                y0 = 0.1 + 0.45 * j
                dirs = [(sx * (0.15 + 0.85 * t), y0 + 0.18 * math.sin(8 * t + j), 1.0 - 0.6 * t)
                        for t in np.linspace(0, 1, 8)]
                groove_paths.append(trace(dirs))
    for pts in vein_paths:
        if len(pts) >= 3:
            Q = [p - n * 0.2 for p, n in pts]
            f.add(Tube(spline(Q, 4), [rf(0.3)] * len(spline(Q, 4))), k=0.07)
            if len(pts) >= 6:  # a branch off the middle
                p, n = pts[len(pts) // 2]
                bd = _n(np.cross(n, pts[len(pts) // 2 + 1][0] - p))
                f.add(Cone(p - n * 0.16, p + bd * 0.9 - n * 0.2, rf(0.3), rf(0.3)), k=0.06)
    for pts in groove_paths:
        if len(pts) >= 3:
            Q = spline([p + n * 0.02 for p, n in pts], 4)
            f.sub(Tube(Q, [0.18] * len(Q)), k=0.06)
    # lamprey mouth at the tentacle hub: a lipped ring of inward-hooked teeth
    mc = Ph((0, -2.35, -2.05))
    max_ = _n(Rh @ np.array([0, -1.0, -0.55]))
    f.sub(Sphere(mc + max_ * 0.1, 0.5 * hs), k=0.1)
    f.add(Torus(mc, max_, 0.55 * hs, rr(0.22)), k=0.08)
    e1 = _n(np.cross(max_, (1.0, 0, 0)))
    e2 = np.cross(max_, e1)
    if not config.FDM:
        for j in range(8):
            a = 2 * math.pi * j / 8
            dv = e1 * math.cos(a) + e2 * math.sin(a)
            q0 = mc + dv * 0.5 * hs - max_ * 0.05
            f.add(Cone(q0, q0 - dv * 0.32 - max_ * 0.22, rf(0.15), _tip(0.05)), k=0.02)
    # four tentacles: the inner pair hanging and curling, the outer pair flaring and coiling
    tent = [
        [(-0.35, -2.35, -1.75), (-0.5, -2.95, -3.1), (-0.35, -3.05, -4.6), (-0.65, -3.3, -5.9), (-1.2, -3.75, -6.35), (-1.45, -4.0, -5.85)],
        [(0.38, -2.35, -1.75), (0.5, -3.0, -3.2), (0.3, -3.2, -4.8), (0.55, -3.55, -6.1), (1.05, -4.05, -6.55), (1.25, -4.4, -6.15)],
        [(-0.8, -2.1, -2.15), (-1.65, -2.85, -2.95), (-2.25, -3.65, -3.85), (-2.1, -4.45, -4.65), (-1.55, -4.85, -4.2), (-1.45, -4.6, -3.55)],
        [(0.8, -2.1, -2.15), (1.7, -2.95, -2.75), (2.55, -3.75, -3.35), (2.95, -4.55, -4.2), (2.6, -5.0, -4.95), (2.05, -4.75, -5.3)],
    ]
    rt0, rt1 = rr(0.6 * hs), rr(0.3)
    for path in tent:
        Q = spline([Ph(q) for q in path], 6)
        m = len(Q) - 1
        rs = [rt0 + (rt1 - rt0) * (i / m) ** 0.85 for i in range(m + 1)]
        f.add(Tube(Q, rs), k=0.18)
        if not config.FDM:  # a row of suckers on the concave face
            for i in range(4, m - 2, 3):
                T = _n(Q[i + 1] - Q[i - 1])
                C = Q[i + 1] - 2 * Q[i] + Q[i - 1]
                C = C - T * (C @ T)
                nrm = _n(C) if np.linalg.norm(C) > 1e-4 else _n(_perp(Rh @ np.array([0, 1.0, 0]), T))
                f.sub(Sphere(Q[i] + nrm * (rs[i] + 0.03), 0.15), k=0.03)
    # ---- the tall flared collar: curved ribs behind the head, webbed, with a rolled hem and spiked tips
    ribs = []
    for j in range(11):
        t = j / 10
        a = math.radians(15 + 150 * t)
        ca, sa = math.cos(a), math.sin(a)
        b0 = Pc((2.6 * ca, 0.9 + 1.5 * sa, 2.55))
        ht = 2.5 + 1.3 * math.sin(math.pi * t)
        b1 = b0 + np.array([0.6 * ca, 0.35 * sa, ht * 0.55])
        b2 = b0 + np.array([1.35 * ca, 1.0 * sa, ht])
        ribs.append((b0, b1, b2))
        f.apply_ops(bezier_tube_ops(b0, b1, b2, rr(0.45), rr(0.36), n=8, k=0.12))
        tip_d = _n(b2 - b1)
        f.add(Cone(b2, b2 + tip_d * 0.9, rr(0.32), _tip(0.12) if not config.FDM else rr(0.3)), k=0.04)  # rib spike
    curve = lambda b: [b[0], (b[0] * 0.25 + b[1] * 0.5 + b[2] * 0.25), b[2]]  # noqa: E731
    for r0_, r1_ in zip(ribs[:-1], ribs[1:]):
        f.apply_ops(membrane_ops(polyline(curve(r0_)), polyline(curve(r1_)), config.fdm_pick(0.82, 1.1), nu=5, nv=3,
                                 sag=0.2, hint=(0, 1.0, 0)))
        f.add(Cone(r0_[2], r1_[2], rr(0.36), rr(0.36)), k=0.08)  # rolled hem along the top
    # ---- girdle with a brooch bearing an eye-and-tentacle sigil; bodice neckline and drape folds
    f.add(Torus(Pp((0, 0, 2.6)), J["Rp"] @ np.array([0, 0, 1.0]), 2.3 * s, rf(0.4)), k=0.15)
    bc = Pp((0, -2.25, 2.6))
    bfw = _n(J["Rp"] @ np.array([0, -1.0, 0.0]))
    f.add(Ellipsoid(bc, np.array([0.85, config.fdm_pick(0.32, 0.5), 0.85]), J["Rp"]), k=0.08)
    f.add(Torus(bc + bfw * 0.18, bfw, 0.7, rr(0.18)), k=0.04)  # brooch rim
    f.add(Sphere(bc + bfw * 0.3 + J["Rp"] @ np.array([0, 0, 0.18]), rf(0.3)), k=0.03)  # the sigil's eye
    if not config.FDM:
        for dx in (-0.3, -0.1, 0.1, 0.3):
            q = bc + bfw * 0.3 + J["Rp"] @ np.array([dx * 0.6, 0, -0.1])
            f.add(Cone(q, q + J["Rp"] @ np.array([dx * 0.8, 0, -0.45]), rf(0.12), rf(0.1)), k=0.02)  # sigil tentacles
    for sx in (-1, 1):  # the high neckline edge
        f.add(Cone(Pc((sx * 1.0, -1.7, 2.7)), Pc((0, -2.15, 1.6)), rf(0.32), rf(0.32)), k=0.08)
    for x_ in (-1.6, -0.75, 0.8, 1.65):  # drape folds down the bodice
        f.add(Cone(Pc((x_, -1.95, 1.0)), Pp((x_ * 0.85, -1.95, 2.7)), rf(0.3), rf(0.34)), k=0.3)
    # ---- the front tabard panel over the skirt, bordered by a raised band
    lefts, rights, mids = [], [], []
    for zz in np.linspace(Z(12.3), Z(1.4), 7):
        for xs, acc in ((-1.05, lefts), (1.05, rights), (0.0, mids)):
            o = np.array([xs * (1.0 + 0.04 * (Z(12.3) - zz)), 0.9, zz])
            tp = f.surface_point(o, (0, -1.0, 0), t_max=8.0)
            if tp is not None:
                acc.append(tp + np.array([0, -0.05, 0]))
    if len(lefts) == len(rights) == 7:
        f.apply_ops(membrane_ops(polyline(lefts), polyline(rights), config.fdm_pick(0.85, 1.1), nu=6, nv=3, hint=(0, -1.0, 0)))
        for edge in (lefts, rights):
            f.add(Tube(spline([p + np.array([0, -0.1, 0]) for p in edge], 4), [rr(0.26)] * len(spline(edge, 4))), k=0.05)
        q = lefts[-1] + np.array([0, -0.1, 0])
        f.add(Cone(q, rights[-1] + np.array([0, -0.1, 0]), rr(0.26)), k=0.05)  # band along the foot of the panel
        for p0 in mids[1:-1]:  # a column of glyphs down the panel
            if not config.FDM:
                f.add(Box(p0 + np.array([0, -0.3, 0]), np.array([0.38, 0.1, 0.3]), 0.05, rot_matrix(0, rng.uniform(-30, 30), 0)), k=0.03)
                f.add(Sphere(p0 + np.array([0, -0.3, -0.5]), rf(0.15)), k=0.02)
    # ---- an embroidered band of glyphs round the skirt
    for j in range(26):
        a = 2 * math.pi * j / 26
        dv = np.array([math.cos(a), math.sin(a), 0.0])
        if dv[1] < -0.9:
            continue  # behind the tabard
        tp = f.surface_point(np.array([0.0, 0.9, Z(3.6)]), dv, t_max=7.0)
        if tp is not None:
            rot_ = rot_matrix(0, 0, math.degrees(a) + 90)
            f.add(Box(tp - dv * 0.08, np.array(config.fdm_pick((0.32, 0.34, 0.4), (0.5, 0.52, 0.55))), 0.08,
                      rot_ @ rot_matrix(0, (30 if j % 3 == 0 else -20 if j % 3 == 1 else 0), 0)), k=0.04)  # glyph
            for dz in (0.75, -0.75):
                f.add(Box(tp - dv * 0.08 + np.array([0, 0, dz]), np.array(config.fdm_pick((0.42, 0.34, 0.3), (0.5, 0.52, 0.52))),
                          0.06, rot_), k=0.04)  # band edges
    # ---- the forward foot's three long toes under the hem
    an = J[("ankle", 1)]
    hem = f.surface_point(np.array([an[0], an[1], Z(0.45)]), (0, -1.0, 0), t_max=8.0)
    if hem is not None:
        for a in (-1, 0, 1):
            d = _n(np.array([0.32 * a, -1.0, -0.05]))
            q0 = hem + np.array([0.45 * a, 0.9, 0.0])
            f.add(Cone(q0, hem + d * 1.15 + np.array([0.3 * a, 0, -0.05]), rf(0.4), rf(0.33)), k=0.12)
            f.add(Sphere(hem + d * 1.15 + np.array([0.3 * a, 0, -0.05]), rf(0.34)), k=0.05)
    # ---- the psionic blast: a widening double helix coiling out of the raised palm, sparks at its front
    pc = J[("wrist", 1)] + fl * 0.85 * 1.05
    ax = _n(np.array([0.08, -1.0, 0.1]))
    u = _n(np.cross(ax, (0, 0, 1.0)))
    v = np.cross(ax, u)
    start = pc + ax * 0.45
    for ph in (0.0, math.pi):
        pts = []
        for t in np.linspace(0, 1, 40):
            a = ph + 2 * math.pi * 1.5 * t
            rad = 0.3 + 1.9 * t ** 0.8  # flares out faster, so the vortex reads from across a table
            pts.append(start + ax * 3.3 * t + (u * math.cos(a) + v * math.sin(a)) * rad)
        f.add(Tube(pts, [rr(0.44) * (0.8 + 0.4 * t) for t in np.linspace(0, 1, 40)]), k=0.08)
    f.add(Cone(pc, start + ax * 0.6, rr(0.42), rr(0.36)), k=0.15)  # the core from the palm
    front = start + ax * 3.3
    for j in range(6):  # sparks crackling off the helix front
        a = 2 * math.pi * j / 6 + 0.3
        q = front + (u * math.cos(a) + v * math.sin(a)) * 2.0
        f.add(Cone(q, q + _n(ax + (u * math.cos(a) + v * math.sin(a)) * 0.9) * 0.7, rr(0.3), rr(0.28)), k=0.03)
    # ---- clip to the base top and the base disk
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, Rh @ np.array([0, 0, 1.0]), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- the cradled skull, its crown sawn away
    sk_c = J[("hand", -1)] + np.array([0.15, -0.2, 1.1])
    skull = list(skull_ops(sk_c, yaw=-25, pitch=-10, scale=0.62))
    skull.append(("sub", Sphere(sk_c + np.array([0, 0, 1.95]), 1.15), 0.05))  # the crown sawn away
    m_sk = field_from_ops(skull, config.vox(0.08), pad=0.6).to_manifold()
    # ---- Underdark floor: stalagmites, cave mushrooms, crystals, a fallen adventurer's remains
    gops = []
    for c, ht, r0 in (((-8.4, 5.6), 6.2, 1.6), ((8.2, 6.4), 4.4, 1.25), ((-6.2, 8.4), 2.4, 0.8)):
        b = np.array([c[0], c[1], Z(-0.2)])
        tip = b + np.array([0.3, 0.2, ht])
        gops.append(("add", Cone(b, tip, r0, rf(0.32)), 0.3))
        gops.append(("add", Ellipsoid(b + np.array([0, 0, 0.2]), (r0 * 1.4, r0 * 1.4, 0.5)), 0.4))  # flowstone skirt
        for i in range(1, 4):  # growth rings
            q = b + (tip - b) * (0.2 * i)
            gops.append(("add", Torus(q, _n(tip - b), r0 * (1 - 0.2 * i) * 0.9, rr(0.12)), 0.1))
    for c, sz, lean in (((-8.0, -4.6), 1.0, (0.3, -0.2, 1)), ((-6.9, -6.2), 0.75, (-0.2, -0.4, 1)),
                        ((-9.2, -2.6), 0.65, (-0.4, 0.2, 1)), ((-6.4, -3.4), 0.55, (0.2, 0.3, 1))):
        gops += mushroom_ops(np.array([c[0], c[1], Z(-0.1)]), lean, s=sz * 1.6, cap=0.95, stem=1.2)
    for j, (dx, dy, ht, tl) in enumerate(((0, 0, 3.4, 0), (0.9, 0.5, 2.4, 22), (-0.8, 0.6, 2.0, -25), (0.4, -0.8, 1.6, 15),
                                           (-0.5, -0.6, 1.3, -12))):
        c = np.array([8.4 + dx, -3.2 + dy, Z(-0.2)])
        Rc_ = rot_matrix(tl * 0.6, tl, j * 37)
        up = Rc_ @ np.array([0, 0, 1.0])
        w = config.fdm_pick(0.42, 0.55)
        gops.append(("add", Box(c + up * ht * 0.5, np.array([w, w * 0.85, ht * 0.5]), 0.05, Rc_), 0.05))  # crystal prism
        gops.append(("add", Cone(c + up * ht, c + up * (ht + 0.8), w * 1.05, rf(0.3) if config.FDM else 0.08), 0.02))  # point
    vsk = np.array([4.8, -7.6, Z(1.15)])
    gops += skull_ops(vsk, yaw=-40, pitch=-25, scale=0.72)
    gops.append(("sub", Sphere(vsk + np.array([0.2, 0.5, 2.15]), 1.25), 0.04))  # the crown broken open
    gops.append(("sub", Ellipsoid(vsk + np.array([0.15, 0.4, 1.0]), (0.5, 0.5, 0.18)), 0.04))  # the emptied brain pan
    cap = np.array([7.8, -6.2, Z(0.25)])
    gops.append(("add", Ellipsoid(cap, (1.0, 0.85, 0.55), rot_matrix(12, 0, 20)), 0.05))  # the broken skull cap
    gops += bone_ops((2.0, -9.6, Z(0.4)), (6.5, -10.0, Z(0.4)), r=0.36, knob=0.62)
    gops += bone_ops((8.6, -1.0, Z(0.4)), (6.0, 1.2, Z(0.4)), r=0.34, knob=0.6)
    for j in range(4):  # ribs
        q = np.array([-1.2 + 0.7 * j, -9.4 + 0.15 * j, Z(0.25)])
        gops.append(("add", Cone(q, q + np.array([0.5, -1.1, 0.25]), rr(0.26), rr(0.24)), 0.05))
    # a dropped shortsword: blade, fuller, crossguard, wrapped grip, pommel
    sa = _n(np.array([-1.0, -0.55, 0.0]))
    sp = _n(np.cross(sa, (0, 0, 1.0)))
    Rs = np.stack([sp, sa, np.array([0, 0, 1.0])], 1)
    g0 = np.array([-2.2, -6.9, Z(0.35)])
    bt = config.fdm_pick(0.6, 1.0)
    gops.append(("add", Box(g0 + sa * 2.6, np.array([0.5, 2.4, bt / 2]), 0.05, Rs), 0.02))
    gops.append(("add", Cone(g0 + sa * 4.9, g0 + sa * 5.9, 0.5, rf(0.3)), 0.02))  # the point
    if not config.FDM:
        gops.append(("sub", Box(g0 + sa * 2.4 + np.array([0, 0, bt / 2]), np.array([0.12, 1.8, 0.08]), 0.04, Rs), 0.02))  # fuller
    gops.append(("add", Box(g0, np.array([1.4, 0.28, 0.32]), 0.1, Rs), 0.03))  # crossguard
    gops.append(("add", Cone(g0 - sa * 0.2, g0 - sa * 1.6, rr(0.33), rr(0.33)), 0.03))  # grip
    if not config.FDM:
        for i in range(4):
            gops.append(("add", Torus(g0 - sa * (0.45 + 0.3 * i), sa, 0.33, 0.08), 0.02))  # wrap
    gops.append(("add", Sphere(g0 - sa * 1.85, rr(0.45)), 0.03))  # pommel
    for j in range(14):  # pebbles and loose scree
        a = rng.uniform(0, 2 * math.pi)
        rad = rng.uniform(6.0, 10.4)
        c = np.array([rad * math.cos(a), rad * math.sin(a), Z(0.05)])
        r_ = rng.uniform(0.35, 0.6)
        gops.append(("add", Ellipsoid(c, (r_ * 1.3, r_, r_ * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.1))
    ground = field_from_ops(gops, config.vox(0.088), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig + m_sk


def measure_height(m):
    """Crown of the cranium above the base top (collar spikes and the psionic helix excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mind_flayer.py",
#  "items": [
#   {"id": "detail:mind_flayer", "name": "Mind Flayer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/mind_flayer.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["bulbous cranium", "face tentacles", "high collar", "psionic blast", "pupil-less eyes", "three-fingered hands", "veined skin", "victim remains"],
#     "gear": ["brooch", "collar", "robes", "skull"],
#     "pose": ["standing, psionic blast from the raised hand, skull cradled in the other"],
#     "race": ["mind flayer"],
#     "role": ["spellcaster"],
#     "weapons": ["psionics", "tentacles"]}}
#  ]}
# ///
