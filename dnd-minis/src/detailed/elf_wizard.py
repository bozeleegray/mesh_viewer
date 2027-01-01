"""Elf Wizard (#21), Medium, 25 mm base: a slender elven wizard standing tall, a carved staff planted
beside the right foot in the right hand, the left hand held out, palm up and fingers spread, a glowing
orb floating above it on spiralling wisps of energy, the head turned to look at it.

Head: an elven face (high cheekbones, almond eyes under fine arched brows, a narrow straight nose, a
small mouth, a narrow, pointed chin), long leaf-shaped ears that sweep back out of the hair; long hair
falling from under the hat in strand groups, two groups over each shoulder down the chest and five down
the back. Hat: a wide, soft brim and a tall pointed crown that rises straight, then bends back and to
the side and droops at the tip, with soft creases on the inside of the bends, a hat band and a crescent
pin. Robe: a long robe with tubular folds that pool on the floor, a standing collar, an embroidered band
above the hem (a raised band following the folds with a running pattern of lozenges and dots between two
border lines), wide bell sleeves with turned cuffs and hanging drapes, a wide sash knotted at the left
hip with two long fringed tails. Staff: a gnarled shaft with knots (bulges with ringed scars), a carved
spiral band below the hand, five roots twisting up at the head to cradle a hexagonal crystal. Orb: a
sphere with swirling grooves, joined to the palm by three spiralling wisps. Pointed slippers peek out
under the hem. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips) refined
into a finer elven face: high cheekbones over soft hollows, a narrow pointed chin, a slim nose bridge,
finely arched brows; the long leaf ears kept (their inner fold no longer punches through). Hair: a
strand-clump scalp under the hat, locks behind the ears, and one curtain of hair from under the brim over
the nape and the back of the mantle, parted at the bottom into five rounded-pointed locks of different
lengths, with strand grooves and deeper partings; a single fine braid falls from behind the left ear over
the shoulder onto the mantle, tied off above a short tuft. The candle-drip strand tubes with blob ends are
gone. A shoulder mantle (open at the throat in a narrow V, longer at the back, a rolled, stitched hem,
drape grooves) replaces the standing collar, with the robe's rolled neckline in the V; the shoulders are no
longer ball joints. The balloon arms become bell sleeves (a sleeve cap, a bell whose underside hangs below
the forearm, diagonal drape folds, a hollow mouth with a rolled, stitched hem) with the thin wrist and hand
coming out of it. The tube robe becomes a robe with irregular folds of different widths, a bodice eased
over the chest with soft folds, gathers under the sash and a hem pooling on the floor, lifted over the
slippers; the embroidered band follows it (two raised borders, engraved lozenges and dots). Sash: shorter,
flat tails with a cut fringe (no hanging fringe tubes); a flap pouch with a toggle on the right hip and a
spell book hung on a strap at the back right. Hat: a thinner, more drooping brim with a rolled edge.
Staff: bark grooves on the upper shaft and a leather binding below the hand. Base: a cluster of three
quartz crystals on a stone and two fallen leaves. FDM leaves off the lids (kit), brows, hair and braid
grooves, mantle and sleeve stitches, bodice folds, robe gathers, band pattern, sash fringe, bark grooves
and leaf veins, makes the spell book a closed block, and thickens the brim (1.0 mm), hair, sleeve walls
and hems.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.biped import lerp
from detailed.canine import _basis, _n
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Elf Wizard", "diam": 25.0, "size": "M", "height": 32.0, "color": (134, 130, 146)}
TAGS = {"category": "hero", "race": "elf", "creature_type": "humanoid", "role": "wizard", "weapons": ["staff"],
        "gear": ["orb", "crystal", "sash", "pouch", "spell book", "crystals", "leaves"], "armor": "none",
        "features": ["wizard hat", "long hair", "pointed ears", "robe", "mantle", "magic effect"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("elf_wizard", INFO)  # dnd-models/src/models/elf_wizard.rs



def face_ops(J, P):
    """Fine elven features over the naturalistic head: high cheekbones over hollow cheeks, a narrow pointed
    chin, a slim nose bridge, arched brows; and long leaf ears. Returns (face ops, ear ops)."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -1.95, -2.08)), 0.36 * s), 0.3),  # narrow pointed chin
           ("add", Cone(P((0, -2.2, 0.25)), P((0, -2.5, -0.55)), 0.17 * s, 0.2 * s), 0.1)]  # slim, straight bridge
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.02, -1.62, -0.32), (0.5, 0.42, 0.26)), 0.22))  # high cheekbones
        ops.append(("sub", E((sx * 1.0, -2.0, -1.0), (0.3, 0.18, 0.32)), 0.25))  # soft hollow under the cheekbone
        if not config.FDM:  # finely arched brows
            br = [P((sx * x, -2.17 + 0.12 * x * x, 0.47 + 0.2 * math.sin(math.pi * min(x / 1.15, 1.0)))) for x in np.linspace(0.2, 1.15, 5)]
            for a_, b_ in zip(br[:-1], br[1:]):
                ops.append(("add", Cone(a_, b_, 0.085 * s), 0.04))
    ears = []
    for sx in (-1, 1):
        base = P((sx * 1.9, 0.2, -0.35))
        tip = P((sx * 2.95, 1.05, 0.3))
        mid = lerp(base, tip, 0.45) + J["Rh"] @ np.array([sx * 0.15, 0, 0.0]) * s
        nrm = _n(J["Rh"] @ np.array([sx * 1.0, -0.25, 0.1]))
        M = _basis(nrm, tip - base)  # columns: across, along, normal
        ears.append(("add", Ellipsoid(lerp(base, tip, 0.42), np.array([0.62 * s, 1.15 * s, config.fdm_pick(0.34, 0.5)]),
                                      np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), 0.15))
        ears.append(("add", Cone(base, mid, 0.5 * s, 0.42 * s), 0.12))
        ears.append(("add", Cone(mid, tip, 0.48 * s, rf(0.16)), 0.15))
        if not config.FDM:
            ears.append(("sub", Ellipsoid(lerp(base, mid, 0.55) + nrm * 0.36, np.array([0.28, 0.5, 0.1]) * s,
                                          np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), 0.08))  # inner fold
    return ops, ears


def measure_height(m):
    """Crown of the skull above the base top (the hat and the staff rise well above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elf_wizard.py",
#  "items": [
#   {"id": "detail:elf_wizard", "name": "Elf Wizard", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["long hair", "magic effect", "mantle", "pointed ears", "robe", "wizard hat"],
#     "gear": ["crystal", "crystals", "leaves", "orb", "pouch", "sash", "spell book"],
#     "pose": ["standing"],
#     "race": ["elf"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}}
#  ]}
# ///
