"""Merfolk Wavebender (Crest), an alternate pose (#1143), Medium, 25 mm base: a merfolk mage conducting the sea with open hands.

The tail comes down in front, coils once round on the water and lifts its fluke at the back. A stream of water
leaves the sea by the right hand, climbs behind the back and breaks in a foaming crest over the raised left palm;
a second, twisted spout rises from the sea to meet the lowered right palm. Hair in long locks drifts with the
current under a coral circlet; fin ears, forearm fins, a scallop-shell breastplate and a pearl necklace.

`Sweep` is a solid along a curve given by its cross-section in curve coordinates; the scaled tail and the
grooved streams of water are both made with it.

HP 97 is engraved under the base, as on the Breaker pose (2024 Monster Manual, by way of aidedd.org).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Merfolk Wavebender (Crest)", "diam": 25.0, "size": "M", "height": 27.6, "color": (74, 140, 146)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "mage",
        "weapons": ["water magic"], "gear": ["coral circlet", "pearl necklace"], "armor": "mixed",
        "features": ["fish tail", "scales", "fin ears", "forearm fins", "long hair", "conjured wave"],
        "pose": "coiled on the sea, bending a wave overhead"}
INFO = {}


def build():
    return rustmodel.build("merfolk_wavebender_crest", INFO)  # dnd-models/src/models/merfolk_wavebender_crest.rs


def measure_height(m):
    """Top of the hair, without the circlet or the wave, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender_crest.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender_crest", "name": "Merfolk Wavebender (Crest)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.6, "hp": 97, "armor_class": 14, "challenge": 6.0, "stat_block": "Merfolk Wavebender (Monster Manual 2024)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["elemental"],
#     "damage": ["cold"],
#     "environment": ["coast", "plane-of-water", "water"],
#     "features": ["conjured wave", "fin ears", "fish tail", "forearm fins", "long hair", "scales"],
#     "gear": ["coral circlet", "pearl necklace"],
#     "pose": ["coiled on the sea, bending a wave overhead"],
#     "race": ["merfolk"],
#     "resistance": ["cold"],
#     "role": ["mage"],
#     "weapons": ["water magic"]}}
#  ]}
# ///
