"""Medjed, Medium, 25 mm base: the obscure god of the Egyptian Book of the Dead (spell 17) "who shoots
with his eyes, yet is unseen". As the papyri draw him, he is a shroud with two great eyes, a knotted belt
below them and two human feet showing under the hem. His gaze has just struck the temple floor.

Detail pass:
- Shroud: heavy linen draped over an unseen body. Deep folds hang from the crown down the back and sides, the
  belt gathers them, and below it the skirt falls in uneven pleats to a wavering hem with a woven border.
- Eyes: large, lidded and bulging, with drilled pupils and the marks of the wedjat (the falcon's tear and curl).
- Belt: a twisted cord, knotted in front with two tasselled ends.
- Feet: two bare human feet (`folk.bare_foot_ops`), the left a step ahead.
- Base (flagstone): the spot his eyes have struck: a scorched crater with cracks running out of it and tongues of
  flame, and the oil jar beside it burst open, its shards on the floor and the oil spilling.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Medjed", "diam": 25.0, "size": "M", "height": 22.0, "color": (214, 206, 186)}
TAGS = {"category": "monster", "race": "medjed", "creature_type": "celestial", "role": "smiter",
        "weapons": ["gaze"], "gear": ["knotted belt", "broken oil jar"], "armor": "none",
        "features": ["dome body", "shroud", "two eyes", "human feet"], "pose": "standing, gaze striking the floor"}
INFO = {}


def build():
    return rustmodel.build("medjed", INFO)  # dnd-models/src/models/medjed.rs


def measure_height(m):
    """Top of the dome above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/medjed.py",
#  "items": [
#   {"id": "detail:medjed", "name": "Medjed", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/medjed.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "tomb"],
#     "features": ["dome body", "human feet", "shroud", "two eyes"],
#     "gear": ["broken oil jar", "knotted belt"],
#     "origin": ["egyptian"],
#     "pose": ["standing, gaze striking the floor"],
#     "race": ["medjed"],
#     "role": ["smiter"],
#     "weapons": ["gaze"]}}
#  ]}
# ///
