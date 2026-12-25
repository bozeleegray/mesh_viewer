"""Ghast, Medium, 25 mm base: a bloated, rotting ghoul-lord loping on all fours over the floor of a
charnel pit beside a half-eaten corpse, its swollen belly sagging nearly to the ground, a long, flat tongue
lolling from a lipless snarl of fangs, both long-clawed hands splayed on the bones as it lunges, the reek
of the grave pooled round its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) in a crouched,
four-limbed lope: the arms planted forward, the legs bent under it. Gaunt limbs with a grossly distended,
sagging belly marked with stretch marks, and a hunched, knobbly spine. Hands and feet: long, hooked claws
(`ghoul._hand`, longer talons). Head: low and thrust forward, ghoulish and elongated, with the muzzle and
jaw drawn forward, deep sunken sockets with pinpoint eyes, sunken cheeks, nasal slits, long pointed ears,
and a lipless snarl of long jagged fangs round a gaping mouth. A long, flat, prehensile tongue lolls out
and curls. Hide: blotchy, sloughing noise with large open sores, eaten back to raw, striated muscle inside
puffy, ragged rims.

Base (rocky): a charnel pit floor with a broken rim of heaped stones along the back. A half-eaten corpse
(gnawed ribs, spine, pelvis, a severed arm, a skull) lies in a spreading pool of gore with clots. Low grave
mist is pooled round the ghast's hands and feet, among skulls and long bones.

Engraved HP 36 (SRD 5.1 Ghast).

Conventions: millimetres, Z up, the ghast faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, rib_ops, skull_ops

META = {"name": "Ghast", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 156, 128)}
TAGS = {"category": "monster", "race": "ghast", "creature_type": "undead", "role": "ghoul-lord",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["bloated belly", "long tongue", "fangs", "claws", "sores"], "pose": "loping on all fours"}
HEAD_TOP = None


def build(seed=1036):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 3.6, Z(8.6)), "pelvis_rot": (52, 0, 6), "chest_rot": (30, 0, -4),
            "head_rot": (-62, 0, 12), "span_mul": 0.92, "head_scale": 1.0,
            "ankle": {-1: (-2.6, 5.0, Z(1.6)), 1: (2.8, 3.0, Z(1.6))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.6, -1.0, 0.0)},
            "hand": {-1: (-3.6, -6.6, Z(1.6)), 1: (3.2, -5.6, Z(2.6))},
            "elbow_pole": {-1: (-1.0, 0.6, 0.2), 1: (1.0, 0.6, 0.2)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=0.4, chest_mul=0.9)
    belly_c = J["pelvis"] + Rp @ np.array([0, -1.8, 2.4]) * s + np.array([0, 0, -0.9])
    ops.append(("add", Ellipsoid(belly_c, np.array([3.1, 2.9, 2.6]) * s, Rp), 0.8))  # a grossly swollen belly
    ops.append(("add", Ellipsoid(belly_c + np.array([0, 0, -0.8]), np.array([2.5, 2.4, 1.5]) * s, Rp), 0.9))  # sagging low, nearly dragging
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.8, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.82)
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.0)
    ops += hb
    det += hd
    hops = OpList()
    for sx in (-1, 1):
        _hand(hops, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)] + np.array([0, -0.6, 0])), np.array([0, 0, -1.0]), s=1.1, spread=34.0, curl=30.0, talon=1.65)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        _hand(hops, an, _n(tf + np.array([0, 0, -0.6])), np.array([0, 0, -1.0]), s=0.95, spread=26.0, curl=24.0, talon=1.4)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    f.apply_ops(ops)
    # blotchy, sloughing hide with open sores
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1, n2 = Noise3(1.4, seed), Noise3(0.4, seed + 1)
    f.d[band] = (f.d[band] + 0.07 * n1(Xb, Yb, Zb) + 0.03 * n2(Xb, Yb, Zb)).astype(np.float32)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    for _ in range(9):  # large open sores, the flesh eaten back to raw, striated muscle
        d = _n(rng.normal(size=3) + np.array([0, 0, 0.4]))
        tp = f.surface_point(J["chest"], d, t_max=6.0)
        if tp is None:
            continue
        rr = rng.uniform(0.6, 0.9)
        f.sub(Sphere(tp, rr), k=0.15)
        mx = _n(np.cross(d, rng.normal(size=3)))
        my = np.cross(d, mx)
        for j in range(7):  # a puffy, ragged rim of swollen flesh
            a = 2 * math.pi * j / 7 + rng.uniform(-0.3, 0.3)
            f.add(Sphere(tp + (mx * math.cos(a) + my * math.sin(a)) * rr * 0.95, rng.uniform(0.32, 0.42) * config.fdm_pick(1.0, 1.3)), k=0.12)
        f.add(Ellipsoid(tp - d * rr * 0.6, (rr * 0.7, rr * 0.45, 0.3), np.stack([mx, my, d], 1)), k=0.2)  # raw muscle bulging in the hole
        for j in (-1, 1):  # its fibres
            q = tp - d * rr * 0.35 + my * j * rr * 0.22
            f.add(Cone(q - mx * rr * 0.55, q + mx * rr * 0.55, config.fdm_pick(0.16, 0.28), config.fdm_pick(0.16, 0.28)), k=0.12)
    if not config.FDM:  # stretch marks across the distended belly
        for j in range(6):
            a = -0.8 + 0.32 * j
            dv = _n(Rp @ np.array([math.sin(a), -math.cos(a) * 0.6, -0.8]))
            tp = f.surface_point(belly_c, dv, t_max=6.0)
            if tp is not None:
                tg = _n(np.cross(dv, Rp @ np.array([1.0, 0, 0])))
                f.sub(Cone(tp - tg * 0.7, tp + tg * 0.7, 0.09, 0.09), k=0.05)
    # knobbly hunched spine
    for j in range(9):
        t = j / 8
        o = J["chest"] + (J["pelvis"] - J["chest"]) * t
        d = _n(Rc @ np.array([0, 1.0, 0.6]))
        tp = f.surface_point(o, d, t_max=6.0)
        if tp is not None:
            f.add(Sphere(tp, 0.45), k=0.15)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: sunken eyes, wide jaw of jagged fangs, long lolling tongue
    # a ghoulish, elongated face: the muzzle and jaw drawn forward, deep sunken sockets, sunken cheeks,
    # a nose rotted to slits, and a lipless snarl baring long jagged fangs round a gaping mouth
    f.add(E((0, -2.5, -1.2), (0.95, 0.95, 0.85)), k=0.35)  # muzzle drawn forward
    f.add(E((0, -2.0, -2.5), (1.1, 1.15, 0.6)), k=0.3)  # long jaw, hanging open
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.62, -2.2, 0.05)), np.array([0.5, 0.55, 0.48]) * hs, Rh), k=0.1)  # deep sockets
        f.add(Sphere(P((sx * 0.6, -1.95, 0.05)), 0.2 * hs), k=0.03)  # a pinpoint eye deep inside
        f.sub(E((sx * 1.05, -1.6, -0.95), (0.4, 0.6, 0.5)), k=0.25)  # sunken cheeks
        f.add(Cone(P((sx * 1.9, 0.2, 0.2)), P((sx * 3.0, 1.1, 1.2)), rf(0.38), rf(0.28)), k=0.12)  # long pointed ears
        f.sub(E((sx * 0.18, -2.95, -0.55), (0.1, 0.22, 0.14)), k=0.04)  # nasal slits
    f.sub(E((0, -2.8, -1.75), (0.8, 0.75, 0.55)), k=0.1)  # gaping, lipless mouth
    for j in range(8):  # long jagged upper and lower fangs
        x = -0.9 + 0.257 * j
        ln = 0.55 + 0.25 * (j in (1, 6))
        f.add(Cone(P((x, -2.95 + 0.1 * abs(x), -1.15)), P((x + rng.uniform(-0.1, 0.1), -3.0 + 0.1 * abs(x), -1.15 - ln)), rf(0.36), rf(0.27)), k=0.03)
        f.add(Cone(P((x * 0.92, -2.8 + 0.1 * abs(x), -2.35)), P((x * 0.92, -2.85 + 0.1 * abs(x), -2.35 + ln * 0.8)), rf(0.34), rf(0.27)), k=0.03)
    # the tongue: long, flat and prehensile, lolling out of the mouth and curling on the bones below
    t0 = P((0, -2.3, -1.9))
    tpts = [t0, P((0.1, -3.6, -2.4)), P((0.4, -3.9, -4.2)), P((0.9, -3.4, -5.6)), P((1.5, -2.8, -5.4)), P((1.6, -2.6, -4.7))]
    tw, tt = config.fdm_pick(0.62, 0.7), config.fdm_pick(0.34, 0.6)
    from detailed.membrane import polyline
    tl = polyline(tpts)
    prev = None
    for i, u in enumerate(np.linspace(0, 1, 20)):
        q = tl(u)
        if prev is not None:
            zz = _n(q - prev)
            xx = _n(np.cross(zz, Rh @ np.array([0, 0, 1.0])) + np.array([1e-6, 0, 0]))
            w = tw * (1 - 0.45 * u)
            f.add(Ellipsoid((q + prev) / 2, (w, tt, np.linalg.norm(q - prev) * 0.5 + 0.35), np.stack([xx, np.cross(zz, xx), zz], 1)), k=0.15 if i == 1 else 0.1)
        prev = q
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- charnel pit floor: skulls, long bones, ribs
    gops = []
    # the edge of the charnel pit: a broken rim of heaped stones along the back
    erng = np.random.default_rng(seed + 4)
    for j in range(9):
        a = math.radians(55 + 70 * j / 8)
        q = np.array([9.3 * math.cos(a), 9.3 * math.sin(a), Z(0.3)])
        gops.append(("add", Ellipsoid(q, erng.uniform(0.9, 1.4, 3) * np.array([1, 1, 1.3]), rot_matrix(*erng.uniform(-25, 25, 3))), 0.4))
    # a half-eaten corpse: ribs gnawed open, the spine, a pelvis, a severed arm and a skull with flesh still on it
    cc = np.array([7.2, 0.8, Z(0.5)])
    Rcr = rot_matrix(90, 0, 80)
    for j in range(4):
        gops += rib_ops(cc + rot_matrix(0, 0, 80) @ np.array([0.0, -1.0 + 0.7 * j, -0.4]), Rcr, 1.9 - 0.15 * j, 0.2, 2.6, r=config.fdm_pick(0.36, 0.52))
    gops += bone_ops(cc + np.array([0.2, -2.4, 0.0]), cc + np.array([-0.3, 3.4, 0.0]), r=0.45, knob=0.6)  # spine
    gops.append(("add", Ellipsoid(cc + np.array([0.3, 4.2, 0.0]), (1.6, 0.9, 0.6)), 0.2))  # pelvis
    gops.append(("add", Ellipsoid(cc + np.array([0.6, 0.5, -0.1]), (1.8, 2.4, 0.55)), 0.4))  # what flesh is left
    gops += bone_ops(cc + np.array([-1.6, -1.5, 0.0]), cc + np.array([-4.8, -2.8, 0.0]), r=0.4, knob=0.6)  # severed arm
    gops += skull_ops(cc + np.array([0.0, -3.8, 0.5]), yaw=100.0, pitch=-15.0, scale=0.85)
    # gore: a spreading pool with clots and gobbets round the kill
    for j in range(8):
        a = erng.uniform(0, 2 * math.pi)
        q = cc + np.array([erng.uniform(0.5, 3.0) * math.cos(a), erng.uniform(0.5, 3.5) * math.sin(a), -0.5])
        gops.append(("add", Ellipsoid(q, (erng.uniform(0.9, 1.6), erng.uniform(0.7, 1.3), 0.28)), 0.4))
    for j in range(6):
        q = cc + np.array([erng.uniform(-3, 3), erng.uniform(-4, 4), -0.1])
        gops.append(("add", Sphere(q, erng.uniform(0.35, 0.5)), 0.1))
    # the reek of the grave: low, clinging mist pooled round its hands and feet
    for c_ in (J[("hand", -1)], J[("hand", 1)], J[("ankle", -1)], J[("ankle", 1)]):
        for j in range(4):
            a = erng.uniform(0, 2 * math.pi)
            q = np.array([c_[0] + 0.9 * math.cos(a), c_[1] + 0.9 * math.sin(a), Z(0.2)])
            gops.append(("add", Ellipsoid(q, (erng.uniform(1.0, 1.6), erng.uniform(0.8, 1.3), 0.45)), 0.6))
    for c, yaw in (((5.0, -8.5), 40.0), ((-7.5, 4.0), -120.0)):
        gops += skull_ops(np.array([c[0], c[1], Z(0.95)]), yaw=yaw, pitch=-12.0, scale=0.85)
    for a, b in (((-8.0, -4.0), (-4.0, -8.0)), ((5.0, 6.0), (9.0, 2.0)), ((-2.0, 8.0), (2.5, 9.0))):
        gops += bone_ops(np.array([a[0], a[1], Z(0.35)]), np.array([b[0], b[1], Z(0.35)]), r=0.42, knob=0.7)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def Torus_(c, n, R, r):
    from detailed.folk import Torus
    return Torus(c, n, R, r)


def measure_height(m):
    """Top of the head above the base top (stench wisps excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghast.py",
#  "items": [
#   {"id": "detail:ghast", "name": "Ghast", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/ghast.jpg", "hp": 36, "armor_class": 13, "challenge": 2.0, "stat_block": "Ghast (SRD 5.1)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "arctic", "caves", "desert", "forest", "grassland", "hills", "mountain", "ruins", "sewer", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban"],
#     "features": ["bloated belly", "claws", "fangs", "long tongue", "sores"],
#     "immunity": ["poison"],
#     "pose": ["loping on all fours"],
#     "race": ["ghast"],
#     "resistance": ["necrotic"],
#     "role": ["ghoul-lord"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
