"""Wereboar (hybrid form), Medium, 25 mm base: a burly, hunched man-beast with the head of a great tusked
boar, charging forward out of a mud wallow with a heavy maul swung up over its right shoulder and its
left fist driving forward, a bristling mane down its spine, its torn clothes hanging off it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and hunched: a barrel
chest, pectorals, deltoids, biceps and heavy thighs, a sagging pig's gut, a massive neck hump running up into
the head, cloven hoof-feet. Head: the Boar's head (`boar.head_ops`, at 1.08x, with its ears and eyes and its
tusks thickened), lowered for the charge. Coat: the Boar's coarse bristle fur kit (`bugbear.StrandFur` down
the back and flanks, `LockFur` on the face, chest, arms, thighs and close on the shins, through
`canine.fur_pass`). Mane: a dense crest of bristle bundles in three rows from the nape down the spine,
raked back along it. Clothes: a ragged kilt of tatters of uneven length with frayed points, and a rope
belt. Maul: a long haft with a spiral leather grip wrap and an iron butt cap, and a wooden head bound in
three riveted iron bands with iron-shod striking faces, gripped in the right fist (`human.fist_ops`).

Base (earth): a deep mud wallow (a churned rim heaped round a hollow with a flat muddy puddle in it),
splashes thrown up round each hoof, mud clods, hoof prints and a root.

Engraved HP 78 (SRD 5.1 Wereboar).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, rot_matrix
from detailed.boar import ear_ops, eye_details, head_ops as boar_head_ops
from detailed.bugbear import LockFur, StrandFur, first_hit
from detailed.canine import _n, fur_pass
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Wereboar", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 96, 80)}
TAGS = {"category": "monster", "race": "wereboar", "creature_type": "humanoid", "role": "brute",
        "weapons": ["maul", "tusks"], "gear": ["maul", "rope belt"], "armor": "none",
        "features": ["boar head", "tusks", "bristle mane", "hooves", "lycanthrope"], "pose": "charging, maul over shoulder"}
HEAD_TOP = None


def build(seed=1078):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.09, 0.097))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 1.4, Z(11.6)), "pelvis_rot": (14, 0, 8), "chest_rot": (24, 0, 10),
            "head_rot": (-18, 0, -8), "span_mul": 1.08, "head_scale": 1.0, "leg_mul": 0.88,
            "ankle": {-1: (-2.6, -3.4, Z(1.8)), 1: (2.6, 4.6, Z(1.8))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-3.6, -0.6, Z(20.2)), 1: (2.6, -8.4, Z(14.0))},
            "elbow_pole": {-1: (-1.0, -0.4, -0.6), 1: (0.6, 0.4, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=1.0, chest_mul=1.3)
    ops += [("add", Ellipsoid(Pc((0, 1.2, 2.2)), np.array([3.0, 2.2, 2.2]) * s, Rc), 0.9),  # neck hump
            ("add", Ellipsoid(Pc((0, -1.3, -2.2)), np.array([2.9, 2.6, 2.4]) * s, Rc), 0.9),  # a heavy pig's gut
            ("add", Ellipsoid(Pc((0, -1.6, -3.6)), np.array([2.4, 2.0, 1.0]) * s, Rc), 0.7)]  # its sag over the belt
    for sx in (-1, 1):  # muscle: pectorals, deltoids, biceps, thighs
        ops += [("add", Ellipsoid(Pc((sx * 1.2, -1.9, 1.0)), np.array([1.4, 0.7, 1.0]) * s, Rc), 0.5),
                ("add", Ellipsoid(J[("sh", sx)] + np.array([sx * 0.3, 0, 0.3]), np.array([1.1, 1.1, 1.2]) * s), 0.5)]
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.25, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.25)
        sh_, el_ = J[("sh", sx)], J[("elbow", sx)]
        ops.append(("add", Ellipsoid(sh_ + (el_ - sh_) * 0.5, np.array([0.9, 0.9, 1.4]) * s, _fz(el_ - sh_)), 0.4))  # biceps
        hp_, kn_ = J[("hip", sx)], J[("knee", sx)]
        ops.append(("add", Ellipsoid(hp_ + (kn_ - hp_) * 0.45 + np.array([0, -0.4, 0]), np.array([1.2, 1.2, 1.9]) * s, _fz(kn_ - hp_)), 0.5))  # thigh
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = np.array([an[0], an[1], Z(0.7)]) + tf * 0.6
        ops.append(("add", Cone(an, fc, 1.0, 0.9), 0.3))
        for a in (-1, 1):  # cloven hooves
            ops.append(("add", Ellipsoid(fc + tf * 0.6 + sd * a * 0.45 + np.array([0, 0, -0.1]), (0.5, 0.85, 0.6),
                                         np.stack([sd, tf, np.array([0, 0, 1.0])], 1)), 0.1))
        fb, fd = fist_ops(J[("hand", sx)], _n(np.array([sx * 0.3, -0.2, 1.0])) if sx == 1 else _n(np.array([0.3, 0.7, 0.7])),
                          _n(np.array([sx * 1.0, 0.2, 0.2])), s=1.15, rh=0.5)
        ops += fb
        det += fd
    # ---- boar head, lowered for the charge
    hR = J["Rh"] @ rot_matrix(-30.0, 0.0, 0.0)
    hc = J["head"] + J["Rh"] @ np.array([0, 0.3, -0.5])
    hb, hd, info = boar_head_ops(hc, hR, s=1.08)  # a bigger head to suit the bulk
    ops += hb
    for o, p_, k_ in hd:  # bigger tusks: thicken the tusk tubes the head kit lays
        if isinstance(p_, Cone) and o == "add" and p_.ra > 0.3 and p_.ra < 0.6:
            p_.ra *= 1.3
            p_.rb *= 1.3
    det += hd
    ops.append(("add", Ellipsoid(Pc((0, 1.3, 3.4)), np.array([2.6, 2.0, 1.7]) * s, Rc), 1.0))  # the hump running up into the head
    ops.append(("add", Cone(Pc((0, 0.8, 3.0)), hc + hR @ np.array([0, 0.8, -0.2]), 2.0, 1.6), 0.9))
    # ---- maul over the right shoulder
    gh = J[("hand", -1)]
    max_ = _n(np.array([0.3, 0.7, 0.7]))
    butt = gh - max_ * 2.2
    top = gh + max_ * 7.0
    rhh = config.r_haft(0.42)
    ops.append(("add", Cone(butt, top, rhh, rhh), 0.0))
    side = _n(np.cross(max_, (1, 0, 0)))
    mh = top + max_ * 0.8
    Rm = np.stack([_n(np.cross(side, max_)), side, max_], 1)
    ops.append(("add", Box(mh, np.array([1.3, 2.2, 1.3]), 0.35, Rm), 0.15))
    for sg in (-1, 1):
        ops.append(("add", Box(mh + side * sg * 1.5, np.array([1.42, 0.32, 1.42]), 0.12, Rm), 0.05))  # iron bands
        ops.append(("add", Box(mh + side * sg * 2.1, np.array([1.38, 0.28, 1.38]), 0.2, Rm), 0.05))  # iron-shod striking faces
        for cx in (-1, 1):
            for cz in (-1, 1):
                ops.append(("add", Sphere(mh + side * sg * 1.5 + Rm @ np.array([cx * 1.42, 0, cz * 0.7]), rf(0.3)), 0.03))  # rivets
    ops.append(("add", Box(mh + max_ * 0.0, np.array([1.42, 0.3, 1.42]), 0.12, Rm), 0.05))  # centre band round the eye
    for t in np.linspace(0.0, 1.0, 26):  # a leather wrap spiralling round the grip
        a = t * 2 * math.pi * 5.0
        q = gh - max_ * 1.4 + max_ * 3.0 * t + (side * math.cos(a) + np.cross(max_, side) * math.sin(a)) * rhh
        ops.append(("add", Sphere(q, rf(0.3)), 0.03))
    ops.append(("add", Ellipsoid(butt - max_ * 0.15, (0.6, 0.6, 0.4), _fz(max_)), 0.1))  # iron butt cap
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    # ---- a coarse bristle coat (the Boar's fur kit): short on the face, coarse strands down the back,
    # locks lying down the chest, arms and legs, close on the shins
    X, Y, Zg = f.grid()
    caps = lambda a, b, r: [(np.asarray(a, float), np.asarray(b, float), r)]  # noqa: E731
    regions = [LockFur([(info["snout0"], info["snout1"], 1.3)], hR @ np.array([0, 1.0, 0.25]), 0.22, 0.4, 0.05, seed),
               LockFur([(info["brow"], info["skull"], 2.0)], hR @ np.array([0, 1.0, 0.3]), 0.3, 0.6, 0.09, seed + 1),
               StrandFur(caps(Pc((0, 1.5, 2.5)), J["pelvis"] + Rp @ np.array([0, 1.4, 0]), 3.0), Rc @ np.array([0, 0.5, -1.0]), 0.4, 1.3, 0.17, seed + 3, strand=0.26),
               LockFur(caps(Pc((0, -1.5, 1.5)), Pc((0, -1.6, -2.4)), 2.6), (0, 0.2, -1.0), 0.38, 1.1, 0.13, seed + 4)]
    for sx in (-1, 1):
        regions += [LockFur(caps(J[("sh", sx)], J[("wrist", sx)], 1.6), _n(J[("wrist", sx)] - J[("sh", sx)]), 0.32, 0.9, 0.11, seed + 5 + sx),
                    LockFur(caps(J[("hip", sx)], J[("knee", sx)], 2.0), (0, 0.1, -1.0), 0.36, 1.0, 0.12, seed + 8 + sx),
                    LockFur(caps(J[("knee", sx)], J[("ankle", sx)], 1.4), (0, 0.05, -1.0), 0.26, 0.5, 0.06, seed + 11 + sx)]
    body_fur = StrandFur([], (0, 0.6, -0.8), 0.4, 1.3, 0.14, seed + 14, strand=0.26)
    quiet = [(info["snout1"], info["snout1"] + hR @ np.array([0, 0.6, 0]), 1.0), (info["jaw0"], info["jaw1"], 0.6)]
    quiet += [(J[("hand", sx)], J[("hand", sx)] + np.array([0, 0, 0.01]), 1.4) for sx in (-1, 1)]
    quiet += [(J[("ankle", sx)], J[("ankle", sx)] - np.array([0, 0, 1.5]), 1.2) for sx in (-1, 1)]
    quiet += [(butt, top + max_ * 2.5, 1.8)]  # the maul
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.7)
    for op, p, k in det:
        f.apply(p, op, k)
    for op, p, k in ear_ops(info, hR):
        f.apply(p, op, k)
    eye_details(f, info)
    # ---- bristle mane from the crown down the spine
    br = config.fdm_pick(0.36, 0.5)
    spine_o = [hc + (Pc((0, 0.5, 3.5)) - hc) * t for t in (0.35, 0.7)] + [Pc((0, 0.3, z)) for z in np.linspace(3.2, -3.0, 16)]
    down = _n(-(Rc @ np.array([0, 0, 1.0])) + Rc @ np.array([0, 0.25, 0]))  # the lie of the crest: down the back
    for j, o in enumerate(spine_o):  # a dense crest of bristle bundles from the nape down the spine, swept back
        t = j / (len(spine_o) - 1)
        d = _n(Rc @ np.array([0, 1.0, 0.35 - 0.3 * t]))
        tp = first_hit(f, o, d, t_max=9.0)  # the first crossing: the haft passes behind the back
        if tp is None:
            continue
        for lat in (-0.4, 0.0, 0.4):  # three rows, the middle one longest
            dd = _n(down * 0.75 + d * 0.65 + rng.normal(size=3) * 0.1 + Rc @ np.array([lat * 0.6, 0, 0]))
            ln = (1.8 - 0.8 * t) * (1.0 if lat == 0 else 0.7) + rng.uniform(-0.15, 0.2)
            q0 = tp + Rc @ np.array([lat, 0, 0]) - d * 0.3
            f.add(Cone(q0, q0 + dd * ln, br + 0.08, rf(0.3)), k=0.12)
    # ---- torn rag kilt and rope belt
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + up * 0.6, up, 2.9 * s, rf(0.36)), k=0.15)
    tk = config.fdm_pick(0.42, 0.55)
    for j in range(12):  # ragged cloth: strips of uneven length flaring out, each torn into tatters of different length
        a = 2 * math.pi * j / 12 + rng.uniform(-0.1, 0.1)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        sdv = _n(np.cross(up, d))
        top_ = pel + up * 0.35 + d * 2.75 * s
        for half in (-1, 1):  # two tatters per strip
            ln = rng.uniform(2.0, 3.9)
            q0 = top_ + sdv * half * 0.4
            q1 = q0 + d * (0.7 + 0.15 * ln) - up * ln
            zz = _n(q1 - q0)
            f.add(Box((q0 + q1) / 2, np.array([0.48, tk, np.linalg.norm(q1 - q0) / 2]), tk * 0.9, np.stack([sdv, np.cross(zz, sdv), zz], 1)), k=0.12)
            f.add(Cone(q1 - zz * 0.1, q1 + zz * 0.5 + sdv * half * 0.15, tk * 0.95, rf(0.3)), k=0.08)  # a frayed point
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- a deep mud wallow: churned rim, a flat muddy puddle, splashes thrown up round the hooves, clods
    wc = np.array([1.5, 1.0])

    def puddle(X, Y, Zz):
        e = np.sqrt(((X - wc[0]) / 6.0) ** 2 + ((Y - wc[1]) / 4.6) ** 2) - 1.0
        return np.maximum(e * 4.6, np.maximum(Zz - Z(0.35), (H - 0.6) - Zz))
    gops = [("add", Ellipsoid((wc[0], wc[1], Z(-0.1)), (7.6, 6.2, 1.0)), 0.6),  # churned mud heaped round the wallow
            ("sub", Ellipsoid((wc[0], wc[1], Z(0.85)), (6.4, 5.0, 0.85)), 0.4),  # the hollow
            ("add", Func(puddle, (wc[0] - 6.0, wc[1] - 4.6, H - 0.6), (wc[0] + 6.0, wc[1] + 4.6, Z(0.35))), 0.3)]  # its flat muddy water
    for _ in range(10):  # mud clods on the churned rim
        a = rng.uniform(0, 2 * math.pi)
        c = np.array([wc[0] + 7.0 * math.cos(a), wc[1] + 5.6 * math.sin(a), Z(0.55)])
        if np.hypot(c[0], c[1]) < R_top - 1.2:
            gops.append(("add", Ellipsoid(c, (rng.uniform(0.45, 0.8), rng.uniform(0.4, 0.7), 0.4), _rz(rng.uniform(0, 180))), 0.15))
    for sx in (-1, 1):  # splashes thrown up round each hoof: a ring of tongues with droplets
        an = J[("ankle", sx)]
        c = np.array([an[0], an[1], Z(0.35)])
        for j in range(6):
            a = 2 * math.pi * j / 6 + 0.3
            dv = np.array([math.cos(a), math.sin(a), 0.0])
            q0 = c + dv * 1.4
            q1 = q0 + dv * 0.7 + np.array([0, 0, 0.55 + 0.2 * (j % 2)])
            gops += [("add", Cone(q0, q1, 0.38, rf(0.3)), 0.08), ("add", Sphere(q1 + dv * 0.15 + np.array([0, 0, 0.25]), rf(0.36)), 0.06)]
    for c in ((-5.0, -7.5), (-7.2, -4.0), (6.0, -8.0)):  # hoof prints left in the mud
        for a in (-1, 1):
            gops.append(("sub", Ellipsoid((c[0] + a * 0.4, c[1], Z(0.1)), (0.38, 0.65, 0.35)), 0.05))
    gops.append(("add", Cone((-9.5, 4.0, Z(0.1)), (-5.0, 9.0, Z(0.3)), 0.6, 0.4), 0.3))  # root
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def _fz(z):
    z = _n(z)
    x = _n(np.cross((0.3, 0.1, 1.0) if abs(z[2]) < 0.9 else (1.0, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def _rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Top of the head above the base top (maul and ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wereboar.py",
#  "items": [
#   {"id": "detail:wereboar", "name": "Wereboar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/wereboar.jpg", "hp": 78, "armor_class": 11, "challenge": 4.0, "stat_block": "Wereboar (SRD 5.1)", "engraved": "HP 78",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["feywild", "forest", "grassland", "hills", "jungle", "shadowfell", "urban"],
#     "features": ["boar head", "bristle mane", "hooves", "lycanthrope", "tusks"],
#     "gear": ["maul", "rope belt"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["charging, maul over shoulder"],
#     "race": ["wereboar"],
#     "role": ["brute"],
#     "weapons": ["maul", "tusks"]}}
#  ]}
# ///
