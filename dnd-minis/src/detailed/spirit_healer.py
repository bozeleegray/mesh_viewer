"""Spirit Healer (#1824), human, Medium NPC, 25 mm base: an old woman shakes a fever out of the air. It hangs in the smoke of the
bowl with a sulky face, and gets the leaf bundle. The monkey on the gourd post has a rattle too.

- Pose: bent by age, the gourd rattle raised in the left hand, the leaf bundle coming down in the right one.
- Clothes: skirt with a fringe, blouse, necklace of seeds and claws, rings of paint on the arms, headband with three
  feathers, medicine bag on a strap, loose gray hair.
- Base: packed earth; the smoking bowl with the fever; a post with two branches, three hanging gourds and the monkey.

NPC of the Spirit-Healer's Hut (`village:jungle_shaman_hut`); the SRD has no spirit healer, so the base carries the
Druid stand-in (HP 27).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Spirit Healer", "diam": 25.0, "size": "M", "height": 23.9, "color": (120, 138, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "healer", "armor": "none",
        "weapons": [], "gear": ["gourd rattle", "leaf bundle", "medicine bag", "smoking bowl", "hanging gourds"],
        "features": ["monkey", "smoke with a face", "necklace of seeds and claws", "painted arms", "wrinkled face", "feathered headband"],
        "pose": "bent over, rattle raised, sweeping down a leaf bundle"}
INFO = {}


def build():
    return rustmodel.build("spirit_healer", INFO)  # dnd-models/src/models/spirit_healer.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spirit_healer.py",
#  "items": [
#   {"id": "detail:spirit_healer", "name": "Spirit Healer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.9, "hp": 27, "armor_class": 11, "challenge": 2.0, "stat_block": "Druid (SRD 5.1)", "engraved": "HP 27 (Druid)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["feathered headband", "monkey", "necklace of seeds and claws", "painted arms", "smoke with a face", "wrinkled face"],
#     "gear": ["gourd rattle", "hanging gourds", "leaf bundle", "medicine bag", "smoking bowl"],
#     "pose": ["bent over, rattle raised, sweeping down a leaf bundle"],
#     "race": ["human"],
#     "role": ["healer"]}}
#  ]}
# ///
