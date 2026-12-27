"""Basan, Medium, 25 mm base: the fire-breathing rooster of Japanese folklore (Iyo, Shikoku), a great
chicken-like bird with a crimson crest that lives in bamboo groves, comes out at night beating its wings with a
"basa-basa" sound and breathes a ghostly fire that burns nothing. It stands in a bamboo grove with its wings
flared and its neck stretched forward, crowing out a ribbon of cold flame, its huge crest and wattles flaring,
its long sickle tail feathers sweeping behind.

Built directly as one signed-distance field in the 25 mm frame: a heavy rooster body with layered hackle
feathers on the neck, wings half-opened with fanned flight feathers, long arching sickle tail feathers, strong
scaled legs with spurs and splayed toes, a head with a tall serrated crest, hanging wattles, a hooked beak
open, and a ribbon of flame tongues pouring from it; a few bamboo culms with nodes and leaf sprays.

Base (earth): a bamboo grove floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Basan", "diam": 25.0, "size": "M", "height": 18.0, "color": (170, 80, 50)}
TAGS = {"category": "monster", "race": "basan", "creature_type": "monstrosity", "role": "fire breather",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant rooster", "ghost fire breath", "crest and wattles", "sickle tail"],
        "pose": "wings flared, neck stretched, breathing a ribbon of flame"}
INFO = {}


def build():
    return rustmodel.build("basan", INFO)  # dnd-models/src/models/basan.rs


def measure_height(m):
    """Top of the bamboo culms above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/basan.py",
#  "items": [
#   {"id": "detail:basan", "name": "Basan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/basan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["crest and wattles", "ghost fire breath", "giant rooster", "sickle tail"],
#     "origin": ["japanese"],
#     "pose": ["wings flared, neck stretched, breathing a ribbon of flame"],
#     "race": ["basan"],
#     "role": ["fire breather"]}}
#  ]}
# ///
