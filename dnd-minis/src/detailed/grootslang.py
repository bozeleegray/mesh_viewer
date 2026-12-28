"""Grootslang, Large, 50 mm base: the primordial elephant-serpent of South African legend that lairs in a
bottomless cave in the Richtersveld, hoarding diamonds and luring the greedy to their deaths. It pours out of
the cave mouth, throws one heavy loop round its hoard and rears over it, ears flared, mouth open, trunk raised
to trumpet. The rest of it is still inside the hill: the tail comes out of a second hole in the rock.

Built in one signed-distance field in the 50 mm frame, except the gems:
- Body and tail (`Hide`, a tube that knows its arc length and its angle round the spine): overlapping keeled
  diamond scales on the back and flanks, broad belly plates underneath, scales that shrink with the tail. Up
  the neck the scales give way to an elephant's creased hide.
- Head (`_head`): an African elephant's, with a domed crown, hollow temples, lidded eyes under heavy brows,
  swollen tusk sockets and a dropped lower jaw with a tongue; ringed trunk with two nostrils and two "fingers".
- Ears (`Ear`): thin sheets cut to an outline, cupped and rippled, with a rolled top edge, veins and torn hems.
- Cave (`Rock`): fractured, layered boulders with a tunnel bored through them for the body.
- Hoard (`_gem`): hulls, so the facets stay sharp: brilliant-cut diamonds and rough octahedra, heaped in the
  coil, spilling out in front of it and still set in the rock round the cave mouth.
- The last visitor: a skull, a pickaxe and a split sack of diamonds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Grootslang", "diam": 50.0, "size": "L", "height": 31.0, "color": (128, 116, 100)}
TAGS = {"category": "monster", "race": "grootslang", "creature_type": "monstrosity", "role": "hoard guardian",
        "weapons": ["tusks", "bite", "constrict"], "gear": [], "armor": "none",
        "features": ["elephant head", "serpent body", "scales", "tusks", "trunk", "gems", "cave"],
        "pose": "coiled over a gem hoard, trunk raised trumpeting"}
INFO = {}


def build():
    return rustmodel.build("grootslang", INFO)  # dnd-models/src/models/grootslang.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grootslang.py",
#  "items": [
#   {"id": "detail:grootslang", "name": "Grootslang", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/grootslang.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "desert"],
#     "features": ["cave", "elephant head", "gems", "scales", "serpent body", "trunk", "tusks"],
#     "origin": ["african"],
#     "pose": ["coiled over a gem hoard, trunk raised trumpeting"],
#     "race": ["grootslang"],
#     "region": ["south african"],
#     "role": ["hoard guardian"],
#     "weapons": ["bite", "constrict", "tusks"]}}
#  ]}
# ///
