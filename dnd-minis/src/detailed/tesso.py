"""Tesso, Medium, 25 mm base: the iron rat of Japanese folklore, the vengeful spirit of the monk Raigo of Mii-dera,
who starved himself to death in rage and returned as a giant rat with teeth of iron and a body of stone, leading
eighty-four thousand rats to devour the sutras and Buddhist statues of the rival Enryaku-ji. It crouches on a heap
of torn sutra scrolls in a temple, gnawing a scroll held in its forepaws, a monk's rosary still about its neck,
while smaller rats swarm over the scrolls around it.

Built directly as one signed-distance field in the 25 mm frame: a huge rat with a hunched, stony body, coarse
fur ridges, heavy haunches, a long scaly tail curling round the base, clawed forepaws gripping a scroll, a long
snout with whiskers, round ears, beady eyes and great iron incisors; a prayer-bead rosary on its neck; a heap of
unrolled sutra scrolls with wooden rollers; a toppled wooden sutra box; four smaller rats.

Base (flagstone): a temple floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tesso", "diam": 25.0, "size": "M", "height": 13.0, "color": (110, 100, 95)}
TAGS = {"category": "monster", "race": "tesso", "creature_type": "monstrosity", "role": "vengeful spirit",
        "weapons": [], "gear": ["rosary"], "armor": "none",
        "features": ["giant rat", "iron teeth", "rat swarm", "torn sutras"],
        "pose": "crouched on a heap of sutra scrolls gnawing one"}
INFO = {}


def build():
    return rustmodel.build("tesso", INFO)  # dnd-models/src/models/tesso.rs


def measure_height(m):
    """Top of the rat's ears above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tesso.py",
#  "items": [
#   {"id": "detail:tesso", "name": "Tesso", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/tesso.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["temple"],
#     "features": ["giant rat", "iron teeth", "rat swarm", "torn sutras"],
#     "gear": ["rosary"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a heap of sutra scrolls gnawing one"],
#     "race": ["tesso"],
#     "role": ["vengeful spirit"]}}
#  ]}
# ///
