"""Keukegen, Small, 25 mm base: the hairy-hairy-hairy yokai of Japanese folklore (Toriyama Sekien), a small creature
like a dog-sized ball of long, matted hair, that lives in the damp, dark crawlspaces under old houses and brings
sickness to the household. It shuffles out from under the raised floor of an old house, a shaggy heap of long hair
with only two glinting eyes and a little nose peeking out, its feet hidden, dust balls and a mouldy wooden bowl
around it, mushrooms sprouting from the damp posts.

Built directly as one signed-distance field in the 25 mm frame: a narrow veranda edge (engawa, boards running along it
on a sill beam, short posts and foundation stones) leaving a dark crawlspace, with a step stone in front and cobwebs
strung between the posts and the sill; the keukegen: a lumpy round body covered in clumps of fine, wavy, tangled
strands that sweep to the ground with curled, matted tips, stray strands crossing between clumps and dust balls caught
in the hair; the hair parts wide over a hollow face with two raised glinting dome eyes and a small nose, two tiny paws
peeking from under the hair; a centipede scurrying out from under the floor, dust balls, a mouldy bowl, clusters of
mushrooms on the posts, the foundation stones and the step stone.

Base (earth): a damp crawlspace.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Keukegen", "diam": 25.0, "size": "S", "height": 11.0, "color": (90, 80, 70)}
TAGS = {"category": "monster", "race": "keukegen", "creature_type": "monstrosity", "role": "sickness bringer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ball of hair", "two eyes", "crawlspace", "veranda", "step stone", "cobwebs", "centipede", "mushrooms"],
        "pose": "shuffling out from under a raised floor"}
INFO = {}


def build():
    return rustmodel.build("keukegen", INFO)  # dnd-models/src/models/keukegen.rs


def measure_height(m):
    """Top of the raised floor above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/keukegen.py",
#  "items": [
#   {"id": "detail:keukegen", "name": "Keukegen", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/keukegen.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["ball of hair", "centipede", "cobwebs", "crawlspace", "mushrooms", "step stone", "two eyes", "veranda"],
#     "origin": ["japanese"],
#     "pose": ["shuffling out from under a raised floor"],
#     "race": ["keukegen"],
#     "role": ["sickness bringer"]}}
#  ]}
# ///
