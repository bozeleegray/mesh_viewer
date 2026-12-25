"""Half-Red Dragon Veteran, Medium, 25 mm base: a battle-hardened warrior with a red dragon's blood, in
full plate, striding over scorched flagstones with a longsword raised high behind the right shoulder for
a cut and the left hand thrust forward wreathed in fire, swept-back horns rising from a scaled brow.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `boot_ops`).
Plate: a rounded breastplate with a central ridge, a fauld of three flared lames over the hips, domed
pauldrons with rolled rims, couters and poleyns, vambraces and greaves, gauntleted fists. Draconic
features: two ridged horns curving back from the brow, a crest of small spines down the back of the
skull, scale plates over the cheekbones and brow, a heavy jaw with fangs. Sword: an arming longsword
(`parts.sword_ops`). Fire: a lick of flame in the open left hand (`imp._flame_ops`).

Base (flagstone): scorch marks, two spent crossbow bolts and a cracked shield boss.

Engraved HP 65 (SRD 5.1 Half-Red Dragon Veteran).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.imp import _flame_ops
from detailed.parts import sword_ops
from detailed.undead import Tube

META = {"name": "Half-Red Dragon Veteran", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 70, 56)}
TAGS = {"category": "monster", "race": "half-dragon", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["longsword", "fire breath"], "gear": ["crossbow bolts"], "armor": "plate",
        "features": ["horns", "scales", "fangs", "head spines", "flames"], "pose": "striding, sword raised to cut"}
HEAD_TOP = None


def build(seed=1984):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.084)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 0.6, Z(10.4)), "pelvis_rot": (4, 0, 14), "chest_rot": (6, 0, 22),
            "head_rot": (-6, 0, -12), "span_mul": 1.12, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 1.0,
            "ankle": {-1: (-2.8, 3.2, Z(1.4)), 1: (2.2, -3.4, Z(1.4))},
            "toe": {-1: (-0.4, -0.9, 0.0), 1: (0.1, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-3.6, 2.6, Z(21.2)), 1: (3.0, -6.0, Z(15.8))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.2), 1: (1.0, 0.2, -0.8)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.0, chest_mul=1.12)
    det = []
    chest = J["chest"]
    fwd_c, up_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0])
    ops.append(("add", Ellipsoid(chest + fwd_c * 0.6 * s - up_c * 0.2, np.array([2.85, 2.3, 2.6]) * s, Rc), 0.4))  # breastplate
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.18)
        ops += leg_ops(J, sx, trouser=1.14)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.5, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.15)
    ops += hb
    det += hd
    # sword raised behind the right shoulder, two-handed? no: right hand, blade angled back for a cut
    hr = J[("hand", -1)]
    bax = _n(np.array([0.35, 0.55, 0.75]))  # pommel -> tip direction
    fb, fd = fist_ops(hr, -bax, (-1.0, 0.0, 0.0), s=s * 1.12, rh=config.r_haft(0.45))
    ops += fb
    det += fd
    tip = hr + bax * 12.0
    sw = sword_ops(tip, -bax, blade_len=10.0, spin=90.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    # sword placed so its grip sits in the fist: shift by the grip centre offset
    f.apply_ops(sw)
    # plate details
    f.add(Cone(chest + fwd_c * 2.55 * s + up_c * 1.6, chest + fwd_c * 2.6 * s - up_c * 1.8, rf(0.34), rf(0.34)), k=0.15)  # ridge
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for j in range(3):  # fauld lames
        c = pel + upp * (0.9 - 0.9 * j)
        f.add(Torus(c, upp, (2.75 + 0.22 * j) * s, rf(0.45)), k=0.2)
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        out = _n(sh - chest)
        f.add(Ellipsoid(sh + out * 0.3 + up_c * 0.35, np.array([1.55, 1.55, 1.15]) * s, Rc), k=0.25)  # pauldron
        f.add(Torus(sh + out * 0.3 - up_c * 0.35, _n(out + up_c), 1.5 * s, rf(0.32)), k=0.1)
        el, kn = J[("elbow", sx)], J[("knee", sx)]
        f.add(Sphere(el, 0.95 * s), k=0.2)  # couter
        f.add(Ellipsoid(kn + np.array([0, -0.35, 0]), np.array([1.05, 0.8, 1.0]) * s), k=0.2)  # poleyn
    # open left hand with fire
    hops = []
    from detailkit.sdf import OpList
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.3, 1.0]), s=1.05, spread=22.0, curl=26.0, talon=0.8)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    nfl = Noise3(0.4, seed + 4)
    f.apply_ops(_flame_ops(J[("hand", 1)] + np.array([0, -0.4, 1.2]), 1.25, rng, nfl))
    # draconic head: horns, spine crest, scale plates, fangs
    hs = J["hs"]
    for sx in (-1, 1):
        ctrl = [P((sx * 1.1, -1.2, 1.5)), P((sx * 1.6, 0.2, 3.1)), P((sx * 2.0, 2.6, 3.6)), P((sx * 2.2, 4.4, 2.6))]
        Q = [(1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3]
             for t in np.linspace(0, 1, 14)]
        rr = [max(0.7 * (1 - i / 13) ** 0.7, rf(0.2)) for i in range(14)]
        f.add(Tube(Q, rr), k=0.15)
        for q, r in (((sx * 1.3, -1.55, -0.35), (0.5, 0.35, 0.4)), ((sx * 1.05, -1.95, 0.7), (0.45, 0.3, 0.25)),
                     ((sx * 1.6, -1.0, 0.2), (0.4, 0.4, 0.35))):
            f.add(Ellipsoid(P(q), np.array(r) * hs, J["Rh"]), k=0.12)  # scale plates over cheek, brow and temple
        f.add(Cone(P((sx * 0.38, -2.25, -1.42)), P((sx * 0.36, -2.32, -1.95)), rf(0.3), rf(0.22)), k=0.03)  # fangs
    for j in range(4):  # crest of spines down the midline, crown to nape
        a = math.radians(35 + 36 * j)
        q = P((0, 2.25 * math.sin(a) + 0.2, 2.25 * math.cos(a) + 0.1))
        d = _n(q - P((0, 0.2, 0.1)))
        f.add(Cone(q - d * 0.2, q + d * 1.0 + (P((0, 1, 0)) - P((0, 0, 0))) * 0.5, 0.6, rf(0.26)), k=0.1)
    # breastplate rim and gorget, vambraces and greaves
    f.add(Torus(chest - up_c * 2.3 * s + fwd_c * 0.4 * s, up_c, 2.55 * s, rf(0.4)), k=0.15)
    f.add(Torus(J["neck"] - up_c * 0.2, up_c, 1.25 * s, rf(0.45)), k=0.15)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el + (wr - el) * 0.25, wr - (wr - el) * 0.1, 0.95 * s, 0.85 * s), k=0.15)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        f.add(Cone(kn + (an - kn) * 0.2, an + (kn - an) * 0.45, 1.2 * s, 1.0 * s), k=0.15)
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
    # ---- scorched flagstones: scorch blisters, spent bolts, a cracked shield boss
    gops = []
    n2 = Noise3(0.9, seed + 7)
    for c in ((-6.5, -6.0), (6.8, 3.0), (-2.0, -9.0)):
        for _ in range(4):
            q = np.array([c[0] + rng.uniform(-1.4, 1.4), c[1] + rng.uniform(-1.4, 1.4), H - 0.05])
            gops.append(("add", Ellipsoid(q, (rng.uniform(0.5, 0.9), rng.uniform(0.5, 0.9), 0.22)), 0.2))
    for a, b in (((-8.4, 2.0), (-4.6, 4.4)), ((5.2, -8.0), (8.4, -5.6))):
        p0, p1 = np.array([a[0], a[1], Z(0.35)]), np.array([b[0], b[1], Z(0.35)])
        d = _n(p1 - p0)
        gops.append(("add", Cone(p0, p1, rf(0.32), rf(0.32)), 0.05))  # bolt shaft
        gops.append(("add", Cone(p1, p1 + d * 0.9, 0.42, rf(0.18)), 0.05))  # head
        sd = np.array([-d[1], d[0], 0])
        for sg in (-1, 1):
            gops.append(("add", Cone(p0 + d * 0.2, p0 + d * 1.0 + sd * sg * 0.35, rf(0.3), rf(0.3)), 0.05))  # fletching
    sb = np.array([6.8, 7.0, H])
    gops.append(("add", Ellipsoid(sb + np.array([0, 0, 0.3]), (2.0, 2.0, 0.55)), 0.15))
    gops.append(("add", Sphere(sb + np.array([0, 0, 0.6]), 0.9), 0.15))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (sword and horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/half_red_dragon_veteran.py",
#  "items": [
#   {"id": "detail:half_red_dragon_veteran", "name": "Half-Red Dragon Veteran", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/half_red_dragon_veteran.jpg", "hp": 65, "armor_class": 18, "challenge": 5.0, "stat_block": "Half-Red Dragon Veteran (SRD 5.1)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["fire", "piercing", "slashing"],
#     "environment": ["desert", "hills", "mountain", "plane-of-fire", "ruins", "urban"],
#     "features": ["fangs", "flames", "head spines", "horns", "scales"],
#     "gear": ["crossbow bolts"],
#     "pose": ["striding, sword raised to cut"],
#     "race": ["half-dragon"],
#     "resistance": ["fire"],
#     "role": ["warrior"],
#     "weapons": ["fire breath", "longsword"]}}
#  ]}
# ///
