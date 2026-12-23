"""Bean-nighe, Medium, 25 mm base: the washer at the ford of Scottish Highland folklore, a small, stooped
crone who kneels at a lonely stream washing the grave-clothes of those about to die. She kneels on the
stones at the water's edge in a ragged hooded shawl, wringing a long shroud in her bony hands. The
shroud trails over a rock into the stream, with a wooden washing beetle beside her.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), small and
bent, kneeling with her knees on the bank and her feet tucked behind.
- Clothing: a ragged hooded shawl over her head and shoulders with a torn, fringed hem, and a heavy
  skirt spread over her knees.
- Face: in the shadow of the hood, gaunt, with a long nose, a single prominent front tooth, a jutting
  chin and long lank hair falling from the hood.
- Hands: long and bony, wringing the shroud between them (`ghoul._hand`).
- Feet: webbed duck-like feet showing behind her (the folklore mark).
- Shroud: a long, twisted rope of cloth through her hands that falls over a rock and spreads flat into
  the water.

Base (rocky): a stream bank, with a solid water slab with ripple rings across the front half,
stepping stones and a wooden washing beetle (paddle) on the bank.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Bean-nighe", "diam": 25.0, "size": "M", "height": 12.0, "color": (120, 128, 118)}
TAGS = {"category": "monster", "race": "bean-nighe", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": ["shroud", "shawl", "washing beetle"], "armor": "none",
        "features": ["hood", "long nose", "webbed feet", "lank hair", "stream"],
        "pose": "kneeling at a stream, wringing a shroud"}
HEAD_TOP = None


def build(seed=1745):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    W = H + 0.9  # water surface (front half)
    pose = {"scale": 0.85, "pelvis": (0.0, 3.6, Z(6.0)), "pelvis_rot": (20, 0, 0), "chest_rot": (36, 0, 0),
            "head_rot": (-30, 0, 0), "span_mul": 0.85, "head_scale": 0.95, "arm_mul": 1.05, "leg_mul": 0.85,
            "ankle": {-1: (-1.6, 7.6, Z(1.0)), 1: (1.6, 7.6, Z(1.0))},
            "knee_pole": {-1: (-0.1, -1.0, -0.2), 1: (0.1, -1.0, -0.2)},
            "hand": {-1: (-1.2, -3.4, Z(6.0)), 1: (1.2, -3.6, Z(7.2))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.4), 1: (1.0, 0.3, -0.4)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.0, chest_mul=0.85)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0)
        ops += leg_ops(J, sx, trouser=1.1)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.85)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(20.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    # face: long nose, single tooth, jutting chin, sunken cheeks
    f.add(Cone(P((0, -2.1, 0.2)), P((0, -3.2, -0.9)), rf(0.36 * hs), rf(0.24 * hs)), k=0.2)
    f.add(Box(P((0.1, -2.35, -1.25)), np.array([0.18, 0.12, 0.3]) * hs, 0.05, Rh), k=0.02)  # single front tooth
    f.add(Sphere(P((0, -2.1, -2.1)), 0.55 * hs), k=0.3)  # jutting chin
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 1.3, -1.7, -0.9)), 0.45 * hs), k=0.15)
    # ---- hooded shawl with a ragged hem
    nz = Noise3(0.6, seed + 2)
    f.add(Ellipsoid(P((0, 1.0, 0.7)), np.array([2.45, 2.7, 2.55]) * hs, Rh), k=0.3)  # hood, set back off the face
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.9, -0.6, -0.4)), np.array([0.55, 1.6, 1.9]) * hs, Rh), k=0.3)  # hood sides framing the face
    chest, up_c, fwd_c = J["chest"], Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    f.add(Ellipsoid(chest, np.array([2.9, 2.3, 2.8]) * s, Rc), k=0.6)  # bodice
    f.add(Displace(Ellipsoid(chest + up_c * 1.9, np.array([4.0, 2.6, 1.5]) * s, Rc), lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.6)  # shawl over the shoulders
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        f.add(Cone(sh, sh + (el - sh) * 0.75, 1.25 * s, 1.0 * s), k=0.3)  # shawl sleeve to the elbow
    for j in range(14):  # shawl falling over the shoulders and back in ragged points
        a = 2 * math.pi * j / 14
        d = Rc @ np.array([math.cos(a), math.sin(a), 0])
        top = J["neck"] + d * 1.2 * s
        bot = chest + d * 3.0 * s - up_c * (1.6 + rng.uniform(0, 1.2))
        f.add(Displace(Cone(top, bot, 0.7, 0.5), lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.5)
    for sx in (-1, 1):  # lank hair from under the hood
        for j in range(2):
            r0 = P((sx * (1.2 + 0.3 * j), -1.4, -0.6))
            f.add(Tube([r0, r0 - up_h * 1.4 + fwd_h * 0.3, r0 - up_h * 2.8 + fwd_h * 0.2], [rf(0.3), rf(0.28), rf(0.26)]), k=0.05)
    # heavy skirt spread over the knees and to the ground
    pel = J["pelvis"]
    for j in range(16):
        a = 2 * math.pi * j / 16
        d = np.array([math.cos(a), math.sin(a), 0])
        top = pel + d * 2.4 * s + np.array([0, 0, 1.0])
        bot = np.array([pel[0] + d[0] * 3.6, pel[1] + d[1] * 3.4 - 1.0, Z(0.5)])
        f.add(Cone(top, bot, 0.7, 0.75), k=0.5)
    for sx in (-1, 1):  # webbed feet showing behind
        an = J[("ankle", sx)]
        fb = np.array([an[0], an[1] + 0.6, Z(0.35)])
        for a in (-30, 0, 30):
            d = rot_matrix(0, 0, a) @ np.array([0, 1.0, 0])
            f.add(Cone(fb, fb + d * 1.6, 0.3, rf(0.22)), k=0.05)  # toes
        f.add(Ellipsoid(fb + np.array([0, 1.0, -0.1]), (0.9, 0.8, 0.22)), k=0.1)  # web
    # hands wringing the shroud
    hl, hr = J[("hand", 1)], J[("hand", -1)]
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0, -1.0]) if sx == 1 else np.array([0, 0, 1.0]),
              s=0.75, spread=6.0, curl=60.0, talon=0.3)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # shroud: twisted rope between the hands, falling over a rock into the stream and spreading flat
    rock = np.array([0.6, -6.0, H + 0.6])
    tw = [hl + np.array([0.2, -0.3, 0.6]), (hl + hr) / 2 + np.array([0, -0.4, -0.2]), hr + np.array([0, -0.4, -0.4]),
          rock + np.array([0, 0.6, 1.6]), rock + np.array([0, -1.2, 1.0]), np.array([0.4, -8.6, W + 0.1])]
    f.add(Tube(tw, [0.6, 0.65, 0.6, 0.65, 0.7, 0.6]), k=0.15)
    for t in np.linspace(0.1, 0.4, 5):  # twist ridges
        q = tw[0] + (tw[2] - tw[0]) * t * 2.0
        f.add(Torus(q, _n(tw[2] - tw[0]), 0.62, rf(0.2)), k=0.03)
    from detailed.faerie_dragon import _FlatEllipse
    f.add(_FlatEllipse(np.array([0.6, -9.6, W + 0.15]), (1.0, 0, 0), (0, 1.0, 0), (0, 0, 1.0), 2.4, 1.6, 0.35), k=0.3)  # spread in the water
    # ---- the stream: solid slab to the waterline across the front, rock, stepping stones, ripples
    wn = Noise3(0.6, seed + 7)
    X, Y, Zg = f.grid()
    f.add(Displace(Box(np.array([0, -7.0, (H - 0.6 + W) / 2]), np.array([R_top, 5.0, (W - H + 0.6) / 2]), 0.3),
                   lambda X, Y, Z: 0.05 * wn(X, Y, Z), 0.08), k=0.3)
    f.add(Displace(Ellipsoid(rock, (2.2, 1.6, 1.3)), lambda X, Y, Z: 0.15 * wn(X, Y, Z), 0.2), k=0.3)
    for (x, y, r) in ((-5.0, -6.5, 1.3), (5.4, -8.4, 1.1), (-6.4, -2.2, 1.4), (6.6, -3.0, 1.2)):
        f.add(Ellipsoid((x, y, W - 0.1), (r, r * 0.85, 0.7)), k=0.2)  # stepping stones
    for r in (2.8, 4.0):
        f.add(Torus(np.array([0.6, -9.6, W + 0.05]), (0, 0, 1.0), r, rf(0.22)), k=0.06)  # ripples
    # washing beetle on the bank
    bb = np.array([-4.6, 4.0, H + 0.4])
    M = rot_matrix(0, 0, 35)
    f.add(Box(bb, np.array([0.9, 1.6, 0.35]), 0.2, M), k=0.1)
    f.add(Cone(bb + M @ np.array([0, 1.6, 0]), bb + M @ np.array([0, 3.8, 0.1]), 0.35, 0.32), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.5, 3.1))[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the hood above the base top."""
    return HEAD_TOP
