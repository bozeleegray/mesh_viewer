"""Vrock, Large, 50 mm base: a vulture-headed demon landing on a heap of bones, great ragged feathered
wings raised, the long bare neck craned forward, the hooked beak open in a screech, the clawed hands and
taloned feet raking out.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) scaled to Large: gaunt and
sinewy, hunched, feathered on the back and thighs (`bodyfur.LockFur`) and bare and warty elsewhere. Head: the
Griffon's raptor head (`griffon.eagle_head_ops`) on a long, bare, S-curved neck ringed with wrinkles, rising out of
a shaggy collar of overlapping feather blades. Wings: re-jointed from the Griffon's to spread wide with the broad
side to the front, the primaries ragged and torn (`_ragged_wing_ops`). Hands: long clawed hands (`ghoul._hand`);
feet: the Griffon's talons (`griffon.talon_ops`), scaled up and curled round the bones.

Base (rocky): a heap of bones and skulls piled under its feet, strays and a broken spear.

Engraved HP 104 (SRD 5.1 Vrock).

Conventions: millimetres, Z up, the vrock faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, OpList, Prim, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, FurRegion, _n, fur_pass
from detailed.bodyfur import LockFur
from detailed.mummy import Band
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.griffon import eagle_head_ops, talon_ops
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bone_ops, skull_ops

META = {"name": "Vrock", "diam": 50.0, "size": "L", "height": 50.0, "color": (110, 96, 84)}
TAGS = {"category": "monster", "race": "vrock", "creature_type": "fiend", "role": "skirmisher",
        "weapons": ["beak", "talons", "claws"], "gear": ["bones", "broken spear"], "armor": "none",
        "features": ["vulture head", "feathered wings", "long neck", "talons", "feather ruff"], "pose": "landing, wings raised"}
HEAD_TOP = None
WS = 1.55  # wing / head / talon scale from the Griffon's 25 mm frame


def _scaled(ops, c, k):
    """Scale ops built around the origin by k and move them to c."""
    out = []
    for op, p, kk in ops:
        out.append((op, _Scaled(p, k, c), kk * k))
    return out



def _ragged_wing_ops(sx, rng):
    """The Griffon's feathered wing re-jointed to spread wide and half raised, its primaries ragged: uneven
    lengths, some torn short, gaps between them, notched tips. Built around the shoulder at the origin."""
    z = lambda x, y, zz: np.array([sx * x, y, zz])  # noqa: E731
    el, wr, hd = z(2.7, 1.4, 1.7), z(5.2, 1.0, 3.3), z(7.3, 0.5, 4.6)
    span = _n(hd - wr)
    back0 = _n(np.array([0.0, 0.5, -0.87]))  # the feathers hang down and back from the arm, broad side to the front
    back = _n(back0 - span * (back0 @ span))
    nrm = _n(np.cross(span, back))
    ops = [("add", Cone(np.zeros(3), el, 0.62, 0.48), 0.3), ("add", Cone(el, wr, 0.48, 0.38), 0.2), ("add", Cone(wr, hd, 0.38, 0.28), 0.15)]
    hh = config.fdm_pick(0.2, 0.3)
    for i in range(10):  # primaries: uneven, a few torn short, splayed with gaps
        t = i / 9
        root = hd + (wr - hd) * t * 0.9
        ph = math.radians(4 + 72 * t + rng.uniform(-4, 4))
        d = _n(span * math.cos(ph) + back * math.sin(ph))
        L = (4.3 - 1.2 * t) * (rng.uniform(0.55, 0.75) if i in (2, 6) else rng.uniform(0.9, 1.08))
        ops.append(("add", Band(root + d * L * 0.5 + nrm * 0.05 * i, nrm, L * 0.5, 0.42, hh, side=d), 0.05))
    for i in range(8):  # secondaries along the forearm
        t = i / 7
        root = wr + (el - wr) * t
        d = _n(back - span * 0.15)
        L = (3.3 - 0.4 * t) * rng.uniform(0.85, 1.05)
        ops.append(("add", Band(root + d * L * 0.5 - nrm * 0.04 * i, nrm, L * 0.5, 0.5, hh, side=d), 0.05))
    for i in range(3):  # tertials by the body
        root = el * (1 - i / 3)
        d = _n(back + np.array([0, 0, -0.3]))
        ops.append(("add", Band(root + d * 1.2, nrm, 1.3, 0.55, hh, side=d), 0.05))
    for a, b in ((np.zeros(3), el), (el, wr), (wr, hd)):  # coverts over the arm
        m = (a + b) / 2 + back * 0.8
        ops.append(("add", Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, 1.1, hh + 0.12, side=_n(b - a)), 0.3))
    for i in range(7):  # a row of greater coverts
        root = wr + (el - wr) * (i / 6)
        d = _n(back - span * 0.1)
        ops.append(("add", Band(root + d * 0.95 + nrm * 0.2, nrm, 0.95, 0.42, hh, side=d), 0.05))
    return ops


class _Scaled(Prim):
    def __init__(self, p, k, c):
        self.p, self.k, self.c = p, float(k), np.asarray(c, float)
        self.pad = getattr(p, 'pad', 0.0) * self.k

    def bbox(self):
        lo, hi = self.p.bbox()
        return self.c + np.asarray(lo) * self.k, self.c + np.asarray(hi) * self.k

    def __call__(self, X, Y, Z):
        return self.p((X - self.c[0]) / self.k, (Y - self.c[1]) / self.k, (Z - self.c[2]) / self.k) * self.k


def build(seed=1044):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.6, "pelvis": (0.0, 2.4, Z(20.6)), "pelvis_rot": (14, 0, 0), "chest_rot": (26, 0, 6),
            "head_rot": (-20, 0, 0), "span_mul": 0.95, "leg_mul": 1.0, "arm_mul": 1.15,
            "ankle": {-1: (-4.2, 5.0, Z(5.4)), 1: (4.0, -2.0, Z(5.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-11.0, -9.0, Z(23.5)), 1: (10.0, -10.0, Z(18.5))},
            "elbow_pole": {-1: (-0.8, 0.6, -0.3), 1: (0.8, 0.6, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.9)
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.85, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.9)
        an = J[("ankle", sx)]
        foot = np.array([an[0], an[1] - 0.6, an[2] - 2.4])
        ops.append(("add", Cone(an, foot, 0.85, 0.75), 0.4))  # scaly shin to the foot
        ops += _scaled(talon_ops(np.zeros(3), (0.2 * sx, -1, 0), True), foot, WS)  # toes curled, gripping the bones
    # ---- long bare neck craned forward out of a feather ruff
    neck0 = Pc((0, 0.2, 2.6))
    hc = neck0 + np.array([0, -6.6, 5.4])
    ncv = [neck0, neck0 + np.array([0, 0.9, 4.6]), neck0 + np.array([0, -4.6, 6.6]), hc + np.array([0, 1.0, -0.7])]
    npts = [(1 - t) ** 3 * ncv[0] + 3 * (1 - t) ** 2 * t * ncv[1] + 3 * (1 - t) * t * t * ncv[2] + t ** 3 * ncv[3] for t in np.linspace(0, 1, 14)]
    for i in range(13):  # the long, bare, S-curved neck rising out of the ruff
        ops.append(("add", Cone(npts[i], npts[i + 1], 1.25 - 0.4 * i / 13, 1.25 - 0.4 * (i + 1) / 13), 0.3 if i else 0.6))
    ops.append(("add", Ellipsoid(Pc((0, 0.4, 2.2)), np.array([3.4, 2.4, 1.5]) * s, J["Rc"]), 0.9))  # the ruff mass
    ops += _scaled(eagle_head_ops(np.zeros(3), rot_matrix(-12, 0, 6)), hc, WS)
    wing_ops = []
    for sx in (-1, 1):
        root = Pc((sx * 1.6, 1.6, 1.8))
        wing_ops += _scaled(_ragged_wing_ops(sx, rng), root, WS * 1.15)
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -0.2, -1.0]), s=s * 1.15, spread=24.0, curl=36.0, talon=1.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(48.0)), h)
    f.apply_ops(ops + wing_ops)
    for op, p, k in hops.ops:
        f.apply(p, op, k)
    # ---- feathers on the back and thighs (lock fur, fading out into the bare skin)
    Rc = J["Rc"]
    back_caps = [(Pc((0, 1.6, 2.0)), Pc((0, 1.8, -2.6)), 2.6 * s)]
    regs = [LockFur(back_caps, Rc @ _n(np.array([0, 0.3, -1.0])), 0.55, 0.85, 0.13, seed + 1)]
    thigh_caps = []
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        thigh_caps.append((hp, hp + (kn - hp) * 0.8, 1.9 * s))
        regs.append(LockFur([thigh_caps[-1]], _n(kn - hp), 0.5, 0.8, 0.12, seed + 2 + sx))
    fur_pass(f, regs, FurRegion([], (0, 0, -1), 0.3, 2.0, 0.0, seed + 4))
    # ---- a shaggy collar: three rings of long feather blades bristling out and down round the base of the neck
    for ring, (rad, dz, ln, n_) in enumerate(((2.4, 0.3, 2.9, 20), (2.1, 1.0, 2.5, 18), (1.7, 1.7, 2.1, 16), (1.3, 2.3, 1.7, 13))):
        for j in range(n_):  # broad, ragged feather blades lying out and down, overlapping into a collar
            a = 2 * math.pi * (j + 0.5 * ring) / n_
            q = Pc((rad * math.sin(a), 0.4 + rad * 0.75 * math.cos(a), 2.4 + dz))
            d = _n(Rc @ np.array([math.sin(a) * 0.8, math.cos(a) * 0.6, -0.9 + 0.12 * ring]))
            tang = Rc @ np.array([math.cos(a), -0.75 * math.sin(a), 0.0])
            f.add(FlatCone(q - d * 0.3, q + d * ln * rng.uniform(0.8, 1.1), 0.85, 0.3, config.fdm_pick(0.7, 1.0), side=tang, rr=0.25), k=0.2)
    # wrinkles ringing the bare neck
    for i in range(2, 12, 2):
        tg = _n(npts[i + 1] - npts[i - 1])
        f.sub(Torus(npts[i], tg, 1.25 - 0.4 * i / 13 + 0.02, 0.1), k=0.06)
    # warts over the bare skin
    origins = [J["chest"], J["pelvis"]] + [J[(a, sx)] * 0.5 + J[(b, sx)] * 0.5 for sx in (-1, 1)
                                           for a, b in (("sh", "elbow"), ("elbow", "wrist"), ("hip", "knee"), ("knee", "ankle"))]
    for _ in range(90):
        o = origins[rng.integers(len(origins))]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is not None and tp[2] > Z(6.0):
            on_back = np.linalg.norm((tp - Pc((0, 1.6, 0))) @ Rc * np.array([1.0, 1.0, 0.45])) < 2.8 * s
            if not on_back:  # warts on the bare skin only
                f.add(Sphere(tp - d * 0.1, rf(rng.uniform(0.32, 0.55))), k=0.12)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- a heap of bones and skulls piled under its feet, a few more strewn round it, a broken spear
    gops = [("add", Ellipsoid(np.array([0.0, 1.5, Z(0.0)]), (8.5, 7.5, 2.6)), 0.0)]  # the heap's core
    for _ in range(34):  # bones piled over it at all angles
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.0, 7.0)
        c = np.array([r * math.cos(a), 1.5 + r * math.sin(a) * 0.88, Z(0.0)])
        top = 2.6 * math.sqrt(max(0.0, 1 - (r / 8.3) ** 2))
        c[2] = Z(top + 0.2)
        b = rng.uniform(0, 2 * math.pi)
        d = np.array([math.cos(b), math.sin(b), rng.uniform(-0.25, 0.25)])
        ln = rng.uniform(1.4, 2.4)
        gops += bone_ops(c - d * ln, c + d * ln, r=0.5, knob=0.85)
    for c, yaw in (((-6.0, -3.0), 30), ((5.5, 6.5), -140), ((-3.5, 7.5), 160), ((2.5, -4.5), -20)):
        rr = math.hypot(c[0], c[1] - 1.5)
        gops += skull_ops((c[0], c[1], Z(2.6 * math.sqrt(max(0.0, 1 - (rr / 8.3) ** 2)) + 1.1)), yaw=yaw, pitch=-10, scale=0.9)
    for _ in range(6):  # strays at the edge
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(12.0, 18.0)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.6)])
        b = rng.uniform(0, 2 * math.pi)
        d = np.array([math.cos(b), math.sin(b), 0.05])
        gops += bone_ops(c - d * 1.8, c + d * 1.8, r=0.55, knob=0.9)
    sp0 = np.array([12.0, -9.0, Z(0.5)])
    gops += [("add", Cone(sp0, sp0 + np.array([-6.0, -2.0, 1.4]), 0.5, 0.45), 0.05),
             ("add", Cone(sp0 + np.array([-6.0, -2.0, 1.4]), sp0 + np.array([-8.4, -2.8, 1.8]), 0.9, 0.3), 0.1)]  # spear head
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vrock.py",
#  "items": [
#   {"id": "detail:vrock", "name": "Vrock", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/vrock.jpg", "hp": 104, "armor_class": 15, "challenge": 6.0, "stat_block": "Vrock (SRD 5.1)", "engraved": "HP 104",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["feather ruff", "feathered wings", "long neck", "talons", "vulture head"],
#     "gear": ["bones", "broken spear"],
#     "immunity": ["poison"],
#     "pose": ["landing, wings raised"],
#     "race": ["vrock"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["skirmisher"],
#     "weapons": ["beak", "claws", "talons"]}}
#  ]}
# ///
