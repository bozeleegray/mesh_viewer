"""Goblin Minion (#1059), Small, 25 mm base: the least of the warband, wearing a saucepan and very sure of itself.

- Pose: left foot planted on a dead knight's great helm, right leg trailing, dagger raised for an overhand stab, a pot lid
  thrust out in front, screaming.
- Head: big for the body, one ragged and one whole long ear, hooked nose, gaping mouth with crooked teeth and a tongue. The
  dented saucepan has slipped to one side; its handle sticks out behind.
- Dress: a hide jerkin cut from someone else's coat, rope belt, loincloth, ankle wraps, a finger-bone necklace.
- Base: churned mud with the great helm, the knight's sword driven into it, a snapped arrow and toadstools.

SRD 5.2 stat block: Goblin Minion, HP 7. Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Goblin Minion", "diam": 25.0, "size": "S", "height": 19.0, "color": (122, 138, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "minion",
        "weapons": ["dagger"], "gear": ["pot lid shield", "saucepan helmet", "rope belt", "pouch"], "armor": "hide",
        "features": ["pointed ears", "hooked nose", "open mouth", "crooked teeth", "bone necklace", "great helm", "knight's sword", "toadstools"],
        "pose": "one foot on a fallen knight's helm, dagger raised, screaming"}
INFO = {}


def build():
    return rustmodel.build("goblin_minion", INFO)  # dnd-models/src/models/goblin_minion.rs


def measure_height(m):
    """Top of the saucepan above the base top (dagger excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_minion.py",
#  "items": [
#   {"id": "detail:goblin_minion", "name": "Goblin Minion", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_minion.jpg", "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Goblin Minion (SRD 5.2)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["bone necklace", "crooked teeth", "great helm", "hooked nose", "knight's sword", "open mouth", "pointed ears", "toadstools"],
#     "gear": ["pot lid shield", "pouch", "rope belt", "saucepan helmet"],
#     "pose": ["one foot on a fallen knight's helm, dagger raised, screaming"],
#     "race": ["goblin"],
#     "role": ["minion"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
