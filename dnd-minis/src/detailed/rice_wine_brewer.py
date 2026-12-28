"""Rice-Wine Brewer (#1705), Medium NPC, 25 mm base: from a plank step he drives the long paddle down through the mash with his
whole weight, and the foam comes over the rim. The brewery cat sleeps on the finished cask.

- Pose: bent over the vat, both fists on the paddle, teeth clenched.
- Clothes: twisted headband, short work jacket with a crest on the back, the sleeves tied up with a crossed cord, narrow
  trousers, straw sandals; a tasting cup on a cord at the right hip.
- Base: flagstones; hooped vat with foaming mash, rope-bound cask with the cat, a cedar ball under its little roof on a
  post. The step adds 2.3 mm to his height.

Townsfolk NPC of the Rice-Wine Brewery (`village:jp_brewery`); the SRD has no rice-wine brewer, so the base carries the Commoner stand-in
(HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Rice-Wine Brewer", "diam": 25.0, "size": "M", "height": 20.7, "color": (86, 104, 132)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "rice-wine brewer", "armor": "none",
        "weapons": [],
        "gear": ["mash paddle", "tasting cup", "plank step", "mash vat", "rope-bound cask", "cedar ball"],
        "features": ["twisted headband", "tied-back sleeves", "topknot", "straw sandals", "foam running over",
                 "sleeping cat"],
        "pose": "driving a long paddle down into the vat with both hands"}
INFO = {}


def build():
    return rustmodel.build("rice_wine_brewer", INFO)  # dnd-models/src/models/rice_wine_brewer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rice_wine_brewer.py",
#  "items": [
#   {"id": "detail:rice_wine_brewer", "name": "Rice-Wine Brewer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["foam running over", "sleeping cat", "straw sandals", "tied-back sleeves", "topknot", "twisted headband"],
#     "gear": ["cedar ball", "mash paddle", "mash vat", "plank step", "rope-bound cask", "tasting cup"],
#     "pose": ["driving a long paddle down into the vat with both hands"],
#     "race": ["human"],
#     "role": ["rice-wine brewer"]}}
#  ]}
# ///
