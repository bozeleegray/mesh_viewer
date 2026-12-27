"""Azukiarai, Small, 25 mm base: the bean washer of Japanese folklore, a small, hunched old man heard by
rivers at dusk washing azuki beans with a "shoki shoki" sound and singing about whether to wash beans or
catch a man to eat. He squats on the bank of a stream, grinning, a bamboo sieve of beans in both hands dipped
over the water, beans spilling from it onto a flat stone, a bundle of beans in a cloth beside him.

Built directly as one signed-distance field in the 25 mm frame: squatting legs (thighs up, knees high, bare
feet flat with toes), a hunched back under a ragged short kimono with a rope belt, a big bald head with a
fringe of wild hair, bushy brows, big ears, a long nose and a wide toothy grin, thin arms, bony hands round
a woven sieve heaped with beans; a stream channel with ripples, a stepping stone and the bean bundle.

Base (earth): a stream bank.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Azukiarai", "diam": 25.0, "size": "S", "height": 12.0, "color": (170, 140, 112)}
TAGS = {"category": "monster", "race": "azukiarai", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["bamboo sieve", "azuki beans"], "armor": "none",
        "features": ["old man", "big grin", "bald head", "squatting"],
        "pose": "squatting on a stream bank washing beans in a sieve"}
INFO = {}


def build():
    return rustmodel.build("azukiarai", INFO)  # dnd-models/src/models/azukiarai.rs


def measure_height(m):
    """Top of the bald head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/azukiarai.py",
#  "items": [
#   {"id": "detail:azukiarai", "name": "Azukiarai", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/azukiarai.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["water"],
#     "features": ["bald head", "big grin", "old man", "squatting"],
#     "gear": ["azuki beans", "bamboo sieve"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a stream bank washing beans in a sieve"],
#     "race": ["azukiarai"],
#     "role": ["trickster"]}}
#  ]}
# ///
