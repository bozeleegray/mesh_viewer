"""Bunyip, Large, 50 mm base: the booming water-monster of Australian billabong folklore. It hauls its bulk out of
the pool at night, over the camp of a swagman who boiled his billy too close to the water.

Detail pass: a built animal in place of a lump with noise on it.
- Body: a bull seal's bulk on a spline, chest high on the bank and rump awash, with blubber rolls round the neck and
  flanks, a coat of wet locks that lie along the body, a shaggy mane and a crest of locks down the spine.
- Limbs: shoulders, bent elbows and forearms ending in broad webbed flippers that follow the ground (`_flipper`),
  ridged with five finger bones and clawed; hind flippers spread on the water and a ribbed paddle tail raised.
- Head: whisker pads, wrinkled snout, brow ridges, small folded ears, jaws wide with teeth and tongue, long tusks.

Base: a mud bank round a rippled pool, one height field (`_Land`); reedmace with strap leaves, lily pads with a
flower and a frog, a rolled swag, a billy can knocked on its side and a slouch hat, with
bootprints leading away.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bunyip", "diam": 50.0, "size": "L", "height": 27.0, "color": (112, 98, 74)}
TAGS = {"category": "monster", "race": "bunyip", "creature_type": "monstrosity", "role": "lurker",
        "weapons": ["bite", "tusks", "claws"], "gear": [], "armor": "none",
        "features": ["tusks", "flippers", "shaggy", "mane", "paddle tail", "billabong", "reeds", "swagman's camp"],
        "pose": "heaving out of the water, bellowing"}
INFO = {}


def build():
    return rustmodel.build("bunyip", INFO)  # dnd-models/src/models/bunyip.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bunyip.py",
#  "items": [
#   {"id": "detail:bunyip", "name": "Bunyip", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/bunyip.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["swamp", "water"],
#     "features": ["billabong", "flippers", "mane", "paddle tail", "reeds", "shaggy", "swagman's camp", "tusks"],
#     "origin": ["australian"],
#     "pose": ["heaving out of the water, bellowing"],
#     "race": ["bunyip"],
#     "role": ["lurker"],
#     "weapons": ["bite", "claws", "tusks"]}}
#  ]}
# ///
