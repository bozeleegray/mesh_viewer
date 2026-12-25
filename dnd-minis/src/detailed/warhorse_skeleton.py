"""Warhorse Skeleton, Large, 50 mm base: the animated bones of a great warhorse striding across a
battlefield grave, its right foreleg raised and its long skull lowered, still wearing the rusted remains
of its barding: a chanfron over the face, a crinet of plates down the neck, a cracked saddle and a girth
strap slung round the ribs.

Skeleton on the Horse kit's proportions (`horse.py` joint layout): a long skull with deep eye sockets,
nasal openings and a full row of teeth, and a lower jaw hanging a little open. The vertebral column
(`undead.spine_ops`) runs from the poll down the neck, along the back and into the tail. A deep ribcage
of curved ribs hangs from the thoracic spine, with a sternum keel. The pelvis has broad iliac wings, and
the scapulae lie over the ribs. The legs are long bones (`undead.long_bone_ops`): humerus, radius, cannon
and pastern in front; femur, tibia, cannon and pastern behind. The hooves are the Horse kit's
(`horse.hoof_ops`).

Base (earth): a battlefield grave with a broken lance, a shield, scattered bones and stones.

Engraved HP 22 (SRD 5.1 Warhorse Skeleton).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.horse import hoof_ops
from detailed.parts import bezier_tube_ops, bone_ops
from detailed.undead import long_bone_ops, spine_ops

META = {"name": "Warhorse Skeleton", "diam": 50.0, "size": "L", "height": 30.0, "color": (214, 204, 178)}
TAGS = {"category": "monster", "race": "warhorse skeleton", "creature_type": "undead", "role": "mount",
        "weapons": ["hooves"], "gear": ["barding", "chanfron", "saddle"], "armor": "plate",
        "features": ["skeleton", "horse skull", "ribcage", "rusted barding"], "pose": "striding, foreleg raised"}
HEAD_TOP = None


def _bez(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=1571):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.105)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 2.2
    S = lambda q: np.array([q[0] * s, y0 + q[1] * s, H + q[2] * s])  # noqa: E731
    ops = []
    # ---- column: tail tip -> sacrum -> back -> withers -> neck -> poll
    col = [S((0, 15.0, 9.0)), S((0, 12.6, 15.0)), S((0, 10.4, 18.2)), S((0, 5.0, 18.8)), S((0, -1.0, 18.6)),
           S((0, -5.6, 19.6)), S((0, -8.6, 22.6)), S((0, -10.8, 25.6)), S((0, -12.6, 27.4))]
    ops += spine_ops(col[2:], np.array([0, 0, 1.0]), r_lo=0.85, r_hi=0.55, pitch=0.95)
    ops += spine_ops(col[:3], np.array([0, 0, 1.0]), r_lo=0.5, r_hi=0.75, pitch=0.8, procs=False)  # tail
    # ---- ribcage: curved ribs hanging from the thoracic spine to a sternum keel
    for j in range(9):
        t = j / 8
        y = -6.6 + 11.4 * t
        top_z = 18.6 + 0.6 * (1 - t)
        depth = 6.6 * (1 - 0.45 * t)
        for sx in (-1, 1):
            a = S((sx * 0.5, y, top_z))
            b = S((sx * 4.0 * (1 - 0.15 * t), y + 0.6, top_z - depth * 0.5))
            c = S((sx * 0.35, y + 1.2, top_z - depth))
            ops += bezier_tube_ops(a, b, c, 0.5, 0.42, n=9, k=0.05)
    ops += bezier_tube_ops(S((0, -8.4, 13.0)), S((0, -4.0, 11.6)), S((0, 0.4, 12.0)), 0.6, 0.45, n=8, k=0.2)  # sternum
    # ---- pelvis: iliac wings and ischium
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(S((sx * 2.2, 8.6, 17.6)), np.array([1.9, 1.2, 0.5]) * s, rot_matrix(60, sx * 25, sx * 20)), 0.3))  # ilium
        ops += bone_ops(S((sx * 1.2, 9.4, 17.8)), S((sx * 1.4, 12.2, 14.8)), r=0.5, knob=0.7)  # ischium
        # scapula lying over the forward ribs
        ops.append(("add", Ellipsoid(S((sx * 3.0, -6.0, 16.8)), np.array([0.5, 1.6, 2.8]) * s, rot_matrix(-25, 0, sx * 6)), 0.4))
        ops.append(("add", Cone(S((sx * 2.4, -5.2, 19.4)), S((0, -4.8, 20.2)), 0.5 * s, 0.4 * s), 0.3))  # scapular cartilage to the withers
    # ---- legs
    hooves = {}
    for sx in (-1, 1):
        x = sx * 2.4
        sh = S((x * 1.25, -7.8, 14.2))
        el = S((x * 1.08, -6.8, 11.0))
        if sx == -1:  # right foreleg raised
            kn = S((x, -10.6, 9.4))
            fl = S((x, -9.8, 5.2))
            hc = fl + np.array([0, -0.9, -1.4]) * s
        else:
            kn = S((x, -7.6, 6.2))
            fl = S((x, -7.9, 1.75))
            hc = S((x, -8.6, 0.0))
        side = np.array([1.0, 0, 0])
        ops += long_bone_ops(sh, el, 0.75, side, top="head", bottom="condyle")  # humerus
        ops += long_bone_ops(el, kn, 0.62, side, top="plateau", bottom="knob")  # radius
        ops += long_bone_ops(kn, fl, 0.5, side, top="knob", bottom="condyle")  # cannon
        if sx == -1:
            ops += long_bone_ops(fl, hc + np.array([0, 0.3, 0.6]) * s, 0.45, side, top="none", bottom="none")
            hf = _n(hc - fl)
            ops.append(("add", Cone(hc + hf * 0.1, hc + hf * 1.2 * s, 1.0 * s, 0.8 * s), 0.12))
        else:
            ops += long_bone_ops(fl, S((x, -8.4, 1.2)), 0.45, side)
            ops += hoof_ops(hc, (0, -1.0, 0), r=s)
        hooves[("fore", sx)] = hc
        xh = sx * 2.6
        hip = S((xh * 1.1, 9.0, 16.4))
        st = S((xh * 1.15, 5.0, 11.8))
        ho = S((xh, 10.2, 6.6))
        fh = S((xh, 9.6, 1.75))
        hh = S((xh, 9.0, 0.0))
        ops += long_bone_ops(hip, st, 0.8, side, top="head", bottom="condyle")  # femur
        ops.append(("add", Sphere(st + np.array([0, -0.5, 0]) * s, 0.5 * s), 0.2))  # patella
        ops += long_bone_ops(st, ho, 0.65, side, top="plateau", bottom="knob")  # tibia
        ops.append(("add", Cone(ho, ho + np.array([0, 1.1, 0.5]) * s, 0.55 * s, 0.4 * s), 0.15))  # point of hock
        ops += long_bone_ops(ho, fh, 0.5, side, top="knob", bottom="condyle")  # hind cannon
        ops += long_bone_ops(fh, S((xh, 9.2, 1.2)), 0.45, side)
        ops += hoof_ops(hh, (0, -1.0, 0), r=s)
        hooves[("hind", sx)] = hh
    # ---- skull: long, lowered, deep sockets, nasal openings, teeth, jaw hanging open
    poll = col[-1]
    a = math.radians(62.0)
    fwd = np.array([0, -math.cos(a), -math.sin(a)])
    up = np.array([0, -math.sin(a), math.cos(a)])
    L = 9.0 * s
    Pk = lambda t, x=0.0, z=0.0: poll + fwd * L * t + np.array([x * s, 0, 0]) + up * z * s  # noqa: E731
    Rk = np.stack([np.array([1.0, 0, 0]), -fwd, up], 1)
    ops.append(("add", Ellipsoid(Pk(0.12, 0, 0.1), np.array([1.5, 1.6, 1.4]) * s, Rk), 0.3))  # cranium
    ops.append(("add", Cone(Pk(0.2, 0, 0.4), Pk(0.95, 0, 0.0), 1.05 * s, 0.7 * s), 0.5))  # face
    jaw_hinge = Pk(0.25, 0, -1.1)
    jd = _n(fwd * 0.97 - up * 0.25)
    ops.append(("add", Cone(jaw_hinge, jaw_hinge + jd * L * 0.72, 0.7 * s, 0.5 * s), 0.3))  # lower jaw
    ops.append(("add", Ellipsoid(Pk(0.32, 0, -1.0), np.array([1.25, 1.3, 0.9]) * s, Rk), 0.4))  # cheek arch
    f = field_from_ops(ops, h, pad=5.0)
    for sx in (-1, 1):
        f.sub(Ellipsoid(Pk(0.22, sx * 1.15, 0.35), np.array([0.6, 0.6, 0.6]) * s, Rk), k=0.12)  # eye socket
        f.sub(Ellipsoid(Pk(0.82, sx * 0.4, 0.45), np.array([0.25, 0.9, 0.25]) * s, Rk), k=0.08)  # nasal opening
    f.sub(Cone(Pk(0.5, 0, -0.75), Pk(1.0, 0, -0.85), 0.35 * s, 0.25 * s), k=0.08)  # gap between the jaws
    for i in range(6):  # teeth
        t = 0.55 + 0.08 * i
        for sx in (-1, 1):
            q = Pk(t, sx * 0.45, -0.55)
            f.add(Cone(q, q - up * 0.5 * s, rf(0.3), rf(0.26)), k=0.04)
    # ---- rusted barding: chanfron over the face, crinet plates down the neck, saddle and girth
    f.add(Box(Pk(0.55, 0, 0.75), np.array([0.85, 2.4, 0.3]) * s, 0.15, Rk), k=0.1)  # chanfron
    f.add(Cone(Pk(0.35, 0, 1.0), Pk(0.35, 0, 1.0) + up * 1.2 * s, 0.45, rf(0.3)), k=0.05)  # spike on the chanfron
    for j in range(5):
        t = 0.2 + 0.15 * j
        c = _bez([col[5], col[6], col[7], col[8]], t)
        d = _n(_bez([col[5], col[6], col[7], col[8]], t + 0.02) - c)
        nrm = _n(np.cross(d, (1.0, 0, 0)))
        if nrm[2] < 0:
            nrm = -nrm
        f.add(Box(c + nrm * 0.55 * s, np.array([1.6, 0.55, 0.3]) * s, 0.12, np.stack([np.array([1.0, 0, 0]), d, nrm], 1)), k=0.1)  # crinet
    sd = S((0, -0.6, 20.0))
    f.add(Ellipsoid(sd, np.array([2.4, 3.0, 0.5]) * s), k=0.3)  # cracked saddle
    f.add(Ellipsoid(sd + np.array([0, -2.4, 0.5]) * s, np.array([1.4, 0.5, 0.6]) * s), k=0.2)  # pommel
    f.sub(Box(sd + np.array([0.6, 0.4, 0.5]) * s, np.array([0.08, 2.0, 0.8]) * s, 0.0, rot_matrix(0, 0, 25)), k=0.03)  # crack
    for sx in (-1, 1):  # girth strap down round the ribs
        f.add(Cone(sd + np.array([sx * 2.2, 0.0, -0.2]) * s, S((sx * 3.5, 0.4, 14.2)), 0.42, 0.42), k=0.1)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(poll[2] + 1.6 * s - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- battlefield grave: a broken lance, a shield, scattered bones, stones
    gops = [("add", Ellipsoid((2.0, 2.0, H - 0.4), (12.0, 6.0, 1.2), rot_matrix(0, 0, 15)), 0.8)]  # grave mound
    gops.append(("add", Cone((-18.0, 6.0, H + 0.4), (-6.0, 14.0, H + 0.5), 0.6, 0.55), 0.1))  # broken lance
    gops.append(("add", Cone((-6.0, 14.0, H + 0.5), (-5.0, 14.6, H + 0.6), 0.65, 0.3), 0.05))  # splintered end
    gops.append(("add", Ellipsoid((14.0, -12.0, H + 0.4), (3.2, 2.6, 0.5), rot_matrix(12, -8, 30)), 0.2))  # fallen shield
    gops.append(("add", Sphere((14.0, -12.0, H + 1.0), 0.8), 0.2))  # shield boss
    for _ in range(4):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(14.0, 21.0)
        c = np.array([r * math.cos(a), r * math.sin(a), H + 0.4])
        d = np.array([math.cos(a + 1.3), math.sin(a + 1.3), 0.0])
        gops += bone_ops(c - d * 1.8, c + d * 1.8, r=0.45, knob=0.8)
    for c, r in (((-16.0, -10.0), 1.3), ((17.0, 8.0), 1.1), ((-4.0, -20.0), 1.0)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.3), (r * 1.3, r, r * 0.8)), 0.2))
    ground = field_from_ops(gops, config.vox(0.105), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the skull above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warhorse_skeleton.py",
#  "items": [
#   {"id": "detail:warhorse_skeleton", "name": "Warhorse Skeleton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/warhorse_skeleton.jpg", "hp": 22, "armor_class": 13, "challenge": 0.5, "stat_block": "Warhorse Skeleton (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["horse skull", "ribcage", "rusted barding", "skeleton"],
#     "gear": ["barding", "chanfron", "saddle"],
#     "immunity": ["poison"],
#     "pose": ["striding, foreleg raised"],
#     "race": ["warhorse skeleton"],
#     "role": ["mount"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
