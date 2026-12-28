"""Yamata no Orochi, Large, 50 mm base: the eight-headed, eight-tailed great serpent of the Kojiki, whose body spanned
eight valleys and eight hills, with moss and cypress growing on its back and a belly bloody and inflamed, slain by the
storm god Susanoo after he set out eight vats of strong sake and cut it apart while it slept drunk. Its great body
lies in a stacked coil on a rolling hillside, five of its eight necks arched down so the heads drink from the sake
vats, three reared high, its eight tails fanned out across the hills behind; little Susanoo waits on a rock in front
with his sword.

Built directly as one signed-distance field in the 50 mm frame:
- Body, necks and tails are `_Scaly` tubes: the distance to the nearest centreline sample, with relief laid out in
  the tube's own frame (along the centreline, and round it from the dorsal line): shingled scales in staggered rows,
  belly scutes as broad transverse bands over the ventral third. The coil is rolled outward so its belly shows on the
  outer flank, swollen, with blistered, inflamed scutes and raw cracks between them.
- The coil: one and a half turns, the inner turn heaped on top of the outer, round a hub from which the necks rise;
  dorsal ridge plates down the inner turn; moss mats and cypress trees (trunk and stacked tufted cones) on top.
- Necks: belly scutes underneath and a row of ridge plates on top (a rotation-minimising frame keeps the top on the
  outside of each arch). Each ends in a horned, fanged dragon-serpent head; five snouts dip into the vats' sake.
- Eight tails root along the rear of the outer coil and wind outward over the hills to the rim.
- Eight hooped, staved sake vats; Susanoo (hakama, mizura side loops, beard) holding the Totsuka sword in a raised
  guard on a rock.

Base (rocky): a rolling hillside.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yamata no Orochi", "diam": 50.0, "size": "L", "height": 30.0, "color": (90, 100, 70)}
TAGS = {"category": "monster", "race": "yamata_no_orochi", "creature_type": "dragon", "role": "great serpent",
        "weapons": [], "gear": ["sake vats"], "armor": "none",
        "features": ["eight heads", "eight tails", "scales", "belly scutes", "ridge plates", "inflamed belly",
                     "moss and trees on its back", "cypress trees", "sake vats", "heads drinking sake",
                     "susanoo with sword"],
        "pose": "coiled on a hillside, five heads drinking from the sake vats, three reared"}
INFO = {}


def build():
    return rustmodel.build("yamata_no_orochi", INFO)  # dnd-models/src/models/yamata_no_orochi.rs


def measure_height(m):
    """Top of the tallest head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamata_no_orochi.py",
#  "items": [
#   {"id": "detail:yamata_no_orochi", "name": "Yamata no Orochi", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["hills"],
#     "features": ["belly scutes", "cypress trees", "eight heads", "eight tails", "heads drinking sake", "inflamed belly", "moss and trees on its back", "ridge plates", "sake vats", "scales", "susanoo with sword"],
#     "gear": ["sake vats"],
#     "origin": ["japanese"],
#     "pose": ["coiled on a hillside, five heads drinking from the sake vats, three reared"],
#     "race": ["yamata_no_orochi"],
#     "role": ["great serpent"]}}
#  ]}
# ///
