"""Poltergeist (#1151), Medium, 25 mm base: a noisy spirit that is mostly the air it has stirred up.

A twisting column of force rises from a swirl on a plank floor and swells into a hunched chest and a
howling face with hollow eyes and a gaping mouth, its hair streaming back. One arm is raised to hurl, the
other claws forward. Ribbons of the whirlwind carry what it has snatched from the room: a tumbling chair,
an open book, a candlestick, a plate, a bottle and a carving knife. Every object is rooted in the column,
a ribbon or a hand, so the figure prints as one piece.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Poltergeist", "diam": 25.0, "size": "M", "height": 36.0, "color": (150, 166, 178)}
TAGS = {"category": "monster", "race": "ghost", "creature_type": "undead", "role": "spirit", "weapons": ["knife"],
        "gear": ["chair", "book", "candlestick", "plate", "bottle"], "armor": "none",
        "features": ["ethereal", "claws", "hair"], "pose": "hovering"}


def build():
    return rustmodel.build("poltergeist")  # dnd-models/src/models/poltergeist.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return 33.3


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/poltergeist.py",
#  "items": [
#   {"id": "detail:poltergeist", "name": "Poltergeist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/poltergeist.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb", "urban"],
#     "features": ["claws", "ethereal", "hair"],
#     "gear": ["book", "bottle", "candlestick", "chair", "plate"],
#     "pose": ["hovering"],
#     "race": ["ghost"],
#     "role": ["spirit"],
#     "weapons": ["knife"]}}
#  ]}
# ///
