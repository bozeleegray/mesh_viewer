"""Djinni, Large, 50 mm base: a noble genie of the elemental plane of air, a muscular giant whose body
below the waist becomes a whirling column of wind spiralling down to a sandy floor, the right hand
raising a great scimitar overhead, the left arm flung out with the palm open to summon a whirlwind.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`) scaled to Large (1.85), bare-
chested and broad, with pectorals, abdominal blocks, serratus, deltoids, biceps, triceps and forearm flexors.
Below the waist: a knotted sash with fluttering ends, the hips dissolving into cloud, then a billowing,
noise-displaced funnel with cloud puffs and loose flat wind streamers, fanning at its foot into a dust cloud
in spiral arms. Head: an expressive brow (one raised), forehead creases, a combed beard (`bodyfur.LockFur`), a
moustache with curled tips, a turban of crossing wraps with fold creases, a jewel in a setting, a plume and a
trailing tail. Arms: arm bands, wrist cuffs. Scimitar: the Bandit Captain's, scaled up, the flat to the front.
A small whirlwind spins up off the open palm.

Base (earth): deep rippled dunes and a toppled oil lamp with a wisp of smoke from its spout.

Engraved HP 161 (SRD 5.1 Djinni).

Conventions: millimetres, Z up, the djinni faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bandit_captain import scimitar_ops
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.bodyfur import LockFur
from detailed.canine import FurRegion, fur_pass
from detailed.human import arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Djinni", "diam": 50.0, "size": "L", "height": 50.0, "color": (110, 150, 190)}
TAGS = {"category": "monster", "race": "djinni", "creature_type": "elemental", "role": "noble",
        "weapons": ["scimitar", "whirlwind"], "gear": ["scimitar", "turban", "sash", "arm bands", "lamp"],
        "armor": "none", "features": ["vortex tail", "beard", "turban", "jewel"], "pose": "scimitar raised, summoning a whirlwind"}
HEAD_TOP = None


def _fz(ax):
    """Rotation whose local Z axis is ax."""
    z = _n(ax)
    x = _n(np.cross((0, 0, 1) if abs(z[2]) < 0.9 else (1, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def build(seed=1611):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.85, "pelvis": (0.0, 1.0, Z(21.0)), "pelvis_rot": (0, 0, -8), "chest_rot": (-6, 0, -6),
            "head_rot": (2, 0, 14), "span_mul": 1.1, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 1.0, Z(8.0)), 1: (2.0, 1.0, Z(8.0))},
            "hand": {-1: (-9.0, 0.0, Z(50.0)), 1: (15.5, -6.5, Z(34.5))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.4), 1: (0.6, 0.4, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.2, chest_mul=1.18)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ua = _n(el - sh)
        ops += [("add", Ellipsoid(sh + (el - sh) * 0.45 + _n(np.cross(ua, (1, 0, 0))) * 0.35 * s, np.array([0.75, 0.75, 1.35]) * s, _fz(ua)), 0.4),  # biceps
                ("add", Ellipsoid(sh + (el - sh) * 0.4 - _n(np.cross(ua, (1, 0, 0))) * 0.4 * s, np.array([0.7, 0.7, 1.45]) * s, _fz(ua)), 0.4),  # triceps
                ("add", Ellipsoid(sh + Rc @ np.array([sx * 0.25, 0, 0.1]) * s, np.array([1.2, 1.15, 1.35]) * s, _fz(ua)), 0.5),  # deltoid
                ("add", Ellipsoid(el + (wr - el) * 0.25, np.array([0.75, 0.75, 1.3]) * s, _fz(wr - el)), 0.35)]  # forearm flexors
        ops += [("add", Ellipsoid(Pc((sx * 1.5, -1.45, 0.75)), np.array([1.45, 0.75, 1.05]) * s, Rc @ rot_matrix(0, sx * 8, 0)), 0.5),  # pectorals
                ("add", Ellipsoid(Pc((sx * 2.55, -0.75, -0.9)), np.array([0.6, 0.6, 1.3]) * s, Rc @ rot_matrix(0, 0, sx * 20)), 0.4)]  # serratus
        for r_ in range(3):  # the abdominal blocks
            ops.append(("add", Ellipsoid(Pc((sx * 0.62, -1.7, -1.1 - 0.85 * r_)), np.array([0.55, 0.35, 0.4]) * s, Rc), 0.25))
    # ---- the vortex tail: a loose, billowing column of cloud and wind, streamers and puffs fanning out at the base
    top_c = Pp((0, 0, -0.2))
    bot = np.array([1.5, 2.0, Z(0.8)])
    nv = Noise3(1.8, seed + 4)
    ops.append(("add", Displace(Cone(top_c, bot + np.array([0, 0, 1.4]), 3.0 * s, 1.3), lambda X, Y, Z_: 0.95 * nv(X, Y, Z_ * 0.45), 0.95), 1.0))
    nb = Noise3(1.2, seed + 5)
    T = config.fdm_pick(0.7, 1.0)
    for b in range(5):  # loose wind streamers: flat ribbons spiralling down, each over part of the column
        t0, t1 = rng.uniform(0.0, 0.35), rng.uniform(0.65, 1.0)
        ph = b * 2 * math.pi / 5 + rng.uniform(-0.3, 0.3)
        pts = []
        for t in np.linspace(t0, t1, 34):
            a = ph + 2 * math.pi * 1.1 * t
            c = top_c + (bot - top_c) * t
            r = (3.4 * s) * (1 - t) + 2.0 * t + 0.6 * math.sin(5 * t + b)
            pts.append(c + np.array([r * math.cos(a), r * math.sin(a), 0.0]))
        for i in range(33):
            w = 1.05 * math.sin(math.pi * (i + 0.5) / 33) + 0.3
            tg = pts[i + 1] - pts[i]
            side = _n(np.array([0, 0, 1.0]) - _n(tg) * _n(tg)[2])  # the ribbon lies along the column's surface
            ops.append(("add", FlatCone(pts[i], pts[i + 1], w, w * 0.95, T, side=side, rr=0.3), 0.3))
    for j in range(30):  # cloud puffs clinging to the column, bigger towards the base
        t = rng.uniform(0.05, 1.0)
        a = rng.uniform(0, 2 * math.pi)
        c = top_c + (bot - top_c) * t
        r = (3.0 * s) * (1 - t) + 1.3 * t
        q = c + np.array([math.cos(a), math.sin(a), 0.0]) * r * 0.9
        rr = 1.3 + 1.1 * math.sin(math.pi * min(1.0, t * 1.3))
        ops.append(("add", Displace(Ellipsoid(q, (rr * 1.2, rr, rr * 0.85)), lambda X, Y, Z_, rr=rr: 0.25 * rr * nb(X, Y, Z_), 0.25 * rr), 0.5))
    for j in range(16):  # the hips dissolving into billowing cloud under the sash
        a = 2 * math.pi * j / 16 + rng.uniform(-0.15, 0.15)
        zz = rng.uniform(-1.8, 0.6)
        q = Pp((3.0 * math.cos(a), 2.2 * math.sin(a), zz))
        rr = rng.uniform(1.6, 2.3)
        ops.append(("add", Displace(Ellipsoid(q, (rr * 1.15, rr, rr * 0.9)), lambda X, Y, Z_, rr=rr: 0.25 * rr * nb(X, Y, Z_), 0.25 * rr), 0.6))
    for j in range(7):  # dust cloud fanning out over the sand from the foot of the column in spiral arms
        a = 2 * math.pi * j / 7 + rng.uniform(-0.2, 0.2)
        for i in range(7):
            u = i / 6
            rr_ = 1.8 + 7.5 * u
            aa = a + 1.1 * u
            q = np.array([bot[0] + rr_ * math.cos(aa), bot[1] + rr_ * math.sin(aa), Z(0.25 + 0.8 * (1 - u))])
            r_ = 1.5 - 0.75 * u
            ops.append(("add", Displace(Ellipsoid(q, (r_ * 1.5, r_, r_ * 0.6), rot_matrix(0, 0, math.degrees(aa) + 90)),
                                        lambda X, Y, Z_, r_=r_: 0.25 * r_ * nb(X, Y, Z_), 0.25 * r_), 0.6))
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.05)
    ops += hb
    det = list(hd)
    # ---- right fist raising the scimitar overhead; left hand open, palm up
    hR = J[("hand", -1)]
    sax = _n(np.array([0.5, -0.35, 0.8]))
    fb, fd = fist_ops(hR, -sax, _n(hR - J[("elbow", -1)]), s=1.65, rh=config.r_haft(0.55))
    ops += fb
    det += fd
    sc = scimitar_ops(hR, sax, np.array([0.15, -1.0, 0.1]), 12.0, 2.0)  # the broad flat to the front
    hL = J[("hand", 1)]
    ops += open_hand_ops(hL, _n(hL - J[("elbow", 1)]), np.array([0, 0, 1.0]), s=1.65, spread=1.4)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(62.0)), h)
    f.apply_ops(ops + sc)
    for op, p, k in det:
        f.apply(p, op, k)
    hs = J["hs"]
    Rh = J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: an expressive brow (one raised in proud disdain), forehead creases; a combed beard; moustache
    for sx, lift in ((-1, 0.0), (1, 0.18)):
        f.add(Ellipsoid(P((sx * 0.58, -1.95, 0.5 + lift)), np.array([0.62, 0.28, 0.17]) * hs, Rh @ rot_matrix(0, sx * (8 + 40 * lift), 0)), k=0.25)
    for j in range(2):
        f.sub(Cone(P((-0.55, -2.0, 1.0 + 0.25 * j)), P((0.55, -2.0, 1.05 + 0.25 * j)), 0.06 * hs * 1.5), k=0.04)  # forehead creases
    f.add(E((0, -1.3, -2.1), (1.3, 1.0, 1.0)), k=0.5)  # full beard
    f.add(Cone(P((0, -1.6, -2.8)), P((0, -1.5, -4.0)), rf(0.7 * hs), rf(0.4 * hs)), k=0.3)  # pointed beard
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.1, -2.35, -1.25)), P((sx * 1.0, -2.05, -1.55)), rf(0.28 * hs), rf(0.18 * hs)), k=0.1)  # moustache
        f.add(Cone(P((sx * 1.0, -2.05, -1.55)), P((sx * 1.25, -1.85, -1.3)), rf(0.18 * hs), rf(0.15 * hs)), k=0.06)  # its curled tips
    fur_pass(f, [LockFur([(P((0, -1.4, -1.6)), P((0, -1.5, -3.9)), 1.4 * hs)], Rh @ np.array([0, -0.15, -1.0]), 0.3, 0.6, 0.08, seed + 9)],
             FurRegion([], (0, 0, -1), 0.3, 2.0, 0.0, seed + 10))  # combed beard strands
    # ---- turban: crossing wraps with fold creases, a jewel in a setting with a plume, a tail of cloth trailing behind
    for j in range(6):
        z = 1.05 + 0.48 * j
        tilt = 14.0 * (1 if j % 2 else -1)
        f.add(Torus(P((0, 0.2, z)), Rh @ rot_matrix(tilt, 0, 0) @ np.array([0, 0, 1.0]), (2.1 - 0.1 * j) * hs, rf(0.5 * hs)), k=0.3)
    f.add(E((0, 0.2, 2.6), (1.9, 2.0, 1.4)), k=0.4)
    for j in range(5):  # fold creases between the wraps
        a = math.radians(-60 + 30 * j)
        o = P((0, 0.2, 2.0))
        d = Rh @ np.array([math.sin(a), -math.cos(a), 0.15])
        tp = f.surface_point(o, d, t_max=6.0)
        if tp is not None:
            f.sub(Cone(tp + Rh @ np.array([0, 0, 0.9]), tp - Rh @ np.array([0, 0, 0.8]), 0.09), k=0.05)
    jw = P((0, -2.15, 1.7))
    f.add(Ellipsoid(jw, np.array([0.75, 0.3, 0.85]) * hs, Rh), k=0.1)  # the setting
    f.add(Sphere(jw + Rh @ np.array([0, -0.2, 0]) * hs, rf(0.45 * hs)), k=0.04)  # the jewel
    f.apply_ops(bezier_tube_ops(P((0, -1.95, 2.3)), P((0.3, -1.7, 4.2)), P((1.0, 0.2, 5.3)), rf(0.45 * hs), rf(0.3), n=8, k=0.15))  # plume
    tl = [P((0.9, 1.6, 1.4)), P((1.3, 2.4, 0.2)), P((1.6, 2.6, -1.6)), P((1.9, 2.4, -3.2)), P((2.0, 2.1, -4.5))]
    for i in range(4):  # the turban's tail
        side = _n(np.cross(tl[i + 1] - tl[i], Rh @ np.array([0, 1.0, 0])))
        f.add(FlatCone(tl[i], tl[i + 1], 0.75 * hs - 0.05 * i, 0.7 * hs - 0.05 * i, config.fdm_pick(0.7, 1.0), side=side, rr=0.3), k=0.15)
    # ---- sash, arm bands, wrist cuffs
    f.add(Torus(Pp((0, 0, 1.2)), J["Rp"] @ np.array([0, 0, 1.0]), 3.0 * s, rf(0.75)), k=0.3)
    kn = Pp((1.6, -2.75, 1.1))
    f.add(Ellipsoid(kn, (1.1, 0.8, 0.9)), k=0.2)  # the sash knot
    for dx, ln in ((-0.3, 4.2), (0.5, 3.4)):  # its ends, fluttering in the wind
        e = [kn, kn + np.array([dx + 0.6, -0.8, -1.6]), kn + np.array([dx + 1.6, -0.6, -ln + 0.4]), kn + np.array([dx + 2.4, -1.2, -ln])]
        for i in range(3):
            f.add(FlatCone(e[i], e[i + 1], 0.8 - 0.1 * i, 0.75 - 0.1 * i, config.fdm_pick(0.7, 1.0), side=np.cross(e[i + 1] - e[i], (0, 1.0, 0)), rr=0.3), k=0.12)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        f.add(Torus(sh + (el - sh) * 0.55, el - sh, 1.15 * s, rf(0.32)), k=0.08)
        f.add(Cone(wr - (wr - el) * 0.2, wr - (wr - el) * 0.02, 0.9 * s, 0.85 * s), k=0.1)
    # ---- a small whirlwind spinning up off the open palm
    w0 = hL + np.array([0, 0, 0.6])
    f.add(Cone(hL, w0 + np.array([0, 0, 0.6]), 0.55, 0.45), k=0.2)  # the whirl's root on the palm
    for b in range(2):
        pts = [w0 + np.array([(0.4 + 0.45 * t) * math.cos(2 * math.pi * 2 * t + b * math.pi), (0.4 + 0.45 * t) * math.sin(2 * math.pi * 2 * t + b * math.pi), 4.0 * t])
               for t in np.linspace(0, 1, 18)]
        for i in range(17):
            f.add(Cone(pts[i], pts[i + 1], rf(0.38), rf(0.38)), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=12.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- desert floor: deep dunes with rippled flanks and crisp crests, a toppled oil lamp
    nd = Noise3(3.0, seed + 12)
    gops = []
    for (cx, cy, ang, ln, wd, ht) in ((-13.5, 9.0, 35, 9.0, 4.0, 2.6), (14.0, 10.0, -40, 8.0, 3.6, 2.3), (16.0, -6.0, 80, 7.0, 3.0, 2.0)):
        Rd = rot_matrix(0, 0, ang)
        c = np.array([cx, cy, Z(-0.4)])
        ripple = lambda X, Y, Z_, Rd=Rd, c=c: 0.07 * np.sin(5.0 * ((X - c[0]) * Rd[0, 1] + (Y - c[1]) * Rd[1, 1]) + 1.5 * nd(X, Y, Z_))  # noqa: E731
        gops.append(("add", Displace(Ellipsoid(c, (ln, wd, ht), Rd), ripple, 0.08), 0.8))
    lc = np.array([-11.0, -10.5, Z(1.05)])
    la = _n(np.array([1.0, -0.4, 0.0]))
    Rl = rot_matrix(0, 0, math.degrees(math.atan2(la[1], la[0])))
    gops += [("add", Ellipsoid(lc, (2.1, 1.3, 1.05), Rl), 0.0),  # the lamp's body
             ("add", Torus(lc + np.array([0, 0, 0.15]), (0, 0, 1), 1.55, 0.18), 0.05),  # a band round its belly
             ("add", Cone(lc + la * 1.7, lc + la * 3.9 + np.array([0, 0, 0.55]), 0.55, 0.3), 0.25),  # long spout
             ("add", Torus(lc + la * 3.9 + np.array([0, 0, 0.55]), la, 0.3, 0.12), 0.05),  # its lip
             ("add", Torus(lc - la * 2.2 + np.array([0, 0, 0.35]), np.cross(la, (0, 0, 1)), 0.75, config.fdm_pick(0.24, 0.5)), 0.1),  # handle
             ("add", Cone(lc + np.array([0, 0, 0.8]), lc + np.array([0, 0, 1.35]), 0.75, 0.45), 0.1),  # lid
             ("add", Sphere(lc + np.array([0, 0, 1.6]), 0.35), 0.05),  # finial
             ("add", Cone(lc + np.array([0, 0, -0.9]), lc + np.array([0, 0, -0.5]), 0.9, 0.8), 0.15)]  # foot
    for j in range(8):  # chased ornament round the body
        a = 2 * math.pi * j / 8
        gops.append(("sub", Sphere(lc + Rl @ np.array([1.75 * math.cos(a), 1.08 * math.sin(a), 0.5]), 0.16), 0.03))
    sp = lc + la * 3.9 + np.array([0, 0, 0.6])
    gops += bezier_tube_ops(sp, sp + np.array([0.6, -0.6, 1.4]), sp + np.array([0.0, -0.4, 2.8]), rf(0.45), rf(0.3), n=7, k=0.1)  # a wisp of smoke from the spout
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the turban above the base top (plume and scimitar excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/djinni.py",
#  "items": [
#   {"id": "detail:djinni", "name": "Djinni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/djinni.jpg", "hp": 161, "armor_class": 17, "challenge": 11.0, "stat_block": "Djinni (SRD 5.1)", "engraved": "HP 161",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["lightning", "slashing", "thunder"],
#     "environment": ["coast", "desert", "plane-of-air"],
#     "features": ["beard", "jewel", "turban", "vortex tail"],
#     "gear": ["arm bands", "lamp", "sash", "scimitar", "turban"],
#     "immunity": ["lightning", "thunder"],
#     "pose": ["scimitar raised, summoning a whirlwind"],
#     "race": ["djinni"],
#     "role": ["noble"],
#     "weapons": ["scimitar", "whirlwind"]}}
#  ]}
# ///
