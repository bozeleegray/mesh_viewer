"""Shokera, Medium, 25 mm base: the skylight peeper of Japanese folklore, a lanky, clawed creature that
creeps over the roofs of houses at night during Koshin-machi, the vigil kept against the three worms that
report a person's sins to heaven, and peers down through the skylight at anyone who has fallen asleep. A
fragment of a house roof stands on the base: a tiled slope rising to a ridge, with a latticed skylight
(tenmado) set into it. Shokera crouches on the ridge, gripping the skylight frame with long claws, its
grinning, wide-eyed face hanging down over the opening to peer inside.

Built directly as one signed-distance field in the 25 mm frame: a plaster wall block with a timber sill
carrying a sloping roof (a board under rows of round tiles), a ridge with a ridge cap and end tiles, a
skylight frame with a lattice let into the slope; a gaunt crouching creature (spine ridge, long arms with
three long claws, bony legs with clawed toes) and a big head (domed skull with a tuft, bulging eyes, a wide
grin with jagged teeth, a lolling tongue, pointed ears).

Base (cobblestone): a street below the eaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shokera", "diam": 25.0, "size": "M", "height": 19.0, "color": (120, 120, 130)}
TAGS = {"category": "monster", "race": "shokera", "creature_type": "fey", "role": "peeper",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["peers through skylights", "long claws", "wide grin", "rooftop"],
        "pose": "crouched on a roof ridge, peering down through a skylight"}
INFO = {}


def build():
    return rustmodel.build("shokera", INFO)  # dnd-models/src/models/shokera.rs


def measure_height(m):
    """Top of the creature's head tuft or haunches above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shokera.py",
#  "items": [
#   {"id": "detail:shokera", "name": "Shokera", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/shokera.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["long claws", "peers through skylights", "rooftop", "wide grin"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a roof ridge, peering down through a skylight"],
#     "race": ["shokera"],
#     "role": ["peeper"]}}
#  ]}
# ///
