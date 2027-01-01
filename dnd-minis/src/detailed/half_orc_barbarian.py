"""Half-Orc Barbarian (#25), Medium, 25 mm base: a muscular half-orc in a wide, aggressive stance (left foot
forward), a double-bitted greataxe raised overhead in both hands mid-swing: the left hand low near the butt,
the right hand above it, the haft rising over the right shoulder with the head poised to come down.

Head: the orc kit's prognathous face (heavy bossed brow with frown furrows, deep-set hooded eyes, broad flat
nose, massive jaw with a jutting lower lip) with two lower tusks; shorter, half-orc ears (a hollowed bowl,
a rolled rim, two notches, iron rings in the left ear). Mohawk: a crest of swept-back locks in strand groups
from the hairline to the crown, with a bound, twisted queue hanging onto the upper back. Scars as 0.15 mm
grooves: across the brow and cheek, the chest, the right upper arm and the left thigh.

Body: the orc kit's modelled musculature (trapezius, sternocleidomastoids, three-headed deltoids, pectorals
with a lower border and sternal furrow, serratus fingers, obliques, a rectus abdominis cut by tendinous
grooves and the linea alba, scapulae, erector spinae, lats; biceps, triceps, brachioradialis and flexor
mass); veins over the forearms and biceps; skin with low lumps and pores. The shoulders are lifted for the
raised arms.

Gear: a fur loincloth (front, back and side flaps of fur-textured hide with ragged hems) on a broad belt
with a skull buckle; a fur mantle over the left shoulder (a pelt dome over the deltoid and trapezius,
hanging fore and aft, a dangling paw with three claws on the chest) held by a strap across the chest to the
right hip; leather wraps spiralling round both forearms from the wrist toward the elbow; hide boots with
crossed bindings and rolled cuffs.

Greataxe: a double-bitted head (two symmetric crescent blades, lens-section with ground bevels, a few nicks)
on an oval socket with forged lips, short riveted langets, a long spiral leather grip under both hands and
an iron ferrule at the butt. The blades face forward and back, in the plane of the swing, inside the 25 mm
base disk. Rocky base.

Realism pass: the loincloth and mantle fur, ridged noise stretched downward that read as dripping wax, is the
Bugbear's strand fur (`StrandFur`): tiers of pointed locks lying down the hide, streaked with fine hair
strands along their lie (on FDM, the plain locks, lower). The skin's lumps and pores are halved, as the skin
read as warty rather than weathered.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Half-Orc Barbarian", "diam": 25.0, "size": "M", "height": 33.0, "color": (126, 134, 108)}
TAGS = {"category": "hero", "race": "half-orc", "creature_type": "humanoid", "role": "barbarian",
        "weapons": ["greataxe"], "gear": ["belt", "forearm wraps"], "armor": "none", "features": ["mohawk", "tusks",
        "scars", "loincloth", "boots", "muscular"], "pose": "mid-swing"}
INFO = {}


def build():
    return rustmodel.build("half_orc_barbarian", INFO)  # dnd-models/src/models/half_orc_barbarian.rs


def measure_height(m):
    """Crown of the head (below the mohawk) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/half_orc_barbarian.py",
#  "items": [
#   {"id": "detail:half_orc_barbarian", "name": "Half-Orc Barbarian", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "loincloth", "mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "forearm wraps"],
#     "pose": ["mid-swing"],
#     "race": ["half-orc"],
#     "role": ["barbarian"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
