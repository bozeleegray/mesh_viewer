"""Leprechaun, Small, 25 mm base: the solitary fairy shoemaker of Irish folklore (leipreachán, luchorpán),
a little wizened old man in a cocked hat, a coat with rows of buttons and a leather apron, who sits alone
under a hedge or on a ditch-bank mending a single shoe, and whose hidden crock of gold can be had by anyone
who catches him and never takes their eyes off him. He sits on a mossy tree stump, leaning over the shoe on
his knee, hammer raised, the clay pipe (dúidín) clamped in his teeth.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `boot_ops`,
`fist_ops`), small and thin-limbed, seated, the torso leaning forward.
- Head: big and old, with a long hooked nose, bushy brows, deep crow's-feet, a sly grin, large ears and a
  long chin beard of combed locks; a cocked hat (`human.TricornBrim`) with a band and a square buckle.
- Clothes: a skirted coat with a turned-down collar, cuffs and two rows of buttons; a leather cobbler's
  apron over the lap; knee breeches; stockings; buckled shoes.
- Hands: the left holds the shoe upside down on his left knee; the right raises a cobbler's hammer.

Base (earth, a green ditch-bank): the tree stump with bark furrows and growth rings, a mushroom at its
foot; the crock of gold, heaped and spilling coins; a few coins in the grass; clumps of three-leaved
shamrock; and a cobbler's awl dropped beside his foot.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import (TricornBrim, arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose,
                            torso_ops)
from detailed.undead import Tube

META = {"name": "Leprechaun", "diam": 25.0, "size": "S", "height": 15.0, "color": (92, 120, 70)}
TAGS = {"category": "monster", "race": "leprechaun", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["cobbler's hammer", "shoe", "leather apron", "clay pipe", "crock of gold", "awl"],
        "armor": "none", "features": ["cocked hat", "beard", "hooked nose", "buckled shoes", "coat"],
        "pose": "seated on a stump, mending a shoe"}
HEAD_TOP = None

STUMP = np.array([0.2, 2.6])  # stump axis (x, y)
STUMP_TOP = 4.3               # seat height above the base top
STUMP_R = 2.9


def _frame(fwd, up=(0, 0, 1.0)):
    """Columns: side, forward, up (orthonormal), forward along fwd."""
    f = _n(np.asarray(fwd, float))
    s = _n(np.cross(f, up))
    return np.stack([s, f, np.cross(s, f)], 1)


def build(seed=1170):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    sx0, sy0 = STUMP
    pose = {"scale": 0.6, "pelvis": (sx0, sy0 - 0.2, Z(STUMP_TOP + 1.05)), "pelvis_rot": (-8, 0, 0),
            "chest_rot": (24, 0, 4), "head_rot": (-18, 0, -6), "head_scale": 1.32, "arm_mul": 1.08,
            "leg_mul": 0.92, "span_mul": 1.0,
            "ankle": {-1: (-1.9, -3.2, Z(1.25)), 1: (2.0, -2.6, Z(1.25))},
            "toe": {-1: (-0.35, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.6), 1: (0.3, -1.0, 0.6)},
            "hand": {-1: (-3.0, -1.0, Z(12.0)), 1: (2.0, -2.5, Z(7.0))},
            "elbow_pole": {-1: (-1.0, 0.6, -0.4), 1: (1.0, 0.3, -0.8)}}
    J0 = solve_pose(pose)
    knee_l = J0[("knee", 1)]
    # the shoe lies sole-up across his left knee, toe pointing in and forward
    shoe_c = knee_l + np.array([-0.45, -0.2, 1.95])
    shoe_f = _n(np.array([-0.85, -0.5, 0.05]))
    Ms = _frame(shoe_f)
    # left hand holds the shoe's heel from outside; right hand raised with the hammer
    hold = shoe_c - shoe_f * 1.25 + Ms[:, 0] * 0.15 + np.array([0, 0, 0.55])
    pose["hand"] = {-1: (-3.1, -2.4, Z(12.2)), 1: tuple(hold + np.array([0.5, 0.25, 0.25]))}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.6, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=config.fdm_pick(1.0, 1.1))
        ops += leg_ops(J, sx, trouser=0.95)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.95)
    hd = hd[1:]  # his own long hooked nose replaces the kit's
    ops += hb
    shoe_det = []
    for sx in (-1, 1):
        bb, bd = boot_ops(J, sx, cuff=False, top=0.18, ground=H - 0.25)
        ops += bb
        shoe_det += bd
    # coat: a skirt flaring from the waist over the stump, a collar, cuffs
    pel, Rp, Rc = J["pelvis"], J["Rp"], J["Rc"]
    up_p = Rp @ np.array([0, 0, 1.0])
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    side_c = Rc @ np.array([1.0, 0, 0])
    ops.append(("add", Cone(pel + up_p * 1.8 * s + np.array([0, 0.3, 0]), pel - up_p * 1.6 * s + np.array([0, 0.6, 0]),
                            3.25 * s, 3.7 * s), 0.5))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(18.5)), h)
    f.apply_ops(ops)
    for op, q, k in hd + (shoe_det if not config.FDM else []):
        f.apply(q, op, k)
    Rh, hs = J["Rh"], J["hs"]
    # ---- face: long hooked nose, bushy brows, crow's-feet, sly grin, big ears
    nose = [P((0, -2.15, 0.2)), P((0, -2.75, -0.35)), P((0, -3.05, -0.85)), P((0, -2.85, -1.15))]
    f.add(Tube(nose, [0.26 * hs, 0.3 * hs, 0.36 * hs, 0.28 * hs]), k=0.15)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.32, -2.45, -0.95)), 0.24 * hs), k=0.12)  # nostril wings
        f.sub(Sphere(P((sx * 0.25, -2.6, -1.15)), 0.1 * hs), k=0.03)
        brow = [P((sx * 0.15, -2.2, 0.5)), P((sx * 0.6, -2.25, 0.62)), P((sx * 1.15, -2.0, 0.7))]
        f.add(Tube(brow, [rf(0.24 * hs * 1.0), 0.28 * hs, rf(0.2 * hs)]), k=0.1)  # bushy brows
        f.add(Ellipsoid(P((sx * 0.95, -1.95, -0.85)), np.array([0.5, 0.35, 0.38]) * hs, Rh), k=0.15)  # cheeks
        if not config.FDM:
            for j in range(3):  # crow's-feet
                a = P((sx * 1.2, -1.85, -0.05 + 0.2 * (j - 1)))
                f.sub(Cone(a, a + Rh @ np.array([sx * 0.55, 0.3, 0.14 * (j - 1)]) * hs, 0.055 * hs), k=0.03)
        # big ears, the tops a little pointed
        e0 = P((sx * 1.95, 0.15, -0.35))
        Me = Rh @ rot_matrix(0, 0, -sx * 22)
        f.add(Ellipsoid(e0, np.array([config.fdm_pick(0.48, 0.6), 0.62, 0.95]) * hs, Me), k=0.15)
        f.add(Cone(e0 + Rh @ np.array([0, 0.05, 0.4]) * hs, e0 + Rh @ np.array([sx * 0.25, 0.25, 1.25]) * hs,
                   config.fdm_pick(0.42, 0.55) * hs, config.fdm_pick(0.32, 0.45)), k=0.15)
        if not config.FDM:
            f.sub(Sphere(e0 + Rh @ np.array([sx * 0.42, -0.05, 0]) * hs, 0.26 * hs), k=0.08)  # ear hollow
    grin = [P((a * 0.75, -2.2 + 0.2 * abs(a) ** 1.6, -1.55 + 0.32 * a + 0.1 * abs(a))) for a in np.linspace(-1, 1, 7)]
    f.sub(Tube(grin, [0.085 * hs] * len(grin)), k=0.05)  # lop-sided grin, up on his left
    for j in range(2):  # forehead creases
        a, b = P((-0.85, -2.05, 1.05 + 0.25 * j)), P((0.85, -2.05, 1.05 + 0.25 * j))
        if not config.FDM:
            f.sub(Tube([a, P((0, -2.18, 1.1 + 0.25 * j)), b], [0.055 * hs] * 3), k=0.03)
    # ---- long chin beard: combed locks from the jaw gathering to a point on his chest
    tip = P((0.1, -1.6, -4.1))
    for j in range(11):
        a = -1.0 + 2.0 * j / 10
        r0 = P((a * 1.25, -1.55 + 0.55 * abs(a), -1.6 + 0.45 * abs(a)))
        mid = P((a * 0.75, -2.05, -2.8))
        end = tip + Rh @ np.array([a * 0.3, rng.uniform(-0.1, 0.15), rng.uniform(0.0, 0.5)]) * hs
        f.add(Tube([r0, mid, end], [config.fdm_pick(0.36, 0.5), config.fdm_pick(0.34, 0.48), config.fdm_pick(0.32, 0.44)]),
              k=config.fdm_pick(0.12, 0.1))
    for j in range(5):  # moustache under the nose, sweeping out to the cheeks
        for sx in (-1, 1):
            a0 = P((sx * 0.15, -2.45, -1.32))
            a1 = P((sx * (0.75 + 0.06 * j), -2.2, -1.5 - 0.06 * j))
            f.add(Cone(a0, a1, config.fdm_pick(0.3, 0.4), config.fdm_pick(0.3, 0.36)), k=0.08)
    # white hair under the hat at the back and sides
    for j in range(9):
        a = math.pi * (0.25 + 0.5 * j / 8) * 2 - math.pi / 2
        q = P((1.9 * math.cos(a), 0.2 + 1.9 * math.sin(a) * 0.9 + 0.4, 0.4))
        out = _n(q - J["head"])
        f.add(Cone(q, q + out * 0.35 - Rh @ np.array([0, 0, 1.0]) * 0.9, config.fdm_pick(0.38, 0.5), config.fdm_pick(0.33, 0.45)), k=0.12)
    # ---- cocked hat
    crown_c = P((0, 0.25, 1.6))
    f.add(Ellipsoid(crown_c, np.array([2.1, 2.3, 1.55]) * hs, Rh), k=0.0)
    f.add(TricornBrim(P((0, 0.25, 0.95)), Rh, 1.95 * hs, 3.15 * hs, config.fdm_pick(0.9, 1.15), up=1.7 * hs, corner=0.24),
          k=0.25 * hs)
    band = [P((2.15 * math.sin(a), 0.25 - 2.35 * math.cos(a), 1.12)) for a in np.linspace(0, 2 * math.pi, 25)]
    f.add(Tube(band, [rf(0.22 * hs)] * 25), k=0.06 * hs)
    f.sub(Ellipsoid(P((0, 0.25, 3.25)), np.array([1.0, 1.35, 0.3]) * hs, Rh), k=0.3 * hs)  # pinched crown
    bk = P((0.0, -2.05, 1.2))  # square buckle on the band at the front
    f.add(Box(bk, np.array([0.55, 0.22, 0.45]) * hs, 0.08, Rh), k=0.05)
    if not config.FDM:
        f.sub(Box(bk + Rh @ np.array([0, -0.22, 0]) * hs, np.array([0.3, 0.12, 0.22]) * hs, 0.04, Rh), k=0.03)
    # ---- clay pipe from the right corner of the mouth: stem down and out, bowl turned up
    pm = P((-0.65, -2.25, -1.55))
    p1 = pm + Rh @ np.array([-0.6, -0.9, -0.55]) * hs
    p2 = p1 + Rh @ np.array([-0.35, -0.7, -0.2]) * hs
    f.add(Tube([pm, p1, p2], [config.fdm_pick(0.34, 0.5)] * 3), k=0.08)
    bowl_a = p2 + np.array([0, 0, -0.1])
    bowl_b = bowl_a + np.array([0, -0.1, 0.95])
    f.add(Cone(bowl_a, bowl_b, config.fdm_pick(0.45, 0.55), config.fdm_pick(0.55, 0.62)), k=0.1)
    if not config.FDM:
        f.sub(Cone(bowl_b - np.array([0, 0, 0.25]), bowl_b + np.array([0, 0, 0.3]), 0.2), k=0.04)
    # ---- coat details: collar, cuffs, two rows of buttons, skirt hem
    chest = J["chest"]
    col = [J["neck"] + side_c * 1.35 * s * math.sin(a) + fwd_c * 1.15 * s * math.cos(a) - up_c * 0.15 * s
           for a in np.linspace(-2.3, 2.3, 15)]
    f.add(Tube(col, [config.fdm_pick(0.42, 0.55)] * 15), k=0.12)  # turned-down collar roll
    for sx in (-1, 1):
        for j in range(3):
            q = f.surface_point(chest - up_c * (0.6 + 0.9 * j) * s, fwd_c + side_c * sx * 0.32, t_max=6.0)
            if q is not None:
                f.add(Sphere(q, rf(0.27)), k=0.04)  # buttons
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        cu = wr + (el - wr) * 0.22
        f.add(Cone(wr + (el - wr) * 0.06, cu, 0.66 * s * config.fdm_pick(1.15, 1.25)), k=0.08)  # turned-back cuffs
    # ---- leather apron: lying on the thighs from the waist to the knees, then hanging over the knees
    kn_mid = (J[("knee", -1)] + J[("knee", 1)]) / 2
    hip_mid = (J[("hip", -1)] + J[("hip", 1)]) / 2
    waist = pel + up_p * 1.6 * s + Rp @ np.array([0, -2.35, 0]) * s
    lap0, lap1 = hip_mid + np.array([0, -0.9, 0.95]), kn_mid + np.array([0, -0.1, 0.95])
    t_ap = config.fdm_pick(0.36, 0.52)
    segs = [(waist + np.array([0, 0, -0.2]), lap0, 1.75), (lap0, lap1, 2.05),
            (lap1 + np.array([0, -0.15, 0]), kn_mid + np.array([0, -1.05, -2.6]), 2.15)]
    for a, b, w in segs:
        Ma = _frame(b - a, up=(0, -0.3, 1.0))
        L = float(np.linalg.norm(b - a)) / 2 + 0.25
        f.add(Box((a + b) / 2, np.array([w, L, t_ap]), 0.14, Ma), k=0.25)
    a, b, w = segs[-1]
    Ma = _frame(b - a, up=(0, -0.3, 1.0))
    hem = [b + Ma[:, 0] * x + Ma[:, 1] * 0.2 for x in np.linspace(-2.0, 2.0, 9)]
    f.add(Tube(hem, [config.fdm_pick(0.3, 0.45)] * 9), k=0.08)
    if not config.FDM:
        for x in (-1.75, 1.75):  # stitched edge seams down the hanging part
            f.sub(Cone(a + Ma[:, 0] * x + Ma[:, 2] * 0.3, b + Ma[:, 0] * x + Ma[:, 2] * 0.3 - Ma[:, 1] * 0.3, 0.06), k=0.03)
    # coat lapels: two ridges from the collar down to the waist
    for sx in (-1, 1):
        pts = []
        for t in np.linspace(0.0, 1.0, 5):
            o = J["neck"] - up_c * (0.5 + 3.2 * t) * s + side_c * sx * (0.55 + 0.9 * t) * s
            q = f.surface_point(o - fwd_c * 0.5 + up_c * 0.0 - fwd_c * 0.0 + (J["chest"] - J["neck"]) * 0.0, fwd_c, t_max=5.0)
            if q is not None:
                pts.append(q)
        if len(pts) >= 2:
            f.add(Tube(pts, [config.fdm_pick(0.26, 0.4)] * len(pts)), k=0.08)
    # coat tails hanging down the back of the stump
    for sx in (-1, 1):
        q0 = pel + np.array([sx * 0.85, 1.75, 0.5])
        q1 = np.array([sx0 + sx * 0.85, sy0 + STUMP_R + 0.2, Z(STUMP_TOP - 0.1)])
        q2 = np.array([sx0 + sx * 1.0, sy0 + STUMP_R + 0.45, Z(STUMP_TOP - 2.6)])
        for a, b, w in ((q0, q1, 0.8), (q1, q2, 0.78)):
            Mt = _frame(b - a, up=(0, 1.0, 0.3))
            f.add(Box((a + b) / 2, np.array([w, float(np.linalg.norm(b - a)) / 2 + 0.25, config.fdm_pick(0.3, 0.5)]), 0.14, Mt), k=0.2)
        f.add(Sphere(q2 + np.array([0, 0.05, 0.1]), rf(0.3)), k=0.08)  # button at the tail
    belt = [waist + Rp @ np.array([3.1 * math.sin(a), 2.35 * (1 - math.cos(a)), 0]) * s for a in np.linspace(-1.9, 1.9, 13)]
    f.add(Tube(belt, [rf(0.24)] * 13), k=0.08)  # apron tie
    # ---- shoe buckles on his own shoes; stocking ribs on resin
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        t = J[("toe", sx)]
        t = _n(np.array([t[0], t[1], 0.0]))
        q = np.array([an[0], an[1], H + 0.95]) + t * 0.95
        Mb = _frame(t)
        f.add(Box(q, np.array([0.55, 0.42, 0.3]), 0.12, Mb @ rot_matrix(-30, 0, 0)), k=config.fdm_pick(0.12, 0.2))
        kn = J[("knee", sx)]
        f.add(Torus(kn + (an - kn) * 0.12, _n(an - kn), 0.62 * s * 0.95 + 0.05, rf(0.24)), k=0.06)  # breeches band
    # ---- the shoe on his knee, sole up, with a buckle
    f.add(Ellipsoid(shoe_c, (0.85, 1.75, 0.62), Ms), k=0.15)
    f.add(Ellipsoid(shoe_c - shoe_f * 1.05 + Ms[:, 2] * 0.05, (0.8, 0.75, 0.68), Ms), k=0.15)  # heel counter
    f.add(Box(shoe_c - Ms[:, 2] * 0.62 + shoe_f * 0.2, np.array([0.74, 1.6, 0.22]), 0.12, Ms), k=0.12)  # sole (up)
    f.add(Box(shoe_c - Ms[:, 2] * 0.7 - shoe_f * 1.15, np.array([0.65, 0.45, 0.2]), 0.1, Ms), k=0.08)  # heel block
    if not config.FDM:
        f.sub(Ellipsoid(shoe_c + Ms[:, 2] * 0.55 - shoe_f * 0.55, (0.5, 0.7, 0.3), Ms), k=0.06)  # opening
        for j in range(5):  # nail heads round the sole
            f.add(Sphere(shoe_c - Ms[:, 2] * 0.74 + shoe_f * (-0.8 + 0.5 * j) + Ms[:, 0] * 0.6, 0.12), k=0.02)
    # ---- hands: the left fist round the heel, the right with the hammer
    hax = _n(np.array([0.1, 0.0, 1.0]))
    for op, q, k in sum(fist_ops(hold + Ms[:, 0] * 0.3, -Ms[:, 0], (0.6, 0.3, 0.6), s=s * config.fdm_pick(1.1, 1.25),
                                 rh=0.5), []):
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", 1)], hold + Ms[:, 0] * 0.3 + np.array([0.3, 0.1, 0.2]), config.fdm_pick(0.42, 0.56), config.fdm_pick(0.38, 0.52)), k=0.2)
    g = np.asarray(pose["hand"][-1], float)
    hax = _n(np.array([-0.25, -0.55, 0.8]))
    for op, q, k in sum(fist_ops(g, hax, (-1.0, 0.2, 0.2), s=s * config.fdm_pick(1.1, 1.25),
                                 rh=config.fdm_pick(config.r_haft(0.3), 0.6)), []):
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", -1)], g, config.fdm_pick(0.42, 0.56), config.fdm_pick(0.38, 0.52)), k=0.2)
    if config.FDM:
        for sx in (-1, 1):
            f.add(Cone(J[("elbow", sx)], J[("wrist", sx)], 0.62, 0.56), k=0.2)
    h0, h1 = g - hax * 1.0, g + hax * 2.4
    f.add(Cone(h0, h1, config.fdm_pick(config.r_haft(0.3), 0.6)), k=0.05)  # hammer handle
    hd_dir = _n(np.cross(hax, (1.0, 0, 0)))  # head across the handle, face toward the shoe
    hd_dir = hd_dir if hd_dir[1] < 0 else -hd_dir
    f.add(Cone(h1 - hd_dir * 0.6, h1 + hd_dir * 1.0, 0.5, 0.42), k=0.08)
    f.add(Cone(h1 + hd_dir * 1.0, h1 + hd_dir * 1.35, 0.58), k=0.05)  # striking face
    f.add(Cone(h1 - hd_dir * 0.6, h1 - hd_dir * 1.3 - hax * 0.3, 0.42, config.fdm_pick(rf(0.2), 0.5)), k=0.06)  # wedge peen
    # clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(np.max(np.asarray(crown_c)[2] + 1.55 * hs) - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- ground: stump, mushroom, crock of gold, coins, shamrocks, awl
    gops = []
    sb = np.array([sx0, sy0, H])
    st = sb + np.array([0, 0, STUMP_TOP])
    gops.append(("add", Cone(sb + np.array([0, 0, 0.1]), st - np.array([0, 0, 0.3]), STUMP_R + 0.35, STUMP_R), 0.2))
    gops.append(("add", Cone(st - np.array([0, 0, 0.6]), st - np.array([0, 0, 0.3]), STUMP_R - 0.05, STUMP_R - 0.25), 0.2))
    for j in range(16):  # bark furrows
        a = 2 * math.pi * j / 16 + rng.uniform(-0.1, 0.1)
        u = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("sub", Cone(sb + u * (STUMP_R + 0.45) + np.array([0, 0, 0.4]), st + u * (STUMP_R + 0.05) - np.array([0, 0, 0.6]), 0.1), 0.04))
    for j in range(5):  # root flares
        a = 2 * math.pi * (j + 0.3) / 5
        u = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("add", Cone(sb + u * 2.2 + np.array([0, 0, 1.2]), sb + u * 4.3 + np.array([0, 0, 0.1]), 0.75, 0.35), 0.4))
    # crock of gold at his right front
    ck = np.array([-6.4, -3.6, H])
    gops.append(("add", Ellipsoid(ck + np.array([0, 0, 1.7]), (2.25, 2.25, 1.95)), 0.1))  # pot belly
    gops.append(("add", Torus(ck + np.array([0, 0, 3.35]), (0, 0, 1.0), 1.75, config.fdm_pick(0.32, 0.5)), 0.12))  # rim
    gops.append(("sub", Cone(ck + np.array([0, 0, 3.35]), ck + np.array([0, 0, 4.4]), 1.3), 0.08))
    gops.append(("add", Ellipsoid(ck + np.array([0, 0, 3.25]), (1.6, 1.6, 0.9)), 0.2))  # heap of gold
    for _ in range(14):  # coins on the heap
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.0, 1.35)
        q = ck + np.array([r * math.cos(a), r * math.sin(a), 3.25 + 0.88 * math.sqrt(max(0.0, 1 - (r / 1.6) ** 2))])
        nrm = _n(np.array([math.cos(a) * r * 0.5, math.sin(a) * r * 0.5, 1.0]) + rng.normal(size=3) * 0.25)
        gops.append(("add", Ellipsoid(q, (0.55, 0.55, config.fdm_pick(0.3, 0.5)), _frame(np.cross(nrm, (1.0, 0, 0)), up=nrm)), 0.08))
    # coins spilling over the rim and down to the grass
    spill = [(0.9, 1.3, 2.9), (1.6, 2.05, 2.0), (2.15, 2.55, 0.9), (2.7, 3.1, 0.25), (3.6, 2.4, 0.2), (2.0, 3.9, 0.2)]
    for (ox, oy, oz) in spill:
        q = ck + np.array([ox, -oy * 0.35 + 0.0, oz]) if oz > 0.5 else ck + np.array([ox, -oy, oz])
        nrm = _n(rng.normal(size=3) * 0.35 + np.array([0, 0, 1.0]))
        gops.append(("add", Ellipsoid(q, (0.55, 0.55, config.fdm_pick(0.3, 0.5)), _frame(np.cross(nrm, (1.0, 0, 0)), up=nrm)), 0.1))
    # mushroom at the stump foot
    mb = np.array([3.4, 4.7, H])
    gops.append(("add", Cone(mb, mb + np.array([0.1, 0, 1.5]), config.fdm_pick(0.45, 0.6), config.fdm_pick(0.38, 0.55)), 0.1))
    gops.append(("add", Ellipsoid(mb + np.array([0.1, 0, 1.6]), (0.95, 0.95, config.fdm_pick(0.45, 0.55))), 0.15))
    # shamrocks: clumps of three heart-shaped leaflets on short stems
    for (cx, cy, rot) in ((5.8, -4.6, 0.3), (-2.0, -7.6, 1.2), (7.2, 1.6, 2.0), (-7.4, 2.2, 0.7), (1.6, -8.0, 2.6)):
        for k2 in range(config.fdm_pick(3, 2)):
            c = np.array([cx + 0.9 * math.cos(rot + 2.1 * k2), cy + 0.9 * math.sin(rot + 2.1 * k2), H + 0.2 + 0.15 * k2])
            gops.append(("add", Cone(np.array([c[0], c[1], H + 0.1]), c, config.fdm_pick(rf(0.2), 0.5)), 0.05))
            for i in range(3):
                a = rot + k2 + 2 * math.pi * i / 3
                u = np.array([math.cos(a), math.sin(a), 0.0])
                Ml = _frame(u)
                for sg in (-1, 1):  # two lobes make the heart
                    gops.append(("add", Ellipsoid(c + u * 0.62 + Ml[:, 0] * sg * 0.26 + np.array([0, 0, 0.05]),
                                                  (0.4, 0.52, config.fdm_pick(0.33, 0.55)), Ml @ rot_matrix(8, 0, sg * 18)), 0.12))
    # cobbler's awl dropped by his right foot
    aw = np.array([-3.6, -6.0, H + 0.45])
    ad = _n(np.array([1.0, -0.35, 0.0]))
    gops.append(("add", Ellipsoid(aw, (1.05, 0.45, 0.45), _frame(ad) @ rot_matrix(0, 0, 90)), 0.1))  # handle
    gops.append(("add", Cone(aw + ad * 0.9, aw + ad * 2.5 + np.array([0, 0, -0.2]), config.fdm_pick(rf(0.2), 0.5),
                             config.fdm_pick(rf(0.15), 0.45)), 0.05))
    ground = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    # growth rings on the stump top (resin)
    if not config.FDM:
        Zt = st[2]
        rr = np.sqrt((Xg - sx0) ** 2 + (Yg - sy0) ** 2)
        ring = 0.06 * np.sin(rr * 2 * math.pi / 0.55) * np.clip(1 - np.abs(np.broadcast_to(Zg2, ground.d.shape) - Zt) / 0.25, 0, 1) * (rr < STUMP_R - 0.4)
        ground.d = (ground.d + ring).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the hat above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leprechaun.py",
#  "items": [
#   {"id": "detail:leprechaun", "name": "Leprechaun", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/leprechaun.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["beard", "buckled shoes", "coat", "cocked hat", "hooked nose"],
#     "gear": ["awl", "clay pipe", "cobbler's hammer", "crock of gold", "leather apron", "shoe"],
#     "origin": ["irish"],
#     "pose": ["seated on a stump, mending a shoe"],
#     "race": ["leprechaun"],
#     "role": ["trickster"]}}
#  ]}
# ///
