"""Camazotz, Medium, 25 mm base: the "death bat" of Maya (Latin American) mythology, a bat spirit in the
service of the lords of the underworld, Xibalba. In the Popol Vuh the Hero Twins spend a night in the
House of Bats squeezed into their blowguns; when Hunahpu puts his head out to see whether the sun has
risen, Camazotz snatches it off and carries it to the ballcourt. In Classic Maya art the bat is a
leaf-nosed bat. Here the bat spirit crouches with its wings half raised, holding Hunahpu's head up by
the hair, the blowgun he hid in lying on the floor.

Body on the human kit through `myth_kit.figure_build`, crouched and leaning forward, with a fine leathery
skin, short sleek fur over the torso, shoulders and thighs (`bugbear.LockFur`), and clawed feet
(`myth_kit.talon_feet`).
- Head: a bat's: a round cranium, a short snout with a leaf nose (a spear-shaped blade standing up
  from a horseshoe-shaped pad), small beady eyes, enormous pointed ears, and the jaws open on long fangs.
- Wings: the Imp's bat wing (`imp._wing`: bones built as a hand with knuckles and talons, scalloped
  membranes to the flank), scaled up and half raised behind the shoulders.
- Hands: the right a fist raised high, gripping a hank of Hunahpu's hair (`human.fist_ops`); the left
  open and clawed (`human.open_hand_ops`), reaching forward.
- Hunahpu's head: a human head (`human.head_ops`) hanging by its hair, eyes shut, the neck cut ragged.

Base (flagstone): the floor of the House of Bats, with the dropped blowgun.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import FlatCone, _n, fur_pass
from detailed.human import fist_ops, head_ops, open_hand_ops
from detailed.imp import _wing
from detailed.myth_kit import Xf, figure_build, talon_feet
from detailed.undead import Tube

META = {"name": "Camazotz", "diam": 25.0, "size": "M", "height": 19.0, "color": (96, 84, 80)}
TAGS = {"category": "monster", "race": "camazotz", "creature_type": "fiend", "role": "death bat",
        "weapons": ["bite", "claws"], "gear": ["severed head"], "armor": "none",
        "features": ["bat wings", "leaf nose", "enormous ears", "fangs", "claws", "severed head", "blowgun"],
        "pose": "crouched, wings half raised, holding up a head"}
HEAD_TOP = None
WING_S = 1.4  # the Imp's wing, scaled


def pose(Z):
    return {"scale": 0.9, "pelvis": (0.0, 1.6, Z(11.6)), "pelvis_rot": (12, 0, 0), "chest_rot": (16, 0, 8),
            "head_rot": (-22, 0, -6), "span_mul": 1.0, "head_scale": 0.98, "arm_mul": 1.08, "leg_mul": 0.9,
            "ankle": {-1: (-2.5, -0.4, Z(2.7)), 1: (2.5, 2.4, Z(2.7))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-4.6, -3.0, Z(19.4)), 1: (4.4, -4.6, Z(11.6))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.5, -0.4)}}


def head(J):
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, rr=np.eye(3): Ellipsoid(P(q), np.asarray(r, float) * hs, Rh @ rr)  # noqa: E731
    rf = config.r_feature
    body = [("add", E((0, 0.3, 0.2), (1.65, 1.85, 1.65)), 0.0),  # cranium
            ("add", Cone(P((0, -1.0, -0.35)), P((0, -2.3, -0.5)), 1.05 * hs, 0.72 * hs), 0.5),  # short snout
            ("add", Cone(P((0, -0.9, -1.15)), P((0, -2.0, -1.8)), 0.8 * hs, 0.5 * hs), 0.35),  # lower jaw, dropped
            ("add", Cone(P((0, 0.5, -1.3)), J["neck"], 1.3 * hs, 1.75 * J["s"]), 0.6)]  # throat
    det = [("sub", Ellipsoid(P((0, -2.0, -1.0)), np.array([0.6, 1.0, 0.32]) * hs, Rh), 0.06),  # gape
           ("add", E((0, -2.55, -0.42), (0.6, 0.3, 0.32)), 0.08)]  # horseshoe pad round the nostrils
    # the leaf: a spear-shaped blade standing up from the snout tip, leaning back
    lb, lt = P((0, -2.55, -0.25)), P((0, -2.15, 1.05))
    det.append(("add", FlatCone(lb, lt, 0.5 * hs, rf(0.16), config.fdm_pick(0.62, 1.05), side=Rh @ np.array([1.0, 0, 0]), rr=0.25), 0.12))
    det.append(("add", Cone(P((0, -2.45, -0.1)), P((0, -2.2, 0.75)), rf(0.22), rf(0.18)), 0.06))  # midrib
    for sx in (-1, 1):
        det += [("sub", Sphere(P((sx * 0.25, -2.75, -0.5)), 0.13 * hs), 0.04),  # nostrils
                ("add", Sphere(P((sx * 0.72, -1.45, 0.25)), 0.26 * hs), 0.04)]  # beady eye
        det.append(("add", Cone(P((sx * 0.55, -2.15, -0.75)), P((sx * 0.5, -2.2, -1.55)), rf(0.22), rf(0.1)), 0.03))  # upper fang
        det.append(("add", Cone(P((sx * 0.4, -1.75, -1.75)), P((sx * 0.38, -1.85, -1.2)), rf(0.2), rf(0.1)), 0.03))  # lower fang
        # enormous pointed ear, cupped forward
        b0, tip = P((sx * 1.0, 0.3, 1.1)), P((sx * 2.4, 0.9, 4.2))
        opening = Rh @ _n((sx * 0.4, -1.0, 0.25))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.76, 1.1)
        det.append(("add", FlatCone(b0, tip, 1.25 * hs, rf(0.22), t, side=side, rr=0.3 * t), 0.25))
        cut = opening * (t * 0.5 + 0.22)
        det.append(("sub", FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.78 + cut, 0.85 * hs, 0.15, 0.6, side=side), 0.15))
    return body, det, P, P((0, 0.3, 1.85))


def wings(J):
    """The Imp's bat wings, scaled and placed at the shoulder blades."""
    ops = []
    Rc, ch = J["Rc"], J["chest"]
    nz = Noise3(0.5, 7)
    skin = lambda X, Y, Z: 0.03 * nz(X, Y, Z)  # noqa: E731
    for sx in (-1, 1):
        root = ch + Rc @ np.array([sx * 1.4, 1.7, 1.5])
        hip = np.array([sx * 0.9, 0.2, -4.6])  # in the wing's frame, before scaling: the flank above the hip
        bones, mem = _wing(sx, np.zeros(3), hip, skin)
        R = Rc @ rot_matrix(-10, 0, -sx * 12)
        ops += [(op, Xf(p, R, root, WING_S), k * WING_S) for op, p, k in mem + bones]
    return ops


def fur(f, J, P):
    """Short, sleek fur over the torso, shoulders and thighs (the limbs below stay bare and sinewy)."""
    s = J["s"]
    caps = [(J["pelvis"], J["neck"], 3.4 * s)] + [(J[("sh", sx)], J[("elbow", sx)], 1.5 * s) for sx in (-1, 1)] + \
           [(J[("hip", sx)], J[("knee", sx)], 1.9 * s) for sx in (-1, 1)]
    region = LockFur(caps, (0, 0.2, -1.0), 0.38, 0.8, config.fdm_pick(0.09, 0.07), 31)
    none = LockFur([], (0, 0, -1.0), 0.38, 0.8, 0.0, 32)
    fur_pass(f, [region], none, quiet=[(J["head"], J["neck"], 2.0)], band=0.5)


def hands_and_trophy(f, J, P):
    s = J["s"]
    fist = J[("hand", -1)]
    fb, fd = fist_ops(fist, (0.0, -0.3, 1.0), (-1.0, 0.2, 0.0), s=s * 1.05, rh=0.35)
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    wr = J[("wrist", 1)]
    fw = _n(J[("hand", 1)] - wr + np.array([0, -0.2, -0.3]))
    hc = wr + fw * 0.5 * s
    for op, q, k in open_hand_ops(hc, fw, (0.0, 0.3, -1.0), s=s * 1.05, spread=1.5):
        f.apply(q, op, k)
    pn = np.array([0.0, 0.3, -1.0])
    sd = _n(np.cross(fw, pn))
    for i in range(4):  # claws at the finger tips
        tip = hc + sd * (-0.6 + 0.4 * i) * s * 1.05 + fw * 1.95 * s
        f.add(Cone(tip, tip + fw * 0.5 - pn * 0.2, config.r_feature(0.17), config.r_feature(0.08)), k=0.03)
    # Hunahpu's head, hanging by a hank of hair from the fist
    hc2 = fist + np.array([0.3, -0.5, -3.3])
    Jh = {"hs": 0.62, "head": hc2, "Rh": rot_matrix(12, 0, -18)}
    hb, hd, Ph = head_ops(Jh, ears=True, hair="short", jaw=1.0)
    for op, q, k in hb:
        f.apply(q, op, k)
    for op, q, k in hd:
        f.apply(q, op, k)
    for sx in (-1, 1):  # shut eyelids over the eyes
        f.add(Ellipsoid(Ph((sx * 0.6, -2.08, -0.04)), np.array([0.36, 0.2, 0.3]) * 0.62, Jh["Rh"]), k=0.05)
    f.add(Tube([Ph((0, 0.4, 1.9)), Ph((0, 0.2, 3.0)), fist + np.array([0, 0, -0.6])], [0.55, 0.45, 0.4]), k=0.2)  # the hank
    nk = Ph((0, 0.3, -2.4))
    f.add(Cone(Ph((0, 0.3, -1.5)), nk, 1.05 * 0.62, 0.95 * 0.62), k=0.3)  # neck
    f.sub(Ellipsoid(nk - Jh["Rh"] @ np.array([0, 0, 0.25]), (0.75, 0.7, 0.32), Jh["Rh"] @ rot_matrix(8, -6, 0)), k=0.1)  # ragged cut


def blowgun(H, rng):
    a, b = np.array([-7.6, 6.2, H + 0.45]), np.array([6.0, 9.0, H + 0.45])
    d = _n(b - a)
    ops = [("add", Cone(a, b, config.fdm_pick(0.66, 0.72), config.fdm_pick(0.66, 0.72)), 0.15),
           ("add", Cone(b - d * 0.4, b + d * 0.25, 0.85, 0.85), 0.05),  # mouthpiece
           ("sub", Sphere(b + d * 0.75, 0.42), 0.03),  # the mouthpiece's cupped end
           ("sub", Sphere(a - d * 0.55, 0.32), 0.03)]  # the bore at the far end
    for t in (0.3, 0.55):  # cord bindings
        c = a + (b - a) * t
        ops.append(("add", Cone(c - d * 0.25, c + d * 0.25, 0.75, 0.75), 0.05))
    return ops


def build(seed=1554):
    global HEAD_TOP
    H = base_dims(25.0)[1]
    nz = Noise3(0.5, seed)
    m, HEAD_TOP, _ = figure_build(pose(lambda z: H + z), head, seed, feet=lambda J, g: talon_feet(J, g, s=1.3),
                                  extras=[fur, hands_and_trophy], ground_ops=blowgun, base_style="flagstone",
                                  skin_fn=lambda X, Y, Z: 0.04 * nz(X, Y, Z), z_top=30.0, h=0.09, body_extra=wings)
    return m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camazotz.py",
#  "items": [
#   {"id": "detail:camazotz", "name": "Camazotz", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/camazotz.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["caves", "underdark"],
#     "features": ["bat wings", "blowgun", "claws", "enormous ears", "fangs", "leaf nose", "severed head"],
#     "gear": ["severed head"],
#     "origin": ["latin american"],
#     "pose": ["crouched, wings half raised, holding up a head"],
#     "race": ["camazotz"],
#     "role": ["death bat"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
