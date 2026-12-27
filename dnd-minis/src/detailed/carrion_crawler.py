"""Carrion Crawler (#1111), Large, 50 mm base: a giant, fat, many-legged grub that feeds on the dead, reared up
beside a burst sarcophagus.

Built here:
- Body: one swept tube with relief in body coordinates: plump ring segments with a hard plate on the back of each,
  soft wrinkles below, a breathing pore on each flank and two rows of blunt warts.
- Legs: a jointed, clawed pair on every segment. The rear pairs stand on the floor, the pairs of the reared front
  part reach forward.
- Head: a domed capsule with a central suture, eyes on short stalks, a pair of toothed mandibles in front of a
  ring of jaw plates, and eight long feeler tentacles sprouting from beneath the mouth.
- Crypt floor: flagstones, a broken stone sarcophagus with its occupant's skull and ribs, the slid-off lid
  and scattered bones.

There is no SRD stat block, so the base carries the name only. The sculpt is an original design: no published
artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Carrion Crawler", "diam": 50.0, "size": "L", "height": 28.0, "color": (138, 150, 96)}
TAGS = {"category": "monster", "race": "carrion crawler", "creature_type": "monstrosity", "role": "scavenger",
        "weapons": ["tentacles", "bite"], "gear": ["broken sarcophagus", "bones"], "armor": "none",
        "features": ["segmented body", "eight tentacles", "many legs", "mandibles", "eye stalks"],
        "pose": "reared up beside a broken sarcophagus, tentacles spread"}
INFO = {}


def build():
    return rustmodel.build("carrion_crawler", INFO)  # dnd-models/src/models/carrion_crawler.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/carrion_crawler.py",
#  "items": [
#   {"id": "detail:carrion_crawler", "name": "Carrion Crawler", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/carrion_crawler.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark", "urban"],
#     "features": ["eight tentacles", "eye stalks", "mandibles", "many legs", "segmented body"],
#     "gear": ["bones", "broken sarcophagus"],
#     "pose": ["reared up beside a broken sarcophagus, tentacles spread"],
#     "race": ["carrion crawler"],
#     "role": ["scavenger"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///
