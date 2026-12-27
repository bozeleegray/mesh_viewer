"""Sunakake-baba, Medium, 25 mm base: the sand-throwing hag of Japanese folklore (Nara and Hyogo), an old
woman who hides in the trees by lonely shrines and throws sand down on people walking beneath. She crouches
on a crooked branch of an old pine by a shrine path, cackling, one hand flinging a stream of sand that pours
down to the path in a widening plume, the other gripping the trunk; a little bag of sand hangs at her waist,
and sand lies heaped on a stone lantern below.

Built directly as one signed-distance field in the 25 mm frame: a gnarled pine (trunk, roots, a crooked
branch, needle tufts); a crouching old woman (bent back, knobbly knees, bare feet gripping the branch, a
ragged kimono, a sash with a cloth sand bag, wild white hair, a hooked nose, a toothy cackle); the flung sand
as a plume of particles joined into a falling stream down to a sand heap on the path (which also braces the
pose); a small stone lantern.

Base (earth): a shrine path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sunakake-baba", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 130, 110)}
TAGS = {"category": "monster", "race": "sunakake-baba", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["sand bag"], "armor": "none",
        "features": ["old woman", "throws sand", "lurks in trees", "wild white hair"],
        "pose": "crouched on a pine branch, flinging sand down onto the path"}
INFO = {}


def build():
    return rustmodel.build("sunakake_baba", INFO)  # dnd-models/src/models/sunakake_baba.rs


def measure_height(m):
    """Top of the pine's crown above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sunakake_baba.py",
#  "items": [
#   {"id": "detail:sunakake_baba", "name": "Sunakake-baba", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/sunakake_baba.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "temple"],
#     "features": ["lurks in trees", "old woman", "throws sand", "wild white hair"],
#     "gear": ["sand bag"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a pine branch, flinging sand down onto the path"],
#     "race": ["sunakake-baba"],
#     "role": ["trickster"]}}
#  ]}
# ///
