"""Solar, Large, 50 mm base: the mightiest of angels, standing on a sun-carved dais with a huge
greatsword raised high overhead in both hands, its vast feathered wings swept up and wide behind it, a
radiant halo ring behind its head and long hair streaming down its back. It wears a muscled breastplate
over a long flowing robe.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), scaled to
Large, upright with both arms raised. Armour: the Planetar's muscled breastplate, neck guard and layered
pauldrons, without tassets, over a long robe falling to the feet. Greatsword: the arming sword
(`parts.sword_ops`) scaled up through the Vrock's `_Scaled` primitive, held point-up overhead. Wings: the
Griffon's feathered wing (`griffon.feather_wing_ops`) scaled up and raised high. Halo: a ring with rays
behind the head. Hair: a long mane down the back.

Base (flagstone): a round dais carved with a sunburst of radiating grooves, on a broken stair.

Engraved HP 243 (SRD 5.1 Solar).

Conventions: millimetres, Z up, the solar faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Prim, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.griffon import feather_wing_ops
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops
from detailed.parts import sword_ops
from detailed.vrock import _scaled

META = {"name": "Solar", "diam": 50.0, "size": "L", "height": 50.0, "color": (226, 206, 150)}
TAGS = {"category": "monster", "race": "solar", "creature_type": "celestial", "role": "champion",
        "weapons": ["greatsword"], "gear": ["greatsword", "halo"], "armor": "plate",
        "features": ["feathered wings", "halo", "long hair", "breastplate", "robe", "greatsword"],
        "pose": "greatsword raised overhead"}
HEAD_TOP = None


class _Rot(Prim):
    """A primitive built round the origin, rotated by R about the origin."""

    def __init__(self, p, R):
        self.p, self.R = p, np.asarray(R, float)
        self.pad = getattr(p, "pad", 0.0)

    def bbox(self):
        lo, hi = (np.asarray(v, float) for v in self.p.bbox())
        cs = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]) @ self.R.T
        return cs.min(0), cs.max(0)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Rt = self.R.T
        return self.p(Rt[0, 0] * X + Rt[0, 1] * Y + Rt[0, 2] * Z, Rt[1, 0] * X + Rt[1, 1] * Y + Rt[1, 2] * Z,
                      Rt[2, 0] * X + Rt[2, 1] * Y + Rt[2, 2] * Z)


def build(seed=1611):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    step = Z(2.0)  # it stands on the upper step
    S = 1.75
    hands = np.array([0.0, -6.0, step + 52.0])  # both hands on the grip, high overhead
    pose = {"scale": S, "pelvis": (0.0, 1.0, step + 25.6), "pelvis_rot": (-2, 0, 0), "chest_rot": (4, 0, 0),
            "head_rot": (-12, 0, 0), "span_mul": 1.1, "head_scale": 0.95,
            "ankle": {-1: (-4.4, 1.0, step + 3.0), 1: (4.4, 1.6, step + 3.0)},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: tuple(hands + np.array([-0.9, 0, -0.9])), 1: tuple(hands + np.array([0.9, 0, 0.9]))},
            "elbow_pole": {-1: (-1.0, 0.2, 0.2), 1: (1.0, 0.2, 0.2)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.2, chest_mul=1.15)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.1, bare_forearm=False)
        # legs hidden under the long robe (left out so the knees do not poke through)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], step + 0.9]) + tf * 1.4
        ops += [("add", Ellipsoid(fc, (1.3, 2.6, 1.0), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.5),  # sabaton
                ("add", Cone(an, fc, 1.3, 1.2), 0.4)]
        fb, fd = fist_ops(J[("hand", sx)], np.array([0, 0, 1.0]), _n(np.array([sx * 1.0, 0.0, 0.0])), s=s * 0.9, rh=0.9)
        ops += fb
        det += fd
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.05)
    ops += hb
    det += hd
    # ---- greatsword raised point-up overhead
    blade = 15.0
    guard = hands + np.array([0, 0, 2.6])
    ops.append(("add", Cone(hands - np.array([0, 0, 2.8]), guard, 0.9, 0.9), 0.1))  # long two-handed grip
    ops.append(("add", Sphere(hands - np.array([0, 0, 3.0]), 1.2), 0.1))  # pommel
    sword = _scaled(sword_ops(np.zeros(3), np.array([0, 0, -1.0]), blade_len=blade / 1.75, spin=90.0), guard + np.array([0, 0, blade]), 1.75)
    # ---- wings half-raised
    wings = []
    for sx in (-1, 1):
        root = Pc((sx * 1.4, 1.8, 1.8))
        wl = [(op, p, k) for op, p, k in feather_wing_ops(sx, np.zeros(3))]
        wings += _scaled([(op, _Rot(p, rot_matrix(0, -sx * 22, 0)), k) for op, p, k in wl], root, 3.0)  # swept up
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(68.0)), h)
    f.apply_ops(ops + sword + wings)
    for op, p, k in det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(E((0, -1.95, 0.45), (1.35, 0.38, 0.3)), k=0.25)  # heavy brow
    f.add(E((0, -1.5, -1.9), (1.2, 0.8, 0.6)), k=0.3)  # strong jaw
    f.add(E((0, 0.55, 0.6), (2.1, 2.2, 2.0)), k=0.3)  # hair over the crown
    for j in range(6):  # long mane down the back
        a = P(((j - 2.5) * 0.65, 1.9, 0.0))
        b = a + np.array([0, 1.2, -8.5]) + Rc @ np.array([(j - 2.5) * 0.4, 0, 0])
        f.add(Cone(a, b, 0.75 * s * 0.6, 0.55), k=0.4)
    hc_ = P((0, 2.6, 0.6))  # halo ring with rays, behind the head
    f.add(Torus(hc_, np.array([0, 1.0, 0.0]), 4.4, 0.55), k=0.1)
    for j in range(12):
        a = 2 * math.pi * j / 12
        d = np.array([math.cos(a), 0, math.sin(a)])
        f.add(Cone(hc_ + d * 4.9, hc_ + d * 6.0, 0.5, rf(0.3)), k=0.08)
    f.add(Cone(hc_ + np.array([0, -0.2, -4.4]), P((0, 1.6, -0.6)), 0.5, 0.5), k=0.2)  # halo stem into the hair
    # ---- armour: muscled breastplate, neck guard, pauldrons, vambraces, tassets, robe, greaves
    f.add(Ellipsoid(Pc((0, -0.3, 0.3)), np.array([3.4, 2.4, 3.0]) * s, Rc), k=0.4)
    f.add(Cone(Pc((0, -2.55, 2.0)), Pc((0, -2.4, -1.8)), 0.4, 0.4), k=0.3)  # centre ridge
    f.add(Torus(Pc((0, 0.1, 3.0)), Rc @ np.array([0, 0, 1.0]), 1.6 * s, 0.5), k=0.2)  # neck guard
    for sx in (-1, 1):
        shp = J[("sh", sx)]
        for j in range(3):
            q = shp + Rc @ np.array([sx * 0.3 * j, 0, 0.8 - 0.6 * j]) * s
            f.add(Ellipsoid(q, np.array([1.7 - 0.1 * j, 1.6, 0.5]) * s, Rc @ rot_matrix(0, sx * 24, 0)), k=0.15)
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el + (wr - el) * 0.25, wr, 0.9 * s, 0.75 * s), k=0.15)
    for j in range(12):  # long flowing robe
        a = 2 * math.pi * j / 12
        d = np.array([math.sin(a), -math.cos(a), 0])
        top_ = Pp((0, 0, 0.4)) + d * 2.4 * s
        bot = np.array([J["pelvis"][0], J["pelvis"][1], step + 1.6]) + d * 6.4
        f.add(Cone(top_, bot, 1.2, 1.6 if j % 2 else 1.2), k=0.6)  # long robe to the feet
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- broken marble stair and fluted column stumps
    gops = [("add", Ellipsoid((0, 1.0, Z(1.0)), (13.0, 13.0, 1.6)), 0.0),  # round sun dais (clamped flat below)
            ("add", Box((0, 4.0, Z(0.9)), np.array([16.0, 12.0, 1.1]), 0.3), 0.0),
            ("add", Box((0, -11.0, Z(0.3)), np.array([14.0, 4.0, 0.5]), 0.3), 0.0),
            ("sub", Ellipsoid((13.0, -2.0, Z(2.4)), (5.0, 4.0, 2.0)), 0.3)]  # broken corner
    for c, hh in (((-15.0, 9.0), 6.0), ((15.0, 10.0), 3.4)):
        cc = np.array([c[0], c[1], Z(0.0)])
        gops.append(("add", Cone(cc, cc + np.array([0, 0, hh + 2.4]), 2.4, 2.3), 0.2))
        gops.append(("sub", Cone(cc + np.array([0, 0, hh + 3.9]), cc + np.array([0, 0, hh + 9.0]), 3.9, 3.9), 0.1))
        for j in range(10):
            a = 2 * math.pi * j / 10
            q = cc + np.array([2.4 * math.cos(a), 2.4 * math.sin(a), 0])
            gops.append(("sub", Cone(q, q + np.array([0, 0, hh + 1.0]), 0.32, 0.32), 0.05))
    for j in range(16):  # sunburst grooves on the dais
        a = 2 * math.pi * j / 16
        gops.append(("sub", Cone((2.5 * math.cos(a), 1.0 + 2.5 * math.sin(a), Z(3.0)), (11.5 * math.cos(a), 1.0 + 11.5 * math.sin(a), Z(3.0)), 0.35, 0.6), 0.05))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    dais = np.sqrt(Xg ** 2 + (Yg - 1.0) ** 2) < 13.2
    ground.d = np.where(dais & (np.broadcast_to(Zg, ground.d.shape) > Z(2.0) - 0.5),
                        np.maximum(ground.d, np.broadcast_to(Zg, ground.d.shape) - Z(2.0)), ground.d).astype(np.float32)
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/solar.py",
#  "items": [
#   {"id": "detail:solar", "name": "Solar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/solar.jpg", "hp": 243, "armor_class": 21, "challenge": 21.0, "stat_block": "Solar (SRD 5.1)", "engraved": "HP 243",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["celestial"],
#     "damage": ["fire", "piercing", "radiant", "slashing"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["breastplate", "feathered wings", "greatsword", "halo", "long hair", "robe"],
#     "gear": ["greatsword", "halo"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["greatsword raised overhead"],
#     "race": ["solar"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["champion"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///
