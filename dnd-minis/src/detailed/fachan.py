"""Fachan, Medium, 25 mm base: the one-eyed, one-handed, one-legged giant of Scottish Highland and Irish folklore (also
fachen, fathach). J. F. Campbell (Popular Tales of the West Highlands) gives it one hand out of the middle of its breast,
one leg out of its haunch, one eye in the front of its face and a tuft that would sooner break a mountain than bend;
Douglas Hyde (Beside the Fire) adds an iron flail with venomous apples on its chains, a girdle of deerskin and a mantle
of hard, twisted feathers.

Detail pass, sculpted from scratch:
- Pose: landed on a crag on its one bent leg, hunched under the mantle, the arm out of its breast whirling the flail.
- Head: one bulging eye under a knotted brow, a broken nose, a snarl full of crooked teeth, bat-like ears and the stiff tuft.
- Arm and leg: sinew, veins and hair; a fist closed round the haft; a broad foot with gripping toes and thick nails.
- Flail: an iron-bound haft, open chain links and studded iron apples.
- Mantle: overlapping feathers with a quill and barbs, a ragged hem and a ruff; below it a hide girdle on a twisted
  thong, with a deer's hooves hanging from it.
- Base: a split crag with heather in flower, a cloven targe and a snapped claymore.
In FDM the feathers, links and teeth are fewer and thicker, and the hair is coarser.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Fachan", "diam": 25.0, "size": "M", "height": 20.0, "color": (128, 116, 104)}
TAGS = {"category": "monster", "race": "fachan", "creature_type": "giant", "role": "glen guardian",
        "weapons": ["chain flail"], "gear": ["deerskin girdle", "feather mantle"], "armor": "none",
        "features": ["one eye", "one arm from the chest", "one leg", "feather tuft", "tusks", "heather", "broken targe",
                     "broken claymore"],
        "pose": "crouched on its one leg on a crag, whirling a chain flail"}
INFO = {}


def build():
    return rustmodel.build("fachan", INFO)  # dnd-models/src/models/fachan.rs


def measure_height(m):
    """Top of the skull, without the tuft, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fachan.py",
#  "items": [
#   {"id": "detail:fachan", "name": "Fachan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/fachan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["hills", "mountain"],
#     "features": ["broken claymore", "broken targe", "feather tuft", "heather", "one arm from the chest", "one eye", "one leg", "tusks"],
#     "gear": ["deerskin girdle", "feather mantle"],
#     "origin": ["irish", "scottish"],
#     "pose": ["crouched on its one leg on a crag, whirling a chain flail"],
#     "race": ["fachan"],
#     "role": ["glen guardian"],
#     "weapons": ["chain flail"]}}
#  ]}
# ///
