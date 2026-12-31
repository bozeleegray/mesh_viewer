"""Befana (#2749), Medium, 25 mm base: the old woman of Italian folklore who flies on her broom on the eve of Epiphany, comes down the
chimney and fills the children's stockings with sweets, or with coal. This year she does not fit.

- House cut down to its chimney: tiled floor, brick fireplace with an arch and a mantelpiece, a strip of snowy roof, the chimney's rim.
- Befana: stuck in the chimney to the waist, chin on her fist, eyes half shut. Long nose with a wart, dotted kerchief, crossed shawl,
  patched sleeve, skirts bunched up on the rim. Her left hand holds the besom, twigs up.
- Fireplace: her legs hang out of the flue in frilled drawers and striped stockings. One boot has dropped to the floor, and her big toe
  looks out of a hole.
- Cat below, one paw out toward the toe.
- Stockings on the mantelpiece: coal at -X, sweets at +X. Sack behind her with a teddy bear and a sugar cane. Mandarins and wine on the floor.

FDM: thicker fingers, twigs, edges and cane, fewer roof tiles, twigs, fingers and stripes, larger pupils and grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, she faces -Y; the broom is at +X, sack and cat at -X.
"""
from detailkit import rustmodel

META = {"name": "Befana", "diam": 25.0, "size": "M", "height": 29.1, "color": (150, 74, 58)}
TAGS = {"category": "monster", "race": "befana", "creature_type": "fey", "role": "gift bringer", "armor": "none",
        "weapons": ["none"], "gear": ["broom", "sack of presents", "kerchief", "shawl", "striped stockings", "boot"],
        "features": ["long nose", "chimney", "fireplace", "stockings with sweets and coal", "teddy bear", "cat", "snow"],
        "pose": "stuck in a chimney to the waist, chin on her fist, legs hanging in the fireplace"}
INFO = {}


def build():
    return rustmodel.build("befana", INFO)  # dnd-models/src/models/befana.rs


def measure_height(m):
    """Twigs of the broom above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/befana.py",
#  "items": [
#   {"id": "detail:befana", "name": "Befana", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "urban"],
#     "features": ["cat", "chimney", "fireplace", "long nose", "snow", "stockings with sweets and coal", "teddy bear"],
#     "gear": ["boot", "broom", "kerchief", "sack of presents", "shawl", "striped stockings"],
#     "origin": ["italian"],
#     "pose": ["stuck in a chimney to the waist, chin on her fist, legs hanging in the fireplace"],
#     "race": ["befana"],
#     "role": ["gift bringer"]}}
#  ]}
# ///
