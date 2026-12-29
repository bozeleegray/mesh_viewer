"""Swamp Guide (#1800), Small goblin NPC, 25 mm base: at the end of the dock he points both ways at once, arms crossed, sure of
himself.

- Pose: bare feet apart on the planks, the forearms crossed before the chest, each index finger pointing its own way; a
  firefly has settled on one of them. Crooked grin.
- Clothes: cape of reeds in three layers over a tunic, breeches tied below the knee, necklace of teeth, a lily pad with its
  flower for a hat.
- Gear: lantern full of fireflies on a pole tied to his back, coil of rope, sheathed knife.
- Base: dock over water, a signpost with one arm snapped off and one hanging from its last nail, pointing at the water; the
  bow half of a punt with a bite taken out of its side and the tooth still in it; a lily pad.

Townsfolk NPC of the Punt Dock (`village:swamp_punt_dock`); the SRD has no swamp guide, so the base carries the Scout
stand-in (HP 16).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Swamp Guide", "diam": 25.0, "size": "S", "height": 17.7, "color": (112, 128, 84)}
TAGS = {"category": "npc", "race": "goblin", "creature_type": "humanoid", "role": "guide", "armor": "none",
        "weapons": ["knife"], "gear": ["lantern pole", "rope", "reed cape", "tooth necklace"],
        "features": ["pointed ears", "long nose", "lily-pad hat", "fireflies", "broken signpost", "bitten punt", "dock"],
        "pose": "arms crossed, pointing two ways at once"}
INFO = {}


def build():
    return rustmodel.build("swamp_guide", INFO)  # dnd-models/src/models/swamp_guide.rs


def measure_height(m):
    """Top of the hat above the base top, the dock included (the signpost and the lantern pole are taller)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swamp_guide.py",
#  "items": [
#   {"id": "detail:swamp_guide", "name": "Swamp Guide", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 17.7, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["swamp"],
#     "features": ["bitten punt", "broken signpost", "dock", "fireflies", "lily-pad hat", "long nose", "pointed ears"],
#     "gear": ["lantern pole", "reed cape", "rope", "tooth necklace"],
#     "pose": ["arms crossed, pointing two ways at once"],
#     "race": ["goblin"],
#     "role": ["guide"],
#     "weapons": ["knife"]}}
#  ]}
# ///
