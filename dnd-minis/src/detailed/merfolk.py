"""Merfolk, Medium, 25 mm base: a lean merfolk warrior rising out of the surf beside a barnacled rock, a
long trident held upright in the right hand, the left hand braced on the rock, long hair streaming wet
down the back. From the hips down its body is a long scaled fish tail that sweeps down into the waves,
curls round behind and lifts a forked fluke clear of the water.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) above the hips, lean. Head: the
naturalistic head (`bandit_kit.head_ops`) with small fin ears and long hair. Tail: a tapering tube along
a cubic curve, ringed with raised scale bands, with dorsal fin ridges and a forked fluke of two broad lobes.
Gear: a trident (a long haft with three barbed tines), a shell-and-pearl necklace and a sash of kelp.

Base (rocky): a barnacled rock breaking out of rolling wave crests, with a starfish and a scallop shell.

Engraved HP 11 (SRD 5.1 Merfolk).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, open_hand_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn

META = {"name": "Merfolk", "diam": 25.0, "size": "M", "height": 21.0, "color": (96, 140, 150)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["trident"], "gear": ["shell necklace", "kelp sash"], "armor": "none",
        "features": ["fish tail", "fin ears", "long hair", "scales", "fluke"], "pose": "rising from the surf, trident upright"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=1691):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.084)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock_c = np.array([5.6, -1.6, H + 3.4])
    pose = {"scale": 0.95, "pelvis": (-0.8, 1.6, H + 8.4), "pelvis_rot": (-6, 0, 8), "chest_rot": (-4, 0, 10),
            "head_rot": (-6, 0, -18), "span_mul": 1.0, "head_scale": 1.05,
            "ankle": {-1: (-1.5, 1.6, H + 1.0), 1: (1.5, 1.6, H + 1.0)},
            "hand": {-1: (-5.4, -1.6, H + 13.4), 1: (4.4, -1.4, H + 6.4)},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.4, 0.2)}}
    J = solve_pose(pose)
    s, Rp = J["s"], J["Rp"]
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops, det = [], []
    ops += torso_ops(J, belly=-0.4, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
    # trident upright in the right hand
    hr = J[("hand", -1)]
    tax = _n(np.array([0.05, -0.05, 1.0]))
    fb, fd = fist_ops(hr, tax, (-1.0, 0.2, 0.0), s=s, rh=config.r_haft(0.4))
    ops += fb
    det += fd
    tb = np.array([hr[0], hr[1], H + 1.0])
    tt = hr + tax * 9.0
    rh = config.r_haft(0.4)
    ops.append(("add", Cone(tb, tt, rh, rh), 0.0))
    sd = np.array([1.0, 0, 0])
    ops.append(("add", Cone(tt - sd * 1.3, tt + sd * 1.3, 0.42, 0.42), 0.08))  # cross-bar
    for k_ in (-1, 0, 1):
        b0 = tt + sd * k_ * 1.25
        tip = b0 + tax * (2.6 if k_ == 0 else 2.0)
        ops.append(("add", Cone(b0, tip, 0.42, rf(0.26)), 0.05))
        ops.append(("add", Cone(tip - tax * 0.7, tip - tax * 0.9 + sd * (0.5 if k_ >= 0 else -0.5), rf(0.32), rf(0.26)), 0.03))  # barb
    # left hand braced on the rock
    wl = J[("wrist", 1)]
    ops += open_hand_ops(wl + np.array([0.4, 0, -0.3]), np.array([0.6, -0.2, -0.8]), np.array([0, 0, -1.0]), s=s)
    hb, hd, P = natural_head_ops(J, ears=False, hair=None, jaw=0.95, age=0.2)
    ops += hb
    det += hd
    # ---- tail: from the hips down into the water, curling round behind to a raised fluke
    tc = [Pp((0, 0.1, -0.5)), np.array([-1.2, 2.2, H + 2.0]), np.array([-7.0, 7.2, H + 0.8]), np.array([-8.6, 1.2, H + 7.2])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 30)]
    trad = [2.9 * s * (1 - t) ** 0.8 + 0.6 * t for t in np.linspace(0, 1, 30)]
    for i in range(29):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], trad[i], trad[i + 1]), 0.4 if i else 1.0))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    for i in range(3, 26, 2):  # raised scale bands round the tail (ridges, not grooves, so no thin rims)
        tg = _n(tpts[i + 1] - tpts[i - 1])
        f.add(Torus(tpts[i], tg, trad[i] * 0.97, rf(0.32)), k=0.1)
    for i in (8, 13, 18):  # dorsal fin ridges
        tg = _n(tpts[i + 1] - tpts[i - 1])
        up = _n(np.cross(np.cross(tg, (0, 0, 1.0)), tg))
        if up[2] < 0:
            up = -up
        f.add(Ellipsoid(tpts[i] + up * trad[i] * 0.95, (0.6, 1.6, 0.9), np.stack([_n(np.cross(tg, up)), tg, up], 1)), k=0.2)
    end = tpts[-1]
    te = _n(tpts[-1] - tpts[-3])
    sdt = _n(np.cross(te, (0, 0, 1.0)))
    for sg in (-1, 1):  # forked fluke of two broad lobes
        c = end + te * 1.2 + sdt * sg * 1.4 + np.array([0, 0, 0.6])
        ax = _n(te + sdt * sg * 1.1 + np.array([0, 0, 0.4]))
        nrm = _n(np.cross(ax, (0, 0, 1.0)) if abs(ax[2]) < 0.9 else np.array([1.0, 0, 0]))
        f.add(Ellipsoid(c, (0.45, 2.2, 1.0), np.stack([nrm, ax, np.cross(nrm, ax)], 1)), k=0.3)
    # fin ears, long wet hair
    Rh, hs = J["Rh"], J["hs"]
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.9, 0.4, 0.3)), np.array([0.35, 1.0, 0.8]) * hs, Rh @ rot_matrix(0, 0, sx * 25)), k=0.15)
    f.add(Ellipsoid(P((0, 0.5, 0.7)), np.array([2.1, 2.35, 2.1]) * hs, Rh), k=0.3)
    for j in range(6):
        a = P(((j - 2.5) * 0.6, 1.9, 0.4))
        b = a + np.array([0, 0.9, -4.6]) + J["Rc"] @ np.array([(j - 2.5) * 0.3, 0, 0])
        f.add(Cone(a, b, 0.7, rf(0.4)), k=0.35)
    # shell-and-pearl necklace, kelp sash round the hips
    nk = J["neck"]
    upc = J["Rc"] @ np.array([0, 0, 1.0])
    for j in range(9):
        a = math.pi * (0.15 + 0.7 * j / 8)
        d = J["Rc"] @ np.array([math.cos(a), -math.sin(a), 0])
        f.add(Sphere(nk - upc * 1.0 + d * 1.9 * s, rf(0.34)), k=0.06)
    f.add(Ellipsoid(nk - upc * 1.6 + J["Rc"] @ np.array([0, -1.8, 0]), (0.7, 0.3, 0.6), J["Rc"]), k=0.1)  # shell pendant
    upp = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(J["pelvis"] + upp * 0.2, upp, 2.6 * s, rf(0.38)), k=0.15)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- surf: rolling wave crests, a barnacled rock, a starfish, a scallop shell
    rock = crust_fn(seed + 3, amp=0.25, crack=0.06, cell=1.2)
    gops = [("add", Displace(Ellipsoid(rock_c + np.array([0.6, 0.2, -1.4]), (3.2, 2.8, 3.0)), rock, 0.3), 0.3)]
    for _ in range(7):
        d = _n(rng.normal(size=3) + np.array([0, 0, 0.8]))
        q = rock_c + np.array([0.6, 0.2, -1.4]) + d * np.array([3.0, 2.6, 2.8])
        gops.append(("add", Cone(q, q + d * 0.5, 0.45, 0.36), 0.08))  # barnacles
    for j in range(5):  # rolling wave crests
        y = -9.0 + 4.2 * j
        gops.append(("add", Ellipsoid((0.0, y, H - 0.1), (12.0, 1.3, 0.5), rot_matrix(0, 0, 3)), 0.8))
    for c in ((-9.0, 1.6, H + 1.2), (-4.0, 6.6, H + 1.0), (-1.0, 1.8, H + 1.0)):  # foam where the tail breaks the water
        gops.append(("add", Ellipsoid(c, (2.0, 1.8, 0.9)), 0.6))
    sf = np.array([7.6, 7.2, H + 0.3])
    for j in range(5):
        a = 2 * math.pi * j / 5
        gops.append(("add", Cone(sf, sf + np.array([math.cos(a), math.sin(a), 0.0]) * 1.6, 0.5, rf(0.34)), 0.1))  # starfish
    sc = np.array([2.8, -8.4, H + 0.3])
    gops.append(("add", Ellipsoid(sc, (1.2, 1.0, 0.4)), 0.1))  # scallop
    for j in range(5):
        a = -0.6 + 0.3 * j
        gops.append(("sub", Cone(sc + np.array([0, -0.8, 0.4]), sc + np.array([math.sin(a) * 1.2, -0.8 + math.cos(a) * 1.6, 0.4]), 0.08), 0.03))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (trident excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk.py",
#  "items": [
#   {"id": "detail:merfolk", "name": "Merfolk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/merfolk.jpg", "hp": 11, "armor_class": 11, "challenge": 0.125, "stat_block": "Merfolk (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "water"],
#     "features": ["fin ears", "fish tail", "fluke", "long hair", "scales"],
#     "gear": ["kelp sash", "shell necklace"],
#     "origin": ["britannic", "germanic", "greek", "irish", "norse", "roman", "scottish"],
#     "pose": ["rising from the surf, trident upright"],
#     "race": ["merfolk"],
#     "role": ["warrior"],
#     "weapons": ["trident"]}}
#  ]}
# ///
