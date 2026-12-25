"""Redcap, Small, 25 mm base: the murderous goblin of the Scottish Borders striding out of a ruined
peel tower's rubble, a long pike levelled in both fists, a tall, drooping pointed cap (dyed red in its
victims' blood, in the tale) on its head and heavy iron boots clanking on the stones.

Built on the Goblin Shaman's body and head (human kit at goblin proportions, long ears, hooked nose,
fanged grin, beady eyes, warts), reworked: a stockier, crouched striding pose; a long pointed cap that
flops over to one side, with a rolled brim; a ragged leather jerkin with a belt and a dagger sheath; and
iron boots (heavy cylinders with a riveted cuff band and a squared toe). Weapon: a pike (a long haft with a
leaf-shaped head and a socket collar) held low and forward in both hands.

Base (rocky): rubble from a ruined tower: squared fallen blocks, a broken arrow-slit stone, and a
dropped iron helm.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Redcap", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 60, 52)}
TAGS = {"category": "monster", "race": "redcap", "creature_type": "fey", "role": "brute",
        "weapons": ["pike"], "gear": ["pointed cap", "iron boots", "jerkin", "dagger"], "armor": "leather",
        "features": ["pointed ears", "hooked nose", "fangs", "warts"], "pose": "striding, pike levelled"}
HEAD_TOP = None


def _feather(f, root, d, ln, rf):
    """A feather: a flat vane along a quill."""
    d = _n(d)
    side = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.9 else np.cross(d, (1.0, 0, 0)))
    f.add(FlatCone(root, root + d * ln, 0.35, rf(0.2), config.fdm_pick(0.55, 0.65), side=side, rr=0.15), k=0.05)


def build(seed=1313):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    S = 0.7
    pose = {"scale": S, "pelvis": (0.0, 1.0, Z(8.0)), "pelvis_rot": (12, 0, 10), "chest_rot": (26, 0, 12),
            "head_rot": (-30, 0, -14), "span_mul": 0.95, "head_scale": 1.25, "arm_mul": 1.2, "leg_mul": 0.9,
            "ankle": {-1: (-2.2, 3.2, Z(1.6)), 1: (2.2, -2.0, Z(1.6))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.7, -1.0, 0.0), 1: (0.7, -1.0, 0.0)},
            "hand": {-1: (-1.6, -1.0, Z(8.6)), 1: (1.2, -4.0, Z(9.6))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.4), 1: (1.0, 0.3, -0.5)}}
    J = solve_pose(pose)
    Rc, Rp = J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.5, chest_mul=0.9)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.9)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ball = np.array([an[0], an[1], Z(0.4)]) + tf * 1.2
        ops.append(("add", Ellipsoid(ball - tf * 0.4, (0.75, 1.3, 0.45), np.stack([np.cross(tf, (0, 0, 1.0)), tf, np.array([0, 0, 1.0])], 1)), 0.3))
        for a in (-24, -8, 8, 24):
            d = np.array([[math.cos(math.radians(a)), -math.sin(math.radians(a)), 0], [math.sin(math.radians(a)), math.cos(math.radians(a)), 0], [0, 0, 1]]) @ tf
            ops.append(("add", Cone(ball, ball + d * 0.9, 0.24, rf(0.2)), 0.06))  # long toes
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(22.0)), h)
    f.apply_ops(ops)
    skin = Noise3(1.1, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.04 * skin(Xb, Yb, Zb)).astype(np.float32)
    # head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    up_h = Rh @ np.array([0, 0, 1.0])
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(E((0, 0.3, 0.3), (2.0, 2.2, 2.1)), k=0.2)  # cranium
    f.add(E((0, -1.2, -1.0), (1.5, 1.3, 1.1)), k=0.4)  # jaw
    f.add(Cone(P((0, -2.0, 0.2)), P((0, -3.6, -0.9)), 0.45 * hs, 0.3 * hs), k=0.15)  # long hooked nose
    f.add(Sphere(P((0, -3.5, -1.0)), 0.36 * hs), k=0.1)
    f.sub(Ellipsoid(P((0, -2.1, -1.35)), np.array([1.15, 0.5, 0.22]) * hs, Rh), k=0.05)  # wide grin
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.75, -2.15, -1.2)), P((sx * 0.72, -2.2, -1.65)), rf(0.24), rf(0.2)), k=0.02)  # fangs
        f.add(Cone(P((sx * 0.2, -2.05, 0.75)), P((sx * 1.3, -1.6, 0.6)), rf(0.28), rf(0.26)), k=0.1)  # brow
        f.add(Sphere(P((sx * 0.72, -1.95, 0.25)), 0.26 * hs), k=0.03)  # beady eyes
        b0 = P((sx * 1.8, 0.1, 0.2))
        tip = P((sx * 4.6, 0.9, -0.6))
        opening = Rh @ _n(np.array([sx * 0.2, -1.0, 0.3]))
        f.add(FlatCone(b0, tip, 0.9, rf(0.2), config.fdm_pick(0.7, 0.85), side=np.cross(opening, tip - b0), rr=0.2), k=0.2)  # long ears
    for _ in range(5):  # warts
        d = _n(rng.normal(size=3) + Rh @ np.array([0, -1.0, 0.4]))
        tp = f.surface_point(C, d, t_max=4.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.26)), k=0.03)
    # ragged leather jerkin over the chest
    chest = J["chest"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    f.add(Ellipsoid(chest - upc * 0.3, np.array([2.5, 2.0, 2.7]) * S, Rc), k=0.4)
    for j in range(9):  # ragged hem tabs
        a_ = 2 * math.pi * j / 9
        d = sdc * math.cos(a_) + fwd_c * math.sin(a_)
        q = chest - upc * 2.4 * S + d * 1.85 * S
        f.add(Cone(q, q - upc * 1.0 + d * 0.25, 0.42, 0.32), k=0.15)
    # tall drooping pointed cap with a rolled brim
    capb = P((0, 0.3, 1.5))
    f.add(Torus(capb, up_h, 1.95 * hs, rf(0.42)), k=0.12)
    cap = [capb, P((0.1, 0.7, 3.6)), P((0.9, 1.4, 5.0)), P((2.2, 1.6, 5.2)), P((3.0, 1.2, 4.2))]
    f.add(Tube(cap, [1.95 * hs, 1.5 * hs, 0.9 * hs, 0.55 * hs, rf(0.36)]), k=0.2)
    # loincloth
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + upp * 0.4, upp, 2.1 * S * 1.15, rf(0.32)), k=0.12)
    for sg in (-1, 1):
        d = Rp @ np.array([0, sg * 1.0, 0])
        top = pel + upp * 0.2 + d * 1.7 * S
        sd_ = np.cross(upp, d)
        f.add(Box(top - upp * 1.1 + d * 0.25, np.array([1.05, config.fdm_pick(0.32, 0.4), 1.2]), 0.15,
                  np.stack([sd_, d, upp], 1)), k=0.2)  # hide flap
    # pike in both fists, levelled low and forward
    pax = _n(J[("hand", 1)] - J[("hand", -1)])
    for sx in (-1, 1):
        for op, q, k in sum(fist_ops(J[("hand", sx)], pax, (sx * 1.0, 0, 0.3), s=S * 1.2, rh=config.r_haft(0.4)), []):
            f.apply(q, op, k)
    p0 = J[("hand", -1)] - pax * 4.0
    p1 = J[("hand", 1)] + pax * 5.5
    f.add(Cone(p0, p1, config.r_haft(0.4), config.r_haft(0.4)), k=0.05)  # haft
    f.add(Cone(p1, p1 + pax * 0.6, 0.5, 0.45), k=0.05)  # socket collar
    sd_p = _n(np.cross(pax, (0, 0, 1.0)))
    nb = np.cross(sd_p, pax)
    f.add(Ellipsoid(p1 + pax * 1.7, np.array([0.75, 1.4, config.fdm_pick(0.28, 0.36)]), np.stack([sd_p, pax, nb], 1)), k=0.08)  # leaf head
    f.add(Cone(p1 + pax * 2.8, p1 + pax * 3.4, 0.3, rf(0.2)), k=0.04)  # point
    # iron boots
    for sx in (-1, 1):
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        g = np.array([an[0], an[1], H + 0.5])
        f.add(Cone(g + np.array([0, 0, 0.2]), an + np.array([0, 0, 1.6]), 1.0, 0.95), k=0.1)  # shaft
        f.add(Torus(an + np.array([0, 0, 1.6]), (0, 0, 1.0), 0.95, rf(0.3)), k=0.04)  # cuff band
        Mf = np.stack([np.cross(tf, (0, 0, 1.0)), tf, np.array([0, 0, 1.0])], 1)
        f.add(Box(g + tf * 0.9, np.array([0.9, 1.4, 0.5]), 0.25, Mf), k=0.15)  # squared toe
        for j in range(6):
            a_ = 2 * math.pi * j / 6
            f.add(Sphere(an + np.array([math.cos(a_) * 1.0, math.sin(a_) * 1.0, 1.6]), rf(0.22)), k=0.02)  # rivets
    # belt and dagger sheath
    f.add(Cone(pel + upp * 0.6 + Rp @ np.array([2.0, 0.4, 0]) * S, pel - upp * 2.0 + Rp @ np.array([2.4, 0.4, 0]) * S, 0.42, 0.3), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.3, 2.3))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # tower rubble: squared blocks, a broken arrow-slit stone, a dropped helm
    gops = []
    stone = crust_fn(seed + 2, amp=0.12, crack=0.05, cell=1.2)
    for c, e, yaw in (((-6.4, 5.0), (1.8, 1.3, 1.0), 20), ((6.8, 5.6), (1.6, 1.2, 0.9), -35), ((-8.2, -2.0), (1.3, 1.0, 0.7), 60)):
        gops.append(("add", Displace(Box((c[0], c[1], H + e[2] * 0.9), e, 0.2, rot_matrix(0, 4, yaw)), stone, 0.2), 0.1))
    sl = np.array([5.6, -6.0, H + 0.9])
    gops.append(("add", Box(sl, (2.0, 1.0, 0.9), 0.2, rot_matrix(0, 0, -20)), 0.1))
    gops.append(("sub", Box(sl + np.array([0, 0, 0.4]), (1.6, 0.25, 0.7), 0.1, rot_matrix(0, 0, -20)), 0.05))  # arrow slit
    hc = np.array([-4.0, -7.6, H + 0.9])
    gops.append(("add", Ellipsoid(hc, (1.4, 1.4, 1.1)), 0.1))
    gops.append(("sub", Ellipsoid(hc - np.array([0, 0, 0.6]), (1.15, 1.15, 0.9)), 0.08))
    gops.append(("add", Torus(hc - np.array([0, 0, 0.5]), (0, 0, 1.0), 1.5, rf(0.3)), 0.05))  # helm brim
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (ears and the staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/redcap.py",
#  "items": [
#   {"id": "detail:redcap", "name": "Redcap", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/redcap.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["fey"],
#     "environment": ["ruins"],
#     "features": ["fangs", "hooked nose", "pointed ears", "warts"],
#     "gear": ["dagger", "iron boots", "jerkin", "pointed cap"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["striding, pike levelled"],
#     "race": ["redcap"],
#     "role": ["brute"],
#     "weapons": ["pike"]}}
#  ]}
# ///
