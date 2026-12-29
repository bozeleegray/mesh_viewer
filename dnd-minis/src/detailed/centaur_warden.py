"""Centaur Warden (#1112), Large monster, 50 mm base: the warden of a fey forest bars the way with a raised hand. The last
visitor, a woodcutter, left in such a hurry that one boot and his axe stayed behind, and the ivy has both of them.

- Pose: four hooves on the ground, the left palm raised at the trespasser, the right hand on a planted staff that still grows.
- Horse body with a blanket of leaves and a girth and breast band of ivy, a plaited tail with flowers, an owl on the croup
  that watches the road behind.
- Woman's torso in a breastplate, girdle and gorget of leaves, bracers of bark, pointed ears, long hair with two plaits, a
  crown of twigs with boughs like antlers.
- Base: forest floor with roots, stones, grass, ferns, mushrooms, the boot and the axe.

The SRD has no Centaur Warden, so the base carries the name only. Built on the Horse kit of the Centaur (`detail:centaur`).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Centaur Warden", "diam": 50.0, "size": "L", "height": 39.8, "color": (108, 122, 74)}
TAGS = {"category": "monster", "race": "centaur", "creature_type": "fey", "role": "guardian", "armor": "none",
        "weapons": ["staff", "hooves"], "gear": ["living staff", "bracers", "twig crown", "ivy girth", "leaf barding"],
        "features": ["horse body", "human torso", "leaf armor", "long hair", "pointed ears", "antler crown", "braided tail", "owl",
                     "abandoned boot", "abandoned axe", "ivy", "mushrooms"],
        "pose": "one palm raised to stop a trespasser, staff planted"}
INFO = {}


def build():
    return rustmodel.build("centaur_warden", INFO)  # dnd-models/src/models/centaur_warden.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/centaur_warden.py",
#  "items": [
#   {"id": "detail:centaur_warden", "name": "Centaur Warden", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.8, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "grassland"],
#     "features": ["abandoned axe", "abandoned boot", "antler crown", "braided tail", "horse body", "human torso", "ivy", "leaf armor", "long hair", "mushrooms", "owl", "pointed ears"],
#     "gear": ["bracers", "ivy girth", "leaf barding", "living staff", "twig crown"],
#     "pose": ["one palm raised to stop a trespasser, staff planted"],
#     "race": ["centaur"],
#     "role": ["guardian"],
#     "weapons": ["hooves", "staff"]}}
#  ]}
# ///
