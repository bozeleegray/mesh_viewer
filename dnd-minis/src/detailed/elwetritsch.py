"""Elwetritsch (#2837), Large, 50 mm base: the shy bird of Palatine folklore, something like a hen with a very long bill and antlers. Locals
take a visitor out at night with a sack and a lantern, tell them to hold the sack open and wait, and go home.

- Goblin: it has fallen for it. It kneels with a grin and holds its sack open in front of it.
- Elwetritsch: it stands behind the goblin and lowers a larger sack over its head, the end in its bill, the hem spread with its wingtips.
- Chick: it practises, with a sack over its own head. Bill and antler buds have come through; it looks out of two holes.
- Base: vineyard soil, two posts with old vines, leaves and grapes, a lantern with a candle, an empty bottle, stones, grass.

FDM: thicker feathers, cloth, fingers, toes and tips, fewer feathers and tabs, no stitches, scutes and seam.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; goblin and bird look to the right front (+X, -Y) and turn their right sides to the viewer at -Y.
"""
from detailkit import rustmodel

META = {"name": "Elwetritsch", "diam": 50.0, "size": "L", "height": 37.4, "color": (150, 98, 58)}
TAGS = {"category": "monster", "race": "elwetritsch", "creature_type": "monstrosity", "role": "trickster", "armor": "none",
        "weapons": ["beak", "claws"], "gear": ["sack", "lantern", "wine bottle"],
        "features": ["bird", "antlers", "long bill", "feathers", "goblin with a sack", "chick with a sack over its head", "grapevines"],
        "pose": "lowering a sack over a kneeling goblin"}
INFO = {}


def build():
    return rustmodel.build("elwetritsch", INFO)  # dnd-models/src/models/elwetritsch.rs


def measure_height(m):
    """Tips of the antlers above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elwetritsch.py",
#  "items": [
#   {"id": "detail:elwetritsch", "name": "Elwetritsch", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 37.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["antlers", "bird", "chick with a sack over its head", "feathers", "goblin with a sack", "grapevines", "long bill"],
#     "gear": ["lantern", "sack", "wine bottle"],
#     "origin": ["germanic"],
#     "pose": ["lowering a sack over a kneeling goblin"],
#     "race": ["elwetritsch"],
#     "role": ["trickster"],
#     "weapons": ["beak", "claws"]}}
#  ]}
# ///
