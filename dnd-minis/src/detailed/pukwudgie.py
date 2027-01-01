"""Pukwudgie (#2583), Small, 25 mm base: the knee-high, gray-skinned being of Wampanoag, Ojibwe and other Algonquian
stories, with a very large nose, ears and fingers. It can turn into a porcupine; it lures people, starts fires, shoots
poisoned arrows and harms by staring. It stares at whoever looks at it, an arrow raised whose tip drips, and its
quills have not gone down yet.

Large head with hanging nose and ears like sails, quills from the crown down the back, kilt of bark, bow. Base: forest
soil with a pot of poison, two toadstools and grass.

FDM: fewer and thicker quills, thicker string and arrow.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pukwudgie", "diam": 25.0, "size": "S", "height": 21.2, "color": (138, 136, 128)}
TAGS = {"category": "monster",
        "race": "pukwudgie",
        "creature_type": "fey",
        "role": "trickster",
        "weapons": ["bow", "poisoned arrow"],
        "gear": [],
        "armor": "none",
        "features": ["gray skin", "large nose", "large ears", "porcupine quills", "pot of poison", "toadstools"],
        "pose": "staring, an arrow raised"}
INFO = {}


def build():
    return rustmodel.build("pukwudgie", INFO)  # dnd-models/src/models/pukwudgie.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pukwudgie.py",
#  "items": [
#   {"id": "detail:pukwudgie", "name": "Pukwudgie", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "swamp"],
#     "features": ["gray skin", "large ears", "large nose", "porcupine quills", "pot of poison", "toadstools"],
#     "origin": ["native american"],
#     "pose": ["staring, an arrow raised"],
#     "race": ["pukwudgie"],
#     "role": ["trickster"],
#     "weapons": ["bow", "poisoned arrow"]}}
#  ]}
# ///
