"""Peryton, Large, 50 mm base: half stag, half bird of prey, and it casts the shadow of a man. It rears on a mountain
ledge with its talons locked on the rock, forehooves striking, wings thrown up and antlers high, bellowing.

Detail pass: a body of its own, no longer the Griffon (`griffon.py`) with the head swapped, which left it a lion's
trunk, paws and tufted tail.
- Forequarters of a stag: shoulders, a long upright neck with a shaggy rutting mane down to the brisket, a coat of
  short locks, jointed forelegs with cloven hooves and dewclaws.
- Hindquarters of an eagle: contour feathers from the ribs back, feathered thighs, bare scaled shanks, hooked talons
  and a fanned tail.
- Wings: an arm under slotted primaries and secondaries, with coverts on both faces.
- Head: long muzzle with a dropped jaw, fangs, tongue, nostrils, preorbital pits, lidded eyes and cupped ears.
- Antlers: beams that taper from a burr through brow, bez and trez tines to a three-point crown, furrowed lengthwise.

Base (rocky): the shadow in front of it, sunk into the bare rock with a crisp edge so that a dark wash settles in it, is
that of a walking man. Beside it lie the last traveller's helm, sword and skull; behind is a nest with two eggs.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Peryton", "diam": 50.0, "size": "L", "height": 34.0, "color": (120, 96, 72)}
TAGS = {"category": "monster", "race": "peryton", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["antlers", "talons", "hooves"], "gear": [], "armor": "none",
        "features": ["stag head", "antlers", "feathered wings", "talons", "cloven hooves", "mane", "fan tail", "human shadow"],
        "pose": "rearing on a ledge, wings raised, bellowing"}
INFO = {}


def build():
    return rustmodel.build("peryton", INFO)  # dnd-models/src/models/peryton.rs


def measure_height(m):
    """Top of the head above the base top (antlers and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/peryton.py",
#  "items": [
#   {"id": "detail:peryton", "name": "Peryton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/peryton.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["antlers", "cloven hooves", "fan tail", "feathered wings", "human shadow", "mane", "stag head", "talons"],
#     "pose": ["rearing on a ledge, wings raised, bellowing"],
#     "race": ["peryton"],
#     "role": ["predator"],
#     "weapons": ["antlers", "hooves", "talons"]}}
#  ]}
# ///
