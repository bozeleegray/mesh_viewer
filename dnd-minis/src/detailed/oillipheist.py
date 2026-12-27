"""Oilliphéist, Large, 50 mm base: the great water serpent of Irish folklore (Irish), a dragon-like monster
of the loughs and rivers (Irish ollphéist, "great beast"). Saint Patrick is said to have driven the
oilliphéisteanna out of Ireland; one, fleeing, gouged out the bed of the River Shannon, and the Caoránach,
mother of demons, was slain in Lough Derg, whose water ran red with its blood. Here it rears out of a lough
in an arch, its humps and tail breaking the surface behind it, and bends its horned head down over a
fishermen's currach it has smashed, beside a rock islet with an old cross-slab.

Built here:
- Body: one seamless spline tube (`undead.tube_chunks`, as the Jörmungandr's), from the head to the tail
  tip: the neck rises out of the water at the back and arches forward over the base, the head hanging down
  toward the front left; behind, two humps break the lough and the tail curls up out of the water at the
  back left.
- Head, teeth, horns and scale texture from the Young Dragon (`young_dragon.py`), the jaws gaping.
- Mane: a ragged crest of long, swept-back bristles down the neck, in three rows, shortening to a single
  row of short bristles along the humps and tail.
- Water (rocky base): a calm lough over the whole base with ripple rings where the coils break it; a clump
  of reeds and a bulrush at the back right.
- The currach: a hide boat swamped and rolled on its side under the head, its side stove in, two thwarts
  across it, and its oar floating beside it.
- The islet at the front right: a low rock with a standing cross-slab, a ring-headed cross incised on its
  face.

FDM: thicker bristles, reed blades and hull, the incised cross cut wider and shallower.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Oilliphéist", "diam": 50.0, "size": "L", "height": 22.0, "color": (52, 74, 66)}
TAGS = {"category": "monster", "race": "oillipheist", "creature_type": "dragon", "role": "lake serpent",
        "weapons": ["bite"], "gear": [], "armor": "scale",
        "features": ["water serpent", "lake monster", "horns", "bristle mane", "scales", "lough", "ripples",
                     "currach", "oar", "cross-slab", "reeds"],
        "pose": "rearing out of the lough in an arch, head bent down over a smashed boat"}
INFO = {}


def build():
    return rustmodel.build("oillipheist", INFO)  # dnd-models/src/models/oillipheist.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and mane excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/oillipheist.py",
#  "items": [
#   {"id": "detail:oillipheist", "name": "Oilliphéist", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/oillipheist.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["coast", "hills", "swamp", "water"],
#     "features": ["bristle mane", "cross-slab", "currach", "horns", "lake monster", "lough", "oar", "reeds", "ripples", "scales", "water serpent"],
#     "origin": ["irish"],
#     "pose": ["rearing out of the lough in an arch, head bent down over a smashed boat"],
#     "race": ["oillipheist"],
#     "role": ["lake serpent"],
#     "weapons": ["bite"]}}
#  ]}
# ///
