"""Trap Fisher (#1796), lizardfolk, Medium NPC, 25 mm base: she lifts her trap to see what is in it. What was in it sits on the
end of her snout, claws up, and she squints at it.

- Pose: standing, the dripping trap held up by its bail in the right hand, the left on the upright spear, both eyes on the
  crayfish. A second one has got a claw out of the trap.
- Clothes: harness of twisted cords crossed under a scallop, loincloth of fish skin, necklace of shells.
- Gear: wicker trap, fishing spear with three barbed prongs, line round its shaft and in a coil at the hip.
- Base: platform of planks over water, two more traps, a turtle waiting at the edge with its mouth open.

Townsfolk NPC of the Fishing Platform (`village:swamp_fishing_platform`); the SRD has no trap fisher, so the base carries the
Tribal Warrior stand-in (HP 11).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Trap Fisher", "diam": 25.0, "size": "M", "height": 29.6, "color": (92, 122, 96)}
TAGS = {"category": "npc", "race": "lizardfolk", "creature_type": "humanoid", "role": "fisher", "armor": "none",
        "weapons": ["spear"], "gear": ["wicker trap", "fishing line", "cord harness", "shell necklace"],
        "features": ["scales", "tail", "crest", "cross-eyed", "crayfish on the snout", "turtle", "plank platform"],
        "pose": "holding up a trap, squinting at the end of her snout"}
INFO = {}


def build():
    return rustmodel.build("trap_fisher", INFO)  # dnd-models/src/models/trap_fisher.rs


def measure_height(m):
    """Top of the head above the base top, the platform included (the spear is taller)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/trap_fisher.py",
#  "items": [
#   {"id": "detail:trap_fisher", "name": "Trap Fisher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.6, "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["swamp"],
#     "features": ["crayfish on the snout", "crest", "cross-eyed", "plank platform", "scales", "tail", "turtle"],
#     "gear": ["cord harness", "fishing line", "shell necklace", "wicker trap"],
#     "pose": ["holding up a trap, squinting at the end of her snout"],
#     "race": ["lizardfolk"],
#     "role": ["fisher"],
#     "weapons": ["spear"]}}
#  ]}
# ///
