"""Draugr, Medium, 25 mm base: a withered barrow-dead of Norse saga striding out of its grave-mound, a
bearded axe raised high in its right hand and a battered round shield braced on its left arm, rusted mail
hanging from its gaunt frame, a frost-rimed beard and two cold points of light in its sunken eyes under a
nasal helm.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`):
gaunt and corpse-thin. Mail: a hauberk to mid-thigh with a ring-row texture and a ragged hem, sleeves to
the elbow; bare, withered forearms with tendons; wrapped leg bindings over boots. Head: the kit face
hollowed into a corpse (sunken eye sockets with two small eye lights, gaunt cheeks, a lipless mouth), a
long matted beard of tapering locks, a rounded nasal helm with a brow band. Weapons: a bearded axe (a
long haft and a crescent blade with a hooked lower "beard"), a round shield of planks with an iron boss
and a rim, hacked.

Base (rocky): the edge of a barrow: a turf mound lip, a carved runestone with banded knotwork, and grave
goods (a scatter of coins and a broken horn).

Folklore undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Draugr", "diam": 25.0, "size": "M", "height": 26.0, "color": (120, 124, 120)}
TAGS = {"category": "monster", "race": "draugr", "creature_type": "undead", "role": "warrior",
        "weapons": ["bearded axe", "round shield"], "gear": ["nasal helm", "mail hauberk"], "armor": "mail",
        "features": ["glowing eyes", "beard", "withered", "frost"], "pose": "striding, axe raised"}
HEAD_TOP = None


def build(seed=873):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 0.8, Z(13.6)), "pelvis_rot": (6, 0, -12), "chest_rot": (12, 0, -14),
            "head_rot": (-6, 0, 10), "span_mul": 1.0, "head_scale": 1.0, "arm_mul": 1.0, "leg_mul": 1.0,
            "ankle": {-1: (-2.4, 4.0, Z(1.4)), 1: (2.6, -2.6, Z(1.4))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-4.6, 0.8, Z(26.4)), 1: (4.2, -4.4, Z(17.2))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.2), 1: (1.0, 0.2, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=-0.4, chest_mul=1.0)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.95, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.0)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.55, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.0)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(33.0)), h)
    f.apply_ops(ops)
    for op, q, k in det + [d for d in hd if d[0] == "add"]:
        f.apply(q, op, k)
    # mail hauberk: a shell from the chest to mid-thigh with ring rows and a ragged hem
    chest, pel = J["chest"], J["pelvis"]
    upp, upc = Rp @ np.array([0, 0, 1.0]), Rc @ np.array([0, 0, 1.0])
    for j in range(12):
        a = 2 * math.pi * j / 12
        d = Rp @ np.array([math.cos(a), math.sin(a), 0])
        top = chest + d * 2.4 * s
        hem = pel - upp * (3.0 + rng.uniform(-0.5, 0.5)) + d * 3.0 * s
        f.add(Cone(top, hem, 0.9, 0.75), k=0.6)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Zb = np.broadcast_to(Zg, f.d.shape)[band]
    Xb, Yb = np.broadcast_to(X, f.d.shape)[band], np.broadcast_to(Y, f.d.shape)[band]
    rings = 0.05 * np.cos(2 * math.pi * Zb / 0.5) * np.cos(2 * math.pi * (np.arctan2(Yb, Xb) * 3.0) / 1.0)
    inmail = (Zb > pel[2] - 3.4) & (Zb < chest[2] + 2.6)
    f.d[band] = (f.d[band] + np.where(inmail, rings, 0.0)).astype(np.float32)
    # leg bindings
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        for t in np.linspace(0.15, 0.6, 4):
            q = kn + (an - kn) * t
            f.add(Torus(q, _n(an - kn), 0.95 * s, rf(0.26)), k=0.05)
    # corpse face: sunken sockets with eye lights, gaunt cheeks, lipless mouth; beard; nasal helm
    Rh, hs = J["Rh"], J["hs"]
    up_h = Rh @ np.array([0, 0, 1.0])
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.62, -2.1, 0.0)), 0.48 * hs), k=0.1)  # sunken sockets
        f.add(Sphere(P((sx * 0.62, -1.85, 0.0)), 0.2 * hs), k=0.02)  # cold eye lights
        f.sub(Ellipsoid(P((sx * 1.05, -1.6, -0.95)), np.array([0.35, 0.5, 0.6]) * hs, Rh), k=0.12)  # gaunt cheeks
    f.sub(Box(P((0, -2.25, -1.5)), np.array([0.7, 0.3, 0.12]) * hs, 0.04, Rh), k=0.04)  # lipless mouth
    for j in range(9):
        x = -1.0 + 0.25 * j
        root = P((x, -1.9 + 0.15 * abs(x), -1.7))
        tip = root + Rh @ np.array([x * 0.25, -0.5, -3.8 + abs(x) * 1.1]) * hs + Rh @ np.array([0, 0, 0]) * 0
        f.add(Cone(root, tip, 0.42, rf(0.24)), k=0.15)  # matted beard locks
    f.add(Ellipsoid(P((0, 0.2, 0.7)), np.array([2.15, 2.4, 2.0]) * hs, Rh), k=0.15)  # helm dome
    f.add(Torus(P((0, 0.0, 0.35)), up_h, 2.1 * hs, rf(0.38)), k=0.08)  # brow band
    f.add(Box(P((0, -2.3, -0.2)), np.array([0.25, 0.2, 0.85]) * hs, 0.08, Rh), k=0.06)  # nasal bar
    f.add(Cone(P((0, -1.0, 2.4)), P((0, 1.2, 2.4)), rf(0.32), rf(0.32)), k=0.08)  # crest ridge
    # bearded axe raised (right)
    hr = J[("hand", -1)]
    hax = _n(np.array([0.25, 0.45, 0.85]))
    for op, q, k in sum(fist_ops(hr, hax, (-1.0, 0, 0), s=s, rh=config.r_haft(0.42)), []):
        f.apply(q, op, k)
    h0, h1 = hr - hax * 2.5, hr + hax * 5.8
    f.add(Cone(h0, h1, config.r_haft(0.42), config.r_haft(0.42)), k=0.05)  # haft
    bdir = _n(np.cross(hax, np.array([1.0, 0, 0])))  # blade faces forward-ish
    bdir = bdir if bdir[1] < 0 else -bdir
    bc = h1 - hax * 0.8
    side = np.cross(hax, bdir)
    M = np.stack([side, bdir, hax], 1)
    f.add(Box(bc + bdir * 1.2, np.array([0.3, 1.2, 0.7]), 0.1, M), k=0.08)  # cheek of the blade
    f.add(Box(bc + bdir * 2.3 - hax * 0.6, np.array([0.28, 0.4, 1.5]), 0.12, M), k=0.1)  # curved edge, hooked down (the beard)
    f.add(Sphere(h1, 0.45), k=0.05)
    # round shield (left)
    hl = J[("hand", 1)]
    for op, q, k in sum(fist_ops(hl, (0, 0, 1.0), (1.0, 0, 0), s=s, rh=0.45), []):
        f.apply(q, op, k)
    sn = _n(np.array([0.35, -1.0, 0.1]))
    sc = hl + sn * 0.9
    us = _n(np.cross(sn, (0, 0, 1.0)))
    vs = np.cross(sn, us)
    from detailed.faerie_dragon import _FlatEllipse
    f.add(_FlatEllipse(sc, us, vs, sn, 4.2, 4.2, 0.35), k=0.1)  # planks
    f.add(Torus(sc + sn * 0.1, sn, 4.1, rf(0.36)), k=0.05)  # rim
    f.add(Sphere(sc + sn * 0.3, 1.0), k=0.1)  # boss
    for j in (-2, -1, 1, 2):
        f.sub(Box(sc + us * j * 1.4 + sn * 0.36, np.array([0.06, 3.6, 0.08]) @ np.eye(3), 0.02, np.stack([us, vs, sn], 1)), k=0.02)  # plank seams
    for q in (sc + us * 3.6 + vs * 1.6, sc - us * 2.4 - vs * 3.2):
        f.sub(Sphere(q, 0.7), k=0.05)  # hacked notches
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.2, 2.7))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # barrow edge: turf lip, runestone with bands, coins, broken horn
    turf = crust_fn(seed + 3, amp=0.25, crack=0.0, cell=1.0)
    gops = [("add", Displace(Ellipsoid((0.0, 7.2, H), (7.6, 3.0, 1.3)), turf, 0.3), 0.4)]
    rs_ = np.array([-7.6, -3.6, H])
    Mr = rot_matrix(4, 0, 20)
    gops.append(("add", Box(rs_ + Mr @ np.array([0, 0, 3.4]), np.array([1.6, 0.8, 3.4]), 0.5, Mr), 0.2))  # runestone
    for zz in (1.6, 3.4, 5.2):
        gops.append(("add", Torus(rs_ + Mr @ np.array([0, 0, zz]), Mr @ np.array([0, 0, 1.0]), 1.45, rf(0.26)), 0.03))  # carved bands
    for j in range(6):
        c = np.array([5.0 + rng.uniform(-1.4, 1.4), -6.0 + rng.uniform(-1.4, 1.4), H + 0.3])
        gops.append(("add", Cone(c - np.array([0, 0, 0.15]), c + np.array([0, 0, 0.15]), 0.6, 0.6), 0.02))  # coins
    hb0 = np.array([7.4, 2.0, H + 0.6])
    gops.append(("add", Tube([hb0, hb0 + np.array([1.2, -1.0, 0.2]), hb0 + np.array([1.8, -2.4, 0.6])], [0.7, 0.5, 0.3]), 0.1))  # horn
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the helm above the base top (axe excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/draugr.py",
#  "items": [
#   {"id": "detail:draugr", "name": "Draugr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/draugr.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["undead"],
#     "environment": ["arctic", "tomb"],
#     "features": ["beard", "frost", "glowing eyes", "withered"],
#     "gear": ["mail hauberk", "nasal helm"],
#     "origin": ["norse"],
#     "pose": ["striding, axe raised"],
#     "race": ["draugr"],
#     "role": ["warrior"],
#     "weapons": ["bearded axe", "round shield"]}}
#  ]}
# ///
