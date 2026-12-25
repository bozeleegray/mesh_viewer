"""Orc Shaman, Medium, 25 mm base: a scarred, heavy-set orc spirit-caller standing among standing stones,
a totem staff topped with a tusked boar skull and hanging fetishes planted beside it, the other hand raised
with a lick of spirit-fire, a headdress of horns and bone over its brow and a wolf-pelt mantle on its
shoulders.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`), broad and heavy.
Head: the Orc Warrior's head (`orc_warrior.head_ops`: heavy brow, massive jaw, broad flat nose, deep-set
eyes, lower tusks, long ears) under a headdress: a band of bone beads with two curved horns and a fan of
bone spikes. Gear: a wolf-pelt mantle (a hide over the shoulders with the wolf's head on one shoulder),
a necklace of tusks and finger bones, a hide kilt with a belt and pouches, fur leg wraps. Staff: a gnarled
shaft wound with cord, topped with a boar skull (`parts.skull_ops` with tusks), hanging feathers and bone
charms. Fire: the Imp's licking flame (`imp._flame_ops`) on the raised palm.

Base (rocky): two small standing stones carved with spirals, a ring of pebbles and a smoking brazier.

Generic orc spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.imp import _flame_ops
from detailed.magma_mephit import crust_fn
from detailed.orc_warrior import head_ops as orc_head_ops
from detailed.parts import skull_ops
from detailed.undead import Tube

META = {"name": "Orc Shaman", "diam": 25.0, "size": "M", "height": 24.0, "color": (104, 124, 82)}
TAGS = {"category": "monster", "race": "orc", "creature_type": "humanoid", "role": "caster",
        "weapons": ["totem staff", "spirit-fire"], "gear": ["wolf pelt", "bone headdress", "necklace", "pouches"], "armor": "hide",
        "features": ["tusks", "pointed ears", "horns headdress", "flames"], "pose": "standing, hand raised with fire"}
HEAD_TOP = None


def build(seed=4040):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.089)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 0.8, Z(13.8)), "pelvis_rot": (4, 0, 8), "chest_rot": (6, 0, 10),
            "head_rot": (-8, 0, -12), "span_mul": 1.2, "head_scale": 1.0, "arm_mul": 1.0,
            "ankle": {-1: (-2.6, 1.6, Z(1.4)), 1: (2.6, -1.4, Z(1.4))},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-4.8, -1.0, Z(15.6)), 1: (6.0, -5.0, Z(21.4))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.0, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.8, chest_mul=1.25)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.2)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.5, ground=H)
        ops += bb
        det += bd
    hc, Rh = J["head"], J["Rh"]
    hb, hd, ears, _rings, _hair = orc_head_ops(hc, Rh)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(32.0)), h)
    f.apply_ops(ops)
    for op, q, k in det + hd + ears:
        f.apply(q, op, k)
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    up_h = Rh @ np.array([0, 0, 1.0])
    # headdress: bone-bead band, two curved horns, a fan of bone spikes
    f.add(Torus(P((0, 0.0, 1.0)), up_h, 2.1, rf(0.38)), k=0.06)
    for j in range(12):
        a = 2 * math.pi * j / 12
        f.add(Sphere(P((math.cos(a) * 2.12, math.sin(a) * 2.12, 1.0)), rf(0.36)), k=0.03)
    for sx in (-1, 1):
        f.add(Tube([P((sx * 1.4, -0.6, 1.4)), P((sx * 2.6, -0.4, 2.6)), P((sx * 3.0, -1.2, 3.8)), P((sx * 2.6, -2.0, 4.4))], [0.55, 0.45, 0.35, rf(0.24)]), k=0.1)  # horns
    for j in range(5):
        a = math.radians(-50 + 25 * j)
        root = P((math.sin(a) * 1.6, 0.6, 1.8))
        f.add(Cone(root, root + Rh @ np.array([math.sin(a) * 0.8, 0.8, 2.0]), 0.32, rf(0.22)), k=0.05)  # bone spikes
    # wolf-pelt mantle with the wolf's head on the left shoulder
    chest = J["chest"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    fur = crust_fn(seed, amp=0.16, crack=0.0, cell=0.6)
    for j in range(11):
        a = math.pi * (-0.1 + 1.2 * j / 10)
        d = sdc * math.cos(a) - fwd_c * math.sin(a)
        top = J["neck"] - upc * 0.6 + d * 2.0
        bot = chest - upc * (1.0 + rng.uniform(0, 1.0)) + d * 3.6
        f.add(Displace(Cone(top, bot, 1.0, 0.8), fur, 0.18), k=0.5)
    wh = J[("sh", 1)] + upc * 1.0 - fwd_c * 0.2
    f.add(Displace(Ellipsoid(wh, (1.2, 1.4, 1.0)), fur, 0.15), k=0.3)  # wolf head
    f.add(Cone(wh - fwd_c * 0.8, wh - fwd_c * 2.4 - upc * 0.2, 0.6, 0.35), k=0.2)  # muzzle
    for sg in (-1, 1):
        f.add(Cone(wh + sdc * sg * 0.6 + upc * 0.5, wh + sdc * sg * 0.8 + upc * 1.4, 0.4, rf(0.22)), k=0.05)  # ears
    # necklace of tusks and bones
    for j in range(9):
        a = math.pi * (0.15 + 0.7 * j / 8)
        q = J["neck"] - upc * 1.2 + (sdc * math.cos(a) + fwd_c * math.sin(a)) * 2.1
        f.add(Sphere(q, rf(0.3)), k=0.03)
        if j % 2 == 0:
            f.add(Cone(q, q - upc * 0.9 + fwd_c * 0.2, rf(0.32), rf(0.22)), k=0.03)  # tusks
    # hide kilt, belt and pouches
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for j in range(12):
        if j in (8, 9, 10):
            continue
        a = 2 * math.pi * j / 12
        d = Rp @ np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(pel + upp * 0.8 + d * 2.6, pel - upp * 2.6 + d * 3.2, 0.7, 0.6), k=0.45)
    f.add(Box(pel + Rp @ np.array([0, -2.75, -1.0]), np.array([2.3, 0.45, 2.0]), 0.3, Rp), k=0.3)  # front hide flap
    # hide strap over the chest, right shoulder to left hip, with a bone toggle
    a0, a1 = J[("sh", -1)] - fwd_c * 0.9 + upc * 0.3, pel + Rp @ np.array([2.4, -2.4, 0.9])
    mid = (a0 + a1) / 2 + fwd_c * 1.6
    f.add(Tube([a0, mid, a1], [0.55, 0.55, 0.55]), k=0.2)
    f.add(Ellipsoid(mid + fwd_c * 0.5, (0.5, 0.35, 0.5)), k=0.05)
    f.add(Torus(pel + upp * 0.9, upp, 2.85, rf(0.42)), k=0.12)
    for sx in (-1, 1):
        f.add(Ellipsoid(pel + Rp @ np.array([sx * 2.6, -1.2, -0.4]), (0.7, 0.55, 0.85)), k=0.15)  # pouches
    # totem staff in the right fist
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0, 0, 1.0), (-1.0, 0, 0), s=s, rh=config.r_haft(0.45)), []):
        f.apply(q, op, k)
    s0, s1 = np.array([hr[0] - 0.3, hr[1] + 0.2, H + 0.3]), hr + np.array([0.2, 0.1, 7.0])
    f.add(Tube([s0, (s0 + hr) / 2 + np.array([0.4, 0, 0]), hr, s1], [config.r_haft(0.45)] * 4), k=0.05)
    for z in (0.2, 0.5, 0.8):
        f.add(Torus(hr + (s1 - hr) * z, _n(s1 - hr), config.r_haft(0.45) + 0.1, rf(0.22)), k=0.02)  # cord
    sk = s1 + np.array([0, -0.3, 0.9])
    for op, q, k in skull_ops(sk, yaw=0.0, pitch=-6.0, scale=0.6):
        f.apply(q, op, k)
    for sx in (-1, 1):
        f.add(Tube([sk + np.array([sx * 0.6, -1.0, -0.9]), sk + np.array([sx * 1.1, -1.5, -0.2]), sk + np.array([sx * 1.0, -1.4, 0.6])], [0.32, 0.28, rf(0.22)]), k=0.03)  # boar tusks
        for j in range(2):  # hanging feathers and bone charms
            a0 = sk + np.array([sx * (0.9 + 0.4 * j), 0.4, -1.0])
            f.add(Cone(a0, a0 - np.array([0, 0, 1.6]), rf(0.22), rf(0.22)), k=0.02)
            f.add(Ellipsoid(a0 - np.array([0, 0, 2.2]), (0.25, 0.25, 0.6)), k=0.02)
    # raised left hand with spirit-fire
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.3, 1.0]), s=1.15, spread=26.0, curl=26.0, talon=0.6)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    f.apply_ops(_flame_ops(J[("hand", 1)] + np.array([0, -0.3, 1.2]), 1.1, rng, Noise3(0.4, seed + 4)))
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # standing stones with spirals, pebble ring, brazier
    stone = crust_fn(seed + 2, amp=0.15, crack=0.06, cell=1.2)
    gops = []
    for c, hgt, yaw in (((-7.6, 4.6), 5.6, 20), ((7.4, 5.2), 4.4, -30)):
        b = np.array([c[0], c[1], H])
        M = rot_matrix(0, 0, yaw)
        gops.append(("add", Displace(Box(b + np.array([0, 0, hgt / 2]), np.array([1.2, 0.8, hgt / 2]), 0.5, M), stone, 0.2), 0.1))
        for t in np.linspace(0, 3 * math.pi, 14):
            r = 0.15 + 0.12 * t
            q = b + M @ np.array([r * math.cos(t), -0.85, hgt * 0.6 + r * math.sin(t)])
            gops.append(("add", Sphere(q, rf(0.24)), 0.02))  # carved spiral
    for j in range(10):
        a = 2 * math.pi * j / 10
        gops.append(("add", Ellipsoid((math.cos(a) * 9.6, math.sin(a) * 9.6, H + 0.15), (0.6, 0.5, 0.35)), 0.1))
    bz = np.array([5.6, -6.4, H])
    for j in range(3):
        a = 2 * math.pi * j / 3
        gops.append(("add", Cone(bz + np.array([math.cos(a) * 0.9, math.sin(a) * 0.9, 0]), bz + np.array([math.cos(a) * 0.6, math.sin(a) * 0.6, 1.6]), 0.25, 0.22), 0.04))
    gops.append(("add", Ellipsoid(bz + np.array([0, 0, 1.9]), (1.6, 1.6, 0.6)), 0.08))  # bowl
    gops += _flame_ops(bz + np.array([0, 0, 2.6]), 1.0, np.random.default_rng(seed + 9), Noise3(0.4, seed + 5))  # fire
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (headdress and staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/orc_shaman.py",
#  "items": [
#   {"id": "detail:orc_shaman", "name": "Orc Shaman", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/orc_shaman.jpg", "hp_note": "Orc caster", "engraved": "Orc caster",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "forest", "grassland", "hills", "mountain", "swamp", "underdark"],
#     "features": ["flames", "horns headdress", "pointed ears", "tusks"],
#     "gear": ["bone headdress", "necklace", "pouches", "wolf pelt"],
#     "origin": ["britannic"],
#     "pose": ["standing, hand raised with fire"],
#     "race": ["orc"],
#     "role": ["caster"],
#     "weapons": ["spirit-fire", "totem staff"]}}
#  ]}
# ///
