"""La Llorona, Medium, 25 mm base: the Weeping Woman of Hispanic American (Latin American) folklore, a
vengeful ghost who roams near bodies of water mourning the children she drowned in the river; whoever
hears her crying suffers misfortune or death. She appears as a woman in a flowing white dress, wet in
many versions, her long black hair loose and her face covered by a vaporous veil that hides its
anguish. Here she wades at the edge of a river at night, one hand pressed to her veiled face as she
wails, the other reaching out over the water.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), after the Yuki-onna's.
- Dress: a long gown in clinging, straight wet folds from the bodice to the hem, which flares and sinks
  into the water; long sleeves, the reaching one hanging heavy and dripping.
- Veil: a thin sheet over the head and face, falling over the shoulders to a rolled hem, with soft folds
  from the crown. The face shows through only as the bridge of the nose, the eye hollows and the hollow of
  a mouth open in a wail.
- Hair: long, loose black hair falling from under the veil down the back.
- Hands: slender (`ghoul._hand`); the right pressed to the face, the left open, reaching.

Base (earth): the river, a smooth water surface over most of the base with ripple rings spreading from
her hem, and the bank behind her with reeds and stones.

FDM: the whole figure grows 0.12 mm; the hair locks, reeds and the veil's hem are thicker and the reed
blades splay less.

Folklore ghost (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "La Llorona", "diam": 25.0, "size": "M", "height": 22.0, "color": (214, 216, 220)}
TAGS = {"category": "monster", "race": "la llorona", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["dress", "veil"], "armor": "none",
        "features": ["long hair", "veil", "wet dress", "wailing", "river", "reeds"],
        "pose": "wading, hand to face, reaching out"}
HEAD_TOP = None
WATER = 0.55  # water surface above the base top


def build(seed=1550):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.1)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (0.0, 1.0, Z(13.4)), "pelvis_rot": (-2, 0, 4), "chest_rot": (10, 0, -4),
            "head_rot": (18, 0, 8), "span_mul": 0.85, "head_scale": 0.98, "arm_mul": 1.0,
            "ankle": {-1: (-1.2, 1.0, Z(1.2)), 1: (1.2, 1.0, Z(1.2))},
            "hand": {-1: (-0.8, -3.7, Z(19.6)), 1: (4.6, -6.6, Z(16.0))},
            "elbow_pole": {-1: (-1.0, 0.2, -1.0), 1: (1.0, 0.6, -0.5)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.5, chest_mul=0.88)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    # ---- gown: clinging wet folds from the bodice to a flared hem sunk in the water
    pel, chest = J["pelvis"], J["chest"]
    for j in range(22):
        a = 2 * math.pi * (j + 0.3 * math.sin(j * 2.1)) / 22
        d = np.array([math.cos(a), math.sin(a), 0])
        top = chest + d * np.array([1.8, 1.3, 0]) - np.array([0, 0, 0.8])
        mid = np.array([pel[0] + d[0] * 2.3, pel[1] + d[1] * 2.0, pel[2] - 4.2])
        trail = 1.6 if d[1] > 0 else 0.0
        bot = np.array([pel[0] + d[0] * 4.1 + 0.2, pel[1] + d[1] * 3.6 + 0.5 + trail * d[1], Z(0.2)])
        f.add(Tube([top, mid, bot], [0.6, 0.7, 0.95 + 0.15 * math.sin(j * 1.7)]), k=0.45)
    fwd_c, up_c, sd_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0]), Rc @ np.array([1.0, 0, 0])
    f.add(Ellipsoid(chest + up_c * 0.2, np.array([3.0, 2.2, 2.9]) * s, Rc), k=0.6)  # bodice
    f.add(Ellipsoid(chest + up_c * 2.0, np.array([3.7, 1.8, 1.1]) * s, Rc), k=0.8)  # sloping shoulders
    f.add(Torus(chest - up_c * 2.2, up_c, 2.0 * s, rf(0.2)), k=0.08)  # sash at the waist
    # ---- sleeves: long, the reaching one hanging heavy and dripping
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(sh, el, 1.05, 1.05), k=0.3)
        f.add(Cone(el, wr - ax * 0.25, 1.05, 1.25), k=0.3)
        if sx == 1:
            hang = (el + wr) / 2 + np.array([0, 0.2, -1.4])
            f.add(Ellipsoid(hang, (0.75, 1.5, 1.6)), k=0.6)
            for t, dz in ((0.25, 1.3), (0.55, 1.6), (0.8, 1.1)):  # drips from the sleeve
                q = el + (wr - el) * t + np.array([0, 0.25, -2.6])
                f.add(Cone(q + np.array([0, 0, 0.4]), q - np.array([0, 0, dz]), rf(0.28), rf(0.22)), k=0.12)
                f.add(Sphere(q - np.array([0, 0, dz]), rf(0.3)), k=0.05)
        ho = OpList()
        if sx == -1:  # pressed to the face, palm in
            _hand(ho, wr, _n(ax + np.array([0, 0, 0.9])), np.array([0, 1.0, 0.1]), s=0.82, spread=8.0, curl=12.0, talon=0.3)
        else:  # reaching, open, palm down
            _hand(ho, wr, _n(ax + np.array([0, 0, -0.15])), np.array([0, 0, -1.0]), s=0.85, spread=18.0, curl=24.0, talon=0.35)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- veil: a thin sheet standing off the head and face, falling over the shoulders to a hemmed edge
    Rh, hs = J["Rh"], J["hs"]
    fwd_h, up_h = Rh @ np.array([0, -1.0, 0]), Rh @ np.array([0, 0, 1.0])
    f.add(Ellipsoid(P((0, 0.1, 0.35)), np.array([2.5, 2.75, 2.45]) * hs, Rh), k=0.3)  # over the head and face
    f.add(Ellipsoid(P((0, -0.7, -1.9)), np.array([1.95, 1.4, 1.7]) * hs, Rh), k=0.7)  # falling past the chin
    vc = chest + up_c * 0.3 - fwd_c * 0.1  # centre of the veil's hem
    vr = 4.9 * s
    f.add(Cone(P((0, 0.3, 0.3)), vc, 2.3 * hs, vr), k=0.9)  # over the shoulders
    f.add(Torus(vc, up_c, vr - 0.05, config.fdm_pick(0.3, 0.55)), k=0.12)  # rolled hem
    for j in range(9):  # soft folds from the crown to the hem
        a = 2 * math.pi * (j + 0.5) / 9
        e = vc + vr * (sd_c * math.cos(a) + fwd_c * math.sin(a))
        f.add(Tube([P((0, 0.2, 2.0)) + (e - vc) * 0.25, (P((0, 0.2, 0.0)) + e) / 2 + (e - vc) * 0.18, e], [0.3, 0.38, 0.42]), k=0.35)
    # the face shows through: bridge of the nose and a mouth open in a wail
    nose_o = P((0, -0.4, -0.4))
    p = f.surface_point(nose_o, fwd_h)
    if p is not None:
        f.add(Ellipsoid(p - fwd_h * 0.05, (0.28, 0.3, 0.55), Rh), k=0.2)
    mo = P((0, -0.6, -1.6))
    p = f.surface_point(mo, _n(fwd_h - up_h * 0.2))
    if p is not None:
        f.sub(Ellipsoid(p + fwd_h * 0.1, (0.46, 0.45, 0.72), Rh), k=0.15)
    for sx in (-1, 1):  # the eye hollows behind the veil
        p = f.surface_point(P((sx * 0.6, -0.6, 0.15)), _n(fwd_h + Rh @ np.array([sx * 0.25, 0, 0])))
        if p is not None:
            f.sub(Ellipsoid(p + fwd_h * 0.05, (0.46, 0.34, 0.3), Rh), k=0.15)
    # ---- hair: long and loose, falling from under the veil's hem down the back
    for j in range(9):
        a = math.radians(40 + 100 * j / 8)
        root = vc + vr * 0.86 * (sd_c * math.cos(a) - fwd_c * math.sin(a)) + up_c * 0.2
        inward = np.array([pel[0] - root[0], pel[1] - root[1], 0.0]) * 0.14
        end = root + inward - up_c * (6.8 + rng.uniform(-0.8, 0.8))
        f.add(Tube([root, (root + end) / 2 + inward * 0.2, end], [config.fdm_pick(0.5, 0.6), config.fdm_pick(0.48, 0.58), config.fdm_pick(0.38, 0.52)]), k=0.25)
    f.d -= config.fdm_pick(0.0, 0.12)  # FDM: the whole figure grows 0.12 mm (slender wrists, ankles, hair)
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
    # ---- the river: smooth water with ripple rings round the hem; the bank behind with reeds and stones
    gops = []
    wz = H + WATER
    gops.append(("add", Box((0, 0, wz - 0.45), (R_top, R_top, 0.45), 0.3), 0.0))  # water over the whole base
    hem = np.array([pel[0] + 0.2, pel[1] + 0.5, wz])
    for rr_ in (4.4, 5.9, 7.5, 9.2):  # low, broad ripple rings
        gops.append(("add", Torus(hem - np.array([0, 0, 0.22]), (0, 0, 1.0), rr_, config.fdm_pick(0.38, 0.45)), 0.25))
    sn = Noise3(0.9, seed + 5)
    crag = lambda X, Y, Z: 0.22 * sn(X, Y, Z)  # noqa: E731
    gops.append(("add", Displace(Ellipsoid((0, 10.4, H + 0.1), (R_top, 3.6, 1.1)), crag, 0.3), 1.0))  # the bank
    for (x, y, a, b, c) in ((-6.6, 6.0, 1.3, 1.0, 0.9), (7.4, 5.2, 1.1, 0.9, 0.8), (3.6, 9.6, 0.9, 0.8, 0.6)):
        gops.append(("add", Displace(Ellipsoid((x, y, H + 0.3), (a, b, c)), crag, 0.3), 0.2))  # stones
    for (x, y, n, hgt) in ((-8.4, 4.0, 4, 7.5), (8.6, 2.4, 3, 7.0), (-3.4, 8.8, 4, 8.0), (5.2, 8.6, 3, 6.0), (-9.6, -3.4, 3, 5.0)):
        for i in range(n):  # a clump of reed blades, splaying and bending over
            a = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            hh = hgt * rng.uniform(0.7, 1.0)
            b = np.array([x, y, H + 0.3]) + d * 0.3
            sp = config.fdm_pick(1.0, 0.55)  # FDM: the blades splay less, so none stands out as a lone sliver
            gops.append(("add", Tube([b, b + d * 0.6 * sp + np.array([0, 0, hh * 0.55]), b + d * 1.8 * sp + np.array([0, 0, hh])],
                                     [config.fdm_pick(0.46, 0.7), config.fdm_pick(0.4, 0.64), config.fdm_pick(0.33, 0.58)]), 0.1))
        if hgt > 6.8:  # a cattail on its stem
            t = np.array([x, y, H + hgt + 1.2])
            gops.append(("add", Cone((x, y, H + 0.3), t, config.fdm_pick(0.36, 0.62), config.fdm_pick(0.33, 0.58)), 0.05))
            gops.append(("add", Ellipsoid(t - np.array([0, 0, 1.4]), (0.5, 0.5, 1.1)), 0.1))
    ground = field_from_ops(gops, config.vox(0.09), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/la_llorona.py",
#  "items": [
#   {"id": "detail:la_llorona", "name": "La Llorona", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/la_llorona.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban", "water"],
#     "features": ["long hair", "reeds", "river", "veil", "wailing", "wet dress"],
#     "gear": ["dress", "veil"],
#     "origin": ["latin american"],
#     "pose": ["wading, hand to face, reaching out"],
#     "race": ["la llorona"],
#     "role": ["ghost"]}}
#  ]}
# ///
