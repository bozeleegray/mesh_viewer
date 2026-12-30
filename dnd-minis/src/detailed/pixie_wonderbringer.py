"""Pixie Wonderbringer (#1071), Tiny, 25 mm base: a wizard meant to catch her. He is a rabbit now.

- Pose: on the toes of one foot on top of a whirl of faerie dust, laughing, the left arm thrown up, the wand down.
- Dress: two rows of petals, a bodice of leaves, a wreath of nine flowers; butterfly wings, pointed ears.
- Whirl: a core with three strands round it and three butterflies.
- Base: soil with the wizard: a rabbit in a pointed hat and spectacles, his staff in his paw, his robe round his feet, his
  book, a toadstool, grass. The spell is Polymorph.

Statistics: Pixie Wonderbringer from the Monster Manual (2024), as listed on aidedd.org (AC 15, HP 60, CR 5); no such
stat block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. The scene is an
original design. Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Pixie Wonderbringer", "diam": 25.0, "size": "T", "height": 31.6, "color": (196, 120, 168)}
TAGS = {"category": "monster", "race": "pixie", "creature_type": "fey", "role": "spellcaster",
        "weapons": ["star wand"],
        "gear": ["dress of petals", "wreath of flowers", "wizard's hat", "staff", "spellbook"],
        "armor": "none",
        "features": ["butterfly wings", "pointed ears", "laughing", "whirl of dust", "butterflies", "rabbit in a wizard's hat"],
        "pose": "on tiptoe on a whirl of dust, wand pointed down, the other arm thrown up"}
INFO = {}


def build():
    return rustmodel.build("pixie_wonderbringer", INFO)  # dnd-models/src/models/pixie_wonderbringer.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pixie_wonderbringer.py",
#  "items": [
#   {"id": "detail:pixie_wonderbringer", "name": "Pixie Wonderbringer", "kind": "monster", "size": "T", "base_mm": 25.0, "height_mm": 31.6, "hp": 60, "armor_class": 15, "challenge": 5.0, "stat_block": "Pixie Wonderbringer (Monster Manual 2024)", "engraved": "HP 60",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["radiant"],
#     "environment": ["feywild", "forest"],
#     "features": ["butterflies", "butterfly wings", "laughing", "pointed ears", "rabbit in a wizard's hat", "whirl of dust"],
#     "gear": ["dress of petals", "spellbook", "staff", "wizard's hat", "wreath of flowers"],
#     "pose": ["on tiptoe on a whirl of dust, wand pointed down, the other arm thrown up"],
#     "race": ["pixie"],
#     "role": ["spellcaster"],
#     "weapons": ["star wand"]}}
#  ]}
# ///
