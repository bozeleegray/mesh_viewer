"""Puca, Large, 50 mm base: the shapeshifter of Irish folklore as the black horse it likes best, down on one knee
with its head turned and every tooth showing, offering the next traveller a ride home. The last one took it up on
that: his legs stick out of the boghole behind it.

Body: lofted sections (`Loft`) for the barrel, neck, head and jaw, pitched down into the bow, with separate
muscles over the shoulder, forearm, haunch and gaskin; the left foreleg kneels and the right reaches ahead. What it
really is shows through the horse: ringed goat horns, a hare's long ears, a goat's beard and slotted
pupils, and a grin of square human teeth. A snapped chain hangs from its neck.
The face is meshed on a finer grid than the rest and set into it.
Hair: every lock is a flat, S-curved blade (`_lock`); the mane is thrown to both sides of the crest, the tail is
carried high and falls to the ground, and the fetlocks are feathered.

Base: a hilltop bog as one height field (`_Land`): the pool with the rider's legs, his hand on the bank and his hat
beside it; a leaning ogham stone; brambles with blackberries, which the puca spoils at Samhain; grass and hoofprints.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Puca", "diam": 50.0, "size": "L", "height": 29.0, "color": (122, 118, 132)}
TAGS = {"category": "monster", "race": "puca", "creature_type": "fey", "role": "trickster",
        "weapons": ["hooves", "horns"], "gear": ["broken chain"], "armor": "none",
        "features": ["black horse", "goat horns", "hare ears", "goat beard", "wild mane", "grin", "boghole", "drowned rider",
                     "ogham stone", "blackberries"],
        "pose": "bowing on one knee, head turned, grinning"}
INFO = {}


def build():
    return rustmodel.build("puca", INFO)  # dnd-models/src/models/puca.rs


def measure_height(m):
    """Top of the skull above the base top (horns and ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/puca.py",
#  "items": [
#   {"id": "detail:puca", "name": "Puca", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/puca.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "hills"],
#     "features": ["black horse", "blackberries", "boghole", "drowned rider", "goat beard", "goat horns", "grin", "hare ears", "ogham stone", "wild mane"],
#     "gear": ["broken chain"],
#     "origin": ["britannic", "irish"],
#     "pose": ["bowing on one knee, head turned, grinning"],
#     "race": ["puca"],
#     "role": ["trickster"],
#     "weapons": ["hooves", "horns"]}}
#  ]}
# ///
