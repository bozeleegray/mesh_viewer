"""Juvenile Shadow Dragon (#1077), Medium, 25 mm base. Somebody left the lights on. It has knocked over the last street
lantern and stands on it until it goes out, very pleased; the candles are done already.

Two pairs of smooth horns swept back like smoke, hollow eye sockets, a crest and jaw of tatters, wisps of shadow off
the hips and the tail. It is the pose of `kits::great_dragon` at half the size, with thicker skin and claws. Base:
cobbles with the iron lantern, its panes smoking, three candles just snuffed, their candlestick.

Size, hit points 45, armor class 15 and challenge 4 from the Monster Manual (2024), as listed on aidedd.org; the
lantern stands for its Sunlight Sensitivity, the wisps for its Living Shadow.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Juvenile Shadow Dragon", "diam": 25.0, "size": "M", "height": 16.8, "color": (58, 54, 70)}
TAGS = {"category": "monster",
        "race": "juvenile shadow dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["street lantern", "candles", "candlestick"],
        "armor": "none",
        "features": ["smooth swept-back horns", "hollow eyes", "wisps of shadow", "scales", "wings", "claws", "tail", "open mouth"],
        "pose": "standing, one forefoot on a fallen lantern"}
INFO = {}


def build():
    return rustmodel.build("juvenile_shadow_dragon", INFO)  # dnd-models/src/models/juvenile_shadow_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/juvenile_shadow_dragon.py",
#  "items": [
#   {"id": "detail:juvenile_shadow_dragon", "name": "Juvenile Shadow Dragon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.8, "hp": 45, "armor_class": 15, "challenge": 4.0, "stat_block": "Juvenile Shadow Dragon (Monster Manual 2024)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["shadowfell", "underdark"],
#     "features": ["claws", "hollow eyes", "open mouth", "scales", "smooth swept-back horns", "tail", "wings", "wisps of shadow"],
#     "gear": ["candles", "candlestick", "street lantern"],
#     "immunity": ["necrotic"],
#     "pose": ["standing, one forefoot on a fallen lantern"],
#     "race": ["juvenile shadow dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
