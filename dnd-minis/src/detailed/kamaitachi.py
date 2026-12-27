"""Kamaitachi, Small, 25 mm base: the sickle-weasel of Japanese folklore, bursting out of its whirlwind with both
sickles drawn. In the tale three come together: the first trips the traveller, the second cuts, the third salves the
wound so it never bleeds.

Detail pass:
- Body (`Pelt`): one seamless, sinuous weasel from nape to tail tip, wound over the top of the whirlwind and rearing at
  the front. Overlapping pointed locks of fur lie nose to tail and lengthen along the brush.
- Head: flat skull, lidded eyes, cupped round ears, open jaws with canines and a tongue, cheek ruffs.
- Sickles (`Sickle`): flat crescent blades with a thick back, a ground bevel and a point, growing out of clawed paws.
  One is raised to strike, the other sweeps out low.
- Whirlwind (`Funnel`, `Ribbon`): a twisting column of lapped sheets of air, solid inside so it carries the figure, with
  ribbons that peel off and curl.
- Base: swept grass, a traveller's straw hat sliced in two, a severed staff, fallen leaves and the salve jar.

Folklore creature (no SRD statistics). Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kamaitachi", "diam": 25.0, "size": "S", "height": 20.2, "color": (168, 124, 76)}
TAGS = {"category": "monster", "race": "kamaitachi", "creature_type": "fey", "role": "skirmisher",
        "weapons": ["sickle claws", "bite"], "gear": ["straw hat", "severed staff", "salve jar"], "armor": "none",
        "features": ["sickle blades", "whirlwind", "bushy tail", "weasel"], "pose": "rearing out of a whirlwind"}
INFO = {}


def build():
    return rustmodel.build("kamaitachi", INFO)  # dnd-models/src/models/kamaitachi.rs


def measure_height(m):
    """Top of the ears above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kamaitachi.py",
#  "items": [
#   {"id": "detail:kamaitachi", "name": "Kamaitachi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland"],
#     "features": ["bushy tail", "sickle blades", "weasel", "whirlwind"],
#     "gear": ["salve jar", "severed staff", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["rearing out of a whirlwind"],
#     "race": ["kamaitachi"],
#     "role": ["skirmisher"],
#     "weapons": ["bite", "sickle claws"]}}
#  ]}
# ///
