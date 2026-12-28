"""Kayak Hunter (#1784), Medium NPC, 25 mm base: harpoon drawn back, he searches the horizon for a seal through the slits of
his wooden visor. The seal is at his feet and has fallen for his sealskin float.

- Pose: at the edge of the ice, leaning back for the throw, trunk turned away from it, the harpoon level with his head; the
  other hand is held out in front with the coiled line. The tip of his tongue shows between his teeth.
- Clothes: gutskin parka of sewn strips, every seam a raised welt; fur at the hem, the cuffs and round the hood; a belt with
  the knife in its sheath; sealskin boots.
- Base: ice with cracks and slabs pushed up behind him, the double paddle lying on it; open water with the bow of the kayak,
  the float (a whole sealskin, blown up and tied off) and the seal, eyes shut, nose to nose with it, a flipper round it.
  The line runs from the harpoon's head to his hand and down to the float.

Townsfolk NPC of the Kayak Boathouse (`village:arctic_boathouse`); the SRD has no kayak hunter, so the base carries the Tribal
Warrior stand-in (HP 11).

Conventions: millimeters, Z up, the base faces -Y; he throws 40 degrees toward his left of it.
"""
from detailkit import rustmodel

META = {"name": "Kayak Hunter", "diam": 25.0, "size": "M", "height": 25.2, "color": (146, 162, 172)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hunter", "armor": "none",
        "weapons": ["harpoon", "knife"],
        "gear": ["sealskin float", "coiled line", "wooden visor", "gutskin parka", "kayak", "paddle", "fur boots"],
        "features": ["seal in love with the float", "fur trim", "hood", "ice edge", "open water", "tongue between the teeth"],
        "pose": "drawing back the harpoon and looking far out while the seal kisses his float"}
INFO = {}


def build():
    return rustmodel.build("kayak_hunter", INFO)  # dnd-models/src/models/kayak_hunter.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kayak_hunter.py",
#  "items": [
#   {"id": "detail:kayak_hunter", "name": "Kayak Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.2, "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic"],
#     "features": ["fur trim", "hood", "ice edge", "open water", "seal in love with the float", "tongue between the teeth"],
#     "gear": ["coiled line", "fur boots", "gutskin parka", "kayak", "paddle", "sealskin float", "wooden visor"],
#     "pose": ["drawing back the harpoon and looking far out while the seal kisses his float"],
#     "race": ["human"],
#     "role": ["hunter"],
#     "weapons": ["harpoon", "knife"]}}
#  ]}
# ///
