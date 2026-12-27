"""Amphisbaena, Medium, 25 mm base: the two-headed serpent of Greek myth, with a head at each end of its
body. It winds up the stump of a ruined column: one head strikes forward from the ground with its fangs
bared, the other rears above the broken top and hisses to the side.

Detail pass:
- Pose: one long body that circles the column twice, instead of lying over a drum that it hid.
- Skin: overlapping, keeled diamond scales, larger along the back, with raised saddle marks; broad belly scutes
  on the underside of the reared necks. The scales point away from the nearer head, so they reverse half-way along.
  The old body was a tube with rings and flat discs.
- Heads: the Giant Snake's viper heads (`giant_snake.head_ops`), one gaping wide, one half open with its tongue
  out, each now flowing out of a tapered neck, with scaled crowns and lips.

Base (rocky): a fluted column stump on its square plinth, broken off at a slant, with a fallen fluted chunk; a
Corinthian helmet half buried in rippled sand.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, the forward head faces -Y, x > 0 is the left side seen from the front.
"""
from detailkit import rustmodel

META = {"name": "Amphisbaena", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 132, 88)}
TAGS = {"category": "monster", "race": "amphisbaena", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bites", "venom"], "gear": [], "armor": "none",
        "features": ["two heads", "serpent body", "fangs", "scales"], "pose": "wound round a column, both heads rearing"}
INFO = {}


def build():
    return rustmodel.build("amphisbaena", INFO)  # dnd-models/src/models/amphisbaena.rs


def measure_height(m):
    """Top of the higher head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amphisbaena.py",
#  "items": [
#   {"id": "detail:amphisbaena", "name": "Amphisbaena", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/amphisbaena.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "ruins"],
#     "features": ["fangs", "scales", "serpent body", "two heads"],
#     "origin": ["greek", "roman"],
#     "pose": ["wound round a column, both heads rearing"],
#     "race": ["amphisbaena"],
#     "role": ["ambusher"],
#     "weapons": ["bites", "venom"]}}
#  ]}
# ///
