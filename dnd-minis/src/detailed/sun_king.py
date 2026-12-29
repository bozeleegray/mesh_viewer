"""Sun King (#1822), human, Medium NPC, 25 mm base: he raises the scepter to begin the feast, and has begun: one cheek is full
and the fruit in his other hand is bitten. The macaw on the bench has seen it.

- Pose: cross-legged on a double-headed jaguar bench, the scepter lifted, the bitten fruit before his chest.
- Clothes: high fan of feathers over a crown with jade plates, collar, cuffs and garters of jade, ear spools, kilt with a
  mask on the belt.
- Base: paving; the bench with a jaguar hide over the seat; a round shield with the face of the sun; a bowl with a
  pineapple, bananas and round fruit.

NPC of the Ruler's Palace (`village:jungle_palace`); the SRD has no sun king, so the base carries the
Noble stand-in (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Sun King", "diam": 25.0, "size": "M", "height": 26.2, "color": (74, 150, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "ruler", "armor": "none",
        "weapons": ["scepter"], "gear": ["round shield", "jade collar", "jaguar bench", "fruit bowl"],
        "features": ["macaw", "feathered headdress", "bitten fruit", "full cheek", "jaguar hide", "ear spools"],
        "pose": "sitting cross-legged on a bench, scepter raised"}
INFO = {}


def build():
    return rustmodel.build("sun_king", INFO)  # dnd-models/src/models/sun_king.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sun_king.py",
#  "items": [
#   {"id": "detail:sun_king", "name": "Sun King", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.2, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "urban"],
#     "features": ["bitten fruit", "ear spools", "feathered headdress", "full cheek", "jaguar hide", "macaw"],
#     "gear": ["fruit bowl", "jade collar", "jaguar bench", "round shield"],
#     "pose": ["sitting cross-legged on a bench, scepter raised"],
#     "race": ["human"],
#     "role": ["ruler"],
#     "weapons": ["scepter"]}}
#  ]}
# ///
