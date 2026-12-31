"""Teakettler (#2810), Small, 25 mm base: a creature of American lumberjack folklore from Minnesota and Wisconsin, a small dog with stubby
legs and the ears of a cat. It walks only backward, steam pours from its mouth, and it whistles like a boiling kettle.

The camp cook has mixed the two up in the dark.

- Teakettler: stands on the iron grate over the campfire and enjoys the warmth, eyes shut, cheeks puffed, lips pursed, a cloud of steam
  rising from them. Shaggy coat, curled tail, and the cook's quilted pot holder on its back.
- The real kettle: a dog collar with studs, buckle and name tag, a leash to a stake, and a bone in front of it.
- A mouse holds up a thimble and waits for tea.
- Base: trodden soil, burning logs, stones, grass.

FDM: thicker bars, rope, tufts, tips, handle and fingers, fewer bars and tufts of fur, wider grooves, no dimples and whisker pits.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y and -X; the mouse is at -X, the kettle at +X.
"""
from detailkit import rustmodel

META = {"name": "Teakettler", "diam": 25.0, "size": "S", "height": 21.9, "color": (150, 104, 66)}
TAGS = {"category": "monster", "race": "teakettler", "creature_type": "monstrosity", "role": "camp nuisance", "armor": "none",
        "weapons": ["steam", "bite"], "gear": ["pot holder", "kettle", "dog collar", "thimble", "bone"],
        "features": ["cat ears", "stubby legs", "steam from the mouth", "campfire", "mouse"],
        "pose": "standing on the grate over a campfire in place of the kettle"}
INFO = {}


def build():
    return rustmodel.build("teakettler", INFO)  # dnd-models/src/models/teakettler.rs


def measure_height(m):
    """Tip of the ears above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/teakettler.py",
#  "items": [
#   {"id": "detail:teakettler", "name": "Teakettler", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["campfire", "cat ears", "mouse", "steam from the mouth", "stubby legs"],
#     "gear": ["bone", "dog collar", "kettle", "pot holder", "thimble"],
#     "origin": ["american"],
#     "pose": ["standing on the grate over a campfire in place of the kettle"],
#     "race": ["teakettler"],
#     "role": ["camp nuisance"],
#     "weapons": ["bite", "steam"]}}
#  ]}
# ///
