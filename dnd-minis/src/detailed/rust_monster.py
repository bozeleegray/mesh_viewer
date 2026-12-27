"""Rust Monster, Medium, 25 mm base: an armoured, hump-backed scavenger with feathered antennae, one of them resting on
the iron shield it is about to eat, its propeller tail curled up behind.

Detail pass:
- Pose: the head is up and turned towards the viewer. It used to hang under the body, out of sight.
- Shell: seven overlapping back plates with thick, scalloped hind lips, knobs in rows and pitted hide, built in the
  frame of the spine (`_shell`); creased flanks and a ribbed belly below them.
- Head: a blunt, lipped muzzle with side jaws, heavy brows, bead eyes and nostrils.
- Antennae: long, curved stalks with combs down both sides, as on a moth.
- Legs: four thick, plated legs with high knees and three-toed feet.
- Tail: ringed, ending in the two-bladed paddle.
- Base: flagstones with a boss-and-rim shield, holed and eaten at the edge, a half-eaten sword and flakes of rust.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rust Monster", "diam": 25.0, "size": "M", "height": 14.6, "color": (176, 104, 60)}
TAGS = {"category": "monster", "race": "rust monster", "creature_type": "monstrosity", "role": "scavenger",
        "weapons": ["bite", "antennae"], "gear": ["shield", "sword", "rust flakes"], "armor": "none",
        "features": ["armored plates", "feathered antennae", "paddle tail"], "pose": "sniffing out iron"}
INFO = {}


def build():
    return rustmodel.build("rust_monster", INFO)  # dnd-models/src/models/rust_monster.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rust_monster.py",
#  "items": [
#   {"id": "detail:rust_monster", "name": "Rust Monster", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.6, "preview": "dnd-minis/previews/detail/rust_monster.jpg", "hp": 27, "armor_class": 14, "challenge": 0.5, "stat_block": "Rust Monster (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["armored plates", "feathered antennae", "paddle tail"],
#     "gear": ["rust flakes", "shield", "sword"],
#     "pose": ["sniffing out iron"],
#     "race": ["rust monster"],
#     "role": ["scavenger"],
#     "weapons": ["antennae", "bite"]}}
#  ]}
# ///
