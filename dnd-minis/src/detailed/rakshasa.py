"""Rakshasa, Medium, 25 mm base: a fiend with the head of a tiger, dressed as a noble in rich robes,
standing in a palace chamber beside a smoking brazier, the left hand raised in a spellcasting gesture
(its hands are reversed, the palms where the backs should be), the right holding a curved dagger low.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`): tall and proud. Head: the Lion's
cat head (`lion.head_ops`), snarling, with solid rounded ears in place of the Lion's thin ear shells, a
ruff of cheek fur, bold tiger stripes displaced across the brow, cheeks, muzzle and hands (resin), and a
jeweled diadem (band, peaked setting, a large front stone, side stones). Dress: a long coat (sherwani)
falling in pipe folds to the floor with a split front, a row of buttons, a high stand collar ringed with
studs, a wide sash with hanging ends, slippers with upturned toes showing under the hem, sleeve cuffs;
brocade cords and lozenges round the hem and studded cords down the front edges. Hands: open hands set
palm-out on the backs of the wrists (`human.open_hand_ops`), the left showing palm pads and a crease;
the right grips a J-curved khanjar built as a slab outline with a mid-rib, a knobbed crossguard, a
grip and a pommel stone.

Base (flagstone): a brazier on a tripod with flames licking up from its bowl and a column of smoke
curling up from them, and a cushion with piped seams, a centre tuft and corner tassels with flaring
fringes.

Engraved HP 110 (SRD 5.1 Rakshasa).

Conventions: millimetres, Z up, the rakshasa faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.membrane import Slab
from detailed.canine import _n
from detailed.flameskull import lick
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, open_hand_ops, solve_pose, torso_ops
from detailed.lion import head_ops as cat_head_ops

META = {"name": "Rakshasa", "diam": 25.0, "size": "M", "height": 25.0, "color": (176, 120, 70)}
TAGS = {"category": "monster", "race": "rakshasa", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "dagger", "spells"], "gear": ["robes", "diadem", "sash", "brazier", "cushion"],
        "armor": "none", "features": ["tiger head", "reversed hands", "stripes", "fangs"],
        "pose": "spellcasting gesture, dagger low"}
HEAD_TOP = None


def build(seed=1100):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.09)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 0.8, Z(14.8)), "pelvis_rot": (0, 0, 6), "chest_rot": (-2, 0, 8),
            "head_rot": (-13, 0, -10), "span_mul": 1.0, "head_scale": 1.12,
            "ankle": {-1: (-1.8, 1.6, Z(1.5)), 1: (1.8, -0.6, Z(1.5))},
            "hand": {-1: (-4.4, -3.6, Z(12.6)), 1: (5.6, -3.4, Z(23.0))},
            "elbow_pole": {-1: (-0.8, 0.4, -0.6), 1: (1.0, 0.4, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.1, chest_mul=1.02)
    det = []
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.08)
    # ---- the long coat: pipe folds to the floor, split at the front
    for j in range(16):
        a = 2 * math.pi * j / 16
        if abs(a - 1.5 * math.pi) < 0.3:
            continue
        top = Pp((2.7 * math.cos(a), 2.0 * math.sin(a), 1.2))
        bot = np.array([3.9 * math.cos(a), 0.8 + 3.6 * math.sin(a), Z(0.9)])
        ops.append(("add", Cone(top, bot, 0.65, 0.85), 0.3))
    ops.append(("add", Cone(Pp((0, 0, 1.2)), np.array([0.0, 0.8, Z(1.0)]), 2.5, 3.4), 0.5))
    # slippers with upturned toes peeping out at the front split
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        c = np.array([an[0], an[1] - 1.8, Z(0.55)])
        ops += [("add", Ellipsoid(c, (0.8, 1.5, 0.55)), 0.2),
                ("add", Cone(c + np.array([0, -1.3, 0.1]), c + np.array([0, -2.1, 0.75]), 0.4, rf(0.24)), 0.15)]
    # ---- the cat head with a ruff, set on the neck
    Rh = J["Rh"]
    sh_ = 1.7  # cat-head scale
    hc = J["head"] + Rh @ np.array([0, -0.3, -0.7])
    hb, hd, he, info = cat_head_ops(hc, Rh, s=sh_, jaw_open=24.0)
    ops += hb
    det += hd  # (the Lion's thin ear shells are replaced by solid flaps below)
    P = lambda q: hc + Rh @ (np.asarray(q, float) * sh_)  # noqa: E731
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 0.95, 0.0, -0.45)), np.array([0.6, 0.7, 0.75]) * sh_, Rh), 0.5))  # cheek ruff
    # ---- hands, reversed: open left hand raised palm-out, the right gripping the dagger
    hl = J[("hand", 1)]
    fwd_l = _n(hl - J[("elbow", 1)])
    ops += open_hand_ops(hl, fwd_l, np.array([0, 1.0, 0.0]), s=1.1, spread=1.6)
    hr = J[("hand", -1)]
    dax = _n(np.array([0.2, -0.8, -0.55]))
    fb, fd = fist_ops(hr, dax, _n(hr - J[("elbow", -1)]), s=1.05, rh=0.35)
    ops += fb
    det += fd
    kside = _n(np.cross(dax, (0, 0, 1)))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.0)), h)
    f.apply_ops(ops)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- solid rounded ears with tufted tips (the Lion's thin ear shells do not survive the scale-up)
    for sx in (-1, 1):
        e0 = P((sx * 0.75, 0.25, 0.85))
        Re = Rh @ rot_matrix(0, sx * 22, 0)
        f.add(Ellipsoid(e0 + Re @ np.array([0, 0, 0.6]) * sh_, np.array([0.55, config.fdm_pick(0.32, 0.56), 0.75]) * sh_, Re), k=0.25)
        if not config.FDM:
            f.sub(Ellipsoid(e0 + Re @ np.array([0, -0.28, 0.65]) * sh_, np.array([0.3, 0.12, 0.45]) * sh_, Re), k=0.06)
    # ---- bold tiger stripes on the brow, cheeks and the backs of the hands (a soft-edged displacement band)
    if not config.FDM:
        idx = np.nonzero(np.abs(f.d) < 0.5)
        Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
        nw = Noise3(0.9, seed + 7)(Pq[:, 0], Pq[:, 1], Pq[:, 2])
        q = ((Pq - hc) @ Rh) / sh_
        near = np.clip((2.4 - np.linalg.norm(q, axis=1)) / 0.3, 0, 1)

        def ss(x):
            x = np.clip(x, 0, 1)
            return x * x * (3 - 2 * x)
        brow = ss((q[:, 2] - 0.4) / 0.3) * ss((q[:, 1] + 1.15) / 0.3) * ss((0.8 - q[:, 1]) / 0.4)
        cheek = ss((np.abs(q[:, 0]) - 0.95) / 0.25) * ss((q[:, 1] + 0.9) / 0.3) * ss((0.45 - q[:, 2]) / 0.3)
        st = near * (brow * ss((np.abs(np.sin(4.4 * q[:, 0] * (1.0 + 0.3 * (q[:, 1] + 1.0)) + 0.5 * nw)) - 0.55) / 0.3)
                     + cheek * ss((np.sin(7.0 * (0.75 * q[:, 2] - 0.65 * q[:, 1]) + 0.8 * nw) - 0.25) / 0.45))
        for c_, fw in ((hl, fwd_l), (hr, _n(hr - J[("elbow", -1)]))):  # bands across the backs of the hands and wrists
            dv = Pq - c_
            along = dv @ fw
            on = ss((1.6 - np.linalg.norm(dv - np.outer(along, fw), axis=1)) / 0.4) * ss((1.4 - np.abs(along + 0.4)) / 0.4)
            st = st + on * ss((np.sin(along * 6.5 + 0.8 * nw) - 0.3) / 0.45)
        f.d[idx] = (f.d[idx] + 0.11 * np.minimum(st, 1.0)).astype(np.float32)
    # ---- the reversed left hand: its palm (pads, creases) shows where the back should be, towards the viewer
    pn = _n(np.array([0, -1.0, 0.0]) - fwd_l * (np.array([0, -1.0, 0.0]) @ fwd_l))
    for dx, dz, rr in ((0.0, 0.2, 0.42), (-0.4, -0.25, 0.32), (0.4, -0.25, 0.32), (0.0, -0.55, 0.3)):
        sd_ = _n(np.cross(pn, fwd_l))
        q = hl + fwd_l * dz * 1.1 + sd_ * dx + pn * 0.35
        f.add(Ellipsoid(q, np.array([rr, rr, rr * 0.55]) * 1.1, np.stack([sd_, fwd_l, pn], 1)), k=0.12)  # pads
    if not config.FDM:
        f.sub(Cone(hl + pn * 0.5 - fwd_l * 0.2 - _n(np.cross(pn, fwd_l)) * 0.45, hl + pn * 0.5 + fwd_l * 0.3 + _n(np.cross(pn, fwd_l)) * 0.45, 0.06), k=0.03)  # a crease
    # ---- the jeweled diadem: a raised band on the brow, a peaked central setting with a big stone, side stones
    band_c = P((0, 0.05, 0.55))
    f.add(Torus(band_c, Rh @ np.array([0, -0.35, 1.0]), 1.12 * sh_, rf(0.38)), k=0.08)
    front = P((0, -1.05, 0.95))
    f.add(Ellipsoid(front, np.array([0.45, 0.22, 0.55]) * sh_, Rh), k=0.08)  # the peaked setting
    f.add(Cone(front + Rh @ np.array([0, 0, 0.3]) * sh_, front + Rh @ np.array([0, 0.05, 0.85]) * sh_, rf(0.3), rf(0.3)), k=0.06)  # its peak
    f.add(Sphere(front + Rh @ np.array([0, -0.18, 0.0]) * sh_, rf(0.42)), k=0.03)  # the big stone
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.85, -0.72, 0.78)), rf(0.32)), k=0.03)  # side stones
    # ---- the khanjar: a J-curved blade with a mid-rib, a jeweled hilt with a crossguard and a pommel stone
    Tb = config.fdm_pick(0.6, 1.0)
    K = lambda a_, b_: hr + dax * a_ + kside * b_  # noqa: E731  the blade's plane
    outline = [(0.9, 0.45), (2.4, 0.5), (3.6, 0.3), (4.5, -0.2), (5.0, -0.9), (4.4, -0.6), (3.4, -0.25), (2.2, -0.4), (0.9, -0.45)]
    cen = K(2.6, 0.0)
    for (a0, b0), (a1, b1) in zip(outline, outline[1:] + outline[:1]):
        f.add(Slab(cen, K(a0, b0), K(a1, b1), Tb), k=0.02)
    f.add(Cone(K(1.0, 0.0), K(3.8, -0.15), rf(0.32), rf(0.3)), k=0.06)  # mid-rib
    f.add(Cone(K(0.7, -0.8), K(0.7, 0.8), rf(0.32), rf(0.32)), k=0.05)  # crossguard
    for sb in (-0.8, 0.8):
        f.add(Sphere(K(0.7, sb), rf(0.36)), k=0.04)  # its knobs
    f.add(Cone(hr - dax * 0.9, hr + dax * 0.6, 0.38, 0.34), k=0.05)  # grip
    f.add(Sphere(hr - dax * 1.15, 0.5), k=0.05)  # pommel stone
    # ---- coat details: high stand collar, buttons, sash and its hanging ends, cuffs
    f.add(Torus(J["neck"] + np.array([0, 0, 0.3]), J["Rc"] @ np.array([0, 0, 1.0]), 1.25 * s, rf(0.42)), k=0.15)
    f.add(Cone(J["neck"] - np.array([0, 0, 0.1]), J["neck"] + np.array([0, 0, 1.0]), 1.35 * s, 1.3 * s), k=0.2)
    for j in range(6):
        f.add(Sphere(Pc((0, -2.32, 2.0 - 0.7 * j)), rf(0.22)), k=0.02)
    f.add(Torus(Pp((0, 0, 2.5)), J["Rp"] @ np.array([0, 0, 1.0]), 2.75 * s, rf(0.55)), k=0.2)
    for dx in (-0.7, 0.5):
        q = Pp((1.6 + dx, -1.9, 2.4))
        f.add(Cone(q, q + np.array([0.2, -0.4, -4.5]), rf(0.5), rf(0.42)), k=0.15)
        f.add(Sphere(q + np.array([0.2, -0.4, -4.7]), rf(0.5)), k=0.05)  # tassel knot
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        cuff = wr - (wr - el) * 0.12
        f.add(Cone(cuff, cuff - (wr - el) * 0.16, 1.0 * s, 0.95 * s), k=0.1)
    # ---- brocade: an embroidered band round the hem, studded bands down the front edges and round the collar
    for z_ in (0.55, 1.45):
        f.add(Torus(np.array([0.0, 0.8, Z(z_)]), (0, 0, 1.0), 3.85 if z_ < 1 else 3.6, rf(0.33)), k=0.15)  # hem cords
    for j in range(22):
        a = 2 * math.pi * j / 22
        if abs(((a - 1.5 * math.pi) + math.pi) % (2 * math.pi) - math.pi) < 0.3:
            continue
        o = np.array([0.0, 0.8, Z(1.0)])
        tp = f.surface_point(o, (math.cos(a), math.sin(a), 0.0), t_max=7.0)
        if tp is not None:
            f.add(Ellipsoid(tp, config.fdm_pick((0.35, 0.35, 0.3), (0.5, 0.5, 0.5))), k=0.06)  # embroidered lozenges between the cords
    for sx in (-1, 1):  # the front edges of the split
        a = 1.5 * math.pi + sx * 0.32
        prev = None
        for t in np.linspace(0.0, 1.0, 9):
            top = Pp((2.7 * math.cos(a), 2.0 * math.sin(a), 1.2))
            bot = np.array([3.9 * math.cos(a), 0.8 + 3.6 * math.sin(a), Z(0.9)])
            q = top + (bot - top) * t + np.array([math.cos(a), math.sin(a), 0]) * 0.55
            if prev is not None:
                f.add(Cone(prev, q, rf(0.32)), k=0.08)
            if 0 < t < 1:
                f.add(Sphere(q + np.array([math.cos(a), math.sin(a), 0]) * 0.2, rf(0.3)), k=0.04)
            prev = q
    for j in range(14):  # studs round the stand collar
        a = 2 * math.pi * j / 14
        o = J["neck"] + np.array([0, 0, 0.45])
        tp = f.surface_point(o, J["Rc"] @ np.array([math.cos(a), math.sin(a), 0.0]), t_max=4.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.3)), k=0.04)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- brazier on a tripod with flames, a tasselled cushion
    bc = np.array([-7.2, -4.4, Z(4.6)])
    gops = [("add", Ellipsoid(bc, (1.7, 1.7, 0.9)), 0.0),
            ("sub", Ellipsoid(bc + np.array([0, 0, 0.7]), config.fdm_pick((1.35, 1.35, 0.8), (1.15, 1.15, 0.72))), 0.1),
            ("add", Torus(bc + np.array([0, 0, 0.55]), (0, 0, 1), 1.55, config.fdm_pick(0.3, 0.5)), 0.1),
            ("add", Ellipsoid(bc + np.array([0, 0, 0.35]), (1.3, 1.3, 0.3)), 0.1)]  # coals
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0])
        gops.append(("add", Cone(bc + d * 1.0 + np.array([0, 0, -0.5]), np.array([bc[0], bc[1], Z(0.0)]) + d * 2.0, config.fdm_pick(0.32, 0.52), config.fdm_pick(0.3, 0.52)), 0.1))
    fops = []
    for j in range(5):
        a = 2 * math.pi * j / 5
        lick(fops, bc + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 0.55]), (0.1 * math.cos(a), 0.1 * math.sin(a), 1.0),
             rng.uniform(1.6, 2.6), rf(0.6), rng, curl=(0, 0.6, 1.0), fork=False, n=7)
    gops += fops
    ns = Noise3(0.8, seed + 4)
    for k_, (dz, dx, rr) in enumerate(((2.7, 0.1, 0.8), (3.35, 0.45, 0.74), (4.0, 0.95, 0.66), (4.6, 1.25, 0.58), (5.15, 1.2, 0.5))):  # smoke curling up from the flames
        q = bc + np.array([dx, -0.25 * k_, dz])
        gops.append(("add", Displace(Ellipsoid(q, (rr * 1.3, rr, rr * 0.85)), lambda X, Y, Z_, rr=rr: 0.2 * rr * ns(X, Y, Z_), 0.2 * rr), 0.3))
    gops.append(("add", Cone(bc + np.array([0.1, 0, 2.2]), bc + np.array([0.3, 0, 3.1]), rf(0.4), rf(0.5)), 0.2))
    cc = np.array([6.8, 4.6, Z(0.75)])
    gops += [("add", Box(cc, np.array([2.0, 1.8, 0.55]), 0.5, rot_matrix(0, 0, 20)), 0.0),
             ("add", Torus(cc, (0, 0, 1.0), 1.95, config.fdm_pick(0.18, 0.4)), 0.05),  # piping round the seam
             ("sub", Sphere(cc + np.array([0, 0, 0.75]), 0.28), 0.08)]  # the centre tuft
    for sx in (-1, 1):
        for sy in (-1, 1):
            corner = cc + rot_matrix(0, 0, 20) @ np.array([sx * 2.2, sy * 2.0, 0.0])
            out = _n(np.array([corner[0] - cc[0], corner[1] - cc[1], 0.0]))
            knot = corner + out * 0.35
            gops += [("add", Sphere(knot, config.fdm_pick(0.42, 0.58)), 0.1),  # tassel knot
                     ("add", Cone(knot + out * 0.15, knot + out * 0.55 + np.array([0, 0, -0.55]), config.fdm_pick(0.3, 0.5), config.fdm_pick(0.55, 0.65)), 0.08)]  # its flaring fringe
            if not config.FDM:
                for j in range(6):
                    a = 2 * math.pi * j / 6
                    e = np.array([math.cos(a), math.sin(a), 0.0]) * 0.45
                    gops.append(("sub", Cone(knot + out * 0.5 + e + np.array([0, 0, -0.1]), knot + out * 0.62 + e * 1.2 + np.array([0, 0, -0.62]), 0.06), 0.02))  # fringe strands
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (raised hand excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rakshasa.py",
#  "items": [
#   {"id": "detail:rakshasa", "name": "Rakshasa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/rakshasa.jpg", "hp": 110, "armor_class": 16, "challenge": 13.0, "stat_block": "Rakshasa (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "nine-hells", "swamp", "urban"],
#     "features": ["fangs", "reversed hands", "stripes", "tiger head"],
#     "gear": ["brazier", "cushion", "diadem", "robes", "sash"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["spellcasting gesture, dagger low"],
#     "race": ["rakshasa"],
#     "role": ["spellcaster"],
#     "vulnerability": ["piercing"],
#     "weapons": ["claws", "dagger", "spells"]}}
#  ]}
# ///
