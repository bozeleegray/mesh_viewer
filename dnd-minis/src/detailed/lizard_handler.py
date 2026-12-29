"""Lizard Handler (#1835), Small goblin on a 25 mm base, a new NPC: her riding lizard has broken its chain and tastes her, from
the chin up to the hat. She shoves its chin away with one hand and keeps the feed bucket behind her back with the other,
where a hatchling has long been eating out of it.

- Handler: leaning back and away, face screwed up; quilted jerkin, padded sleeves (wadding sticks out of the left elbow), felt
  hat with bites missing from the brim, plait, ring in the right ear, whistle on a cord, belt pouch, patched trousers, bare feet.
- Lizard: head, neck and forelegs out of a den between boulders; rows of scales, a crest of soft spines, a frill, eyes half
  shut, climber's feet with round toe pads, a studded collar with two links of chain left on it.
- Base: cave floor, the floor ring with the rest of the chain and the link that gave way, her goad under the lizard's foot, the
  bucket on a ledge with beetles, mushrooms and a fish tail in it, toadstools.

She belongs to the Cave Lizard Stable of the Underdark cavern city (`village:ud_beast_pens`).
Engraved HP 4 (Commoner), the stand-in named in the issue: SRD 5.1 has no lizard handler.

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Lizard Handler", "diam": 25.0, "size": "S", "height": 14.9, "color": (118, 136, 92)}
TAGS = {"category": "npc", "race": "goblin", "creature_type": "humanoid", "role": "animal handler", "armor": "none",
        "weapons": ["none"],
        "gear": ["feed bucket", "goad", "whistle", "belt pouch"],
        "features": ["riding lizard", "hatchling", "chewed hat", "padded sleeves", "pointed ears", "plait", "broken chain",
                     "toadstools"],
        "pose": "pushing away a lizard that licks her face"}
INFO = {}


def build():
    return rustmodel.build("lizard_handler", INFO)  # dnd-models/src/models/lizard_handler.rs


def measure_height(m):
    """Top of the head above the base top; the hat is higher."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lizard_handler.py",
#  "items": [
#   {"id": "detail:lizard_handler", "name": "Lizard Handler", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 14.9, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["underdark", "urban"],
#     "features": ["broken chain", "chewed hat", "hatchling", "padded sleeves", "plait", "pointed ears", "riding lizard", "toadstools"],
#     "gear": ["belt pouch", "feed bucket", "goad", "whistle"],
#     "pose": ["pushing away a lizard that licks her face"],
#     "race": ["goblin"],
#     "role": ["animal handler"]}}
#  ]}
# ///
