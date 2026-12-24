"""Pazuzu, Medium, 25 mm base: the king of the wind demons of Mesopotamian myth (Assyria and Babylonia),
a combination of animal and human parts: a face with gazelle horns, human ears, a doglike muzzle,
bulging eyes and wrinkled cheeks; a scaled body; birds' talons for feet; two pairs of wings and a
scorpion's tail. He stands as his statuettes do, the right hand raised and the left held down.

Body on the human kit through `myth_kit.figure_build`, lean and upright, with a scaled hide (a fine
cracked-crust texture, `magma_mephit.crust_fn`). Built here:
- Head: a rounded cranium, a short, broad muzzle with a nose pad and a snarling, open mouth with fangs,
  bulging round eyes under a heavy brow, furrowed wrinkles across the cheeks, small human ears, and two
  long, slender gazelle horns ringed with growth ridges, sweeping up and back.
- Wings: two pairs of feathered wings (`myth_kit.wing_ops`, the Gynosphinx's wing): the upper pair
  raised and spread from the shoulders, the lower pair spread down and out from below them.
- Feet: eagle talons (`myth_kit.talon_feet`) on scaly shanks.
- Tail: a segmented scorpion's tail (`myth_kit.scorpion_tail`) arching up behind, the sting forward.
- Hands: open, clawed; the right raised beside the head, palm out, the left held down at the side.

Base (rocky): wind-scoured ground with stones.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.human import open_hand_ops
from detailed.magma_mephit import crust_fn
from detailed.myth_kit import figure_build, scorpion_tail, talon_feet, wing_ops
from detailed.undead import Tube

META = {"name": "Pazuzu", "diam": 25.0, "size": "M", "height": 30.0, "color": (120, 104, 84)}
TAGS = {"category": "monster", "race": "pazuzu", "creature_type": "fiend", "role": "king of the wind demons",
        "weapons": ["claws", "bite", "sting"], "gear": [], "armor": "scale",
        "features": ["gazelle horns", "dog muzzle", "bulging eyes", "four wings", "talons", "scorpion tail", "scales"],
        "pose": "standing, right hand raised, left hand down"}
HEAD_TOP = None


def pose(Z):
    return {"scale": 0.95, "pelvis": (0.0, 0.4, Z(15.1)), "pelvis_rot": (0, 0, 0), "chest_rot": (-2, 0, 0),
            "head_rot": (4, 0, 0), "span_mul": 1.0, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 0.95,
            "ankle": {-1: (-1.9, 0.9, Z(2.9)), 1: (1.9, 0.0, Z(2.9))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-4.4, -1.2, Z(26.4)), 1: (4.4, -0.3, Z(11.8))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (0.5, 1.0, 0.0)}}


def head(J):
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, rr=np.eye(3): Ellipsoid(P(q), np.asarray(r, float) * hs, Rh @ rr)  # noqa: E731
    rf = config.r_feature
    body = [("add", E((0, 0.3, 0.2), (1.75, 2.0, 1.85)), 0.0),  # cranium
            ("add", Cone(P((0, -1.3, -0.35)), P((0, -3.3, -0.55)), 1.2 * hs, 0.85 * hs), 0.55),  # broad muzzle
            ("add", Cone(P((0, -1.1, -1.25)), P((0, -2.9, -1.85)), 0.85 * hs, 0.55 * hs), 0.35),  # lower jaw, dropped
            ("add", E((0, -1.55, 0.75), (1.45, 0.5, 0.4)), 0.3),  # heavy brow
            ("add", Cone(P((0, 0.5, -1.4)), J["neck"], 1.35 * hs, 1.8 * J["s"]), 0.6)]  # throat
    det = [("sub", Ellipsoid(P((0, -2.6, -1.05)), np.array([0.62, 1.2, 0.32]) * hs, Rh), 0.06),  # gape
           ("add", E((0, -3.5, -0.3), (0.5, 0.35, 0.36)), 0.08)]  # nose pad
    for sx in (-1, 1):
        det += [("add", Sphere(P((sx * 0.78, -1.55, 0.25)), 0.44 * hs), 0.06),  # bulging eye
                ("add", E((sx * 0.78, -1.6, 0.55), (0.5, 0.3, 0.16)), 0.06),  # upper lid
                ("add", E((sx * 1.85, 0.35, -0.1), (0.3, 0.55, 0.8), rot_matrix(0, 0, -sx * 18)), 0.12)]  # human ear
        for j in range(3):  # wrinkles across the cheek
            a, b = P((sx * (0.95 + 0.12 * j), -2.4 + 0.25 * j, -0.05 - 0.3 * j)), P((sx * (1.25 + 0.1 * j), -1.3 + 0.2 * j, -0.3 - 0.3 * j))
            det.append(("sub", Cone(a, b, 0.07), 0.04))
        for j in range(4):  # fangs, upper and lower
            y = -3.1 + 0.45 * j
            det.append(("add", Cone(P((sx * (0.58 - 0.03 * j), y, -0.75)), P((sx * (0.55 - 0.03 * j), y, -1.15)), rf(0.2), rf(0.12)), 0.03))
            det.append(("add", Cone(P((sx * (0.5 - 0.03 * j), y + 0.2, -1.5)), P((sx * (0.5 - 0.03 * j), y + 0.2, -1.12)), rf(0.18), rf(0.12)), 0.03))
        # gazelle horn, ringed
        hp = [P((sx * 0.55, -0.4, 1.55)), P((sx * 0.75, 0.3, 3.4)), P((sx * 0.85, 1.5, 4.9)), P((sx * 0.8, 3.0, 5.6))]
        det.append(("add", Tube(hp, [0.36 * hs, 0.3 * hs, 0.22 * hs, rf(0.14)]), 0.12))
        for t in np.linspace(0.08, 0.6, 6):
            i = min(int(t * 3), 2)
            u = t * 3 - i
            q = hp[i] + (hp[i + 1] - hp[i]) * u
            det.append(("add", Torus(q, hp[i + 1] - hp[i], (0.34 - 0.14 * t) * hs, rf(0.1)), 0.04))
    return body, det, P, P((0, 0.3, 2.05))


def body_extra(J):
    ops = []
    Rc, ch = J["Rc"], J["chest"]
    for sx in (-1, 1):
        up_root = ch + Rc @ np.array([sx * 1.4, 1.9, 1.6])
        ops += wing_ops(sx, up_root, rot_matrix(0, 0, -sx * 24), s=0.9, grow=0.22)  # upper pair, raised
        lo_root = ch + Rc @ np.array([sx * 1.2, 2.0, -0.8])
        ops += wing_ops(sx, lo_root, rot_matrix(0, 0, -sx * 30) @ np.diag([1.0, 1.0, -1.0]), s=0.8, grow=0.22)  # lower pair, down
    z = J["pelvis"][2]
    ops += scorpion_tail(J["pelvis"] + np.array([0, 2.0, -0.6]),
                         [(0, 4.2, z - 1.8), (0, 5.8, z - 0.6), (0, 6.8, z + 1.6), (0, 6.8, z + 4.2), (0, 5.9, z + 6.2)],
                         r0=0.75, r1=0.48)
    return ops


def hands(f, J, P):
    s = J["s"]
    for op, q, k in open_hand_ops(J[("hand", -1)], (0, 0.15, 1.0), (0, -1.0, 0), s=s, spread=1.3):
        f.apply(q, op, k)
    for op, q, k in open_hand_ops(J[("hand", 1)], (0.05, 0, -1.0), (-1.0, 0, 0), s=s, spread=1.1):
        f.apply(q, op, k)
    for sx, fw in ((-1, np.array([0, 0.15, 1.0])), (1, np.array([0.05, 0, -1.0]))):  # claws at the finger tips
        h = J[("hand", sx)]
        sd = np.cross(fw, (0, -1.0, 0)) if sx < 0 else np.cross(fw, (-1.0, 0, 0))
        sd = sd / np.linalg.norm(sd)
        for i in range(4):
            tip = h + sd * (-0.6 + 0.4 * i) * s + fw * 1.85 * s
            f.add(Cone(tip, tip + fw * 0.45 + np.array([0, -0.15, 0]), config.r_feature(0.16), config.r_feature(0.08)), k=0.03)


def stones(H, rng):
    ops = []
    for (x, y, r) in [(-7.5, -5.0, 1.0), (7.8, -5.6, 0.8), (-8.4, 4.0, 0.7), (6.0, 7.2, 0.9), (2.0, -9.4, 0.6)]:
        ops.append(("add", Ellipsoid((x, y, H), (r, r * 0.8, r * 0.6), rot_matrix(0, 0, x * 17)), 0.2))
    return ops


def build(seed=9191):
    global HEAD_TOP
    H = base_dims(25.0)[1]
    skin = crust_fn(seed, amp=0.05, crack=0.04, cell=0.36)
    m, HEAD_TOP, _ = figure_build(pose(lambda z: H + z), head, seed, feet=lambda J, g: talon_feet(J, g, s=1.45), extras=[hands],
                                  ground_ops=stones, base_style="rocky", skin_fn=skin, z_top=36.0, h=0.086, body_extra=body_extra)
    return m


def measure_height(m):
    """Top of the skull above the base top (horns excluded)."""
    return HEAD_TOP
