"""Otyugh, Large, 50 mm base: at home in the sewer, with the rat-catcher head first in its maw.

Detail pass, sculpted from scratch:
- Body: a sagging sack of hide on three elephant's legs, the hind one still up on the quay, so that it tips forward into
  the channel. Pebbled plates of crusted skin, large on the back and small on the belly, wrinkles drawn up round the mouth.
- Maw: gaping across the whole front, thick crumpled lips, two rows of crooked fangs.
- Rat-catcher: gone to the hips. Two booted legs kick, one hand has hold of the lip, and the tongue is round his thigh.
- Eye stalk: bent over from the back, three lidded eyes looking down at what it has caught.
- Right tentacle: coiled round the rat-catcher's pole and waving it, the day's bag still hanging from the crossbar.
- Left tentacle: the rat-catcher's terrier has it by the end and will not let go.

Base: a brick quay with a drain running out of its face, sewage with rings and scum, fallen blocks, bones, a skull, a fish's
skeleton, a bottle, and one live rat drifting past in the rat-catcher's hat.

Engraved HP 114 (SRD 5.1 Otyugh).

Conventions: millimetres, z = 0 at the base top, the otyugh faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Otyugh", "diam": 50.0, "size": "L", "height": 25.8, "color": (150, 138, 104)}
TAGS = {"category": "monster", "race": "otyugh", "creature_type": "aberration", "role": "scavenger",
        "weapons": ["bite", "tentacles"], "gear": ["rat-catcher's pole", "hat", "refuse", "bones", "skull"], "armor": "none",
        "features": ["maw", "teeth", "eye stalk", "spiked tentacles", "three legs", "swallowed rat-catcher", "terrier", "rats",
                     "sewer"],
        "pose": "tipping off a sewer quay, a rat-catcher head first in its maw"}
INFO = {}


def build():
    return rustmodel.build("otyugh", INFO)  # dnd-models/src/models/otyugh.rs


# used by other Python models

def measure_height(m):
    """Top of the body (stalk, pole and tentacles excluded) above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/otyugh.py",
#  "items": [
#   {"id": "detail:otyugh", "name": "Otyugh", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.8, "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Otyugh (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["caves", "laboratory", "ruins", "sewer", "swamp", "underdark"],
#     "features": ["eye stalk", "maw", "rats", "sewer", "spiked tentacles", "swallowed rat-catcher", "teeth", "terrier", "three legs"],
#     "gear": ["bones", "hat", "rat-catcher's pole", "refuse", "skull"],
#     "pose": ["tipping off a sewer quay, a rat-catcher head first in its maw"],
#     "race": ["otyugh"],
#     "role": ["scavenger"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///
