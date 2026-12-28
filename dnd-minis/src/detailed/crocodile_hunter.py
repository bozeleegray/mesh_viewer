"""Crocodile Hunter (#1802), Medium NPC, 25 mm base: a swamp hunter tying a live crocodile's jaws shut.

His left boot is planted on the snout; he leans back and hauls on both ends of the rope that is wound round the jaws,
the right fist pulled up to the shoulder, the left low in front. The crocodile lies half sunk in the mud and curls right
round him: head and clawing forefoot in front, scuted back along his left side, tail lashing up out of the mud behind.

Hunter: an elliptical torso profile in a frame leaning back (`Torso`), once for the bare chest and once, grown and cut open
in front, for the crocodile-hide vest. Crocodile: `CrocHead` is one distance function with separate upper and lower jaw
profiles in a frame along the snout; the body is a tube along a spline carrying scutes and a crest.

Base: churned mud with a bow wave pushed up round the crocodile, a bitten-through boot, rushes.

Townsfolk NPC; the SRD has no crocodile hunter, so the base carries the Tribal Warrior stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Crocodile Hunter", "diam": 25.0, "size": "M", "height": 27.0, "color": (128, 112, 82)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "crocodile hunter", "armor": "none",
        "weapons": ["spear", "knife"], "gear": ["rope", "torn boot"],
        "features": ["crocodile", "crocodile-tooth hatband", "hide vest", "scars", "moustache", "mud", "rushes"],
        "pose": "one boot on a crocodile's snout, hauling the rope tight round its jaws"}
INFO = {}


def build():
    return rustmodel.build("crocodile_hunter", INFO)  # dnd-models/src/models/crocodile_hunter.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crocodile_hunter.py",
#  "items": [
#   {"id": "detail:crocodile_hunter", "name": "Crocodile Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/crocodile_hunter.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["swamp"],
#     "features": ["crocodile", "crocodile-tooth hatband", "hide vest", "moustache", "mud", "rushes", "scars"],
#     "gear": ["rope", "torn boot"],
#     "pose": ["one boot on a crocodile's snout, hauling the rope tight round its jaws"],
#     "race": ["human"],
#     "role": ["crocodile hunter"],
#     "weapons": ["knife", "spear"]}}
#  ]}
# ///
