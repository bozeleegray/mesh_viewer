"""Akaname, Small, 25 mm base: the "filth-licker" of Japanese folklore, a red, sticky imp that creeps into neglected
bathhouses at night to lick the scum off the tubs.

Detail pass, sculpted from scratch:
- Pose: a frog squat on the rim of a bathtub, long toes hooked over the staves, hunched forward over the water. One
  hand grips the rim, the other is flung up with its claws spread.
- Head: bulging eyes under heavy lids, a snub nose, bat ears, a gaping mouth with crooked teeth, and a shock of greasy
  hair swept up and back in separate locks.
- Tongue: broad, grooved and pimpled; it pours out over the front rim and down the outside of the tub, its tip curling
  through the grime. It rests on the staves, so it needs no support of its own.
- Body: starved ribs, a pot belly, a knobbled spine, a knotted loincloth (fundoshi) with its tail hanging behind.
- Tub: separate staves of uneven height, two twisted bamboo hoops, scummy water with rings and froth, slime running
  down from the rim.
- Base: wet bathhouse flagstones, a slatted duckboard, a tipped wash pail with its puddle, a ladle leaning on the tub and
  toadstools growing at its foot.
In FDM the fingers, teeth, locks and slime are thicker and the skin texture is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Akaname", "diam": 25.0, "size": "S", "height": 16.7, "color": (176, 70, 56)}
TAGS = {"category": "monster", "race": "akaname", "creature_type": "fey", "role": "pest",
        "weapons": ["claws", "tongue"], "gear": ["bathtub", "wash pail", "ladle", "loincloth"], "armor": "none",
        "features": ["long tongue", "wild hair", "claws", "big eyes", "slime", "duckboard", "toadstools"],
        "pose": "squatting on a tub rim, licking the grime off its side"}
INFO = {}


def build():
    return rustmodel.build("akaname", INFO)  # dnd-models/src/models/akaname.rs


def measure_height(m):
    """Top of the scalp above the base top (hair excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/akaname.py",
#  "items": [
#   {"id": "detail:akaname", "name": "Akaname", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.7, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["big eyes", "claws", "duckboard", "long tongue", "slime", "toadstools", "wild hair"],
#     "gear": ["bathtub", "ladle", "loincloth", "wash pail"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a tub rim, licking the grime off its side"],
#     "race": ["akaname"],
#     "role": ["pest"],
#     "weapons": ["claws", "tongue"]}}
#  ]}
# ///
