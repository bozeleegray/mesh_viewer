"""Myconid Adult (#1068), Medium, 25 mm base: a mushroom folk gardener that has heard strangers in the cave. It has
stepped in front of its sprout and holds up an open palm; heavy pacifying spores pour out of the palm, down to the rock
and over the torch that one of the intruders dropped.

- Cap: a tall, bell-shaped cap with a drooping tip, thrown back off the face, with a wavy inrolled rim, scabs and deep
  radial gills beneath. (The Sovereign has a broad, flat one.)
- Body: a pear-shaped stalk with sinuous fibres, split into two stout legs with root toes; a torn veil as a collar and
  bracket fungi up the back.
- Face: round, wide-set eyes under heavy lids drawn together, a small turned-down mouth, no nose.
- Arms: the left one thrust out, palm forward, three fingers and a thumb spread; the right one down and back, its hand on
  the sprout's cap.
- Sprout: pot-bellied and wide-eyed, clinging to the leg with both hands.
- Ground: cave rock, the spore cloud, the smothered torch, toadstools and puffballs.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Myconid Adult", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 168, 178)}
TAGS = {"category": "monster", "race": "myconid", "creature_type": "plant", "role": "circle guardian",
        "weapons": ["spores"], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "torn veil", "bracket fungi", "spore cloud", "sprout",
                     "toadstools", "dropped torch"],
        "pose": "stepping in front of a sprout, left palm thrust out pouring spores, right hand on the sprout's cap"}
INFO = {}


def build():
    return rustmodel.build("myconid_adult", INFO)  # dnd-models/src/models/myconid_adult.rs


def measure_height(m):
    """Tip of the cap above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_adult.py",
#  "items": [
#   {"id": "detail:myconid_adult", "name": "Myconid Adult", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungi", "dropped torch", "fungus", "gills", "mushroom cap", "spore cloud", "sprout", "toadstools", "torn veil"],
#     "pose": ["stepping in front of a sprout, left palm thrust out pouring spores, right hand on the sprout's cap"],
#     "race": ["myconid"],
#     "role": ["circle guardian"],
#     "theme": ["mushroom"],
#     "weapons": ["spores"]}}
#  ]}
# ///
