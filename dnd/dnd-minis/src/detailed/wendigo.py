"""Wendigo, Medium, 25 mm base: a starved, impossibly gaunt hunter of the winter woods, stalking forward
on long digitigrade legs through the snow, stooped and towering, its hollow chest showing every rib,
arms far too long ending in long hooked claws, and for a head a bare deer skull crowned with branching
antlers.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), drawn out thin: long arms
(arm_mul 1.3), stretched legs, a sunken belly, ribs, a ridge of vertebrae down the stooped back and sharp
shoulder blades. Hands: long, spread clawed fingers (`ghoul._hand`). Legs: digitigrade with a high hock
and cloven hooves. Head: a deer skull: a narrow cranium, a long tapering snout with exposed teeth, deep
empty eye sockets, and two antlers each with a main beam and three tines. Skin: tight, leathery,
patched with ragged fur at the shoulders.

Base (earth): a snowy forest floor with drifts, a broken stump and scattered gnawed bones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.parts import bone_ops
from detailed.undead import Tube

META = {"name": "Wendigo", "diam": 25.0, "size": "M", "height": 26.0, "color": (150, 142, 128)}
TAGS = {"category": "monster", "race": "wendigo", "creature_type": "monstrosity", "role": "hunter",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["deer skull", "antlers", "emaciated", "ribs", "claws", "hooves", "digitigrade"], "pose": "stalking, claws spread"}
HEAD_TOP = None


def _antler(f, root, beam, rf):
    """Main beam through `beam` control points, with three tines branching up from it."""
    f.add(Tube(beam, [0.55, 0.48, 0.4, 0.32, rf(0.24)]), k=0.12)
    for i, (ln, tilt) in enumerate(((1.6, 0.2), (1.9, 0.0), (1.3, -0.15))):
        p = beam[i + 1]
        d = _n(beam[i + 2] - beam[i])
        tine = _n(np.array([0, 0, 1.0]) + d * tilt - d * 0.2)
        f.add(Tube([p, p + tine * ln * 0.55 + d * 0.15, p + tine * ln], [0.34, 0.28, rf(0.22)]), k=0.08)


def build(seed=3301):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (0.0, 1.8, Z(12.2)), "pelvis_rot": (10, 0, 6), "chest_rot": (34, 0, 8),
            "head_rot": (-40, 0, -10), "span_mul": 1.0, "head_scale": 0.8, "arm_mul": 1.3, "leg_mul": 1.12,
            "ankle": {-1: (-2.2, 4.6, Z(3.2)), 1: (2.2, -1.6, Z(3.2))},
            "toe": {-1: (-0.1, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-6.6, -3.6, Z(10.6)), 1: (5.8, -5.0, Z(13.6))},
            "elbow_pole": {-1: (-1.0, 0.6, 0.0), 1: (1.0, 0.4, 0.0)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.8, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.86)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        hoof = np.array([an[0], an[1], Z(0.55)]) + tf * 1.4
        ops.append(("add", Cone(an, hoof, 0.6, 0.5), 0.2))  # long metatarsus to the hoof
        for sg in (-1, 1):  # cloven hoof
            side = np.cross(tf, (0, 0, 1.0)) * sg * 0.32
            ops.append(("add", Cone(hoof + side, hoof + side + tf * 0.9 - np.array([0, 0, 0.15]), 0.42, 0.3), 0.08))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops)
    skin = Noise3(1.2, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.06 * skin(Xb, Yb, Zb)).astype(np.float32)
    # ribs, vertebrae, shoulder blades
    chest = J["chest"]
    fwd_c, up_c, sd_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0]), Rc @ np.array([1.0, 0, 0])
    for i in range(5):
        z = 1.2 - 0.55 * i
        for sx in (-1, 1):
            pts = []
            for a in np.linspace(0.15, 1.35, 6):
                d = _n(sd_c * sx * math.sin(a) + fwd_c * math.cos(a))
                tp = f.surface_point(chest + up_c * z * s, d, t_max=5.0)
                if tp is not None:
                    pts.append(tp - d * 0.08)
            if len(pts) >= 3:
                f.add(Tube(pts, [rf(0.3)] * len(pts)), k=0.1)
    for i in range(7):
        q = J["neck"] - up_c * (0.4 + 1.1 * i) * s
        tp = f.surface_point(q, -fwd_c, t_max=5.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.4)), k=0.12)  # vertebrae
    for sx in (-1, 1):
        q = chest + up_c * 0.8 * s + sd_c * sx * 1.3 * s
        tp = f.surface_point(q, -fwd_c, t_max=5.0)
        if tp is not None:
            f.add(Ellipsoid(tp, np.array([0.9, 0.35, 1.2]), Rc), k=0.3)  # shoulder blades
    # ragged fur on the shoulders
    for _ in range(14):
        a = rng.uniform(0, 2 * math.pi)
        d = _n(-fwd_c * 0.7 + sd_c * math.cos(a) + up_c * (0.6 + 0.4 * math.sin(a)))
        tp = f.surface_point(chest + up_c * 1.2 * s, d, t_max=6.0)
        if tp is not None:
            f.add(Cone(tp - d * 0.1, tp + d * 0.3 - up_c * 0.9, 0.38, rf(0.22)), k=0.12)
    # clawed hands
    for sx, palm in ((-1, np.array([0.2, -0.3, -1.0])), (1, np.array([0, -0.5, -0.8]))):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), palm, s=1.25, spread=30.0, curl=26.0, talon=1.5)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # deer skull head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(Cone(J["neck"], P((0, 0.6, -1.0)), 1.0 * s, 0.9 * hs), k=0.4)  # thin neck
    f.add(E((0, 0.6, 0.4), (1.6, 2.0, 1.6)), k=0.3)  # cranium
    f.add(Cone(P((0, -0.8, -0.2)), P((0, -4.6, -1.2)), 1.15 * hs, 0.5 * hs), k=0.4)  # snout
    f.add(Cone(P((0, -0.4, -1.3)), P((0, -4.0, -1.8)), 0.7 * hs, 0.35 * hs), k=0.3)  # lower jaw
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.95, -0.9, 0.35)), 0.6 * hs), k=0.08)  # empty eye sockets
        f.add(Cone(P((sx * 0.2, -1.4, 0.95)), P((sx * 1.35, -0.9, 0.85)), rf(0.3), rf(0.3)), k=0.1)  # brow ridge
        for j in range(4):  # exposed teeth
            y = -1.8 - 0.6 * j
            f.add(Cone(P((sx * 0.35, y, -1.25 + 0.05 * j)), P((sx * 0.35, y - 0.05, -1.65 + 0.05 * j)), rf(0.26), rf(0.2)), k=0.02)
        f.sub(Ellipsoid(P((sx * 0.3, -4.2, -0.8)), np.array([0.25, 0.55, 0.2]) * hs, Rh), k=0.04)  # nasal opening
        root = P((sx * 1.0, 0.3, 1.6))
        beam = [root, P((sx * 2.0, 0.6, 3.0)), P((sx * 3.2, 1.6, 4.0)), P((sx * 3.8, 3.0, 5.6)), P((sx * 3.6, 3.4, 7.4))]
        _antler(f, root, beam, rf)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.6, 2.0))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # snowy floor: drifts, a broken stump, bones
    snow = crust_fn(seed + 3, amp=0.18, crack=0.0, cell=1.4)
    bark = crust_fn(seed + 4, amp=0.15, crack=0.08, cell=0.6)
    gops = []
    for c, e in (((-5.0, 6.0), (4.0, 2.6, 0.9)), ((6.0, -2.0), (3.2, 4.0, 0.8)), ((-2.0, -7.6), (4.0, 2.0, 0.6))):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H), e), snow, 0.25), 0.4))  # drifts
    sc = np.array([7.2, 5.4, H])
    gops.append(("add", Displace(Cone(sc, sc + np.array([0, 0, 4.2]), 1.6, 1.3), bark, 0.2), 0.3))  # stump
    for a in range(6):  # splintered top
        d = np.array([math.cos(a), math.sin(a), 0])
        gops.append(("add", Cone(sc + np.array([0, 0, 4.0]) + d * 0.9, sc + np.array([0, 0, 5.2 + (a % 3) * 0.5]) + d * 0.8, 0.45, rf(0.24)), 0.1))
    gops.append(("add", Cone(sc + np.array([0.8, -0.6, 0.3]), sc + np.array([2.6, -1.8, 0.2]), 0.6, 0.4), 0.3))  # root
    gops += bone_ops(np.array([-8.6, -2.0, H + 0.5]), np.array([-5.4, -4.4, H + 0.5]), r=0.42, knob=0.72)
    gops += bone_ops(np.array([1.4, 8.8, H + 0.5]), np.array([4.0, 9.6, H + 0.5]), r=0.36, knob=0.6)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the skull above the base top (antlers excluded)."""
    return HEAD_TOP
