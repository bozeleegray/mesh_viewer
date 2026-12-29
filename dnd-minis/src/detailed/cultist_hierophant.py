"""Cultist Hierophant (#1052), Medium, 25 mm base: on fire, unaware.

The head of the cult in full splendor on the steps of the altar: a sun of radiance over one palm, the other hand on the pact
blade. The train of the cope lies too close to a candle and has caught fire. The only one who has noticed is a mouse. Miter,
rays of light behind the head, a breastplate with a sun, a stole.

Size, hit points 144, armor class 16 and challenge 10 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cultist Hierophant", "diam": 25.0, "size": "M", "height": 32.6, "color": (150, 44, 48)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "head of a cult",
        "weapons": ["pact blade", "radiance"],
        "gear": ["miter", "cope", "stole", "holy symbol", "candles"],
        "armor": "breastplate",
        "features": ["rays of light", "sun over the palm", "burning train", "mouse", "altar steps"],
        "pose": "on the steps of an altar, a sun over one palm, the other hand on the pact blade"}
INFO = {}


def build():
    return rustmodel.build("cultist_hierophant", INFO)  # dnd-models/src/models/cultist_hierophant.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cultist_hierophant.py",
#  "items": [
#   {"id": "detail:cultist_hierophant", "name": "Cultist Hierophant", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.6, "hp": 144, "armor_class": 16, "challenge": 10.0, "stat_block": "Cultist Hierophant (Monster Manual 2024)", "engraved": "HP 144",
#    "tags": {
#     "armor": ["breastplate"],
#     "creature_type": ["humanoid"],
#     "damage": ["radiant", "slashing"],
#     "environment": ["desert", "forest", "hills", "jungle", "ruins", "sewer", "temple", "urban"],
#     "features": ["altar steps", "burning train", "mouse", "rays of light", "sun over the palm"],
#     "gear": ["candles", "cope", "holy symbol", "miter", "stole"],
#     "pose": ["on the steps of an altar, a sun over one palm, the other hand on the pact blade"],
#     "race": ["human"],
#     "role": ["head of a cult"],
#     "weapons": ["pact blade", "radiance"]}}
#  ]}
# ///
