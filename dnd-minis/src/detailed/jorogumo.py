"""Jorogumo, Large, 50 mm base: the binding bride of Japanese folklore, a golden orb-weaver spider that
lives four hundred years and gains the power to take the form of a beautiful woman, luring men to her lair
with the music of a biwa and binding them in silk. She is shown half-transformed: the upper body of a woman
in a kimono rising from the front of a huge spider's body, her long hair loose, one hand plucking a thread of
her web like a lute string, the other beckoning; the spider's eight striped legs stand on the stones of a
waterfall pool, a wrapped victim hangs in the web strung between two dead trees behind her.

Built directly as one signed-distance field in the 50 mm frame: a large banded abdomen and a cephalothorax;
eight long jointed legs with banded segments and claw tips; the woman's torso in a kimono bodice with crossed
collar and obi, arms in sleeves, a face with a calm smile, hair in a loose fall with pins; two dead trees
with an orb web of radial and spiral threads between them; a silk-wrapped victim; pool stones.

Base (rocky): a stony pool edge.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jorogumo", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 110, 60)}
TAGS = {"category": "monster", "race": "jorogumo", "creature_type": "monstrosity", "role": "seducer",
        "weapons": [], "gear": ["web"], "armor": "none",
        "features": ["spider body", "woman's torso", "orb web", "wrapped victim", "kimono"],
        "pose": "rearing on eight legs before her web, beckoning"}
INFO = {}


def build():
    return rustmodel.build("jorogumo", INFO)  # dnd-models/src/models/jorogumo.rs


def measure_height(m):
    """Top of the dead trees above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jorogumo.py",
#  "items": [
#   {"id": "detail:jorogumo", "name": "Jorogumo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/jorogumo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "water"],
#     "features": ["kimono", "orb web", "spider body", "woman's torso", "wrapped victim"],
#     "gear": ["web"],
#     "origin": ["japanese"],
#     "pose": ["rearing on eight legs before her web, beckoning"],
#     "race": ["jorogumo"],
#     "role": ["seducer"]}}
#  ]}
# ///
