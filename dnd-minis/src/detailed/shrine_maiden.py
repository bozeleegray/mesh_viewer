"""Shrine Maiden (#1807), Medium NPC, 25 mm base: in the turn of the sacred dance, bell tree and fan raised, sleeves
flying, she must not stop and must not laugh, although a fox kit from the shrine has got hold of one of the ribbons.

- Pose: the left foot slides forward, the trunk turns against the hips; the right hand holds the bell tree above her
  head, the left one the open fan out to the side. She looks down at the kit from the corner of her eye.
- Clothes: jacket with crossed collars and long sleeves, long pleated skirt tied high with a bow; blossoms and beads in the
  hair, which is tied low in a paper sleeve.
- Base: shrine boards with fallen maple leaves, a stand with folded paper streamers, the fox kit in its bib. The boards add
  0.6 mm to her height.

NPC of the Shrine (`village:jp_shrine`); the SRD has no shrine maiden, so the base carries the Acolyte stand-in (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Shrine Maiden", "diam": 25.0, "size": "M", "height": 20.5, "color": (186, 62, 54)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "shrine maiden", "armor": "none",
        "weapons": [],
        "gear": ["bell tree", "ribbons", "folding fan", "paper streamers"],
        "features": ["flying sleeves", "long pleated skirt", "blossoms in the hair", "fox kit", "fallen maple leaves"],
        "pose": "turning in a sacred dance, bells raised"}
INFO = {}


def build():
    return rustmodel.build("shrine_maiden", INFO)  # dnd-models/src/models/shrine_maiden.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shrine_maiden.py",
#  "items": [
#   {"id": "detail:shrine_maiden", "name": "Shrine Maiden", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.5, "hp": 9, "armor_class": 10, "challenge": 0.25, "stat_block": "Acolyte (SRD 5.1)", "engraved": "HP 9 (Acolyte)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "urban"],
#     "features": ["blossoms in the hair", "fallen maple leaves", "flying sleeves", "fox kit", "long pleated skirt"],
#     "gear": ["bell tree", "folding fan", "paper streamers", "ribbons"],
#     "pose": ["turning in a sacred dance, bells raised"],
#     "race": ["human"],
#     "role": ["shrine maiden"]}}
#  ]}
# ///
