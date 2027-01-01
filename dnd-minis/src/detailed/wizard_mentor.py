"""Old Wizard (#45), Medium, 25 mm base: an elderly wizard mentor, a little stooped, leaning on a tall staff
in his right hand with a heavy book tucked under his left arm.

Head (naturalistic head from the bandit kit, aged): open eyes under a heavy brow, bags under the eyes,
deep crow's feet, three forehead wrinkles, a big bulbous nose with a hooked bridge, large ears; bushy
eyebrows of long tufts sweeping out, up and forward over the eyes; a drooping moustache of grooved
locks running into a long, flowing beard (a full mass from the cheeks and jaw down over the chest to
below the belt, combed with wavy strand grooves that converge downward, ending in three twisting
locks); long grooved hair falling behind the ears onto the mantle. The head is tipped up so the face
shows under the brim.

Hat: a wide, soft brim drooping more at the back and sides than at the front, with a wavy, worn rolled
edge; a tall crown that is dented, crumpled with creases at each bend, bends back and to the side and
flops over to a soft, tapering hanging tip; a hat band with a small square buckle.

Clothes: a hooded shoulder mantle (open at the throat, longer at the back) with drape grooves and a
stitched, rolled hem, its hood lying down behind the neck (the folded rim of its opening arcing
over the top, folds running into its point). Wide bell sleeves: a sleeve
cap under the mantle, the cloth widening from the elbow into a bell whose underside hangs well below
the forearm, with diagonal drape folds on both faces, a rolled, stitched hem round the hollow mouth,
and the thin wrist coming out of it. A long robe with irregular natural folds (ridges and valleys of
different widths, starting at different heights, the back fuller), gathered under the belt, its
hem pooling on the floor at the sides and back and lifted over the pointed shoes at the front, and an
embroidered hem band (two raised borders with engraved stars and crescent moons between them).
Twisted cord belt knotted at the front left with two tasselled ends; on it a leather scroll case with
capped ends and bands (back left), a flap pouch with a toggle (back right) and a small corked potion
flask on a cord (front right).

Staff: a gnarled, wobbling shaft with knots, twig stubs and bark grooves, a leather grip binding below
a knuckled hand; at the top it splits into four root-like prongs that swell at a knuckle and curl
over a tall, pointed hexagonal crystal, with two small crystals budding at its foot. Book: boards, banded
spine, page block lines, corner fittings, a strap clasp, a cover boss with an engraved border, and
three bookmark ribbons. Cobblestone base with a dropped, half-unrolled scroll, a candle stub with drips
in a dish, and a cluster of mushrooms. FDM: a plain cord instead of the twisted one, fewer beard and
gather grooves, no stitches. (The round spectacles of the earlier version are gone: they hid the eyes.)

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Old Wizard", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 140)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "wizard",
        "weapons": ["staff"], "gear": ["book", "crystal", "scroll case", "pouch", "potion", "scroll", "candle"],
        "armor": "none", "features": ["wizard hat", "long hair", "moustache", "beard", "robe", "mantle", "hood"],
        "pose": "leaning"}
INFO = {}


def build():
    return rustmodel.build("wizard_mentor", INFO)  # dnd-models/src/models/wizard_mentor.rs


# used by other Python models
UP = np.array([0, 0, 1.0])


def old_face(J, P):
    """Aged features over the naturalistic head: big hooked nose, bags, crow's feet, forehead
    wrinkles, bushy eyebrows, sideburns and a drooping moustache. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Cone(P((0, -2.2, 0.18)), P((0, -2.78, -0.78)), 0.24 * s, 0.3 * s), 0.14),  # long nose
           ("add", Sphere(P((0, -2.47, -0.22)), 0.23 * s), 0.1),  # hooked bridge
           ("add", Sphere(P((0, -2.78, -0.86)), 0.33 * s), 0.12)]  # bulbous tip
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.3, -2.5, -0.95), (0.22, 0.22, 0.18)), 0.08))  # nostril wings
        ops.append(("add", E((sx * 0.62, -2.02, -0.4), (0.36, 0.14, 0.12)), 0.06))  # bags under the eyes
        for a in (-30, 25):  # crow's feet (the kit adds two more)
            d = np.array([sx * math.cos(math.radians(a)), 0.35, math.sin(math.radians(a))])
            p0 = np.array([sx * 1.02, -1.88, -0.02])
            ops.append(("sub", Cone(P(p0), P(p0 + d * 0.5), 0.065 * s), 0.04))
        # bushy eyebrows: long tufts sweeping out, up and forward from the brow ridge
        for j in range(7):
            x0 = 0.12 + 0.17 * j
            b0 = P((sx * x0, -2.1, 0.4 + 0.03 * j))
            b1 = P((sx * (x0 + 0.55 + 0.07 * j), -2.5 + 0.06 * j, 0.58 + 0.05 * j + 0.05 * (j % 2)))
            ops.append(("add", Cone(b0, b1, rf(0.24 * s), rf(0.1 * s)), 0.06))
        # sideburns from the hair to the beard, in front of the ears
        ops.append(("add", E((sx * 1.48, -0.75, -1.05), (0.42, 0.75, 1.05)), 0.3))
    for z in (0.78, 1.0, 1.22):  # forehead wrinkles (just under the hat band)
        pts = [P((x, -2.0 + 0.2 * x * x, z + 0.05 * math.cos(x * 3.2 + z * 4))) for x in np.linspace(-0.8, 0.8, 7)]
        for a, b in zip(pts[:-1], pts[1:]):
            ops.append(("sub", Cone(a, b, 0.065 * s), 0.04))
    return ops


def moustache_ops(J, P):
    s = J["hs"]
    rf = config.r_feature
    ops, det = [], []
    for sx in (-1, 1):
        pts = [P((sx * 0.08, -2.74, -1.1)), P((sx * 0.58, -2.7, -1.32)), P((sx * 0.98, -2.48, -1.75)),
               P((sx * 1.1, -2.28, -2.4))]
        rr = [0.3 * s, 0.31 * s, 0.25 * s, rf(0.14 * s)]
        for i in range(3):
            ops.append(("add", Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.1))
        for o in (-0.1, 0.1)[:config.fdm_pick(2, 0)]:  # strand grooves along each lock
            g = [p + np.array([0, -0.05, 0]) + J["Rh"] @ np.array([0, -0.2, o * 2.2]) * s for p in pts[:3]]
            for a, b in zip(g[:-1], g[1:]):
                det.append(("sub", Cone(a, b, 0.06 * s), 0.03))
    return ops, det


def measure_height(m):
    """Crown of the skull above the base top (the hat rises well above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wizard_mentor.py",
#  "items": [
#   {"id": "detail:wizard_mentor", "name": "Old Wizard", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)", "engraved": "HP 40 (Mage)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "hood", "long hair", "mantle", "moustache", "robe", "wizard hat"],
#     "gear": ["book", "candle", "crystal", "potion", "pouch", "scroll", "scroll case"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}}
#  ]}
# ///
