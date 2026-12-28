"""Baku, Medium, 25 mm base: the dream-eater of Japanese and Chinese legend, made from the pieces left over when the
other animals were finished: the trunk and tusks of an elephant, the eyes of a rhinoceros, the tail of an ox and the
legs and paws of a tiger. A sleeper who wakes from a bad dream calls it three times, and it comes and eats the dream.
Here it has come into the bedroom, set a paw on the quilt, and is drawing the nightmare out of the pillow.

Body: sculpted from scratch after the baku carved on temple beams, from lofted sections (`loft.Loft`) with separate
muscles; tiger stripes cut into the coat, spiral curls on shoulder and haunch, flame-shaped tufts behind the joints, a
mane of overlapping locks (`loft.lock`) and a flaming tuft on the raised ox tail.
Nightmare: a horned, wailing face in a twist of smoke, its top already going into the trunk.

Base: tatami mats, woven, with patterned cloth borders; the corner of a rumpled quilt; the tasselled pillow; a
candle stand, the candle just gone out; a folding fan.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Baku", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 132, 112)}
TAGS = {"category": "monster", "race": "baku", "creature_type": "celestial", "role": "guardian",
        "weapons": ["tusks", "claws"], "gear": ["pillow", "quilt", "candle stand", "folding fan"], "armor": "none",
        "features": ["trunk", "tusks", "fan ears", "tiger stripes", "curled mane", "flame tufts", "ox tail",
                     "nightmare spirit", "tatami"],
        "pose": "one paw on the quilt, drawing a nightmare out of a pillow with its trunk"}
INFO = {}


def build():
    return rustmodel.build("baku", INFO)  # dnd-models/src/models/baku.rs


def measure_height(m):
    """Top of the skull above the base top (mane and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baku.py",
#  "items": [
#   {"id": "detail:baku", "name": "Baku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/baku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["urban"],
#     "features": ["curled mane", "fan ears", "flame tufts", "nightmare spirit", "ox tail", "tatami", "tiger stripes", "trunk", "tusks"],
#     "gear": ["candle stand", "folding fan", "pillow", "quilt"],
#     "origin": ["chinese", "japanese"],
#     "pose": ["one paw on the quilt, drawing a nightmare out of a pillow with its trunk"],
#     "race": ["baku"],
#     "role": ["guardian"],
#     "weapons": ["claws", "tusks"]}}
#  ]}
# ///
