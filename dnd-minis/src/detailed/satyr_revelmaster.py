"""Satyr Revelmaster, Medium, 25 mm base: the master of the revels, a stout old satyr roaring a toast with one hoof up
on a cask of wine that is emptying itself over the forest floor.

Pose: weight on the right leg, the left hoof planted on the cask, chest and belly thrown out. The right hand holds a
thyrsus (a tall staff wound with ivy and topped with a pine cone) planted on the ground; the left throws a goblet up
over the head, the wine slopping over its rim. The head is tipped back, mouth wide open.

Body: the Satyr's goat legs and hooves (`satyr._hoof_ops`, `bugbear.StrandFur`) under a heavier trunk: a round drinker's
belly with a deep navel, a soft chest, thick arms. Ram's horns coil a full turn round the ears, ridged with growth
rings. A full beard falls in curling locks to the chest. A wreath of vine leaves with bunches of grapes at the temples.

Dress: a leopard's pelt hung down the back from the shoulders (rosettes, a ragged hem), its forepaws knotted on the
chest; a rope belt with a drinking horn at the right hip.

Base: forest earth; a hooped oak cask on its side, wine pouring out of its bung into a spreading puddle, a bunch of
grapes and a dropped set of panpipes. No SRD stat block, so the base carries the name only.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Satyr Revelmaster", "diam": 25.0, "size": "M", "height": 28.1, "color": (150, 116, 92)}
TAGS = {"category": "monster", "race": "satyr", "creature_type": "fey", "role": "reveller",
        "weapons": ["thyrsus"], "gear": ["goblet", "leopard pelt", "vine wreath", "grapes", "drinking horn", "rope belt",
                                         "wine cask", "panpipes"],
        "armor": "none", "features": ["ram horns", "goat legs", "hooves", "fur", "beard", "pot belly",
                                      "pointed ears", "open mouth"],
        "pose": "raising a toast, hoof on a wine cask"}
INFO = {}


def build():
    return rustmodel.build("satyr_revelmaster", INFO)  # dnd-models/src/models/satyr_revelmaster.rs


def measure_height(m):
    """Top of the horns above the base top (staff and goblet excluded)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satyr_revelmaster.py",
#  "items": [
#   {"id": "detail:satyr_revelmaster", "name": "Satyr Revelmaster", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.1, "preview": "dnd-minis/previews/detail/satyr_revelmaster.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "hills", "jungle"],
#     "features": ["beard", "fur", "goat legs", "hooves", "open mouth", "pointed ears", "pot belly", "ram horns"],
#     "gear": ["drinking horn", "goblet", "grapes", "leopard pelt", "panpipes", "rope belt", "vine wreath", "wine cask"],
#     "pose": ["raising a toast, hoof on a wine cask"],
#     "race": ["satyr"],
#     "role": ["reveller"],
#     "weapons": ["thyrsus"]}}
#  ]}
# ///
