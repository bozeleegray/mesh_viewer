"""Nue, Medium, 25 mm base: the chimera of Japanese legend and the Tale of the Heike. Night after night a black cloud settled on the roof
of the imperial palace and the emperor fell ill, until Minamoto no Yorimasa shot into it and brought this down: the face
of a monkey, the body of a tanuki, the legs of a tiger and a living snake for a tail. Here it comes over the roof ridge
out of its cloud, and Yorimasa's first arrow has missed.

Body: lofted sections (`loft.Loft`) with separate muscles over the shoulder, forearm, thigh and gaskin. The barrel has a
tanuki's thick coat of overlapping locks; the legs have a tiger's short fur with tapered stripes.
Head: a snarling macaque: bare face under a heavy brow, wrinkled muzzle, long canines, ears in a radiating ruff. It is
meshed on a finer grid than the rest and set into it.
Tail: a snake with rows of overlapping scales and belly scutes, rearing over the back to strike past the left shoulder.

Base: a tiled palace roof with rolls of round tiles, a stacked ridge and a demon end-tile (onigawara); the black cloud in
scrolls round its edge; the arrow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nue", "diam": 25.0, "size": "M", "height": 13.0, "color": (120, 96, 70)}
TAGS = {"category": "monster", "race": "nue", "creature_type": "monstrosity", "role": "omen",
        "weapons": ["bite", "claws", "snake bite"], "gear": [], "armor": "none",
        "features": ["monkey face", "snake tail", "tiger stripes", "fangs", "shaggy", "storm cloud", "tiled roof",
                     "demon end-tile", "arrow"],
        "pose": "stalking over a roof ridge, snake tail rearing over the back"}
INFO = {}


def build():
    return rustmodel.build("nue", INFO)  # dnd-models/src/models/nue.rs


def measure_height(m):
    """Top of the monkey's skull above the base top (the snake is higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nue.py",
#  "items": [
#   {"id": "detail:nue", "name": "Nue", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/nue.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["arrow", "demon end-tile", "fangs", "monkey face", "shaggy", "snake tail", "storm cloud", "tiger stripes", "tiled roof"],
#     "origin": ["japanese"],
#     "pose": ["stalking over a roof ridge, snake tail rearing over the back"],
#     "race": ["nue"],
#     "role": ["omen"],
#     "weapons": ["bite", "claws", "snake bite"]}}
#  ]}
# ///
