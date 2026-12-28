"""Firebird, Medium, 25 mm base: the Zhar-ptitsa of Slavic folklore, whose feathers glow like flame and who steals the
golden apples from the tsar's orchard. Caught in the act: it stands on a bough with its wings thrown up, an apple
clutched in one foot, and its burning train pours off the branch and sweeps round the tree to the ground.

Detail pass:
- Train (`_plume`): six long plumes that follow curves, each with a shaft, slanting barbs, a flame-tongued edge, a
  raised eye-spot and a licking tip. They come to rest on the ground. It was five stiff rods ending in lumps.
- Wings: an arm under slotted flight feathers with burning tips, and two rows of coverts on both faces.
- Body: contour feathers laid along the form, hackles down the neck, feathered thighs, bare shanks, hooked talons.
- Head: hooked beak with a gape and nostrils, browed eyes, a fan of five flame-tipped crest plumes.
- Tree: ridged bark, spreading roots, a knot hole, twigs, veined leaves, and dimpled apples on stems.

Base (earth): the gardener's wicker basket of apples, windfalls, grass, and the one glowing feather that Ivan finds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Firebird", "diam": 25.0, "size": "M", "height": 21.0, "color": (214, 120, 52)}
TAGS = {"category": "monster", "race": "firebird", "creature_type": "celestial", "role": "omen",
        "weapons": ["talons", "fire"], "gear": ["golden apples", "wicker basket"], "armor": "none",
        "features": ["flame plumes", "feathered wings", "long tail", "crest", "golden apples", "apple tree"],
        "pose": "on an apple bough, wings raised, an apple in one foot, train sweeping to the ground"}
INFO = {}


def build():
    return rustmodel.build("firebird", INFO)  # dnd-models/src/models/firebird.rs


def measure_height(m):
    """Top of the head above the base top (crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/firebird.py",
#  "items": [
#   {"id": "detail:firebird", "name": "Firebird", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/firebird.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["forest", "grassland"],
#     "features": ["apple tree", "crest", "feathered wings", "flame plumes", "golden apples", "long tail"],
#     "gear": ["golden apples", "wicker basket"],
#     "origin": ["slavic"],
#     "pose": ["on an apple bough, wings raised, an apple in one foot, train sweeping to the ground"],
#     "race": ["firebird"],
#     "role": ["omen"],
#     "weapons": ["fire", "talons"]}}
#  ]}
# ///
