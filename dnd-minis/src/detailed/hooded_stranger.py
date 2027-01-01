"""Hooded Stranger (#44), Medium, 25 mm base: a cloaked traveller leaning on a staff, weight on the left
leg, right ankle crossed in front, the left hand resting on a sword hilt that shows through the opening
of the cloak.

Built on the clothed human kit (`human.py`) and the bandit realism kit (`bandit_kit.py`): muscled arms
and legs under the sleeves and trousers, a naturalistic head and gloved, knuckled hands.

Hood: a cloth hood sitting a cloth thickness off the skull, its brim overhanging the brow and reaching
just past the face, so the face sits recessed in a deep, shadowed opening with a rolled hem; the slack
cloth gathers behind the crown into a soft point lying down the back along a centre seam, and the sides
fall into a cowl over the shoulders, with drape folds running down the sides of the hood and hanging
round the cowl. Face (inside the hood, head pitched only slightly down so it stays legible): a lean,
weathered face with a square, stubbled jaw, hollow cheeks, a thin mouth with a scar through the lip and
a second scar down the right cheek. Shoulder cape under the cowl; cloak: a full-length open shell
hanging from the cape in irregular folds (three fold frequencies) that deepen toward the hem, the front
edges rolled and falling outward with long folds beside them, a stitched hem band and a weathered hem
with frayed V notches; a ring brooch with a pin at the throat; two sewn patches and a darned tear on the
back. Under it: a belted tunic with a short skirt and trousers; on the belt a flap pouch and a dagger in
a tooled sheath tucked slantwise through it; gloves with flared, seamed cuffs; boots with turned-down
cuffs, criss-cross laces up the front and stitched soles. Staff: a gently bowed natural staff with grain
lines, branch scars, a gnarled root head with a broken twig, a leather grip under the hand with a
spiral strap edge, end bindings and a hanging tie, a waterskin lashed below the head and an iron
ferrule. Sword: a cross-guard and leather-wrapped grip under the left hand, the scabbard pressing out
the cloak behind the hip. Cobbled road base with a still puddle between the cobbles, a fallen leaf with
veins and a stalk, and a few loose stones.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

import numpy as np

from detailkit import rustmodel

META = {"name": "Hooded Stranger", "diam": 25.0, "size": "M", "height": 31.0, "color": (118, 112, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "stranger",
        "weapons": ["staff", "sword", "dagger"], "gear": ["pouch", "waterskin", "brooch", "gloves"], "armor": "none",
        "features": ["hood", "cloak", "tunic", "boots", "scar", "stubble"], "pose": "leaning"}
INFO = {}


def build():
    return rustmodel.build("hooded_stranger", INFO)  # dnd-models/src/models/hooded_stranger.rs


# used by other figures
V3 = lambda *a: np.array(a, float)

HOOD_OC, HOOD_ORAD = V3(0, -3.25, -0.5), V3(1.42, 1.55, 1.85)  # face opening of the hood (head-local)


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hooded_stranger.py",
#  "items": [
#   {"id": "detail:hooded_stranger", "name": "Hooded Stranger", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["urban"],
#     "features": ["boots", "cloak", "hood", "scar", "stubble", "tunic"],
#     "gear": ["brooch", "gloves", "pouch", "waterskin"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["stranger"],
#     "weapons": ["dagger", "staff", "sword"]}}
#  ]}
# ///
