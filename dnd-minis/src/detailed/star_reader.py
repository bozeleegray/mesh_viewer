"""Star Reader (#1821), human, Medium NPC, 25 mm base: an old man takes the height of a planet through two crossed sticks and
has the bark book ready to write it down. The planet is a firefly that has sat down in the fork.

- Pose: head back, the left eye shut, the crossed sticks before the right one; the left hand carries the folded book, which
  runs down over the edge of the step and on across the paving.
- Clothes: robe with a sash, the spotted hide of a jaguar as a cape, its forepaws knotted on the breast and its tail behind,
  tall wound headdress with two feathers, ear spools, thin beard.
- Base: round step with signs of the planets; a mirror of obsidian propped against it; a burning oil bowl.

NPC of the Star Observatory (`village:jungle_observatory`); the SRD has no star reader, so the base carries the Acolyte
stand-in (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Star Reader", "diam": 25.0, "size": "M", "height": 27.1, "color": (196, 150, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "star reader", "armor": "none",
        "weapons": [], "gear": ["sighting sticks", "folded bark book", "obsidian mirror", "oil bowl", "jaguar cape"],
        "features": ["firefly", "tall wound headdress", "one eye shut", "star signs", "thin beard", "ear spools"],
        "pose": "standing with the head back, sighting through crossed sticks"}
INFO = {}


def build():
    return rustmodel.build("star_reader", INFO)  # dnd-models/src/models/star_reader.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/star_reader.py",
#  "items": [
#   {"id": "detail:star_reader", "name": "Star Reader", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.1, "hp": 9, "armor_class": 10, "challenge": 0.25, "stat_block": "Acolyte (SRD 5.1)", "engraved": "HP 9 (Acolyte)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["ear spools", "firefly", "one eye shut", "star signs", "tall wound headdress", "thin beard"],
#     "gear": ["folded bark book", "jaguar cape", "obsidian mirror", "oil bowl", "sighting sticks"],
#     "pose": ["standing with the head back, sighting through crossed sticks"],
#     "race": ["human"],
#     "role": ["star reader"]}}
#  ]}
# ///
