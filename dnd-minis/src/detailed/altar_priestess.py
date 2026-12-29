"""Altar Priestess (#1823), human, Medium NPC, 25 mm base: she catches the first ray of the day in a polished disk over her head
and is blinded by it. The iguana on the altar step has been waiting for that patch of warmth.

- Pose: bent back a little, both hands on the rim of the disk above her head, eyes squeezed shut.
- Clothes: long robe with strings of beads and a stepped border, bead collar, garland of marigolds, crown with the sun
  behind it, plait, ear spools, incense pouch on a strap.
- Base: altar step with rays on its top and the rising sun on its front; a smoking burner; marigolds; an iguana flat on
  its belly, its tail under her hem.

NPC of the Sun Altar Platform (`village:jungle_sun_altar`); the SRD has no altar priestess, so the base carries the
Priest stand-in (HP 27).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Altar Priestess", "diam": 25.0, "size": "M", "height": 29.9, "color": (216, 164, 64)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "priestess", "armor": "none",
        "weapons": [], "gear": ["sun disk", "incense pouch", "smoking burner", "marigold garland"],
        "features": ["iguana", "sun crown", "beaded robe", "marigolds", "eyes squeezed shut", "ear spools"],
        "pose": "standing, holding a disk over the head in both hands"}
INFO = {}


def build():
    return rustmodel.build("altar_priestess", INFO)  # dnd-models/src/models/altar_priestess.rs


def measure_height(m):
    """Top of the disk above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/altar_priestess.py",
#  "items": [
#   {"id": "detail:altar_priestess", "name": "Altar Priestess", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.9, "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "temple", "urban"],
#     "features": ["beaded robe", "ear spools", "eyes squeezed shut", "iguana", "marigolds", "sun crown"],
#     "gear": ["incense pouch", "marigold garland", "smoking burner", "sun disk"],
#     "pose": ["standing, holding a disk over the head in both hands"],
#     "race": ["human"],
#     "role": ["priestess"]}}
#  ]}
# ///
