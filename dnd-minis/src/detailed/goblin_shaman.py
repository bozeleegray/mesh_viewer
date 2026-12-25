"""Goblin Shaman, Small, 25 mm base: a wizened, hunched goblin witch-doctor capering beside a smoking
ritual cauldron, a gnarled staff topped with a horned animal skull, feathers and dangling charms thrust up
in its right hand, and the left hand flung out with a lick of witch-fire dancing on the palm.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at goblin proportions
(scale 0.7, big head, long arms, bandy legs). Head, built here: a large bald cranium, long drooping
pointed ears, a long hooked nose, a wide fanged grin, heavy brow and beady eyes, warts. Hands: long
clawed fingers (`ghoul._hand`) and a fist round the staff. Bare, long-toed feet.

Gear: a mantle of layered feathers over the shoulders, a necklace of finger bones and teeth, a ragged
hide loincloth, bone bracelets; the staff (a crooked shaft wound with cord) topped with a horned skull,
two feathers and three dangling bone charms. Fire: the Imp's licking flame (`imp._flame_ops`).

Base (rocky): a small three-legged cauldron over a ring of fire stones with a curl of smoke, a fallen
feather, and pebbles.

Generic goblin spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.imp import _flame_ops
from detailed.parts import skull_ops
from detailed.undead import Tube

META = {"name": "Goblin Shaman", "diam": 25.0, "size": "S", "height": 17.0, "color": (108, 124, 76)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "caster",
        "weapons": ["staff", "witch-fire"], "gear": ["feather mantle", "bone necklace", "loincloth", "cauldron"], "armor": "hide",
        "features": ["pointed ears", "hooked nose", "fangs", "warts", "claws", "flames"], "pose": "capering, staff raised"}
HEAD_TOP = None


def _feather(f, root, d, ln, rf):
    """A feather: a flat vane along a quill."""
    d = _n(d)
    side = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.9 else np.cross(d, (1.0, 0, 0)))
    f.add(FlatCone(root, root + d * ln, 0.35, rf(0.2), config.fdm_pick(0.55, 0.65), side=side, rr=0.15), k=0.05)


def build(seed=707):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    S = 0.7
    pose = {"scale": S, "pelvis": (0.0, 1.0, Z(8.0)), "pelvis_rot": (12, 0, 10), "chest_rot": (26, 0, 12),
            "head_rot": (-30, 0, -14), "span_mul": 0.95, "head_scale": 1.25, "arm_mul": 1.2, "leg_mul": 0.9,
            "ankle": {-1: (-2.4, 2.6, Z(0.9)), 1: (2.0, -1.4, Z(1.4))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.7, -1.0, 0.0), 1: (0.7, -1.0, 0.0)},
            "hand": {-1: (-3.6, -1.0, Z(15.0)), 1: (5.2, -3.4, Z(10.6))},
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
    # feather mantle over the shoulders
    chest = J["chest"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    for row in range(2):
        for j in range(11):
            a = math.pi * (-0.15 + 1.3 * j / 10)
            d = sdc * math.cos(a) - fwd_c * math.sin(a) * 0.9
            root = J["neck"] - upc * (0.4 + 0.9 * row) + d * (1.6 + 0.5 * row) * S
            _feather(f, root, d * 0.5 - upc * 1.0, 2.0 + 0.4 * row, rf)
    # necklace of bones and teeth
    for j in range(9):
        a = math.pi * (0.15 + 0.7 * j / 8)
        q = J["neck"] - upc * 0.9 + (sdc * math.cos(a) + fwd_c * math.sin(a)) * 1.7 * S
        f.add(Sphere(q, rf(0.24)), k=0.03)
        if j % 2:
            f.add(Cone(q, q - upc * 0.7, rf(0.26), rf(0.2)), k=0.03)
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
    # hands: staff (right), clawed hand with flame (left)
    hr = J[("hand", -1)]
    sax = _n(np.array([0.1, -0.2, 1.0]))
    for op, q, k in sum(fist_ops(hr, sax, (-1.0, 0, 0), s=S * 1.2, rh=config.r_haft(0.42)), []):
        f.apply(q, op, k)
    s0, s1 = np.array([hr[0] - 0.8, hr[1] + 1.6, Z(0.3)]), hr + sax * 5.0
    mid = (s0 + s1) / 2 + np.array([0.5, 0, 0])
    f.add(Tube([s0, mid, hr, s1], [config.r_haft(0.42)] * 4), k=0.05)  # crooked staff
    for t in (0.55, 0.62, 0.69):
        q = s0 + (mid - s0) * 2 * t if t < 0.5 else mid + (hr - mid) * (2 * t - 1)
        f.add(Torus(q, _n(hr - mid), config.r_haft(0.42) + 0.1, rf(0.2)), k=0.02)  # cord wraps
    st = s1 + sax * 0.9
    for op, q, k in skull_ops(st, yaw=0.0, pitch=-10.0, scale=0.45):
        f.apply(q, op, k)
    for sx in (-1, 1):  # horns on the skull
        f.add(Tube([st + np.array([sx * 0.6, 0.2, 0.6]), st + np.array([sx * 1.6, 0.4, 1.4]), st + np.array([sx * 1.7, -0.4, 2.3])], [0.32, 0.26, rf(0.2)]), k=0.05)
        _feather(f, st + np.array([sx * 0.7, 0.6, -0.4]), np.array([sx * 0.6, 0.4, -1.0]), 2.4, rf)
    for j in range(3):  # dangling charms
        a0 = st + np.array([(j - 1) * 0.7, -0.5, -0.9])
        f.add(Cone(a0, a0 - np.array([0, 0, 1.4]), rf(0.2), rf(0.2)), k=0.02)
        f.add(Sphere(a0 - np.array([0, 0, 1.6]), rf(0.32)), k=0.02)
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.2, 1.0]), s=0.85, spread=30.0, curl=24.0, talon=0.8)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    f.apply_ops(_flame_ops(J[("hand", 1)] + np.array([0, -0.3, 1.0]), 0.85, rng, Noise3(0.4, seed + 4)))
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.3, 2.4))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # cauldron over fire stones, smoke curl, pebbles
    gops = []
    cc = np.array([6.2, 4.4, H])
    for j in range(7):
        a = 2 * math.pi * j / 7
        gops.append(("add", Ellipsoid(cc + np.array([math.cos(a) * 2.7, math.sin(a) * 2.7, 0.35]), (0.8, 0.65, 0.5)), 0.15))  # fire stones
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.3
        gops.append(("add", Cone(cc + np.array([math.cos(a) * 1.3, math.sin(a) * 1.3, 0.1]), cc + np.array([math.cos(a) * 1.1, math.sin(a) * 1.1, 1.4]), 0.3, 0.28), 0.05))  # legs
    gops.append(("add", Ellipsoid(cc + np.array([0, 0, 2.4]), (2.0, 2.0, 1.6)), 0.1))  # pot
    gops.append(("add", Torus(cc + np.array([0, 0, 3.6]), (0, 0, 1.0), 1.5, rf(0.36)), 0.08))  # rim
    gops.append(("sub", Ellipsoid(cc + np.array([0, 0, 3.8]), (1.3, 1.3, 0.6)), 0.08))  # mouth
    gops.append(("add", Ellipsoid(cc + np.array([0, 0, 3.4]), (1.25, 1.25, 0.22)), 0.06))  # brew surface
    sm = [cc + np.array([0, 0, 3.6]), cc + np.array([0.6, 0.3, 5.0]), cc + np.array([-0.2, 0.6, 6.4]), cc + np.array([0.5, 0.2, 7.6])]
    gops.append(("add", Tube(sm, [0.6, 0.7, 0.6, 0.45]), 0.1))  # curl of smoke
    for c, r in (((-7.0, -5.6), 0.7), ((-8.4, 3.0), 0.5), ((3.0, -9.0), 0.6)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7)), 0.15))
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
# {"path": "dnd-minis/src/detailed/goblin_shaman.py",
#  "items": [
#   {"id": "detail:goblin_shaman", "name": "Goblin Shaman", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/goblin_shaman.jpg", "hp_note": "Goblin caster", "engraved": "Goblin caster",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["claws", "fangs", "flames", "hooked nose", "pointed ears", "warts"],
#     "gear": ["bone necklace", "cauldron", "feather mantle", "loincloth"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["capering, staff raised"],
#     "race": ["goblin"],
#     "role": ["caster"],
#     "weapons": ["staff", "witch-fire"]}}
#  ]}
# ///
