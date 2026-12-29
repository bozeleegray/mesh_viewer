"""Goat (#1088), Medium, 25 mm base: a nanny goat has found a wizard's things in the grass. She stands with her forehooves on his
spellbooks and eats his scroll from the top down. His pointed hat is on her head, her horns out through its sides, and with her
beard she makes a fair wizard herself. Her kid has climbed onto her back and has the tip of the hat in its mouth.

- Goat: a barrel of a belly, hip bones, a rough coat that hangs from the backbone, sturdy legs, cloven hooves, an udder, a short
  cocked tail, ears out to the sides, a beard of five locks, a collar with a bell.
- Hat: a wavy brim, a band, a crescent moon, a creased cone that slumps backward, torn cloth round the ringed horns.
- Scroll: from her lips to its roller on the ground, with lines of writing and bitten edges.
- Kid: horn buds, ears out, tail up, a short coat.
- Ground: earth with two closed spellbooks, an open one that lacks a corner, an inkwell with a quill, scraps of pages, grass and
  droppings.

Trunk, legs, hooves, head and grass are shared with the Deer (`dnd-models/src/kits/deer.rs`).

Statistics: name, size and hit points (HP 4) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Goat", "diam": 25.0, "size": "M", "height": 15.4, "color": (206, 196, 176)}
TAGS = {"category": "monster", "race": "goat", "creature_type": "beast", "role": "scroll eater", "armor": "none",
        "weapons": ["horns"], "gear": ["wizard's hat", "scroll", "collar bell"],
        "features": ["kid on its back", "beard", "ringed horns", "cloven hooves", "spellbooks", "inkwell and quill"],
        "pose": "forehooves up on two spellbooks, eating a scroll, a kid standing on its back"}
INFO = {}


def build():
    return rustmodel.build("goat", INFO)  # dnd-models/src/models/goat.rs


def measure_height(m):
    """Top of the withers above the base top (the head, the hat and the kid are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goat.py",
#  "items": [
#   {"id": "detail:goat", "name": "Goat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Goat (SRD 5.1)", "engraved": "HP 4",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "mountain"],
#     "features": ["beard", "cloven hooves", "inkwell and quill", "kid on its back", "ringed horns", "spellbooks"],
#     "gear": ["collar bell", "scroll", "wizard's hat"],
#     "pose": ["forehooves up on two spellbooks, eating a scroll, a kid standing on its back"],
#     "race": ["goat"],
#     "role": ["scroll eater"],
#     "weapons": ["horns"]}}
#  ]}
# ///
