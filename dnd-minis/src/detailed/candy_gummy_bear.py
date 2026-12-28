"""Gummy Bear, Large, 50 mm base: a brown bear's worth of cherry gelatin, set in no mold anyone remembers making, with a
meal that will not stay down. It sits as it came out of the mold, soles forward, and the knight it swallowed is cutting
his way out: his face, his spread hands and a knee push the belly out from inside, and his sword has come through its
shoulder. The bear stares down at him and tries to press him back in. In its other paw a gingerbread man, one leg gone
already, throws up his arms. Somebody has bitten its ear.

Behind: the knight's shield, half drowned in the flank, and an older meal, a skull and a groping arm. The body is one soft
mass with rolls at neck and waist, a molded coat, the seam of the mold up its sides, bubbles, paw pads, claws and drips.

Base: piped frosting, a puddle of melted gelatin, the knight's great helm, the gingerbread leg and its crumbs, a wall of
sugar cubes, gumdrops, a mint and sprinkles. Original design. Stand-in stat block: Brown Bear.

Print: resin with light supports under the raised arm, the gingerbread man, the jaw and the sword; FDM with tree supports
in the same places.
"""
from detailkit import rustmodel

META = {"name": "Gummy Bear", "diam": 50.0, "size": "L", "height": 34.6, "color": (178, 58, 62)}
TAGS = {"category": "monster", "race": "gummy bear", "creature_type": "ooze", "role": "brute", "weapons": ["bite", "claws"],
        "gear": ["swallowed sword", "swallowed shield", "great helm", "gingerbread man"], "armor": "none",
        "features": ["gelatin body", "swallowed knight", "skull", "skeletal hand", "bitten ear", "drips", "open jaws"],
        "pose": "sitting, pressing a swallowed knight back into its belly"}


def build():
    return rustmodel.build("candy_gummy_bear")  # dnd-models/src/models/candy_gummy_bear.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gummy_bear.py",
#  "items": [
#   {"id": "detail:candy_gummy_bear", "name": "Gummy Bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.6, "hp": 34, "armor_class": 11, "challenge": 1.0, "stat_block": "Brown Bear (SRD 5.1)", "engraved": "HP 34 (Brown Bear)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest"],
#     "features": ["bitten ear", "drips", "gelatin body", "open jaws", "skeletal hand", "skull", "swallowed knight"],
#     "gear": ["gingerbread man", "great helm", "swallowed shield", "swallowed sword"],
#     "pose": ["sitting, pressing a swallowed knight back into its belly"],
#     "race": ["gummy bear"],
#     "role": ["brute"],
#     "theme": ["candy"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
